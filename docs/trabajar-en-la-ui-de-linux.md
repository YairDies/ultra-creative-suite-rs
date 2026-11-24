# Trabajar en la interfaz de Linux

Esta página existe por una razón concreta: **el código de GTK no se puede compilar
en Windows**, y en este proyecto se escribe desde Windows. Eso convierte cada error
en un ciclo de integración continua de minutos, y ha costado varias rondas.

Lo que sigue es lo aprendido a base de fallos. No es teoría: cada punto viene de un
commit que falló.

---

## Sí hay compilador local: `scripts/typecheck-gtk.ps1`

Al principio de este documento decía que no lo había. Ya lo hay:

```sh
pwsh -File scripts/typecheck-gtk.ps1
```

Tarda alrededor de un minuto y comprueba el código de `ultra-ui-gtk` **desde
Windows**, contra un GTK4 de verdad. Sustituye a un ciclo de integración continua de
dos a cuatro minutos.

### Cómo se monta, una sola vez

1. **MSYS2** y su GTK4 (la versión de Windows, 4.24, que además es más nueva que la
   del CI):

   ```sh
   pacman -S --needed mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf mingw-w64-ucrt-x86_64-gcc
   ```

2. El objetivo GNU de Rust, porque el GTK de MSYS2 está compilado con MinGW:

   ```sh
   rustup target add x86_64-pc-windows-gnu
   ```

Ocupa unos 1,5 GB entre MSYS2 y sus paquetes. Conviene tener más de 3 GB libres: si
`target/` está crecido, `cargo clean` los devuelve.

### Por qué el guion hace lo que hace

El crate se compila **vacío** fuera de Linux, por dos motivos: una puerta
`#![cfg(target_os = "linux")]` y unas dependencias declaradas solo para Linux. El
guion abre los dos temporalmente, comprueba y **deja los ficheros en su sitio**,
tanto si la comprobación pasa como si no. Se verificó por huella: con un error
deliberado devuelve 101 y los ficheros quedan idénticos a como estaban.

Tres variables de entorno hacen falta, y las pone el guion:

- `PKG_CONFIG_PATH`, para que se encuentre el `.pc` de GTK4.
- `PKG_CONFIG_ALLOW_CROSS=1`, porque `pkg-config` se niega a trabajar en compilación
  cruzada salvo que se le diga que sí. Aquí lo es: la biblioteca es de Windows y el
  objetivo también.
- `PATH` con `C:\msys64\ucrt64\bin`, para que se use **su** `pkg-config` y no otro.

Lo que este guion **no** hace es ejecutar la aplicación: comprueba que compila, no
que funcione. Para eso sigue haciendo falta Linux.

---

## Se puede ejecutar, y conviene hacerlo

```sh
pwsh -File scripts/probar-gtk-en-windows.ps1 -Medio tono.wav -Captura ventana.png
```

Abre la interfaz de GTK **desde Windows**, con MSYS2, y guarda una captura de la
ventana. Con `-Captura` se usa `PrintWindow` con `PW_RENDERFULLCONTENT`, que captura la
ventana aunque otra esté encima: con una captura de pantalla normal se coge la ventana
que esté delante, y eso fue lo primero que me pasó.

**Compilar no basta.** Ninguno de estos defectos se veía en el código:

1. La aplicación **se cerraba** si le pasabas un fichero: GTK interpreta el argumento
   como una petición de «abrir» y, sin manejador, termina. Rompía la asociación de
   ficheros.
2. El aviso de los ajustes se **cortaba** en el borde de la ventana.
3. La línea de estado **nunca se escribía**: solo se anunciaba al lector, así que quien
   no use lector de pantalla no veía el estado. La de Windows sí lo mostraba.
4. Los tres campos de los proveedores de IA salían como **tres cajas vacías**. El nombre
   accesible estaba puesto —el lector lo leía—, pero en la pantalla no había nada que
   dijera qué iba en cada una. La de Windows tenía el mismo defecto, con el mismo
   origen: nombre accesible sin rótulo visible.
5. Las filas de la lista salían **sin nombre accesible**. GTK deduce el nombre de un
   botón a partir del rótulo que lleva dentro, pero no lo hace con las filas de una
   lista, así que el lector anunciaba «elemento de lista» y se quedaba ahí.

Y abriendo **las dos** interfaces con el mismo fichero salieron otros dos, esta vez de la
de Windows, que solo se ven comparando:

6. La lista de subtítulos **no se dibujaba**. Dentro de un `StackPanel` vertical un hijo
   se mide con altura infinita, y una `ListView` virtualizada en esa situación se queda en
   cero: rectángulo vacío en UI Automation y ni un elemento. Ahora va en una rejilla con
   fila elástica, que es lo que ocupa el hueco.
7. Abrir un `.srt` desde la línea de órdenes lo trataba como un **medio**: el estado
   decía «Cargado» y la lista quedaba vacía. La de GTK ya distinguía por la extensión;
   ahora las dos lo hacen igual.

### Lo que está comprobado mirándola

| Qué | Resultado |
|---|---|
| Abrir un medio | La duración se lee y se muestra: `00:00:03,000` |
| Abrir un `.srt` al arrancar | Se importa, las tres líneas se dibujan con sus tiempos |
| Acentos y caracteres del español | Correctos |
| Serbio: č, ć, š, ž | **Se dibujan bien**, sin cuadros vacíos |
| Plurales | «Se importaron 3 líneas» / «Uvezeno 3 linije» |
| Estado | Visible y en el idioma elegido |
| Idioma guardado | Se respeta al arrancar |

### Lo que **no** está comprobado

- La integración con Linux: AT-SPI, los diálogos por el portal, PipeWire. Aquí se
  ejecuta con GTK para Windows, que no es lo mismo.
- Que el lector de pantalla lo diga bien —entonación, momento, orden de los anuncios—.
  Eso es la Fase 7, con NVDA, JAWS u Orca delante. Lo estructural sí se comprueba aquí:
  ver «La accesibilidad, desde Windows», más abajo.
- Leer el árbol accesible y pulsar un control **por su nombre**: eso pide UI Automation,
  y esta compilación de GTK no la alimenta. El tabulador sí se puede mover desde aquí,
  así que a los controles se llega con el teclado.

---

## La accesibilidad, desde Windows: `-AuditarFoco`

```sh
pwsh -File scripts/probar-gtk-en-windows.ps1 -Medio tono.wav -AuditarFoco -Tabuladores 20
```

Saca una tabla con cada parada del tabulador, su papel accesible y su nombre. Es lo que
se pudo hacer después de entender **por qué** la ventana no aparecía en UI Automation.

### El diagnóstico que hubo que corregir

Aquí decía que la accesibilidad de GTK «no existe» en Windows, porque la ventana no salía
en el árbol de UI Automation y GTK se quejaba de un backend `win32` que no reconoce. Eso
era el síntoma, no la causa. Preguntándole a GTK (`GTK_A11Y=help`):

```
atspi     - Not available on this platform
accesskit - Disabled during GTK build      <- es el que habla UIA en Windows
test      - Use the test accessibility backend
```

AccessKit existe en GTK desde 4.18 y es justo lo que publica el árbol en Windows, pero
**la compilación de MSYS2 lo trae desactivado**. No es un fallo de esta interfaz ni algo
que se arregle desde el código: haría falta recompilar GTK con `-Daccesskit=enabled`.

### Cómo se saca el árbol sin AccessKit

El backend `test` no escribe ningún fichero ni habla con nadie: son funciones que se
llaman **dentro del proceso** que tiene los widgets (`gtk_test_accessible_has_role` y
compañía, en `gtk/gtktestatcontext.c`). Desde fuera no hay árbol que leer.

Lo que sí hace es **contarlo**: con `GTK_DEBUG=accessibility`, cada cambio de estado
accesible se imprime con el papel y las propiedades, nombre incluido. De ahí el guion.

Tres cosas que costaron un intento cada una:

- La salida va a **stdout**, no a stderr. Se probó con un fichero de volcado inventado
  (`GTK_A11Y_TEST_FILE`) que no existe en ninguna parte; no apareció nada, y con razón.
- Los contextos accesibles se crean **a petición**: al arrancar solo lo tienen la ventana
  y el widget con el foco. Sin pulsar el tabulador salen dos paradas y no veinte. Por eso
  el guion tabula: además de crear los contextos, deja ver el **orden de tabulación**,
  que era otra de las cosas que se daban por buenas sin mirar.
- Las teclas se mandan **a la ventana**, con `PostMessage`. Con `SendKeys` y `AppActivate`
  funciona mientras la consola esté delante; en segundo plano Windows no deja quitar el
  primer plano, la llamada falla **en silencio** y la auditoría salía con dos paradas
  diciendo que todo estaba bien. Un falso verde, que es peor que un fallo. GTK lleva su
  propio foco dentro de la ventana y procesa `WM_KEYDOWN` esté activa o no.

Un aviso sobre la tabla: un control puede tener nombre por **dos** vías, la propiedad
`label` o la relación con el rótulo que lleva dentro (`labelledby`). Los botones hechos
con `set_label` usan la segunda, y contarla como «sin nombre» dio un falso positivo que
hubo que corregir en el propio guion. Donde pone `(por su rótulo)` es eso.

### Una trampa: no leer la captura con lupa

En una captura leí `00:00:50 a 00:00:00,02` y creí haber encontrado un defecto de
formato. Medido, el formato era correcto: `00:00.50` y `00:02.00`. El punto parecía dos
puntos al tamaño al que se ve.

**Una captura es una prueba, pero leerla a ojo no es medir.** Antes de dar por bueno un
defecto que solo se ve en una imagen, conviene comprobarlo con una llamada.

---

## Las trampas, en el orden en que me han costado un ciclo cada una

### 1. `unwrap_or_else` recibe el error

```rust
// mal: el cierre no recibe ningún argumento
valor.unwrap_or_else(|| por_defecto())
// bien
valor.unwrap_or_else(|_| por_defecto())
```

### 2. Un valor movido por un `match` no se puede consultar después

```rust
// mal: el match se queda con `detail`, y luego se pregunta por `problem`
match problem {
    Some(detail) => ...,
    None => ...,
}
if problem.is_none() { ... }   // error: valor movido a medias

// bien: se mira antes
let saved = problem.is_none();
match problem { ... }
if saved { ... }
```

**Este lo reintroduje al reescribir el fichero, habiéndolo arreglado antes.** De ahí
que esté aquí.

### 3. `mut` de más en un préstamo que solo lee

```rust
// mal: se pide mutable para leer
let mut ui = ui.borrow_mut();
let x = ui.document.selected();
// bien
let ui = ui.borrow();
```

Y el error del compilador apunta al `let`, no a la línea que lo usa, así que cuesta
de leer.

### 4. `RefCell`: nunca leer y escribir bajo el mismo préstamo

```rust
// mal: préstamo inmutable vivo mientras se pide uno mutable
if let Some(media) = &state.media {
    state.position = player.position();   // pánico en tiempo de ejecución
}

// bien: se lee en un préstamo, se cierra, y se escribe en otro
let (position, finished) = {
    let state = state.borrow();
    ...
};
{
    let mut state = state.borrow_mut();
    state.position = position;
}
```

Es un pánico en ejecución, no un error de compilación: el más caro de todos.

### 5. Tocar un control puede disparar su manejador

Escribir en un `Entry` dispara `connect_changed`, que vuelve a pedir el estado. Por
eso todo lo que se lee del estado se cierra en un bloque **antes** de tocar un
control, y por eso `set_text` del modelo devuelve si cambió algo: sin esa
comprobación, refrescar el campo escribiría el mismo texto y no pararía nunca.

### 6. Los mensajes de la interfaz, sin huecos sin rellenar

`text()` devuelve el mensaje tal cual y **deja los huecos escritos** si los tiene.
Para los que llevan valores hay que usar `format()`, y para los que son plurales,
`plural()`. La prueba `los_mensajes_con_valores_estan_declarados_como_tales` de
`ultra-i18n` lo vigila, y ya ha cazado dos.

### 7. Los eventos de teclado y foco de Reactor solo los expone `Border`

No es de esta interfaz, pero comparte la lección: la documentación de una crate
preliminar no siempre dice la verdad sobre qué tipos tienen qué. Se comprueba en el
código fuente, no en el ejemplo.

---

## El flujo que menos duele

1. Sacar a `ultra-ui-model` todo lo que sea decidible sin widgets, con sus pruebas.
2. Escribir el cableado en trozos pequeños: un manejador por vez.
3. Antes de subir, repasar esta lista a mano. Es lo único que sustituye al
   compilador que no hay.
4. Subir y esperar al CI. Si falla, el error llega sin el contexto del código:
   conviene mirar el número de línea y leer esa función entera.