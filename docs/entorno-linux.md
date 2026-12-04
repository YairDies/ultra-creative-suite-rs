# El entorno de Linux para verificar GTK

**3 de diciembre de 2026.** Hasta hoy, GTK era «compila o no compila»: no había forma de ejecutarlo
desde este equipo, así que cada cambio en la interfaz de Linux se verificaba con el guion de MSYS2 y
poco más. Eso cambió al montar una **máquina virtual de Ubuntu Desktop con GTK4, Orca y AT-SPI**,
accesible por `ssh`, en la que la aplicación **se ejecuta** y su árbol de accesibilidad **se vuelca**.

## La máquina

* **Ubuntu Desktop 26.04.1 LTS**, con sesión de escritorio (Wayland) y `systemd --user`.
* **GTK 4.22.4** (`pkg-config --modversion gtk4`).
* **AT-SPI activo**: `at-spi-dbus-bus.service` en `active (running)` bajo el bus del usuario.
* Acceso por `ssh ubuntu-vm`.

## Lo que hubo que instalar

No venía casi nada de lo necesario. La lista exacta, en un solo comando:

```bash
sudo apt-get update
sudo apt-get install -y \
  python3-pyatspi xvfb scrot imagemagick \
  git libasound2-dev libayatana-appindicator3-dev
```

Y Rust, que **no viene en los repositorios de Ubuntu** en una versión aceptable: se instala con
`rustup`, que es además lo que respeta la `rust-version` del proyecto.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
source "$HOME/.cargo/env"
rustup component add rustfmt clippy
```

Lo que **ya estaba**: `libgtk-4-dev`, `build-essential`, `libssl-dev` y `pkg-config`.

## El ciclo de verificación

Cada cambio de GTK pasa por los tres escalones: compila, se ejecuta, y **su árbol de accesibilidad se
compara con la checklist**.

### 1. Sincronizar y compilar

```bash
ssh ubuntu-vm 'source $HOME/.cargo/env && cd ~/ultra-creative-suite-rs && git pull && cargo build -p ultra-ai-settings'
```

Para iterar sin commitear, se copia el fichero cambiado:

```bash
scp apps/ultra-ai-settings/src/gtk_ui.rs ubuntu-vm:~/ultra-creative-suite-rs/apps/ultra-ai-settings/src/
```

### 2. Ejecutar sobre Xvfb y capturar

Sirve para **ver** la ventana sin molestar la sesión real, y es reproducible.

```bash
ssh ubuntu-vm '
  cd ~/ultra-creative-suite-rs
  Xvfb :99 -screen 0 1280x800x24 >/tmp/xvfb.log 2>&1 &
  sleep 1
  DISPLAY=:99 ./target/debug/ultra-ai-settings >/tmp/app.log 2>&1 &
  sleep 5
  DISPLAY=:99 scrot -o /tmp/shot.png
  kill %1 %2 2>/dev/null
'
scp ubuntu-vm:/tmp/shot.png ./shot-gtk.png
```

Si la aplicación no arranca, `ssh ubuntu-vm 'cat /tmp/app.log'` dice por qué.

### 3. Volcar el árbol de accesibilidad

**Esto es lo que sustituye a «oír a Orca»**: en vez de escuchar, se le pide a AT-SPI exactamente lo
que Orca recibe. El script vive en `scripts/dump_atspi.py`.

Necesita la **sesión real**, no la de `ssh`: hay que tomar el bus del escritorio.

```bash
ssh ubuntu-vm '
  cd ~/ultra-creative-suite-rs
  eval $(systemctl --user show-environment | grep -E "^(DISPLAY|WAYLAND_DISPLAY|XDG_RUNTIME_DIR|DBUS_SESSION_BUS_ADDRESS)=" | sed "s/^/export /")
  ./target/debug/ultra-ai-settings >/tmp/app-real.log 2>&1 &
  sleep 5
  python3 scripts/dump_atspi.py ultra-ai-settings > /tmp/atspi.txt
  kill %1 2>/dev/null
'
scp ubuntu-vm:/tmp/atspi.txt ./atspi-gtk.txt
```

## Qué se comprueba en el volcado

Contra la checklist de `docs/ultra-ai-settings-ui.md`:

* los nodos de sección con su rol y su **nombre numerado**;
* el estado `EXPANDED`/`COLLAPSED` donde corresponda;
* que las filas lleven **la posición en el nombre** («N de M»);
* que cada botón diga **qué hace y sobre qué** («subir Groq en la cadena de transcripción»);
* que existan las **regiones vivas**.

## Lo que este entorno no puede verificar

* **El oído de Orca**: el volcado dice *qué* se anuncia; si suena natural y en el orden correcto en
  tiempo real, eso es del usuario.
* **La navegación con teclado en vivo**: el árbol muestra el estado del foco; que moverse con las
  flechas «se sienta bien» es del usuario.
* **NVDA en Windows**, que sigue siendo la verificación pendiente de los pasos 1 a 6 de esa ventana.

## Lo que la ejecución encontró, y la compilación no

En la primera hora de uso real, ejecutar la ventana encontró **cuatro fallos** que el typecheck no
podía ver. Se apuntan aquí porque son la justificación de todo este montaje:

| Fallo | Cómo se vio | Por qué la compilación no lo ve |
|---|---|---|
| El desplegable de idioma mostraba «English» con la interfaz en español | captura | compila igual: el control se crea y se rellena mal |
| El sidebar no cambiaba de página salvo en español | el árbol AT-SPI y la captura tras pulsar | comparaba el nombre **traducido** con una cadena fija en español |
| El clic no cambiaba de sección | captura antes y después de pulsar | `activate` solo salta con Enter o Espacio |
| El sidebar y las páginas eran **hermanos**, no dos columnas | captura | el `Paned` se creaba y se añadía sin su segunda hija |

El cuarto es el más elocuente: el código era **correcto para el compilador** y la ventana estaba mal.
Ninguna prueba automática de las que tenemos lo habría dicho.

### Las dos trampas de Xvfb, para no repetirlas

* **Sin `GSK_RENDERER=cairo`** la ventana **nunca se mapea**: en Xvfb no hay Vulkan ni EGL, GTK no
  consigue crear la superficie y la captura sale negra de 3 KB. El log lo dice
  (`VK_ERROR_INCOMPATIBLE_DRIVER`, `MESA: error: ZINK`), y `xwininfo -root -children` muestra
  **0 children**, que es la pista definitiva.
* **`pgrep` sin `-f` no encuentra el proceso**: Linux trunca el nombre a 15 caracteres
  (`ultra-ai-settin`), así que `pgrep -c ultra-ai-settings` devuelve 0 aunque la aplicación esté
  viva. Hay que usar `pgrep -fc`.

### Dos trampas más, y la segunda es de método

**`gtk::Application` deduplica por `application_id`.** Si queda una instancia viva, la nueva **se
conecta a ella**, hace `present()` de la ventana **vieja** y se cierra. El volcado enseña entonces la
configuración anterior y parece que la aplicación ignora el fichero que se le pasa. Hay que matar
todo antes de arrancar, y el script lo hace con `pkill -9` y lo comprueba.

**Y la de método: sincronizar la máquina virtual de verdad.** Durante una sesión entera se
verificaron cambios **copiados con `scp`** sin hacer `git pull`, así que la VM tenía un `main.rs` de
días antes. El síntoma fue `Opción desconocida --config`: el binario era más viejo que la opción. El
ciclo correcto es **commit → push → `git pull` en la VM**, y `scp` solo para el fichero que se está
iterando. Comprobarlo antes de medir: `git log --oneline -1` en la VM tiene que coincidir con el de
aquí, y la fecha de `main.rs` con la del binario.

### El typecheck de Windows no es clippy

`scripts/typecheck-gtk.ps1` lanza **`cargo check`**, no `cargo clippy`. Así que el código de GTK
pasaba el typecheck local y **la CI de Linux lo tumbaba por avisos de clippy** —`needless_borrow` en
dos sitios— que aquí no se veían: el fichero está detrás de `cfg(target_os = "linux")` y el clippy
normal no lo compila.

Antes de comitear un cambio de GTK hay que pasar **los dos**: el typecheck, y una copia del guion que
lance `cargo clippy -- -D warnings` (está descrita arriba). O, más simple y definitivo: compilar con
clippy **en la máquina virtual**, que es la que tiene el código de verdad.

### Resuelto: el nombre accesible de un botón se da con `LabelledBy`, no con `Label`

**Medido el 4 de diciembre de 2026, en GTK 4.22.** El volcado mostraba los botones con el **nombre
pelado**: `Subir`, `Bajar`, `Quitar`, `Editar`, aunque el código les ponía
`update_property(Label)` con la frase completa. En los `Entry` de solo lectura la misma propiedad
**sí** funcionaba, así que la diferencia era el tipo de control.

**Lo que no funciona**, en un `Button` con etiqueta visible:

```rust
boton.update_property(&[accessible::Property::Label("subir Groq en la cadena")]);
// el árbol sigue diciendo: button name='Subir'
```

**Lo que funciona** — la relación `LabelledBy` con un `Label` oculto colgado del propio botón:

```rust
fn nombrar_boton(boton: &gtk::Button, nombre: &str) {
    let oculto = gtk::Label::new(Some(nombre));
    oculto.set_visible(false);
    // Colgado del botón: así el Label viaja con él y la relación no apunta a algo que no está.
    oculto.set_parent(boton);
    boton.update_relation(&[accessible::Relation::LabelledBy(&[oculto.upcast_ref()])]);
}
```

**La clave está en `set_parent`**: un `Label` suelto con `set_visible(false)` no siempre existe para
la accesibilidad, y la relación entonces no resuelve. Colgándolo del botón sí.

**Salida del volcado que lo confirma:**

```
button name='Editar Groq (1/2)'
button name='Quitar Mistral (2/2)'
button name='Subir groq en speech-to-text+word'
button name='Bajar groq en speech-to-text+word'
button name='Quitar groq en speech-to-text+word'
button name='Añadir a la cadena: speech-to-text+word'
button name='Dar de alta el proveedor completa antes los campos obligatorios'
```

El botón **sigue siendo un botón** —`FOCUSABLE`, activable con Enter y Espacio—, que es lo que no se
podía perder cambiándolo por un `Entry`.

**La regla, para no volver a tropezar:** en GTK 4.22, el nombre accesible de un `Button` con etiqueta
visible **se controla con `LabelledBy`, no con `Label`**. En `Entry`, `Label` sí funciona.

### `text()` normaliza los huecos, y eso rompía la sustitución

**Medido el 4 de diciembre de 2026.** El volcado mostraba un texto de estado así:

```
text name='{$name}: pendiente de descarga'
```

Las llaves, a la vista. La causa: `Translator::text()` pasa el mensaje por el formateador de
Fluent, y con el argumento ausente **no lo sustituye pero normaliza el hueco** —`{ $name }` queda
como `{$name}`—. La sustitución que usa el proyecto, `textos_con(plantilla, "{ $name }", valor)`,
buscaba la forma del catálogo **con espacios** y no encontraba nada.

Afectaba a **todos** los usos de `textos_con` en la ventana de GTK, no solo al nuevo: entre ellos la
pregunta de la confirmación de borrado, que llevaba sesiones escrita así.

**El arreglo** es en el propio ayudante, no en cada llamada: si la primera sustitución no cambia nada,
se prueba la forma normalizada. Son veinte sitios y el siguiente que escriba `textos_con` no tiene
por qué saber este detalle del formateador.

```rust
pub fn textos_con(plantilla: &str, marcador: &str, valor: &str) -> String {
    let sustituido = plantilla.replace(marcador, valor);
    if sustituido == plantilla {
        let sin_espacios = marcador.replace("{ $", "{$").replace(" }", "}");
        return plantilla.replace(&sin_espacios, valor);
    }
    sustituido
}
```

**Lo que se ve ahora**, del volcado:

```
text name='Base (cuantizado q5_1): pendiente de descarga'
```

### El script de captura

`scripts/captura-gtk.sh` hace todo eso en un paso y deja el informe y la imagen en `/tmp`.

## El guion de MSYS2

`scripts/typecheck-gtk.ps1` **sigue sirviendo** para comprobar desde Windows que el código de GTK
compila, y es útil para no esperar a la máquina virtual. Lo que ya no es: la verificación principal.
Compilar no dice si la ventana se abre, ni si el lector anuncia lo que debe.
