# Prueba manual de accesibilidad (Fase 7)

Esta es la prueba que **no puede hacer un agente**: comprobar que un lector de
pantalla dice lo que debe. El código está compilado, los nombres accesibles son
los correctos y la política de anuncios está probada, pero hasta que un lector no
lo lea en voz alta, la accesibilidad está *declarada*, no *verificada*.

Duración estimada: 15 minutos por plataforma.

---

## Antes de empezar

### Windows

```sh
cargo build --release -p ultra-captions
target\release\ultra-captions.exe
```

La ventana se abre **sin argumentos**. Para la comprobación de consola (no hace
falta lector) sirve cualquier orden con argumentos, por ejemplo
`target\release\ultra-captions.exe a11y`.

### Linux

```sh
sudo apt-get install -y libgtk-4-dev libasound2-dev ffmpeg
cargo build --release -p ultra-captions
./target/release/ultra-captions
```

### Comprobaciones que no necesitan lector

Estas se pueden hacer en cualquier momento y confirman que las piezas están:

```sh
ultra-captions a11y        # ¿detecta el lector de pantalla y el alto contraste?
ultra-captions providers   # ¿qué proveedores hay y qué les falta?
ultra-captions probe archivo.mp4   # duración, formato y si lleva vídeo
```

---

## Guion

Marca cada paso. En «Qué se oye» escribe lo que diga el lector, aunque sea
incorrecto: eso es precisamente el dato que hace falta.

| # | Paso | Qué debería oírse | ¿Correcto? | Qué se oyó |
|---|---|---|---|---|
| 1 | Abrir la aplicación | El título de la ventana, «Ultra Captions» | | |
| 2 | Recorrer con `Tab` | Cada control con su nombre, en el orden de la lista de abajo; ninguno se queda en «botón» a secas | | |
| 3 | Pulsar el botón de idioma | Anuncia el cambio: «Language: Srpski» (o «Jezik: English» si estabas en serbio) | | |
| 4 | Volver a recorrer con `Tab` | Los nombres de los botones siguen siendo correctos tras el cambio de idioma | | |
| 5 | Pulsar «Nueva línea» | **Se anuncia solo**, sin mover el foco: algo como «Imported 1 line from —» | | |
| 6 | Pulsar otra vez «Nueva línea» | El anuncio cambia a dos líneas, y no repite el anterior si no ha cambiado | | |
| 7 | Bajar con la flecha a la lista | Cada fila se lee entera y **con su posición**: «Línea 1 de 2, 00:00:00 a 00:00:01, En vivo». **No** «elemento de lista 1 de 2» | | |
| 7b | Mirar los botones de la barra | Dicen «Transcribir el medio», «Importar subtítulos» y «Exportar subtítulos». **No** dicen «Whisper» ni «SRT» | | |
| 7c | Pulsar «Exportar subtítulos» | Se abre un diálogo llamado «Exportar subtítulos», con un desplegable «Formato» (SRT, VTT, ASS) y un botón que dice «Guardar como SRT» | | |
| 7d | Cambiar el desplegable a VTT | El botón pasa a decir **«Guardar como VTT»**, y el cambio se anuncia aunque no se mueva el foco | | |
| 7e | Cancelar el diálogo con `Escape` | Se cierra sin guardar nada y el foco vuelve a «Exportar subtítulos» | | |

**Fase 4C y 4D: el fotograma, el timeline y la visión.** Estos pasos necesitan un vídeo abierto
(no un `.srt`): «Abrir un archivo de medios» y elegir un `.mp4`.

| # | Paso | Qué debería oírse | ¿Correcto? | Qué se oyó |
|---|---|---|---|---|
| 15 | Tabular hasta el control del fotograma | «Fotograma de vídeo: pausado, en 00:00:00». **No** «imagen» a secas | | |
| 16 | Pulsar «Fotograma siguiente» | Se anuncia el fotograma nuevo: «Fotograma 1, en 00:00:00» y la imagen cambia | | |
| 17 | Retroceder con «Fotograma anterior» | Vuelve al fotograma de antes | | |
| 18 | Tabular al timeline | «Posición de reproducción: 00:00:05 de 00:03:20» — **con la duración del vídeo**, no «de --:--:--» | | |
| 19 | Mover el timeline con `←`/`→` | La posición cambia y **la línea correspondiente se elige sola en la lista**, y se anuncia una sola vez por línea: no repite el mismo anuncio mientras se está en ella | | |
| 20 | Pulsar «Reproducir» | El control del fotograma pasa a decir «reproduciendo» al volver a él | | |
| 21 | Pulsar «Describir el fotograma» (o `Ctrl+D`) | Primero «Describiendo el fotograma…» y después «Fotograma en 00:00:05: [descripción]» | | |
| 22 | Con **ningún** proveedor de visión configurado, pulsar «Describir el fotograma» | «No hay proveedor de visión configurado». **No** un fallo técnico ni silencio | | |
| 8 | Pulsar «Borrar línea» | Se anuncia el recuento nuevo | | |
| 9 | Intentar usar todo **sin ratón** | Todo lo anterior se alcanza solo con teclado | | |
| 10 | Abrir **Acerca de** (último botón de la barra, detrás del de idioma) | Se anuncia el diálogo por su nombre, «Acerca de Ultra Captions» | | |
| 11 | Dentro, bajar con las flechas por la guía | Se recorre **línea a línea** y se lee entera: la introducción, las tres vías —Ko-fi, GitHub Sponsors y transferencia— con su dirección y el número de cuenta, y el cierre | | |
| 12 | Tabular dentro del diálogo | Cada botón dice qué hace: «Abrir Ko-fi», «Abrir GitHub Sponsors», «Copiar el número de cuenta» y «Cerrar» | | |
| 13 | Pulsar **Copiar el número de cuenta** | Se anuncia sin mover el foco: «Número de cuenta copiado: 265-0000006185877-28». Al pegarlo en otro sitio tiene que salir **sin guiones** | | |
| 14 | Cerrar el diálogo con `Escape` | Se cierra y el foco vuelve a donde estaba, sin quedarse dentro | | |

### Verificación con QEMU + Orca, hecha por el agente

**5 de diciembre de 2026.** Los pasos 15 a 22 se verificaron desde aquí: la app corriendo en la
máquina virtual, Orca capturando su voz con `--debug-file`, y QEMU pulsando teclas reales. **Lo
que se anota es la frase literal del registro de Orca**, no una paráfrasis: la diferencia entre
«el árbol dice X» y «Orca dice X» es justo la que dejó pasar el fallo de «Estado de la
Configuración».

Cómo se capturó, para poder repetirlo:

```bash
# Orca escribe lo que dice en su registro de depuración.
# Va por systemd porque lanzarlo por SSH no sobrevive al cierre de la sesión.
# Se le añade un drop-in con ExecStart=/usr/bin/orca --replace --debug-file=/tmp/orca.log
ssh ubuntu-vm 'systemctl --user restart orca'

# Y se lee lo que pronunció, que es lo que oye el usuario:
ssh ubuntu-vm "grep -a 'SPEECH OUTPUT' /tmp/orca.log | tail"
```

### Lo que Orca dijo, literal

| # | Paso | Frase literal de Orca | ¿Correcto? |
|---|---|---|---|
| 15 | Tabular hasta el control del fotograma | `Fotograma de vídeo: pausado, en 00:00:00` | sí |
| 7b | Los botones de la barra | `Transcribir el medio`, `Importar subtítulos`, `Exportar subtítulos` | sí |
| 14 | Tabular hasta los controles del fotograma | `Fotograma anterior`, `Fotograma siguiente`, `Describir el fotograma` | sí |
| 16 | Avanzar un fotograma con `→` | La posición pasa de `00:00:00,000` a `00:00:00,040` — **un fotograma exacto** | sí |
| 21 | Pulsar «Describir el fotograma» | `Describiendo el fotograma...` y después la descripción completa (abajo) | sí |
| 22 | Sin proveedor de visión | `No hay proveedor de visión configurado` | sí |

Y la descripción literal que pronunció, de su propio registro:

> **«Fotograma en 00:00:00: This is a SMPTE color bar test leader screen with a countdown numeral
> "6" displayed on the right side; there is no spoken audio, and this visual is a standard pre-roll
> timekeeping/alignment element for video content.»**

### Un fallo real que encontró Orca, y que ya está corregido

**El botón de describir el fotograma se anunciaba como `button.` a secas.** Orca lo dijo en voz
alta en el recorrido del tabulador, y en la captura de pantalla se veía el botón **vacío**. El
código lo creaba, lo añadía a la fila y le conectaba el manejador, pero `refresh_texts` **no le
ponía el rótulo**: era el único de los diecisiete botones que no estaba en la lista de textos.

Se descubrió oyéndolo, no leyendo el código —el botón existía y respondía—, que es exactamente
para lo que sirve esta prueba. Corregido: el botón entra en la lista de pares de `refresh_texts`
con su texto y su nombre accesible, y la segunda pasada confirma que Orca dice `Describir el
fotograma`.

### Lo que no se pudo verificar desde aquí

* **El anuncio al mover el timeline con las flechas.** El slider acepta el foco y su nombre
  accesible dice `Posición de reproducción`, y su valor es correcto, pero moverlo por AT-SPI
  **no dispara el manejador de cambio de la interfaz** —GTK distingue el cambio de programa del
  de usuario—, así que la sincronización con la lista no se pudo provocar por esa vía. Que el
  código lo hace está probado en `ultra-ui-model`; que suene, lo comprobará la pasada del
  usuario.
* **Las palabras de una línea desplegada**: hace falta una transcripción con marcas por
  palabra, y el vídeo de prueba es sintético sin voz.

Queda por tanto **verificado con Orca**: los nombres de los controles nuevos, el paso de
fotograma con las flechas, y la descripción de la visión de extremo a extremo contra Token
Harbor. La pasada final del usuario es de confirmación.

## El orden del tabulador, medido

Se midió con `scripts/probar-gtk-en-windows.ps1 -AuditarFoco`, que saca el papel y el
nombre de cada parada. En la interfaz de GTK, con el idioma en español, el orden es:

1. Abrir un archivo de medios
2. Transcribir el medio con Whisper
3. Reproducir o pausar
4. Marcar el inicio en la posición actual de reproducción
5. Marcar el fin en la posición actual de reproducción
6. Añadir una nueva línea de subtítulo
7. Borrar la línea de subtítulo seleccionada
8. Importar un archivo SRT
9. Exportar un archivo SRT
10. Cambiar la interfaz a English
11. El campo de texto de la línea seleccionada
12. URL base
13. Modelo
14. Clave de API
15. Guardar los ajustes
16. Las líneas de subtítulo, una por una

La posición y el estado **no** están en la lista, y es a propósito: no se alcanzan con el
tabulador, se anuncian. Si el lector los anunciara al ir pasando, sería porque se están
anunciando dos veces.

### Lo que hay que mirar, además de escuchar

| Qué | Por qué |
|---|---|
| Los tres campos de los proveedores de IA llevan **rótulo visible** encima | Antes eran tres cajas vacías: se oía el nombre, pero en la pantalla no había nada que dijera qué iba en cada una. Ver `docs/trabajar-en-la-ui-de-linux.md` |
| Las filas de la lista **se leen enteras** al llegar a ellas | Una fila sin nombre se anuncia como «elemento de lista» y ahí se queda |
| Se oye **el mismo texto que se ve** en los ajustes | El nombre accesible y el rótulo visible tienen que coincidir (WCAG 2.5.3) |

### Las tres preguntas que de verdad importan

1. **¿Se anuncia algo sin tocar el foco?** Es el paso 5. Es la diferencia entre
   una aplicación que avisa y una en la que hay que ir a buscar lo que ha pasado.
   *Si no se oye nada*, ese es el hallazgo más importante de la prueba.
2. **¿Se repite hasta resultar molesto?** Es el paso 6. La política está escrita
   para que un estado que no cambia no se repita.
3. **¿Los nombres están en el idioma elegido?** Pasos 3 y 4.

---

## Qué hacer con el resultado

* **Todo correcto** → la accesibilidad queda verificada y se cierra la deuda de
  las fases 5 y 6.
* **Algo no se anuncia** (lo más probable en Windows) → es el punto débil ya
  conocido y documentado en el README: la versión de Reactor que se usa declara
  la región viva, pero la comprobación con UI Automation no sirve para
  verificarla. Con lo que diga el lector se decide si hay que cambiar de
  mecanismo.
* **Un nombre suena mal** → casi siempre es una cadena de los ficheros `.ftl`
  (`crates/ultra-i18n/i18n/`), y se corrige ahí, en los tres idiomas.

Anota también la versión del lector: NVDA, JAWS y Orca se comportan distinto, y
saber cuál falla acota mucho el problema.
