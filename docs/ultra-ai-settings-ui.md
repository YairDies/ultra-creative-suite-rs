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
