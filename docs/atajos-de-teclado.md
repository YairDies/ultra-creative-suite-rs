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
