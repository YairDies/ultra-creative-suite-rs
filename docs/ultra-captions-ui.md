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
