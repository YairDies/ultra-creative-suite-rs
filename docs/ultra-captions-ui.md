# La interfaz de edición con marcas por palabra: la lista expandible

**Estado: decidido. Se implementa por partes, y la lista de líneas sigue siendo la vista
principal.**

## La decisión (paso 0)

Se enseña con la **opción B, la lista de líneas que se expande**, y la **línea es la dueña del
texto**: el texto de una línea se escribe en su caja, como hoy, y sus **palabras son derivadas**
—se leen, se usan para ajustar las marcas y no se editan una a una—.

El motivo no es el gusto. B **conserva el recorrido por líneas** que el usuario ya conoce y que
NVDA y Orca ya anuncian bien, y **degrada sin cambiar nada** cuando `words` está vacío, que es
el caso normal fuera de los proveedores que devuelven marcas por palabra. Que la línea mande
deja fuera de la primera versión el problema difícil —dos dueños del mismo texto—, y si algún
día la edición por palabra pasa a ser el trabajo principal, la opción A será la buena; más abajo
está escrito lo que costaría llegar a ella.

El resto de este documento es el estudio del que sale esa elección, con las dos opciones y lo
que cuesta cada una.

## El problema

La interfaz actual de `ultra-captions` es una **lista de líneas**, cada una con su tiempo y su
caja de texto. Está pensada para un `.srt`, que es exactamente eso: líneas con un principio y un
final.

Con marcas por palabra, el programa ya tiene más información de la que ese modelo puede enseñar:
cada línea lleva dentro sus palabras con sus tiempos. Hoy esa información **se guarda pero no se
usa** para editar, así que la capacidad `+word` se queda en el transporte.

Hay dos formas razonables de enseñarla, y no son intercambiables: cambian el recorrido del
teclado, lo que el lector de pantalla anuncia y lo que el usuario puede tocar.

## Opción A: árbol de nodos (audio → segmentos → palabras)

`@text
▾ Audio
  ▾ 00:00:00,050 – 00:00:04,990   "En vivo, comparando…"
      · En        00:00:00,050 – 00:00:00,430
      · vivo      00:00:00,430 – 00:00:00,890
      · comparando 00:00:00,890 – 00:00:01,610
`@

**A favor**

* La jerarquía **es** el dato: no hay nada que explicar sobre dónde está cada cosa.
* Es el patrón que los lectores de pantalla entienden mejor: un árbol accesible se recorre con
  flechas, y se anuncia el nivel y la posición (`árbol, nivel 2, 3 de 12`). NVDA y Orca lo
  tratan de serie, sin trabajo por nuestra parte.
* Permite **editar la palabra**, no solo leerla: acortar una palabra, mover su tiempo, y ver el
  efecto en la línea.
* Escala: con 1541 palabras, un árbol de tres niveles sigue siendo navegable; una lista plana de
  1541 elementos, no.

**En contra**

* **Se pierde la vista de conjunto**: con el árbol plegado se ve la estructura, pero comparar dos
  líneas lejanas cuesta más que en una lista.
* Editar el **texto de la línea** deja de ser un campo obvio: ¿se edita la línea o se editan sus
  palabras? Las dos cosas a la vez se contradicen, y hay que decidir qué manda.
* Un árbol mal hecho es peor que una lista: si los nodos no dicen su nivel ni su posición, el
  lector de pantalla lo anuncia como una lista plana y se pierde la ventaja.
* Guardar en `.srt` exige **volver a componer la línea** desde sus palabras, y eso significa
  que la línea deja de ser la fuente de verdad. Es un cambio de modelo mental.

## Opción B: lista de líneas que se expande

`@text
00:00:00,050 – 00:00:04,990   "En vivo, comparando…"        [▸ 8 palabras]
00:00:04,990 – 00:00:08,000   "un agente de IA, no con una…"  [▸ 11 palabras]
`@

y al expandir una, sus palabras aparecen dentro.

**A favor**

* **Conserva lo que ya funciona**: el recorrido por líneas, la caja de texto, los atajos y lo que
  el usuario ya sabe. El cambio es incremental y se puede hacer por partes.
* La línea sigue siendo la fuente de verdad para exportar, así que el `.srt` no cambia.
* Las palabras son **opcionales**: quien no las quiera, no las ve nunca. Con `+word` ausente
  —el motor local sin la bandera, o un proveedor que no las dé— la interfaz es la misma de hoy.
* Menos riesgo para accesibilidad: añadir un botón «expandir» por línea es un patrón conocido, y
  el `aria-expanded` equivalente (`accessible::Property::Expanded` en GTK,
  `ExpandCollapsePattern` en WinUI) ya existe en las dos plataformas.

**En contra**

* La jerarquía queda **escondida**: hay que descubrir que se puede expandir. Un árbol se ve;
  esto hay que saberlo.
* Para llegar a una palabra concreta hacen falta **dos pasos**: elegir la línea, expandirla,
  navegar. En un árbol es un recorrido continuo.
* Con muchas líneas, expandir y contraer se vuelve ruidoso para el lector: cada cambio de estado
  es un anuncio.
* Editar palabras dentro de una línea **desincroniza** el texto de la línea con sus palabras, y
  hay que decidir cuál manda (el mismo problema que en A, pero escondido dentro de un nodo
  plegado).

## Lo que hay que decidir, y no es solo estético

1. **Quién manda en el texto**: ¿la línea, o sus palabras? Si se puede editar una palabra, el
   texto de la línea deja de poder escribirse a mano; si se puede escribir la línea, las palabras
   dejan de corresponder. **Hay que elegir una**, y la otra pasa a ser derivada. Ya está elegida:
   **manda la línea**.
2. **Qué se exporta**: el `.srt` sigue siendo por líneas —el formato no tiene otra cosa—, así
   que las palabras se usan para **editar**, no para guardar. Eso ya está decidido y no cambia
   con la opción.
3. **Qué pasa sin palabras**: las dos opciones tienen que funcionar cuando `words` está vacío,
   que es el caso normal fuera de Groq y del motor local con `-ml 1`. En A significa no mostrar
   el tercer nivel; en B, no mostrar el botón de expandir.

## Recomendación, con el motivo

**B para empezar, y A cuando la edición por palabra sea el trabajo principal.**

El motivo no es el gusto: B conserva el recorrido que el usuario ya conoce y que los lectores
anuncian bien, y **degrada sin cambiar nada** cuando no hay palabras. A es mejor modelo de datos,
pero cambia a la vez el modelo mental, el recorrido del teclado y la fuente de verdad del texto
—tres cambios de golpe, en una aplicación que hoy funciona—.

Ninguna de las dos es urgente: el servicio **ya entrega el JSON estructurado**, así que la
decisión se puede tomar y ejecutar sin volver a tocar el transporte.

## Cómo se hace, cuando se haga

La decisión se ejecuta en cuatro pasos, cada uno en su commit: la lista enseña las palabras de
la línea que se despliega; el guardado elige formato —SRT, VTT, ASS con karaoke y YTT—; el
estado de la transcripción se anuncia como ya se anuncia hoy; y se comprueba con NVDA en Windows
y con Orca en la máquina virtual.

Ese cuarto paso es el que decide si esto está bien: la decisión de arriba se tomó porque este
recorrido es el que los lectores anuncian bien, y eso hay que oírlo, no suponerlo.

## Lo que cambió la fase 4A, y por qué

### 4A.1: los botones dejan de nombrar un formato

«Transcribir con Whisper», «Importar .srt» y «Exportar .srt» prometían un modelo y dos formatos
que el programa ya no elige. Ahora dicen «Transcribir el medio», «Importar subtítulos» y
«Exportar subtítulos», y con ellas cambiaron `status-transcribing` —decía «Transcribiendo con
Whisper» cuando el modelo lo decide el daemon— y `dialog-filter-srt` → `dialog-filter-subtitles`.

### 4A.2: la fila tiene dos caras, y no son la misma cadena

La fila **enseña** `00:00:00 – 00:00:01  En vivo, comparando los dos` y **anuncia**
`Línea 2 de 173: 00:00:00 a 00:00:01: En vivo, comparando los dos agentes`. Lo que se ve va
recortado a 40 caracteres por límite de palabra; lo que se oye **no se recorta**. Una línea
larga oída a medias es peor que una línea larga recortada en pantalla, y un lector no tiene
ancho que justifique el recorte.

**El formato del tiempo cambia, y es deliberado.** La lista enseñaba `mm:ss.ff` —`00:01.23`,
con centésimas y el minuto dando la vuelta a los 60—, que es lo que hacía el original. Ahora
enseña `HH:MM:SS`: `00:00:01`, y un subtítulo de dos horas llega a `01:59:59` sin dar la vuelta.
Un subtítulo se revisa a ojo de segundo y las centésimas ensucian la fila; el minuto 61, en
cambio, es una errata esperando a ocurrir. `format_mmss_ff` **se queda**: lo usa la exportación
y su prueba sigue pasando.

En **WinUI**, el nombre accesible no puede ir en un `DataItem`: esta revisión de Reactor no
tiene contrato para `automation_name` en un elemento de datos, y el lector acababa diciendo
«elemento de lista 1 de 3». La lista pasó a ser un `ListBox` de `ListBoxItem`, que sí lleva
`automation_name` y además `tag`, y en esta revisión el `ListBox` no expone `selected_index`:
la selección se pone con `is_selected` y se lee por la etiqueta. Está medido en la ventana de
ajustes, y es la misma solución.

En **GTK**, el rótulo visible y el nombre accesible son dos propiedades distintas del mismo
`ListBoxRow`, así que el reparto fue directo: el `Label` lleva `visible` y el `update_property`
del `Label` accesible lleva `label`.

### 4A.3: tres formatos, y el que no se hace

El catálogo vive en `ultra-core` (`Formato::TODOS`), y el diálogo de guardar ofrece **lo que se
sabe escribir** y el de abrir filtra por **lo que se sabe leer**, los dos sacados de la misma
lista. Una lista en cada diálogo se separa en cuanto se añade un formato, y el desajuste se ve
como un fichero que se puede guardar y no abrir.

| Formato | Se lee | Se escribe | Palabras | Karaoke |
|---|---|---|---|---|
| SubRip (`.srt`) | sí | sí | no | no |
| WebVTT (`.vtt`) | sí | sí | no | no |
| SubStation Alpha (`.ass`) | sí | sí | no | **sí, con `{\k}`** |

**El `.ass` sí se hace, y no es un extra.** Es el único de los tres que puede llevar el karaoke,
y el programa ya sabe cuándo empieza y acaba cada palabra: tirar esa información al guardar
sería desperdiciar lo que la fase 4B va a enseñar en pantalla. El `{\k}` lleva la duración de
cada palabra en centésimas, y **solo se escribe si la línea trae palabras**: repartir el texto en
trozos iguales daría un karaoke que va a destiempo, y eso es peor que no llevarlo.

**El YTT no se hace en esta fase**, y el motivo está medido, no supuesto: YouTube no lee el
karaoke de un `.ass` ni de un `.vtt`; para el karaoke de verdad hace falta el formato propio de
YouTube —SRV3, «YouTube Timed Text»— y la vía práctica para llegar a él es
[YTSubConverter](https://github.com/arcusmaximus/YTSubConverter), que convierte desde `.ass`.
Por eso el `.ass` con karaoke no es un callejón sin salida: es el intermedio que hace falta.
Escribir el YTT nosotros mismos sería reimplementar SRV3 y su subconjunto de TTML, y el
resultado solo se podría comprobar subiéndolo a YouTube —fuera del alcance de una prueba de
CI—. Queda anotado como pendiente con su razón, no como olvido.

**Lo que se pierde al importar un `.ass`** son los estilos, los colores, las posiciones y las
capas: el documento tiene un texto por línea y nada más. Lo que sí se trae es el texto y los
tiempos, con las etiquetas `{\...}` ya quitadas, que es lo que el programa edita.

**El diálogo de formato es propio y no del sistema**, porque el del sistema sabe pedir un
fichero y no sabe leer un desplegable. En GTK está hecho con `Window` y `DropDown` y no con
`Dialog` y `ComboBoxText`, que están deprecados desde GTK 4.10 y el proyecto compila con los
avisos como errores. En WinUI es un `ContentDialog` con un `ComboBox`, declarado en el árbol y
abierto con estado, como el del idioma del audio.

**El botón de guardar dice el formato** —«Guardar como VTT»— y cambia con el desplegable. Es lo
que se oye al llegar al botón, y lo que evita guardar en SubRip creyendo que se guarda en
WebVTT. El formato no se traduce: «VTT» se llama así en todas partes.

**Comprobado con un fichero de verdad**, no solo con pruebas: el comando `srt roundtrip` acepta
ahora un destino con otra extensión y convierte, así que el mismo `.srt` de dos líneas se escribe
como `.vtt`, como `.ass` y vuelve a `.srt` **idéntico al de entrada** —que es la prueba de
paridad con el original que ese comando existe para hacer—.

### 4A.4: lo verificado, y lo que falta

**Verificado por el agente, con UI Automation sobre el binario compilado** —no supuesto por el
código—. El volcado del árbol de la lista con un `.srt` de dos líneas cargado da exactamente
esto:

```text
LISTA: nombre=[Líneas de subtítulo]
  [ControlType.ListItem] NOMBRE=[1 de 2: 00:00:00 a 00:00:01: En vivo, comparando los dos]
  [ControlType.ListItem] NOMBRE=[2 de 2: 00:00:01 a 00:00:03: agentes de IA]
```

El nombre está en el **elemento de lista**, no en el contenedor, y lleva posición, tiempo y
texto. No aparece por ninguna parte «elemento de lista 1 de 2».

Los botones, por sus nombres accesibles:

```text
[Transcribir el medio abierto]
[Importar un archivo de subtítulos]
[Exportar los subtítulos a un archivo]
```

Ninguno dice «Whisper» ni «SRT».

Y el diálogo de exportar, abierto con `Invoke` sobre el botón:

```text
VENTANA nombre=[Exportar subtítulos]
   COMBO nombre=[Formato]
   BOTON [Guardar como SRT]
   BOTON [Cerrar]
```

El desplegable se llama «Formato» —no solo lleva el valor— y el botón dice el formato que se
va a escribir. El cambio de formato a VTT está cubierto por la prueba
`el_boton_de_guardar_dice_el_formato`, que recorre el catálogo entero; comprobarlo desde UI
Automation **se cuelga** en esta versión de WinUI al pedir los patrones del `ComboBox`, y por eso
no se afirma: es el mismo límite que ya está documentado en `scripts/verificar-accesibilidad.ps1`.

**La auditoría estructural** (`scripts/verificar-accesibilidad.ps1`) pasa entera: 44 elementos,
42 con nombre, sin huecos, sin identificadores sin traducir, sin nombres con `{$…}` a la vista, y
el selector de idioma diciendo cuál está puesto. De paso se corrigió el propio guion, que pedía
**cuatro** cajas de edición cuando la ventana tiene una desde que la configuración de proveedores
se fue al servicio central: un mínimo que falla siempre enseña a ignorar el guion.

**Lo que falta, y no puede hacer el agente: oírlo.** NVDA en Windows y Orca en la máquina
virtual. Los pasos 7, 7b, 7c y 7d de
[la prueba manual](prueba-manual-accesibilidad.md) cubren justo lo de esta fase, y están escritos
para que lo que se oiga se pueda apuntar tal cual.

## Fase 4B.1: la línea se despliega, y las palabras son de solo lectura

Cada línea que trae palabras lleva un botón **«Mostrar palabras»**, y al pulsarlo las palabras
aparecen dentro de la propia fila con sus tiempos: `En (0.0–0.3)`. El botón pasa a
**«Ocultar palabras»**, y su nombre accesible lleva el recuento —«Mostrar palabras (8)»— porque
es lo único que dice, antes de pulsarlo, que esa línea **tiene** palabras.

Una línea sin palabras no lleva botón. No es una omisión: es el caso normal, porque el motor
local devuelve un `.srt` y un `.srt` no tiene palabras. Un botón que no hace nada es peor que un
botón que no está, y la interfaz sin palabras queda **exactamente** como estaba.

**Lo que se anuncia.** Al desplegar, las palabras con sus tiempos de una vez —«Palabras de la
línea 1: En (0.0–0.3), vivo (0.3–1.1)»—, no un «desplegado» a secas: lo que se acaba de pedir es
oírlas, y obligar a navegar después para oír lo que cabía en un anuncio es un paso de más. Al
plegar, «Palabras ocultas». Y una línea sin palabras, si llega la orden de todos modos, dice
«Esta línea no tiene palabras» en vez de callarse.

**El tiempo de una palabra va en segundos con una décima** —`0.3`, `12.5`— y no en el formato de
la línea. Una palabra dura décimas de segundo, así que `HH:MM:SS` diría `00:00:00` para casi
todas y no distinguiría una de otra; el formato de la línea está pensado para líneas.

**Las palabras son de solo lectura, y la línea manda.** Editar el texto de una línea no toca sus
palabras: se quedan como las dio la transcripción, y exportar usa **el texto de la línea**, que
es lo que el usuario escribió. La alternativa —reescribir las palabras al editar la línea—
obligaría a repartir a mano los tiempos de un texto que ya no corresponde, y eso es inventar
datos. Si algún día la edición por palabra es el trabajo principal, la decisión se revisa y la
opción A del principio del documento será la buena; hoy no lo es.

**Las filas desplegadas se guardan por índice y se recolocan al borrar.** Sin eso, tras borrar
una línea se desplegaría la de al lado sin que nadie la hubiera abierto, que es el tipo de fallo
que nadie reporta porque parece cosa del lector.

En **GTK** el despliegue es un `Button` dentro del `ListBoxRow` y las palabras son `Label`
dentro de la misma fila, para que el lector las lea como parte de la línea que se abrió. En
**WinUI** es un `Button` dentro del `StackPanel` del `ListBoxItem` y `TextBlock` para las
palabras, por la misma razón. El botón se conecta con un `Rc<dyn Fn(usize)>`, que es lo que exige
el cierre `'static` de `connect_clicked`.

## Fase 4B.2: el corte ajustado dice qué se movió

El ajuste del corte al borde de la palabra **ya estaba** en el modelo desde antes de esta fase:
`mark` busca la palabra más cercana y pone su `start` o su `end` según el extremo. Lo que
faltaba era contarlo bien, y había dos cosas mal.

**La primera:** el mensaje era uno solo —«Corte ajustado a la palabra más cercana: …»— y no
decía **de qué extremo** se trataba. Quien marca el principio y luego el final oía dos veces lo
mismo y tenía que deducir cuál de los dos había cambiado. Ahora son dos mensajes: «Inicio marcado
en 0.3 (borde de palabra)» y «Fin marcado en 0.9 (borde de palabra)».

**La segunda:** el tiempo salía en formato de línea —`00:00:00,300`— cuando el corte había caído
en una **palabra**. Eso obliga a traducir de cabeza entre lo que se vio al desplegar las palabras
—`En (0.0–0.3)`— y lo que se anuncia. Ahora el tiempo va en el formato de palabra, `0.3`, que es
el mismo que se lee en la lista. Cuando el corte **no** cayó en una palabra, se conserva el
formato de línea: no es una incoherencia, es que son dos cosas distintas, y cada una se cuenta en
la unidad en la que se está trabajando.

**Lo que no cambia:** el ajuste solo ocurre si la línea trae palabras. Sin ellas el corte queda
exactamente donde el usuario lo pidió, y el mensaje no menciona palabras —afirmar que se ajustó a
algo que no existe sería peor que no decirlo—.

## Fase 4C.0: los tres prerequisitos, medidos

Esta fase se pidió **verificar antes de escribir**, y la verificación cambia lo que se puede
hacer. Los tres datos, y de dónde sale cada uno.

### 1. WinUI: Reactor no tiene control de vídeo

Se listaron los **80 tipos de control** que declara `crates/libs/reactor/src/generated_declarations.rs`
en la revisión fijada (`c614bab`). No hay `MediaPlayerElement`, ni `MediaPlayer`, ni
`MediaElement`, ni `VideoView`. Lo que hay con relación al vídeo es `Image`, `SwapChainPanel` y
`WebView2`.

De los tres:

* **`Image` sirve para mostrar un fotograma, no para reproducir.** Acepta `source_data`, es
  decir, bytes de imagen, y tiene `on_opened` y `on_failed`. Con `ffmpeg` extrayendo un fotograma
  por posición se puede enseñar el vídeo **fotograma a fotograma**, que es justo lo que necesita
  un editor de subtítulos: se marca un corte sobre una imagen quieta, no sobre una que corre.
* **`SwapChainPanel`** permitiría pintar un `MediaPlayer` de `windows-rs` por debajo, pero eso es
  salirse de Reactor: habría que crear el `MediaPlayer` a mano, conectarlo a un
  `MediaPlayerSurface` y gestionar el ciclo de vida del objeto COM dentro del árbol declarativo.
  Es factible y **no es lo que se hace primero**: es una cantidad de código nativo que hay que
  mantener, y el fotograma a fotograma ya cubre el trabajo real.
* **`WebView2`** reproduciría con un `<video>` de HTML, pero mete un motor de navegador entero en
  la aplicación, con su propio árbol de accesibilidad, para una función que se puede hacer sin él.

**Lo que Reactor sí tiene es `Slider`**, que es lo que hace falta para el timeline de 4C.2, y
`Image`, que es lo que hace falta para 4C.1 en su forma útil.

### 2. GTK4: GStreamer está, las cabeceras no

Medido en la máquina virtual, no supuesto:

```text
gst-launch-1.0 version 1.28.2   (GStreamer 1.28.2)
gst-inspect-1.0 gtk4paintablesink -> «GTK 4 Paintable Sink», Klass Sink/Video
pkg-config --modversion gstreamer-1.0 -> Package 'gstreamer-1.0' was not found
```

Es decir: **el motor está y el sumidero de GTK está**, pero faltan los ficheros de desarrollo
(`libgstreamer1.0-dev`), así que enlazar `gstreamer-rs` desde el crate no compila hoy. `gtk::Video`
existe en la crate de GTK, pero por dentro necesita GStreamer para pintar nada.

**Lo que sí funciona sin GStreamer y sin dependencias nuevas:** `gtk::Picture` con un `gdk::Texture`
cargado desde bytes —el mismo camino que en Windows con `Image`— y `ffmpeg` extrayendo el
fotograma. El control queda enfocable, con nombre accesible, y los botones de fotograma anterior
y siguiente mueven de verdad la imagen.

Añadir las cabeceras es una línea en el Dockerfile de la CI y un `apt-get install` en la VM, pero
mete a GStreamer en la cadena de compilación de un proyecto que hasta ahora compila con GTK y
nada más. **No se hace en esta fase**: se anota como lo que hay que decidir si algún día hace
falta reproducción continua, y mientras tanto el editor funciona con fotogramas, que para
subtitular es lo que se usa.

### 3. El daemon: el transporte admite la imagen, la cadena no la declara

Tres piezas, y las tres se comprobaron por separado:

* **El transporte ya lleva bytes opacos.** `InferenceRequest.body` es `Vec<u8>`, así que una imagen
  en base64 cabe sin tocar el protocolo. `/v1/infer` no distingue texto de imagen, y no tiene por
  qué: la capacidad es la que dice qué va dentro.
* **El adaptador sabe mandar una imagen.** `Parte::Imagen { url }` se serializa como
  `{"type":"image_url","image_url":{"url":…}}`, que es el formato de OpenAI y compañía, y hay una
  prueba —`la_vision_viaja_como_partes_de_imagen`— que comprueba que una URL `data:image/png;base64,`
  llega tal cual. **No hace falta adaptador nuevo.**
* **Lo que falta es la cadena.** Ningún proveedor declara la capacidad `image-understanding` en su
  catálogo, así que `resolver` no encuentra ruta y el servicio responde `NoRoute`. Eso **no es un
  fallo silencioso**: es un error con nombre, y la interfaz puede anunciar «No hay proveedor de
  visión configurado», que es exactamente lo que pide 4D.1.

### Lo que esto implica para 4C y 4D

El reproductor **no se hace como reproductor de vídeo continuo**, y no por comodidad: es que en
ninguna de las dos plataformas se puede hacer hoy sin meter una dependencia pesada o código nativo
que no existe. Lo que sí se puede —y es lo que 4C.1 y 4C.2 entregan— es:

* un **control de fotograma** enfocable, con nombre accesible, que muestra el vídeo en la posición
  actual, extraído con `ffmpeg` (que ya es dependencia del proyecto para `probe` y `decode_pcm`);
* **fotograma anterior y siguiente**, con `←`/`→`, que mueven la posición exactamente un fotograma;
* **reproducir**, que avanza la posición con el temporizador que ya existe y va pidiendo fotogramas,
  con la salvedad honesta de que a 25 fps eso no es suave y el estado lo dirá;
* el **timeline** de 4C.2, que es independiente del vídeo y se sincroniza con la lista;
* la **visión** de 4D, con `resolver` diciendo si hay Cadena antes de intentarlo, para poder
  anunciar «no hay proveedor de visión configurado» sin gastar una llamada.

Y queda anotado, para quien lo retome: la reproducción continua en GTK es cuestión de añadir
`libgstreamer1.0-dev` y `gstreamer-rs`; en Windows, de bajar un `MediaPlayer` por `SwapChainPanel`.
Ninguna de las dos es imposible: las dos son más grandes que esta fase.

## Fase 4C.1: el control de fotograma

Con la decisión de 4C.0 tomada —fotograma a fotograma, la única vía que evita dependencias
frágiles y cumple el propósito real de la función— el control quedó así.

**Es una imagen, no un reproductor**, y su nombre accesible lleva el estado dentro:
«Fotograma de vídeo: pausado, en 00:00:05» o «Fotograma de vídeo: reproduciendo». Quien no ve la
imagen no tiene otra forma de saber si el vídeo corre o está parado, y por eso el estado va en el
nombre y no solo en lo que se pinta.

**Dos botones, «Fotograma anterior» y «Fotograma siguiente»**, más `←`/`→`. En GTK los atajos
cuelgan de la ventana con un `ShortcutController` **y comprueban antes si el foco está en la caja
de texto**: ahí la flecha mueve el cursor, y robársela rompería la edición. En WinUI cuelgan del
`Border` que ya rodea la lista, que es lo que hace que actúen donde se trabaja y no mientras se
escribe.

**El paso es de 40 ms**, que son 25 fotogramas por segundo. Es la cadencia estándar del cine y de
la televisión europea, y está dicho en el código que **no es la del fichero**: `ffprobe` no se
consulta para esto. A 30 fps el paso se queda corto y a 24 se pasa; lo que el botón promete es
llevar a un fotograma distinto, y lo cumple; lo que no promete es el número exacto.

**Moverse de fotograma para la reproducción.** Se pide para mirar algo quieto, y dejar el latido
corriendo desharía el movimiento enseguida. Por eso hay un `detener_reproduccion` aparte de
`toggle_play`: en ese punto, alternar pondría en marcha el vídeo si estaba parado, que es lo
contrario de lo que se pide.

**El fotograma se extrae en un hilo aparte**, con el mismo patrón que la transcripción —
`Arc<Mutex<Option<…>>>` y un latido que lo recoge en el hilo de la interfaz—. En GTK decodificar
en el hilo de la interfaz dejaría la ventana congelada en cada pulsación de flecha. En WinUI va
síncrono y se dice en el código que es aceptable porque solo ocurre al pulsar, y que si algún día
molesta el camino es `spawn_background`.

**Al abrir un medio se enseña el primer fotograma**, y al arrancar o parar se enseña el de la
posición: abrir un vídeo y ver un hueco vacío obliga a pulsar una flecha para saber si se ha
abierto bien. Un medio de solo audio **no da fotograma y no es un error**: se quita la imagen y se
sigue, sin anunciar nada en cada flecha, que sería ruido.

Verificado con un vídeo de verdad generado con `ffmpeg`: `extract_frame` devuelve un PNG con su
firma y **dos posiciones distintas dan imágenes distintas**, que es lo que hace que «fotograma
siguiente» signifique algo. Las tres pruebas de `ultra-media` se saltan solas si no hay FFmpeg.

## Fase 4C.2: el timeline y la sincronización con la lista

Una barra de progreso enfocable, con su nombre accesible y su valor dentro: «Posición de
reproducción: 00:00:05 de 00:03:20». Se mueve con `←`/`→` —que es lo que hace un `Scale` y un
`Slider` de serie, sin trabajo por nuestra parte— y al moverla pasan tres cosas: la posición
cambia, **la línea que cubre ese instante se elige sola en la lista**, y se enseña el fotograma de
ese punto.

**La escala va de 0 a 1000, no de 0 a la duración en milisegundos.** Una película de dos horas
pasa de siete cifras en milisegundos, y los saltos que da el control al enfocarlo dejan de ser
finos. Con mil pasos, cada uno es una milésima de la duración: a dos horas, dos segundos y medio.
Es resolución de arrastre, no de fotograma: para el fotograma están los botones de 4C.1, que
trabajan sobre la posición exacta.

**La sincronización no repite el anuncio.** Con el timeline moviéndose, el cambio de línea se
dispara en cada paso, y anunciar la misma línea en cada uno convertiría el lector en un
metrónomo. `sincronizar_con` devuelve si cambió y solo entonces se anuncia: «línea 5 de 173» se
oye cuando se llega a la 5, no mientras se está en ella.

**La línea que se elige es la que contiene el instante.** Si el instante cae en un hueco —entre
dos líneas, o antes de la primera— se elige la anterior, que es lo que el usuario está viendo en
pantalla: la línea que acaba de pasar, no la que viene. Antes de la primera no se elige nada.

**Mover el timeline para la reproducción**, igual que moverse de fotograma y por el mismo motivo:
se pide un instante concreto, y seguir reproduciendo lo desharía en el mismo latido.

**Sin duración conocida el control se deshabilita** y el texto dice solo la posición. «00:00:05 de
--:--:--» no informa de nada y suena a error.

En GTK es un `Scale` y en WinUI un `Slider`; los dos llevan el valor accesible como **texto** y no
como número —`ValueText` en GTK— porque «5 de 200» no dice nada sin saber la unidad, y lo que hay
que oír es «00:00:05 de 00:03:20».

## Fase 4D.1: describir el fotograma

Un botón **«Describir el fotograma»** y `Ctrl+D`. Con el vídeo en la posición que se está
mirando, extrae el fotograma, lo manda al servicio y anuncia la descripción en la región viva:
«Fotograma en 00:00:05: un gato en la ventana». El tiempo va delante porque es lo que sitúa: la
descripción sola no dice de qué momento se está hablando.

**Va por el mismo canal que la transcripción.** `/v1/infer` con la capacidad
`image-understanding`, sin camino nuevo: el servicio decide qué proveedor la atiende, y el
adaptador pone el base64 y el `data:` que cada proveedor espera. Ya sabía hacerlo —`Parte::Imagen`
y una prueba que lo comprueba—, así que lo que faltaba era la petición, no el transporte.

**Si no hay proveedor de visión, se dice.** `hay_vision` pregunta al servicio antes de mandar
nada, y con la respuesta en `Some(false)` se anuncia «No hay proveedor de visión configurado» y no
se gasta la llamada. Es lo que se pidió: un aviso, no un fallo silencioso. Y el `None` —el
servicio no está o no contesta— **no se trata como «no hay»**: se intenta igual, porque un
servicio que no contesta a la consulta puede contestar a la petición, y callar por no haber podido
preguntar sería peor que probar.

**La pregunta al modelo va en inglés y no se traduce.** Es una instrucción para un modelo, no un
texto de la interfaz: traducirla haría que la misma imagen se describiera distinto en cada
idioma sin motivo. Lo que se traduce es lo que se **oye**.

**Extraer y describir tardan, así que van en un hilo.** En GTK con el patrón de la transcripción;
en WinUI con `spawn_background`. Antes de empezar se anuncia «Describiendo el fotograma…», porque
sin eso la ventana parece no responder a la pulsación.

**La imagen se codifica en base64 a mano**, en `ultra_ai_proto::base64`. Traer una crate para eso
habría que justificarla en el candado, y el candado afecta al paquete de Flatpak: no vale la pena
por algo que cabe en una función y se prueba sola.

> **Aquella función se escribió para las imágenes y acabó sirviendo para todo.** El 13 de diciembre
> de 2026 se descubrió que los tres `body` del camino —el del sobre, el de la petición de inferencia
> y el de la respuesta— escribían los bytes como un array de números, no en base64, y que cada nivel
> volvía a multiplicarlos: el audio de una transcripción salía por 45. El codificador se movió aquí,
> a `ultra-ai-proto`, porque lo necesitan **los dos lados** —quien escribe y quien lee— y las tres
> capas lo usan ya. Ver el comentario del módulo para las cuentas.

Probado lo que puede fallar en silencio: que `choices[0].message.content` se lea, que un cuerpo
que ya sea el texto también valga, y que una respuesta vacía **sea un error** en vez de una cadena
vacía —que la interfaz anunciaría como «Fotograma en 00:00:05: » y nada más—.

## Fase 4D.2: lo verificado, y lo que falta oírlo

**Verificado por el agente, con UI Automation sobre el binario compilado y un vídeo de verdad**
—no supuesto por el código—. Con `target/muestras/video.mp4` abierto:

```text
=== BOTONES ===
[Fotograma anterior]
[Fotograma siguiente]
[Describir el fotograma]
=== SLIDER ===
nombre=[Posición de reproducción: 00:00:00 de 00:00:03] habilitado=True
=== IMAGEN ===
nombre=[Fotograma de vídeo: pausado, en 00:00:00]
```

Tres cosas que esto sí demuestra: que el control del fotograma **dice su estado** en el nombre
accesible y no solo lo pinta; que el timeline **dice la duración real del vídeo** y no un hueco; y
que los tres botones nuevos tienen nombre propio.

**La auditoría estructural** pasa entera con los controles nuevos: 52 elementos, 50 con nombre,
sin huecos ni identificadores sin traducir.

**Lo que no se puede comprobar desde aquí, y por qué.**

* Que el lector **anuncie** la descripción o el cambio de línea: eso es oído, y es de NVDA y
  Orca. Los pasos 15 a 22 de [la prueba manual](prueba-manual-accesibilidad.md) los cubren.
* Que el fotograma **cambie de verdad** al pulsar: la imagen se extrae y se pinta, pero comprobar
  que los píxeles son otros requiere comparar dos volcados de pantalla, y eso mide la extracción
  —que ya está probada con PNG y firmas— no la accesibilidad.
* Que el servicio **describa**: eso depende de que haya un proveedor de visión configurado, que
  hoy ninguno declara la capacidad. El camino está probado por partes —la petición, el base64, la
  lectura de la respuesta— y el aviso de «no hay proveedor» es lo que se puede ver sin uno.

Queda como estaba: **la accesibilidad está declarada, no verificada**, hasta que un lector la lea
en voz alta.
