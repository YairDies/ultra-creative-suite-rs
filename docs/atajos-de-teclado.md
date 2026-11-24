# Los atajos de teclado, y por qué dependen del idioma

Esta página existe por una corrección: yo objeté que `Ctrl+A` para «Abrir» chocaría con
«seleccionar todo», y eso es cierto **en inglés y falso en español**. Windows cambia los
atajos con el idioma del sistema, y no es una rareza de Windows: es la convención de cada
idioma, y quien usa ese idioma la tiene en los dedos.

| Acción | En inglés | En español |
|---|---|---|
| Abrir | `Ctrl+O` (Open) | **`Ctrl+A`** (Abrir) |
| Seleccionar todo | `Ctrl+A` | **`Ctrl+E`** (seleccionar todo) |
| Guardar | `Ctrl+S` (Save) | **`Ctrl+G`** (Guardar) |
| Buscar | `Ctrl+F` (Find) | `Ctrl+B` (Buscar) |
| Negrita | `Ctrl+B` (Bold) | `Ctrl+N` (Negrita) |

Lo que manda es la **letra inicial de la palabra en ese idioma**, no la tecla inglesa. Por eso
`Ctrl+A` significa dos cosas distintas según el idioma, y las dos son correctas en el suyo.

Fuentes: [Microsoft Q&A sobre «seleccionar todo» en español](https://learn.microsoft.com/en-us/answers/questions/4868463/keyboard-shortcut-for-select-all-in-spanish)
y [la respuesta que describe el caso](https://stackoverflow.com/questions/11419146/how-to-map-keyboard-shortcut-select-all-ctrla-to-seleccionar-todo-ctrle).

## Qué usamos hoy, y qué está bien

| Atajo | Acción | ¿Depende del idioma? |
|---|---|---|
| `Espacio` | Reproducir / pausar | No: en español también se dice «espacio» |
| `[` y `]` | Marcar principio y final | No: son símbolos |
| `Ctrl+N` | Nueva línea | **No hace falta**: «Nueva» y «New» empiezan por N |
| `Supr` | Borrar la línea | No: es una tecla física, y el lector la dice en su idioma |

O sea que **lo que ya está no hay que tocarlo**, y el `Ctrl+N` que eligió el original acierta
en los dos idiomas por casualidad afortunada.

## La trampa que sí existe, y cómo la esquiva lo que ya hicimos

Las bibliotecas de interfaz **no** traducen sus atajos: en GTK y en WinUI, `Ctrl+A` dentro de
una caja de texto selecciona todo, en español y en inglés. Si la aplicación tomara `Ctrl+A`
para «Abrir» a nivel de ventana, al escribir un subtítulo abriría un diálogo de ficheros en
vez de seleccionar.

Pero eso no pasa aquí, y no por suerte: **los atajos cuelgan del contenedor de la lista**, no
de la ventana —en GTK con ámbito `Managed` y en Windows del `Border` que envuelve la lista—,
precisamente para que no disparen mientras se escribe. Esa decisión, que se tomó por otro
motivo, es la que hace que los atajos puedan depender del idioma sin pisar los de la caja de
texto:

- Fuera de la caja de texto, `Ctrl+A` (español) abre un medio.
- Dentro de la caja de texto, `Ctrl+A` sigue seleccionando todo.

## Lo que hay que hacer

Los atajos nuevos que dependen del idioma —y solo esos— se eligen según el idioma de la
interfaz:

| Acción | Inglés | Español | ¿Por qué |
|---|---|---|---|
| Abrir un medio | `Ctrl+O` | `Ctrl+A` | La inicial de Open / Abrir |
| Exportar | `Ctrl+S` | `Ctrl+G` | Save / Guardar |
| Ir a la lista | `Ctrl+Alt+L` | `Ctrl+Alt+L` | «Lista» y «List» empiezan por L: no depende |
| Ir al texto de la línea | `F2` | `F2` | Tecla de función: no depende |

El reparto tiene que vivir en **`ultra-ui-model`**, como todo lo que se decide sin widgets,
con esta forma —que no depende de GTK ni de Windows y por tanto se prueba una vez—:

```rust
pub enum Action { Open, Export, FocusList, FocusText }

pub struct Chord { pub key: char, pub control: bool, pub alt: bool }

pub fn chord(language: Language, action: Action) -> Chord
```

Cada interfaz traduce ese `Chord` a su tipo de tecla, y una prueba comprueba lo que importa:
que en español «abrir» es `Ctrl+A` y en inglés `Ctrl+O`, y que **ningún atajo nuevo choca con
otro del mismo idioma**.

## Y el botón de idioma, de momento, se queda

Sin él no hay forma de corregir la detección del sistema cuando acierta mal, que es
exactamente lo que pasó en esta máquina: Windows dice `es-MX`, el sistema dice `es-CO` y la
aplicación tuvo que elegir. Es una decisión aparte y no se toca aquí.

---

## El reparto, en serio: qué se centraliza y qué se comprobó

Se propuso centralizar los atajos en un «keymap» con `accesskit`, `key-names`, `handy-keys`,
`global-hotkey` y varios frameworks. Comprobado pieza por pieza, esto es lo que hay:

| Pieza | ¿Existe? | ¿Nos sirve? |
|---|---|---|
| [`key-names`](https://docs.rs/key-names) | Sí | **No para esto.** Traduce códigos de tecla según la **disposición del teclado** (y en macOS tiene una tabla fija QWERTY). Nuestro problema es otro: que el lector diga *el atajo*, no qué carácter produce esa tecla. |
| [`handy-keys`](https://crates.io/crates/handy-keys) · [`global-hotkey`](https://crates.io/crates/global-hotkey) | Sí | **No hacen falta.** Son para atajos **globales**, con la aplicación sin el foco. Aquí todo ocurre con la ventana delante, y en Linux `global-hotkey` se limita a X11. |
| `zsui` | Sí, pero muy nuevo | **No.** Traería otro motor de interfaz y otro árbol de accesibilidad, y nuestra decisión —documentada y con motivo— es usar **controles nativos** (WinUI 3 y GTK4) para que NVDA y JAWS los lean sin plugins. |
| `toddy-iced`, `forma-winit` | **No se encuentran** | No se puede adoptar lo que no se puede citar. |
| `accesskit` | Sí | **No en nuestra pila.** En Windows, lo que NVDA lee de WinUI 3 es **UI Automation**, nativo; AccessKit es lo que usa **GTK en Windows** —y la compilación de MSYS2 lo trae desactivado, ya documentado—. En Linux, GTK habla AT-SPI por su cuenta. Adoptarlo sería reescribir las dos interfaces para empeorar lo que ya funciona. |

O sea: la centralización es buena idea y ya está empezada, pero **sin cambiar de motor de
interfaz**.

### El keymap que sí queremos

Una acción tiene: identificador, **descripción localizable** (en Fluent, como todo el texto),
**atajo por plataforma** (hoy `Ctrl` en las dos; el día que haya macOS, `Cmd`), **atajo por
idioma** y **ámbito**. Eso ya vive en `ultra_ui_model::shortcuts`, y lo que falta es:

1. **El ámbito**: los atajos que ya funcionan cuelgan del contenedor de la lista, para no
   disparar mientras se escribe. El keymap tiene que declararlo, no darlo por supuesto.
2. **La descripción** de cada acción, que es lo que se lee en la ayuda y en el diálogo de
   atajos si algún día lo hay.

### Y que el lector lo anuncie, que es lo que de verdad importa

Un atajo que nadie anuncia no existe para quien no ve la pantalla. Comprobado en nuestra
pila:

- **En GTK**: la propiedad correcta existe —`gtk::accessible::Property::KeyShortcuts`— y
  **no la usamos en ninguna parte** (0 usos). Se puede poner y, además, **la auditoría la
  vería**: el volcado de `-AuditarFoco` imprime las propiedades de cada control, así que se
  comprueba sin oídos.
- **En Windows**: la propiedad equivalente es `AutomationProperties.AcceleratorKey` y **la
  revisión de Reactor que usamos no la expone** (no hay `accelerator_key` en su superficie).
  Hoy lo que hacemos es escribir el atajo dentro del nombre accesible —«Nueva línea
  (Ctrl+N)»—, que funciona porque el lector lee el nombre, pero es un apaño: lo correcto es
  la propiedad, y para eso hace falta o una revisión de Reactor que la exponga, o el enganche
  nativo que Reactor ofrece para propiedades que no cubre.

Y una corrección al plan que se propuso: **derivar la letra del atajo de la primera letra de
la etiqueta traducida** es tentador —es lo que hace Windows— pero automático choca: dos
acciones pueden empezar por la misma letra, y el fallo es mudo. Por eso se **declara** por
idioma, y la prueba que ya existe impide que dos acciones del mismo idioma compartan tecla.
