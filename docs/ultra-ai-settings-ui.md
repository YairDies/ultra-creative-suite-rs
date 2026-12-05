# La navegación de la ventana de configuración: árbol o pestañas

**Estado: documento de decisión. No hay nada implementado, y no debe haberlo hasta que se
apruebe.**

## De qué se está decidiendo

La ventana de configuración va a crecer. Hoy es una sola página con el idioma, los proveedores y
el formulario; la Fase 3 le añade **proveedores con su clave y sus modelos**, **tareas con su
cadena de respaldo** y ya tiene **componentes locales** y lo del servicio. Son cuatro o cinco
secciones, y hay que elegir cómo se llega a cada una.

No es una decisión estética: cambia cómo se recorre la ventana con el teclado y cómo la lee un
lector de pantalla. En una aplicación cuya razón de ser es la accesibilidad, eso es el criterio.

## Opción A: árbol lateral

`@text
┌────────────────┬──────────────────────────────────────┐
│ ▾ Configuración│                                      │
│   · Servicio   │   (la sección elegida)               │
│   · Proveedores│                                      │
│   · Tareas     │                                      │
│   · Componentes│                                      │
│   · Idioma     │                                      │
└────────────────┴──────────────────────────────────────┘
`@

**Cómo se recorre**

* Se llega con un tabulador al árbol; dentro, las **flechas** mueven entre nodos y
  **Izquierda/Derecha** contraen y expanden.
* El foco **entra** en la sección al pulsar Tab desde el árbol: el orden es árbol → contenido.
* El lector anuncia el nodo con su **nivel y su posición**: «Proveedores, árbol, nivel 1, 2 de 5».
  Y al expandir o contraer, el estado (`expandido` / `contraído`).

**A favor**

* **Es el patrón del sistema**: Configuración de Windows y Preferencias del Sistema de macOS.
  Quien usa un lector ya sabe cómo se comporta, y los lectores lo tratan de serie.
* Escala sin cambiar de forma: añadir una sección es añadir un nodo, no rediseñar la barra.
* El estado expandido/colapsado **se anuncia**, así que no hay que adivinar dónde está uno.
* Permite jerarquía real: «Proveedores» puede tener dentro «Groq», «Mistral»…, y eso en pestañas
  no cabe.

**En contra**

* **Más profundo**: para llegar a un control concreto hay más pasos que en una página plana.
* Un árbol mal hecho es peor que no tenerlo: si los nodos no anuncian nivel ni posición, el
  lector lo lee como una lista y se pierde la ventaja entera. Hay que hacerlo bien o no hacerlo.
* Ocupa ancho fijo: con la ventana estrecha, el contenido se queda sin sitio.

## Opción B: pestañas horizontales

`@text
┌───────────────────────────────────────────────────────┐
│ [Servicio] [Proveedores] [Tareas] [Componentes] [Idioma]│
├───────────────────────────────────────────────────────┤
│  (la sección elegida)                                  │
└───────────────────────────────────────────────────────┘
`@

**Cómo se recorre**

* Se llega a la tira de pestañas con un tabulador; dentro, **flechas** o **Ctrl+Tab** cambian de
  pestaña.
* **El foco no baja al contenido**: tras elegir pestaña hay que **tabular otra vez** para entrar
  en la sección. Es el punto que más molesta con lector de pantalla, porque el anuncio del cambio
  de pestaña no viene seguido del contenido.
* El lector anuncia «Proveedores, pestaña, 2 de 5, seleccionada». El estado es seleccionada, no
  expandida.

**A favor**

* **Menos pasos** para llegar al contenido: una pestaña y un tabulador.
* Toda la ventana horizontal disponible para el contenido, sin columna fija.
* Patrón conocido por mucha gente, y `Ctrl+Tab` es rápido con teclado.

**En contra**

* **El foco no entra solo**: el salto pestaña → contenido exige un tabulador extra que hay que
  saber, y el cambio de pestaña no mueve el foco al contenido, así que el lector no lo lee.
* **No escala**: con ocho pestañas empiezan a caber mal, y no hay jerarquía posible.
* El estado (seleccionada) dice menos que expandida/colapsada: no indica qué hay dentro.

## Comparación, en una tabla

| | Árbol lateral | Pestañas |
|---|---|---|
| Patrón del sistema | Sí (Windows, macOS) | Sí (muchas apps, no las de ajustes) |
| Anuncio del lector | Nivel, posición y estado | Posición y selección |
| Llegar al contenido | Tab desde el árbol | Tab desde la pestaña (**no automático**) |
| Escala al crecer | Sí | Mal a partir de 6-8 |
| Jerarquía | Sí | No |
| Ancho del contenido | Restado por la columna | Completo |
| Riesgo de hacerlo mal | Alto (hay que anunciar nivel y posición) | Bajo |

## Recomendación

**Árbol lateral.**

El motivo concreto, y es el que decide: con lector de pantalla, la diferencia no está en cómo se
cambia de sección sino en **qué se sabe después**. Un árbol anuncia nivel, posición y estado, y
el foco entra en el contenido con un tabulador. Una pestaña anuncia posición y selección, no
dice qué hay dentro, y **deja el foco donde estaba**, así que el cambio no se convierte en
lectura: hay que tabular para que el lector diga algo de la sección nueva.

Y hay una razón de fondo: esta ventana va a tener jerarquía de verdad —proveedores con sus
modelos, tareas con sus cadenas—. Las pestañas no la pueden representar, y llegarían a ocho.

**Con una condición, y no es menor**: el árbol hay que hacerlo bien. Si los nodos no anuncian su
nivel y su posición, el lector lo degrada a lista y entonces **es peor que las pestañas**, porque
se queda el coste (más profundidad) sin la ventaja (estructura anunciada). En WinUI eso significa
`TreeView` con `AutomationProperties` correctos; en GTK, `GtkTreeView` o una lista con
`accessible::Property::Level` y `Role::TreeItem`.

En las dos plataformas el criterio de aceptación sería el mismo: recorrer la ventana entera con
el teclado y **oír** en qué sección se está y cuántas hay, sin mirar.

## Lo que no cambia con la decisión

Los controles de dentro de cada sección, sus nombres accesibles y las regiones vivas. La
navegación decide cómo se llega; lo que se encuentra al llegar ya está decidido por los criterios
de accesibilidad de cada paso.
## Aprobado: árbol. Y un obstáculo que hay que resolver antes de escribirlo

**Decisión tomada: árbol lateral.** Lo que sigue queda como registro de lo que hay que hacer y
de lo que se encontró al ir a hacerlo.

### El obstáculo: libadwaita no está

El plan era `NavigationSplitView` —de **libadwaita**— con un `TreeListModel` y un
`TreeExpander` dentro. Al comprobarlo antes de escribir código, libadwaita **no está en ninguno
de los dos entornos donde se compila**:

| Dónde | Qué hay | libadwaita |
|---|---|---|
| Integración continua (Ubuntu) | `@ffmpeg libssl-dev pkg-config libgtk-4-dev libasound2-dev`@ | **no instalada** |
| MSYS2 (chequeo local de GTK) | la carpeta de cabeceras de libadwaita-1 | **no existe** |

Así que el árbol **no se puede escribir como estaba descrito** sin decidir antes qué se hace con
la dependencia. Hay tres caminos, y elegir uno es una decisión aparte:

1. **Añadir libadwaita**: la crate `libadwaita` al manifiesto, `libadwaita-1-dev` al `apt` de
   la CI y el paquete de MSYS2. Es lo que pedía el plan; el coste es que la compilación pasa a
   depender de un paquete más en dos entornos, y que instalarlo en MSYS2 puede no estar
   disponible.
2. **Hacer el árbol con GTK4 a secas**: sidebar con `gtk::Paned`, y al ancho estrecho un
   `gtk::Stack` con botón de volver —el mismo comportamiento de NavigationSplitView, escrito a
   mano—. Se conserva lo que da el valor: `TreeListModel`, `TreeExpander`, las flechas y el
   anuncio de expandido/contraído, que **son de GTK y no de libadwaita**.
3. **Aplazarlo** hasta que haya una decisión sobre meter libadwaita en el proyecto.

**Lo que no depende de esta decisión**: `TreeListModel`, `TreeExpander` y `ListView`
existen en gtk4 0.11, y `TreeExpander` anuncia EXPANDED/COLLAPSED desde la 4.12; el proyecto
compila con la función `v4_14`, así que está cubierto. La accesibilidad del plan **no se pierde**
con la opción 2: se pierde solo el contenedor.

### Lo que falta, en cualquier caso

* el árbol con sus nodos, con `AccessibleProperty::Label` en la etiqueta de cada fila, y sin
  sobrescribir el rol de TreeExpander —que sea botón con estado EXPANDED, que es lo que Orca
  espera—;
* las hojas con rol de elemento de lista y sin TreeExpander;
* flechas para mover, expandir y colapsar, y Enter o Espacio para activar;
* el equivalente del llavero en GTK, que **no depende de esto**: la crate `keyring` ya está en
  el manifiesto y el módulo `llavero` ya está probado contra el almacén de verdad. Falta el
  campo en la ventana de GTK.

### Verificación pendiente

Con **Orca**: al recorrer el sidebar debe anunciarse «sección, elemento de lista, nivel N,
expandido/colapsado». Eso no lo puede comprobar este agente: hace falta alguien delante con el
lector, igual que con NVDA en la ventana de Windows.
## Componentes Locales: el selector de modelos y sus dos secciones

**2 de diciembre de 2026.**

### El catálogo está en el código, no en un servidor

Los **11 modelos** de Whisper salen de `ultra_tools::modelos::catalogo()`, una constante
**hardcodeada** en `crates/ultra-tools/src/modelos.rs`. No se pregunta a ninguna API ni se lee de un
archivo de configuración. Solo van los multilingües: los que acaban en `.en` son solo para inglés y
ocuparían lo mismo, y ofrecerlos en un editor de 74 idiomas sería una trampa.

**Si whisper.cpp añade modelos, hay que añadirlos aquí a mano.** No es deuda urgente —el catálogo se
comprobó contra el repositorio real y hay una prueba que vigila que el tamaño declarado no mienta—,
pero conviene que esté escrito: nadie va a recibir un modelo nuevo por actualizar la aplicación.

### La lista plana pasó a ser un desplegable

Antes eran once filas seguidas, cada una con su texto, su estado y su botón: para llegar al último
había que atravesar los diez anteriores con el tabulador. Ahora hay un desplegable con
«nombre (N MB)» y, debajo, **solo el estado y el botón del modelo elegido**.

### El estado es un bloque, no una barra suelta

El estado del modelo es **un solo bloque**: el texto dice la etapa —«pendiente de descarga»,
«descargando... 45 %», «listo para usar»— y la barra va debajo, y solo mientras baja. Salen de la
misma función, `estado_modelo_texto`, así que el anuncio y el rótulo no pueden discrepar.

Antes la barra era un control aparte y el texto otro, y además **no se movía**: el latido solo
actualizaba el aviso de FFmpeg, así que la descarga de un modelo se quedaba con la barra en cero y sin
porcentaje en el texto hasta que terminaba. Se corrigió en el mismo latido.

### Una descarga a la vez

Solo se descarga **un modelo a la vez**. Mientras hay una en curso:

* el modelo que se está bajando muestra su porcentaje y **no tiene botón**: ya se pidió, y lo único
  que podría hacer un botón ahí es cancelar;
* cualquier otro modelo muestra su estado normal, pero su botón de descargar está **apagado** y el
  nombre accesible **dice por qué** («Descargar modelo X. Descargando»). Un botón apagado sin motivo
  deja al usuario pulsando sin entender.

### Eliminar: confirmación inline

Eliminar un modelo cuesta una descarga entera, así que se confirma **en la propia fila**, con «No»
primero para que el foco caiga en el seguro —el mismo patrón que en los proveedores—. Al confirmar se
llama a `modelos::borrar`, y el resultado distingue «ya no estaba» de «no se pudo borrar»: lo primero
no es un fallo y decirlo así mandaría a mirar permisos sin motivo.

### Las dos secciones, numeradas

1. **FFmpeg** — va primero porque es requisito para lo demás.
2. **Modelos de Whisper**.

**Ctrl+1** y **Ctrl+2** llevan a cada una y **mueven el foco a su título**. Son dos atajos y no tres
porque aquí solo hay dos secciones, y el número del título es el mismo que el del atajo: si
discreparan, el atajo mentiría.

### El texto informativo, ya convertido

En esta página no queda **ningún** `TextBlock` informativo: los títulos, las descripciones y el estado
del modelo son controles enfocables. Los **dos** `TextBlock` que quedan en todo el fichero son las dos
regiones vivas —el estado de FFmpeg y la línea de estado—, que es exactamente lo decidido.

## El botón de alta: deshabilitado hasta que se puede, y con Ctrl+Enter

**2 de diciembre de 2026.**

El botón de dar de alta está **apagado hasta que el formulario tiene lo imprescindible**:
identificador, nombre y dirección, más la credencial cuando el tipo la pide. Lo que se exige es
exactamente lo que ya validaba `dar_de_alta`, y sale de **una sola función**,
`alta_disponible()`, para que el botón y el atajo no puedan decir cosas distintas.

**El nombre accesible dice el estado**: «Dar de alta el proveedor. Disponible» o «… Completa antes los
campos obligatorios». Un botón apagado sin explicación deja al usuario pulsando sin saber qué falta.

**El anuncio solo sale cuando el estado cambia.** Se compara si estaba disponible antes del cambio y
después: sin esa comparación habría que anunciar con cada tecla y el lector repetiría «disponible»
letra a letra. Solo interesa el momento en que ya se puede pulsar.

**Ctrl+Enter** activa el botón desde cualquier campo del formulario, así que no hay que tabular hasta
él. Es `AcceleratorKey::Enter` con `AcceleratorModifiers::Control`: a diferencia de F6, `Enter` sí está
en la enumeración.

## Las flechas entre filas, y el tabulador a los botones

**2 de diciembre de 2026.**

Cada fila de las dos listas —proveedores y escalones de cadena— es ahora **un `Border` enfocable**
que contiene su texto y sus botones. Con eso:

* el foco entra en la fila con las **flechas arriba y abajo**, y en los botones de dentro con **Tab**;
* `Inicio` y `Fin` van a la primera y a la última fila;
* al recibir el foco, **la fila se anuncia** con su nombre y su posición: «Groq (1 de 3)».

Lo último es lo que hace que moverse no sea silencioso. El foco se mueve solo al pulsar una flecha, y
un lector de pantalla no dice nada de una fila a la que no ha llegado «él».

### Qué se comprobó antes de escribirlo

Esta revisión de Reactor **no tiene** `tab_navigation`, así que el `TabNavigation=Once` que se había
pensado **no se puede usar**, y `IsTabStop` solo está declarado para `Border`. Pero `Border` sí expone
lo que hacía falta:

* `is_tab_stop(bool)` — para entrar en el orden de tabulación;
* `on_preview_key_down` y `on_key_up`, con `KeyEventInfo { key, modifiers }`;
* `on_got_focus`, que es de donde sale el anuncio;
* y `VirtualKey::UP/DOWN/HOME/END`, que son constantes con nombre.

`RoutedCallback` es `Fn(T) -> bool`, y ese `bool` es «ya lo manejé»: por eso las flechas se
interceptan y no llegan además al contenedor.

### Un error que se repitió, y cómo se cazó

Al buscar la API de teclado se concluyó que **no existía**. La búsqueda devolvió 83 coincidencias y se
leyeron **las quince primeras**, que eran todas de `AcceleratorKey`. La conclusión era falsa: `Border`
tiene los tres métodos.

Es el mismo error que con el `TextBox` y el borde —mirar poco y dar por hecho lo que no se vio—, y es
la tercera vez en esta fase. La defensa que funcionó fue **listar la superficie entera de un tipo**
(`windows_reactor::Border::`, 69 métodos) en vez de buscar por nombre y leer el principio.

## El orden de las secciones y los atajos para saltar

**2 de diciembre de 2026.**

Las tres secciones del servicio van **numeradas y en este orden**, que es el de tabulación:

1. **Añadir un proveedor** — el formulario.
2. **Proveedores configurados** — la lista con Editar y Quitar.
3. **Cadenas de proveedores** — las cadenas con Subir, Bajar y Quitar.

Antes el formulario estaba **el último**, después de las cadenas: para dar de alta un proveedor había
que atravesar toda la lista y todas las cadenas con el tabulador. El rótulo numerado no es adorno —
es lo que el lector anuncia al saltar de sección, y lo que dice cuántas hay.

### Ctrl+1, Ctrl+2 y Ctrl+3

Llevan a cada sección **y mueven el foco a su rótulo**. Sin lo segundo, el anuncio sería falso: diría
«sección 2» y el cursor se quedaría en la 1, así que el siguiente Tab seguiría donde estaba.

**No son F6, y no por elección.** La enumeración `AcceleratorKey` de esta revisión de Reactor tiene 24
teclas —flechas, espacio, N, P, R, teclado numérico y Enter— y **ninguna tecla de función**, y
`AcceleratorModifiers` solo conoce `None` y `Control`: no hay `Shift`, así que tampoco hay sentido
inverso. Es el mismo tipo de límite que `LocalizedControlType`: no está expuesto, y se dice.

Además, `key_accelerators` **solo existe en `Grid` y en `Button`**, no en `StackPanel`. El panel del
servicio es un `Grid` con un `StackPanel` dentro por ese motivo, y no al revés.

Los dígitos son los del **teclado numérico** porque es lo único que la enumeración ofrece
(`NumberPad1`…`NumberPad3`). F6 se podrá añadir encima cuando Reactor exponga teclas de función, sin
quitar nada de esto.

## El texto informativo se oye: `TextBlock` y `Label` convertidos

**2 de diciembre de 2026.** Un `TextBlock` de WinUI y un `Label` de GTK **se ven pero no se
alcanzan**: el lector recorre lo enfocable, así que un título de sección, un estado o el ordinal de
una fila se quedan fuera del recorrido. No basta con darles `automation_name` o `AccessibleProperty`:
el nombre está ahí para cuando el foco llega, y el foco no llega nunca.

Se convierten a texto **enfocable y de solo lectura**, con estilo transparente para que se vean igual
que antes:

* **WinUI**: `TextBox` con `is_read_only(true)`, `background` y `border_brush` transparentes,
  `border_thickness(0)`, `padding(0)` y `text_wrapping(Wrap)`. El nombre accesible es el propio texto.
* **GTK**: `Entry` con `set_editable(false)`, `set_can_focus(true)` y `set_has_frame(false)`, y
  `AccessibleProperty::Label` con el texto. El `set_has_frame(false)` es lo que evita el aspecto de
  campo.

Los dos viven en un ayudante, `texto_que_se_oye`, en su fichero respectivo, para que la conversión
sea **un patrón y no veinte copias**.

### Un error anterior, corregido

Cuando se probó el contador de modelos se dejó escrito en el código que «el `TextBox` de esta
revisión no expone relleno ni borde, así que se verá como una caja». **Era falso.** Se había mirado
`Border` —que sí tiene `is_tab_stop` pero no esas propiedades— en vez de `TextBox`, que expone
`background`, `border_brush`, `border_thickness` y `padding`. Con las cuatro a cero, el control se ve
como el texto plano que es. El comentario se quedó ahí y la caja también, hasta ahora.

### Qué se convirtió

| Fichero | Qué muestra |
|---|---|
| `win_ui.rs` | el desplegable de idioma (su nombre accesible), el título de proveedores, la fila de cada proveedor con su estado, el título de cada capacidad, el aviso de cadena vacía, el encabezado del campo proveedor, el aviso del llavero, el título de componentes locales, la introducción, el título de FFmpeg y su necesidad, el título del motor, su ayuda, el título de modelos, la fila de cada modelo y el aviso de caché, y el resultado de probar la conexión |
| `gtk_ui.rs` | los mismos, más el desplegable de idioma |

### Las dos que se quedan como estaban, y por qué

**La línea de estado** (`win_ui.rs`) y **el estado de FFmpeg** siguen siendo `TextBlock`/`Label` con
`AutomationLiveSetting::Polite` y `announce`. Ya cumplen su función: se anuncian solas cuando cambian.
Hacerlas **además** enfocables las anunciaría dos veces —una al cambiar y otra al pasar por encima— y
alargaría el recorrido con controles que no dicen nada nuevo. Convertirlas habría sido más fácil de
escribir y peor de usar.

## Verificación pendiente: lo que hay que oír con el lector

**Fecha: 29 de noviembre de 2026. Estado: pendiente de ejecución por el usuario.**

El código pone las propiedades; que **suenen** como deben solo se comprueba con un lector
delante. Esto es lo que hay que comprobar, y qué significa que esté bien.

### NVDA, en Windows (la ventana de WinUI)

Con `NavigationView` en modo lateral, la mayoría de lo que sigue es comportamiento nativo: si
algo falla ahí, suele ser una propiedad mal puesta y no falta de código.

| # | Qué hacer | Qué debe oírse |
|---|---|---|
| 1 | Recorrer el sidebar con flechas arriba y abajo | «…, elemento de navegación, N de M» — la sección y su posición |
| 2 | Flecha derecha sobre un ítem con hijos; flecha izquierda después | «expandido» y «contraído» |
| 3 | Enter sobre una sección | El cambio de contenido, y **el anuncio de la sección** en la región viva |
| 4 | Tabulador hasta el campo de la clave | «Clave API, campo de contraseña» — el valor **no** se anuncia |
| 5 | Pulsar «Guardar en el llavero» | El resultado: guardada, o el motivo por el que no |
| 6 | Recorrer el formulario de proveedor entero | Cada control con su nombre, y el estado de la conexión cuando se prueba |

### Orca, en Linux (la ventana de GTK4)

Los mismos seis puntos, con dos matices propios de GTK, y dos más para la confirmación de
borrado:

| # | Qué hacer | Qué debe oírse |
|---|---|---|
| 1 | Recorrer el sidebar con flechas arriba y abajo | «…, elemento de lista, nivel N» |
| 2 | Flecha derecha en un nodo cerrado; en uno abierto | «expandido», y luego **el foco baja al primer hijo** |
| 3 | Flecha izquierda en uno abierto; en uno cerrado | «contraído», y luego **sube a la madre** |
| 4 | Enter o Espacio sobre una sección | El cambio de contenido, anunciado en la región viva |
| 5 | Tabulador hasta el campo de la clave | El nombre del campo; el valor, nunca |
| 6 | Pulsar «Guardar en el llavero» | El resultado, con prioridad educada |
| 7 | Pulsar «Eliminar» en un proveedor | La pregunta, **con el nombre dentro**, y el foco en «No» |
| 8 | Pulsar «No» | El foco vuelve a «Eliminar» del mismo proveedor |
| 9 | Pulsar «Sí, eliminar» | «Proveedor quitado», y la fila desaparece de la lista |

El punto 2 y el 3 son los que más valor tienen en GTK, porque **ahí no son nativos**: las
flechas las implementa `arbol::atajos_de_arbol`, y es lo único de esta navegación que no viene
puesto por el toolkit.
#### Lo que añadió la Sesión C — **pendiente de ejecución por el usuario, 4 de diciembre de 2026**

**Proveedores, en las dos ventanas:**

| # | Qué hacer | Qué debe oírse |
|---|---|---|
| 1 | Ctrl+1, Ctrl+2, Ctrl+3 | El foco en el título de cada sección y «Sección: N. nombre» |
| 2 | Flechas arriba y abajo por las filas de proveedores | «Groq — API remota: … (1 de 2)» al cambiar de fila |
| 3 | Tabulador dentro de una fila | Recorre **sus** botones: Editar y Quitar, no los de la fila vecina |
| 4 | Escribir en Identificador, Nombre y URL base | Al completar el último, «Dar de alta el proveedor. disponible» |
| 5 | Pulsar Ctrl+Enter desde cualquier campo | Se da de alta, sin tabular hasta el botón |
| 6 | Pulsar Ctrl+Enter con el formulario incompleto | «Dar de alta el proveedor. completa antes los campos obligatorios» |

**Componentes Locales, en las dos ventanas:**

| # | Qué hacer | Qué debe oírse |
|---|---|---|
| 7 | Recorrer el desplegable de modelos | «Modelo de Whisper», y cada ítem con nombre y tamaño |
| 8 | Elegir otro modelo | Su estado: «pendiente de descarga» o «listo para usar» |
| 9 | Llegar al botón | «Descargar modelo large-v3-turbo» o «Eliminar modelo …», con el nombre dentro |
| 10 | Pulsar «Descargar» | El porcentaje subiendo en la región viva |
| 11 | Pulsar «Eliminar» en un modelo | La confirmación inline, **con el foco en «No»** |
| 12 | Ctrl+1 y Ctrl+2 | El foco en «1. FFmpeg» y «2. Modelos de Whisper» |

Un aviso para quien lo pruebe: **el paso 10 es el que más valor tiene**, porque la barra de un
modelo se quedaba en cero antes de esta sesión —el latido solo miraba a FFmpeg— y el porcentaje no
aparecía hasta terminar. Si no se oye subir, es que volvió a romperse.

#### Lo que dejó de ser «pendiente», medido el 4 de diciembre de 2026

Se encontró la forma de **pulsar teclas de verdad** en la máquina virtual —por el puerto VNC de QEMU,
no por la sesión—, así que esto ya no se pregunta: se mide. El montaje está en
`docs/entorno-linux.md`, «Se puede teclear en la máquina virtual: `mcp-qemu-vnc`».

**Los atajos de las dos páginas, en el árbol de AT-SPI:**

| Se pulsó | Foco | Región viva |
|---|---|---|
| Ctrl+1, Ctrl+2, Ctrl+3 en **Servicio** | «1. Añadir un proveedor», «2. Proveedores configurados», «3. Cadenas de proveedores» | «Sección: N. …» en los tres |
| Ctrl+1, Ctrl+2 en **Componentes locales** | «1. FFmpeg», «2. Modelos de Whisper» | «Sección: 1. FFmpeg», «Sección: 2. Modelos de Whisper» |

Los de Componentes **se repiten** —pulsar Ctrl+1, luego Ctrl+2, luego Ctrl+1 otra vez— sin dejar de
funcionar. Eso era justo lo que se había arreglado y luego revertido por prudencia.

**El desajuste que se oyó con Orca —Ctrl+2 llevaba a «2. Modelos de Whisper» pero el lector decía
«2. Proveedores»— no se reproduce en `92c59db`**, y la comprobación lo confirma por los dos lados: el
foco cae en el nodo de Componentes y la región viva dice el título de Componentes. La causa que lo
explicaba —**dos bucles de atajos registrando los mismos disparadores sin mirar en qué página se
está**— ya se había unificado en `f1214d0`; es todo lo que se puede afirmar sin volver a verlo. El
usuario confirmó de oído que **Ctrl+1 ya funciona**.

**La posición, en todas las filas** (era la otra petición pendiente):

```
list item name='Groq — API remota: https://api.groq.com/openai/v1 (1 de 3)'
list item name='groq en la cadena de speech-to-text+word (1 de 3)'
button    name='Editar Groq (1/3)'
```

**El tabulador dentro de una fila**, medido parada a parada: fila → su detalle → «Editar Groq (1/3)» →
«Quitar Groq (1/3)» → la fila siguiente. No se salta a los botones de la vecina. Y **las flechas
recorren las filas**, que es lo que se buscaba al cambiarlas.

**Las dos confirmaciones de borrado**, que era lo que quedaba por comprobar de la lista:

| Qué se pulsó | Qué se oyó |
|---|---|
| «Quitar Groq» | **«No: Quitar Groq (1/3)»** tiene el foco, y la pregunta lleva el nombre dentro |
| «No» | El foco vuelve a «Quitar Groq (1/3)» |
| «Eliminar modelo Base» | **«No: Base (cuantizado q5_1)»** tiene el foco |

Las dos pruebas encontraron un fallo real, y ninguno se veía en el código:

* **El foco no iba al «No»** en ninguna de las dos: se quedaba en el título de la página. Los
  botones sí existían y se alcanzaban tabulando, así que no era que faltaran. El repintado
  reconstruye la lista y `grab_focus` durante ese repintado **no siempre gana**, porque el
  contenedor todavía está colocando a sus hijos. Pedirlo en el turno siguiente lo coloca donde debe.

* **La página de componentes era de una sola vez.** `componentes_locales` se llamaba al montar la
  ventana y **nunca más**, mientras que el repintado reemplaza el estado por uno recién compuesto.
  El botón que había en pantalla seguía cerrando sobre el estado **viejo**: pulsar «Eliminar modelo»
  ponía la confirmación en el estado nuevo, que nadie leía, y **en la pantalla no pasaba nada**. Lo
  estructural estaba bien; lo que fallaba era que no se reconstruía. Ahora tiene su propio
  contenedor y se rehace en cada repintado, como la de servicio.

El segundo es el que justifica todo el montaje de poder pulsar: **una comprobación de compilación no
lo ve, y el árbol de accesibilidad tampoco**, porque el árbol decía la verdad de lo que había en el
estado. Se vio pulsando, que es distinto de leer.

**Lo que sigue siendo del usuario**, porque un árbol no tiene oído: que el anuncio suene natural, en
el orden correcto y sin repeticiones molestas —los pasos 5, 6 y 10 de la lista de arriba—. Lo
estructural ya está comprobado.

### Sobre el entorno para probarlo

Para Orca hace falta un Linux de escritorio de verdad. **WSL2 no sirve bien**: su AT-SPI no
conecta con el lector y la bandeja del sistema no existe, así que el árbol se probaría sin
anuncios y parecería roto. Una máquina virtual con escritorio es más fiable.

**Y la ventana de WinUI tiene que estar abierta para poder probarla.** El 4 de diciembre de 2026
se descubrió que **no abría**: el aviso de SmartScreen es normal en un binario sin firmar, pero al
permitirlo el proceso arrancaba, imprimía dos líneas y **moría antes de pintar nada**. No era un
problema de firma, era un fallo del programa —dos listas de filas compartían el mismo vector de
referencias y el toolkit rechaza la declaración—, y está corregido en `496da5c`. Se cuenta en la
sección «La ventana de WinUI no abría» de más abajo.

Consecuencia para quien vaya a probar: **si el proceso no aparece en el administrador de tareas
con su ventana, no sigas con la lista de NVDA**; no es que el lector no anuncie, es que no hay
nada que anunciar.

### Lo que sí está comprobado sin lector

* Las dos ventanas **compilan** (WinUI en Windows; GTK por el chequeo de tipos, que se ejecuta
  desde Windows contra MSYS2 y por eso compila la rama de Linux de verdad).
* El **llavero** funciona de punta a punta: se probó guardar, leer y borrar contra el almacén
  real de esta máquina.
* El **árbol de GTK** se compila de verdad, y eso se verificó rompiéndolo a propósito para
  comprobar que el chequeo muerde.

Lo que **no** está comprobado, y es todo lo de las listas de arriba: que el lector anuncie lo
que el código declara.
## Auditoría de la sección «Servicio» antes del CRUD

**Fecha: 29 de noviembre de 2026.** Lo que sigue está comprobado leyendo el código de las dos
ventanas, no de memoria: la Sesión B no debe reimplementar lo que ya existe.

### WinUI (`apps/ultra-ai-settings/src/win_ui.rs`)

La sección tiene **más de lo que parece**. La lista de proveedores configurados se construye
recorriendo `vista.proveedores` y cada fila lleva estado en palabras y **dos botones**:
`Editar` —que carga el proveedor en el formulario— y `Quitar`, ambos con nombre accesible que
incluye el nombre del proveedor, para que el lector no diga dos veces «Editar» sin decir de
quién. El formulario de alta está completo: identificador, nombre, dirección base, dialecto de
API, tipo de credencial, nombre de la credencial y las casillas de capacidades, con
`Message::Alta` al final. Existe también la edición por cadena —subir, bajar y quitar un
escalón—, que es el orden de respaldo por capacidad. **El llavero sí está conectado al campo**:
el `PasswordBox` lee el estado de `llavero::estado`, se bloquea cuando hay variable de
entorno y guarda con su botón; no es solo el núcleo.

**Lo que falta en WinUI**: el botón **«Probar conexión»** —no existe ninguno que haga una
petición mínima al proveedor— y el **campo de modelos**, que no está en el formulario: el
modelo se elige al configurar cada escalón de la cadena, no al dar de alta el proveedor. Tampoco
hay confirmación al quitar: el botón quita directamente.

### GTK4 (`apps/ultra-ai-settings/src/gtk_ui.rs`)

Está **a la par con WinUI, y con los mismos huecos**. `repintar` construye la lista de
proveedores con su estado, sus botones `Editar` y `Quitar` —con `Accion::QuitarProveedor`—
y las filas de cada cadena con subir, bajar y quitar escalón; `formulario` monta el alta con
los mismos campos que Windows, y `Accion::Alta` la envía. La edición de una fila carga sus
valores con `cargar_en_formulario`. Y el llavero está conectado desde el commit de cierre de la
Sesión A: `gtk::PasswordEntry` con su nombre accesible, el aviso de variable de entorno sin
campo, y el botón que guarda y anuncia.

**Lo que falta en GTK**: exactamente lo mismo que en WinUI —**«Probar conexión»** y el **campo de
modelos** en el formulario—, y la **confirmación al quitar**, que hoy quita sin preguntar.

### Resumen, para no duplicar trabajo en la Sesión B

| Pieza | WinUI | GTK4 |
|---|---|---|
| Lista de proveedores con su estado | sí | sí |
| Editar (carga en el formulario) | sí | sí |
| Eliminar | sí | sí |
| Confirmación al eliminar | **no** | **no** |
| Formulario: identificador, nombre, base_url, dialecto, credencial | sí | sí |
| Formulario: **campo de modelos** | **no** | **no** |
| Formulario: **api_key con llavero** | sí | sí |
| Botón **«Probar conexión»** | **no** | **no** |
| Orden de respaldo por capacidad (subir/bajar/quitar) | sí | sí |
| Posición anunciada en la lista («proveedor 2 de 3») | **no** | **no** |

Así que la Sesión B **no es un CRUD desde cero**: son cuatro huecos concretos —probar conexión,
campo de modelos, confirmación al eliminar y posición anunciada— replicados en dos plataformas.
Saberlo cambia el tamaño del trabajo, y por eso valía la pena mirarlo antes de escribirlo.
## Decisiones tomadas, para no reabrirlas

### El campo de modelos no va en el formulario del proveedor

**Decidido el 29 de noviembre de 2026.** El modelo se sigue eligiendo **al configurar cada
escalón de la cadena**, que es donde se decide qué modelo usa cada tarea. Un campo de modelos en
el formulario del proveedor crearía **dos fuentes de verdad para lo mismo**, y la segunda se
quedaría vieja sin que nadie lo notara.

Si en algún momento hace falta enseñarlo, será como **texto informativo y no editable**: la
lista de modelos que el proveedor expone, o la frase «los modelos se eligen al configurar cada
tarea». Nunca un campo que escriba.

### La confirmación al eliminar, en WinUI: el toolkit no deja montarla

**Comprobado el 29 de noviembre de 2026.** El diálogo nativo es `ContentDialog`, y esta
revisión de Reactor **no ofrece forma de montarlo**:

* `ContentDialog` **no se convierte en `View`**, así que no puede ir como hijo;
* `window_frame(titulo, contenido)` **no tiene ranura para capas**: monta una barra de título y
  un borde, y nada más.

Lo que sí está hecho y compila: el **estado** de la confirmación, los **mensajes**
(`PedirQuitar` y `RespuestaDeBorrado`), las **dos claves nuevas** en los 74 idiomas y el
botón de la lista, que ya no borra al pulsarlo: pide confirmación. Lo que falta es **dónde
poner el diálogo**, y eso depende de que el toolkit exponga una capa o de montarlo a mano
contra Win32 —una decisión aparte, no un detalle de este paso—.

La alternativa, si se prefiere no esperar: confirmar **sin diálogo**, con un segundo botón que
aparezca en la fila («¿Eliminar? Sí / No»). Es menos bonito y no usa el control nativo, pero es
accesible y no depende del toolkit.

### Lo que sí quedó hecho de la posición

El toolkit **no expone** `PositionInSet` ni `SizeOfSet`, así que se aplicó la alternativa
acordada: **la posición va dentro del nombre accesible**. Los botones de cada fila anuncian
«editar el proveedor Groq (2/3)», y con eso el lector dice de cuál habla y cuántos hay.

### La confirmación de borrado es **inline**, no un diálogo — y por qué

**Decidido el 29 de noviembre de 2026, tras una regresión.** El botón «Eliminar» llegó a
quedar **muerto**: se cambió para pedir confirmación con un `ContentDialog`, y como ese
diálogo no se puede montar en esta revisión del toolkit, pulsarlo no hacía nada visible. Un botón
que no responde es peor que uno que borra sin preguntar.

**Por qué el diálogo no se puede montar**, comprobado en el código del toolkit:

* `ContentDialog` **no se convierte en `View`**, así que no puede ir como hijo;
* `window_frame(titulo, contenido)` **no tiene ranura para capas**: monta una barra de título y
  un borde, y nada más.

**La alternativa adoptada, y que no hay que volver a discutir:** al pulsar «Eliminar», la fila
se transforma en dos botones, «No» y «Sí, eliminar». Con dos decisiones que importan:

* **«No» va primero**, porque en esta revisión tampoco hay forma de mover el foco por código: el
  primer botón de la fila es el que recibe el tabulador, así que poner delante el seguro hace
  que pulsar por inercia no borre nada;
* **el estado se anuncia** en la región viva con el nombre del proveedor: quien no ve la
  pantalla tiene que saber que la fila cambió y que hay un sí y un no.

Los dos botones llevan nombre accesible completo («confirmar eliminación del proveedor Groq»,
«cancelar eliminación del proveedor Groq»), porque «Sí» y «No» sueltos no dicen de qué.

Si algún día el toolkit expone capas o foco programático, se puede volver al diálogo nativo;
hasta entonces, esto es lo correcto y no un apaño.
### El orden de los botones: lo que se midió, y lo que se creía

**Medido el 29 de noviembre de 2026, con NVDA.**

**Orden visual: «Sí, eliminar» → «No»** (antes de corregir era «No» → «Sí»).
**Orden de tabulación: «Sí» → «No»** (sigue el de añadido, salvo el foco inicial).
**Foco inicial: «Sí»** — y eso era el problema.

Lo que pasaba: **el foco cae en el último botón añadido, no en el primero**. Yo había añadido
«No» primero, creyendo —sin medirlo— que el foco iría ahí. NVDA demostró lo contrario: al pulsar
«Eliminar», el foco quedaba en «Sí, eliminar» y había que hacer `Mayús+Tab` para llegar a «No».
Con un Enter por inercia, eso borra sin querer.

**La corrección**: «Sí» se añade primero y «No» después, así que el foco cae en «No». La línea
medida queda así, ya corregida:

* **Orden visual**: «Sí, eliminar» → «No».
* **Orden de tabulación**: «Sí» → «No» al recorrer, pero **el foco inicial es «No»**.
* **Foco inicial: «No».**

**El precio, aceptado y documentado**: visualmente «Sí» queda a la izquierda de «No», que es el
orden inverso al habitual en una confirmación. No hay forma de separar el orden visual del de
tabulación en esta revisión: el toolkit **no ofrece `TabIndex` ni `IsDefault`** —solo
`IsTabStop`, que es un booleano y no fija orden—. Se elige que el foco caiga en el botón seguro
a que el orden visual sea el de costumbre, porque lo primero protege de un borrado accidental y
lo segundo es cosmético.

Si el toolkit llegara a exponer `TabIndex`, esto se corrige asignando «No» = 0 y «Sí» = 1 y
volviendo al orden visual natural.

### La misma confirmación en GTK: aquí sí se puede mover el foco

**Implementado el 29 de noviembre de 2026.** Es la misma idea que en Windows —dos botones en la
propia fila; nunca un diálogo que saque al lector de la lista— con una diferencia que allí se
pagó y aquí sale gratis:

* **«No» va primero**, en el orden natural de lectura y de tabulación, y el foco se pone ahí con
  `grab_focus()`. Windows tuvo que invertir el orden visual porque no tiene forma de mover el
  foco; GTK sí, así que no hay que elegir entre lo seguro y lo natural.
* El foco se pide **después** de colgar la fila de la ventana. La documentación de GTK es
  explícita: da el foco «a la ventana a la que pertenece» el control, así que uno que todavía no
  cuelga de ninguna no puede recibirlo.
* Al cancelar, **el foco vuelve al botón «Eliminar»** que abrió la confirmación. Importa: el
  botón que lo tenía desaparece con el repintado, y sin devolverlo el foco se queda en el aire.
  Lo hace el campo `devolver_foco`, que se consume en el repintado siguiente — si no se
  consumiera, el foco saltaría a esa fila en cada repintado.
* La línea de estado se **limpia** al cancelar: la pregunta ya no está en pantalla, así que no
  puede quedarse ahí diciendo que espera una respuesta que ya se dio.

El texto de la pregunta sale del catálogo y el nombre se sustituye con `textos_con`, que es el
mecanismo del proyecto para los mensajes que llevan un valor dentro. Comprobado: los **74**
idiomas usan el mismo hueco, `{ $name }`. Conviene saber que la prueba de paridad solo mira el
inglés, así que si una traducción cambiara el hueco la sustitución fallaría en silencio y se
leerían las llaves. Hoy no pasa; queda anotado.

**Cómo se comprobó, sin Linux de por medio**: con `scripts/typecheck-gtk.ps1` (MSYS2 + GTK4),
una copia del guion que lanza `cargo clippy -- -D warnings`, y dos roturas deliberadas para no
creerse el «verde»: una de tipos, que dio `E0308` en `gtk_ui.rs:316`, y otra con un
`vec_init_then_push`, que es un aviso de clippy y no de rustc. Las dos saltaron, así que está
demostrado que ese código **se compila y se revisa** aunque en Windows la puerta
`cfg(target_os = "linux")` lo deje fuera de las comprobaciones normales. Lo que no se puede
comprobar aquí es el lector de pantalla: eso es la lista de Orca de arriba.


### El resultado de «probar conexión»: dos fallos, y la solución que se quedó

**Medido y corregido el 29 de noviembre de 2026, probando con NVDA.**

#### 1. Salía `@{$count}`@ en vez del número

**Causa**: los textos se estaban sustituyendo a mano sobre el resultado de `text()`. Y
`text()` llama a `format(id, &[])` —con **cero** argumentos— así que Fluent **no interpola** y
deja el hueco escrito tal cual. La sustitución buscaba `@{ $count }`@ con espacios y lo que
llegaba era el hueco ya «renderizado», así que no casaba nunca.

**Solución**: `format()` con sus argumentos, que es lo que usa el resto del proyecto. El hilo
devuelve **datos** —el número o el motivo— y el texto se compone en el hilo de la interfaz,
porque el traductor no se puede mover entre hilos.

**Afecta a más sitios**: cualquier clave mía con valor dentro —`settings-ffmpeg-installed`,
`status-mark-snapped`, `settings-api-key-from-env`— tiene el mismo defecto. Queda anotado
como pendiente de revisar con el mismo criterio.

#### 2. El tabulador saltaba por encima del resultado

**Causa**: un `TextBlock` no es enfocable, y **no se puede hacer que lo sea**: no tiene
`is_tab_stop`. Por eso el tabulador pasaba del botón al desplegable de dialecto.

**Solución aplicada**: un `Button` con estilo **`Subtle`**, que es un botón sin fondo ni borde
—se ve como texto— y es enfocable por naturaleza. Su nombre accesible es el resultado, así que al
llegar con el tabulador se oye «conexión correcta: 11 modelos disponibles».

**Por qué no se usó la otra vía**: `is_tab_stop` no existe en `TextBlock` en esta revisión, así
que la primera opción del plan —hacerlo enfocable— no era posible. No hay que reintentarla.

Se queda además el resultado en el nombre accesible del **botón** de probar, y en la línea de
estado: tres sitios donde puede oírse, porque las regiones vivas de esta ventana han fallado ya
dos veces sin que se pueda comprobar sin lector.
### El tipo de control del contador: `LocalizedControlType` es lo correcto, y Reactor no lo expone

**Comprobado el 29 de noviembre de 2026**, a raíz de la observación del usuario de que lo que
cambia el anuncio es `LocalizedControlType` y no `AutomationControlType`. **La observación es
correcta**: `AutomationControlType` es de solo lectura y lo deriva el propio control; lo que se
puede asignar es el tipo **localizado**, que es el texto que el lector dice.

Lo que no es posible hoy es asignarlo desde aquí. La evidencia, buscada en el código de Reactor:

| Dónde se buscó | Qué hay |
|---|---|
| `PropertyId` de la revisión fijada | seis propiedades de automatización: `AutomationName`, `AutomationId`, `AutomationHelpText`, `AutomationFullDescription`, `AutomationHeadingLevel` y `AutomationLiveSetting`. **Ninguna es `LocalizedControlType`** |
| `Declaration` | no tiene un `set` genérico de propiedades: sus métodos son de imagen, recurso y ruta |
| `ResourceOverrides::set` | existe, pero es para recursos de XAML, no para propiedades adjuntas |
| copia 0.100.0 del registro | igual: `LocalizedControlType` solo aparece en `bindings.rs` como los símbolos crudos del vtable de WinRT (`GetLocalizedControlType`, `SetLocalizedControlType`) |

**Conclusión**: no es un problema de la revisión fijada —tampoco lo expone la versión más
reciente que hay en el registro—. Reactor **no declara` LocalizedControlType`**, y el escape
hatch para propiedades adjuntas no existe en esta API. Lo único accesible son los métodos del
peer de automatización, y tocar el peer es justo lo que no hay que hacer.

**Por eso no se ha implementado**, y no por no haberlo intentado. Para conseguirlo haría falta una
de estas tres, y las tres son decisiones de más alcance que un retoque de interfaz:

1. **que Reactor lo exponga** y actualizar la revisión fijada;
2. **tocar el peer de automatización** desde aquí —lo que el usuario ha descartado con razón—;
3. **dejar de usar un botón** para el contador y buscar un control cuya clase nativa sea texto y
   además admita foco, que en WinUI no existe: `TextBlock` no es enfocable y no se puede hacer
   que lo sea.

Mientras tanto el contador se anuncia como **botón con nombre corto** —«Probar conexión.
Completado, botón»—, que es peor que «texto» y mucho mejor que el párrafo repetido que decía
antes.
#### Se probó también el `TextBox` de solo lectura

**Añadido el 29 de noviembre de 2026.** Como `LocalizedControlType` no está expuesto, el
contador pasa de un `Button` con estilo `Subtle` a un **`TextBox` de solo lectura**:

* es **enfocable por naturaleza**, así que el tabulador llega sin necesidad de propiedades de
  tabulación —que además esta revisión solo expone en `Border`, no en `TextBox`—;
* un lector lo anuncia como **«texto de solo lectura»**, no como «botón», que era el objetivo;
* **el precio es el aspecto**: el `TextBox` de esta revisión no expone relleno ni borde, así
  que se ve como una caja y no como texto plano.

Queda así **a la espera de confirmación con NVDA**: si el anuncio es «texto de solo lectura», se
queda; si resulta que la caja afea demasiado o el lector no lo anuncia bien, se vuelve al
`Button` con nombre corto —«botón» claro antes que «texto» mal anunciado—, que es lo que el
usuario dejó decidido de antemano.

**La solución ideal sigue siendo otra**: un `TextBlock` enfocable anunciado como «texto». Eso
requiere que Reactor exponga `LocalizedControlType` —o que un `TextBlock` admita foco—, y
ninguna de las dos cosas está en esta revisión. Se deja escrito para cuando se actualice.

## La ventana de WinUI no abría: una referencia de elemento duplicada

**Encontrado y corregido el 4 de diciembre de 2026** (`496da5c`), al ir a probar con NVDA.

El síntoma era engañoso. Doble clic en `ultra-ai-settings.exe`: sale el aviso de SmartScreen
—normal, el binario no está firmado—, se permite, y **no pasa nada**. Ninguna ventana, ningún
error, ningún rastro. Lo mismo desde el menú «Configuración» de la bandeja del daemon. La
conclusión fácil era «antivirus» o «firma», y las dos eran falsas.

**Lo que se veía ejecutándolo desde la consola**, que es lo único que dijo la verdad:

```
thread 'main' panicked at reactor/src/ir.rs:277:
element reference declared more than once
```

El programa **arrancaba, imprimía sus dos líneas y abortaba** antes de pintar nada. Doble clic no
enseña eso porque no hay consola donde verlo: la ventana no aparece y ya está.

### La causa

Las filas navegables de la página del servicio son **dos listas** —los proveedores configurados y
los escalones de cada cadena— y las dos guardaban sus referencias en **el mismo vector**, cada una
indexando desde cero. Con un proveedor y un escalón, la fila 0 de una lista y la fila 0 de la otra
eran **la misma** `ElementRef`. Reactor rechaza una declaración que use la misma referencia dos
veces, así que aborta al construirla.

No hacía falta una configuración rara: **basta una fila en cada lista**. La de esta máquina —tres
proveedores y dos cadenas de cinco escalones en total— lo disparaba y no había forma de abrir la
ventana.

**Por qué no se cazó antes**: el código **compila**, la prueba de tipos de GTK no toca esta rama
—es Windows—, y **no hay pruebas unitarias de esta ventana** porque Reactor no se puede montar en
una prueba. El fallo solo aparece al construir la declaración, o sea **al ejecutar**. Se coló en
`77984dc`, al añadir el segundo bucle, y nadie había lanzado la ventana desde entonces.

### El arreglo

No un índice numérico, que es lo que se escribió primero y compila igual de bien cuando te
equivocas de lista: **una estructura con un campo por lista**, y un método que la elige. Así
confundirlas **no compila**.

La lección, que es la de siempre en este proyecto pero con una vuelta de tuerca: las pruebas
cubrían el modelo (`vista.rs`, `model.rs`, `i18n.rs`) y **no la construcción de la interfaz**. Un
fallo que solo existe en el camino que nadie recorre no lo ve ninguna prueba que no lo recorra.

### Lo que esto cambia en las listas de arriba

Nada de lo que hay que oír, pero sí una comprobación previa: **antes de empezar con NVDA, mirar
que el proceso tenga ventana**. Si no la tiene, no es el lector.

## Token Harbor: el proveedor que cierra el hueco de la visión

**Verificado el 5 de diciembre de 2026, contra el servicio real.**

### Es OpenAI-compatible, y se comprobó antes de configurarlo

```text
GET https://tokenharbor.ai/v1/models   con la clave como Bearer
HTTP 200  {"data": [{"id": ...}, ...]}   -> 94 modelos
```
Responde en el formato de OpenAI —`{"data": [{"id": "…"}]}`— y sin clave contesta 401 con
`{"error": {"message": "Invalid or revoked API key"}}`, que también es el formato de OpenAI. El
adaptador actual sirve **sin escribir uno específico**.

**La dirección base es `https://tokenharbor.ai/v1`, con el `/v1` dentro.** El adaptador construye
`{base_url}/chat/completions`, así que quitarlo daría 404. Está anotado aquí porque es el error que
se comete una vez.

### Los modelos, y cuáles ven imágenes

De los 94, los que interesan para esta suite:

| Modelo | Ve imágenes | Coste |
|---|---|---|
| `mimo-v2.6-flash:free` | **sí** (probado) | gratis |
| `deepseek-v4.1-flash:free` | **sí** (probado) | gratis |
| `mimo-v2.5:free` | sí (acepta `image_url`) | gratis |
| `deepseek-v4.1-flash`, `mimo-v2.6-pro` | sí | 402 sin plan |
| `mimo-v2.6-flash`, `mimo-v2.5` (sin `:free`) | sí | 402 sin plan |

**La prueba fue mandar un PNG rojo de 2×2 y preguntar el color.** `mimo-v2.6-flash:free` contestó
«Red» y `deepseek-v4.1-flash:free` contestó «Pink»: los dos ven la imagen. Los identificadores sin
`:free` responden **402** —«No active plan was found on this account»— aunque el servicio
sugiere en el propio mensaje que se use la variante `:free`.

### Cómo queda configurado

```toml
[providers.tokenharbor]
display_name = "Token Harbor"
capabilities = [
    { kind = "image-understanding" },
    { kind = "text-generation" },
]
credential = { from = "env-var", name = "TOKENHARBOR_API_KEY" }
location = { where = "remote-api", base_url = "https://tokenharbor.ai/v1", flavour = "open-ai-compatible" }
timeout_seconds = 120

[[chains]]
capability = { kind = "image-understanding" }

[[chains.steps]]
provider = "tokenharbor"
model = "mimo-v2.6-flash:free"
```

**La clave no está en este fichero.** `credential` dice de dónde sale —una variable de entorno—,
y el valor lo pone quien administra el equipo. Es la misma forma que ya usaba Groq, y la razón de
que el repositorio se pueda publicar sin rotar nada.

### Dos fallos que aparecieron al configurarlo, y que ya están corregidos

**1. El adaptador ignoraba el modelo del escalón de la cadena.** La cadena decía
`model = "mimo-v2.6-flash:free"` y el adaptador no lo miraba: mandaba el del proveedor o `null`,
y Token Harbor contestaba 402. El orden ahora es: lo que pide la petición, si no el del escalón,
si no el del proveedor. Afectaba también a la transcripción.

**2. El mensaje de error del bus se comía el motivo.** Decía «se intentó la cadena entera» y
nada más, cuando el servicio devuelve `{"error": "…", "intentos": ["…"]}`. Ahora se pega el
motivo y los intentos. Sin eso, configurar esto habría sido adivinar.

### El resultado, con un vídeo real

Describiendo un fotograma del curso de tipografía del usuario, Token Harbor devolvió:

> «This static title frame displays bold pink text **TIPOGRAFÍA** above smaller text **MANUEL
> PALLARÉS**, set against a dark blue background with stylized lettering; these on-screen texts are
> the only content to caption, with no spoken dialogue present.»

Ve la imagen y **lee el texto en pantalla**, que es justo lo que un editor de subtítulos necesita
para decidir qué escribir.
