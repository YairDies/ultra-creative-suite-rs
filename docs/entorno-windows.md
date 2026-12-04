# El entorno de Visual Studio en Windows

## Para qué hace falta, y para qué no

**No hace falta para compilar este proyecto tal como está.** Todo el árbol es Rust puro, y
`cargo build` funciona en un PowerShell normal sin preparar nada. Eso es deliberado: mira el
comentario de `crates/ultra-ai/Cargo.toml` sobre por qué se eligió `native-tls` y no
`rustls`.

Hace falta **en cuanto entra una dependencia que compile C o C++**: `ring` (el proveedor
criptográfico de `rustls`), `whisper.cpp`, `xz2`, o cualquier `-sys` que se construya con
CMake. Ahí es donde se tropieza.

## El tropiezo, tal como pasó

Compilando `ring` desde un PowerShell normal salió esto:

```
cl : Línea de comandos error D8050 : no se puede ejecutar 'c1.dll':
     no se pudo insertar la línea de comandos en los registros del depurador
```

Y compilando `whisper-rs-sys` (que usa CMake y MSBuild):

```
Failed to run MSBuild command: ...MSBuild.exe to get the value of VCTargetsPath
MSBUILD : error MSB1025: Error interno al ejecutar MSBuild.
System.UnauthorizedAccessException
```

Los dos errores **no dicen lo que pasa**: el primero habla de un depurador y el segundo de
permisos, y ninguno menciona que falte el entorno de Visual Studio. Se pierde un rato largo
buscando en el sitio equivocado —en el código, en los permisos del sandbox, en la versión del
compilador— cuando el problema es que **la ventana de comandos no está preparada**.

## La causa, y la comprobación que la demuestra

`link.exe` no está en el `PATH` de un PowerShell normal. `cl.exe` sí puede estar, y eso
engaña: compila un fichero pequeño sin problema, pero los proyectos grandes —como los de
`ring`— fallan porque el entorno no está completo.

Lo definitivo es comprobar el enlazador **dentro** del entorno:

```powershell
$vc = 'C:\Program Files\Microsoft Visual Studio\18\Professional\VC\Auxiliary\Build\vcvars64.bat'
cmd /c "call `"$vc`" >nul 2>&1 && where link.exe"
```

Debe responder la ruta de `link.exe` dentro del Visual Studio. Si no responde nada, el
problema es el que se cuenta abajo. Con esto se comprueba además que `cl.exe` contesta:

```powershell
cmd /c "call `"$vc`" >nul 2>&1 && cl 2>&1 | findstr /i version"
# Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37029 for x64
```

## Cómo se compila con C cuando hace falta

Con el entorno cargado, en la misma sesión:

```powershell
cmd /c "call `"C:\Program Files\Microsoft Visual Studio\18\Professional\VC\Auxiliary\Build\vcvars64.bat`" && cargo build"
```

O abriendo una **Developer Command Prompt for VS** desde el menú Inicio y ejecutando `cargo
build` ahí. Comprobado en este equipo: `ring` compila así, y no compila sin ello.

## Si `vcvars64.bat` no existe

Se instala la carga de trabajo **«Desktop development with C++»** (Desarrollo de escritorio con
C++) desde el Instalador de Visual Studio. Esa carga trae el compilador, el enlazador y las
bibliotecas. Hace falta además el **Windows SDK**, que el propio instalador ofrece como
componente y viene marcado por defecto con esa carga.

Después de instalar, **cierra y vuelve a abrir la terminal**: las variables de entorno de una
sesión no se actualizan solas, y `vcvars64.bat` no aparece hasta que exista el fichero.

La ruta cambia según la edición (Community, Professional, Enterprise) y la versión; basta con
buscarla:

```powershell
Get-ChildItem 'C:\Program Files\Microsoft Visual Studio' -Recurse -Filter vcvars64.bat |
    Select-Object -First 3 -ExpandProperty FullName
```

## Lo que esto implica para la integración continua

Los ejecutores de GitHub para Windows **ya traen** Visual Studio, así que no hay que hacer nada
especial mientras no entren dependencias con C. Si algún día entran, habrá que añadir además
`libclang` al de Linux para los `-sys` que usan `bindgen`, y eso es un paso más que hoy no
existe. Es una de las razones por las que la descarga de herramientas se hace con Rust puro.

## Las flechas en WinUI: navegación direccional, no manejadores de tecla

**Medido el 4 de diciembre de 2026**, al intentar que las filas de «Proveedores configurados» y
«Cadenas de proveedores» se recorrieran con las flechas. Lo que sigue ahorra una tarde a quien lo
reintente, porque el camino natural **no funciona y no dice por qué**.

### Lo que pasa

Dentro de un `StackPanel`, **WinUI consume las flechas para su navegación direccional *antes* del
enrutado de eventos**. Un `Border` con `on_preview_key_down` no las ve nunca, ni en la fila ni en
un ancestro que envuelva la ventana.

Se probaron las cuatro puertas, con UI Automation sobre el binario en marcha:

| Puerta | ¿Recibe las flechas? |
|---|---|
| `on_preview_key_down` en el `Border` de la ventana | **no** |
| `on_preview_key_down` en el `Border` de cada fila | **no** |
| `on_key_up` en el `Border` de la ventana | **no** |
| `key_accelerators` con `AcceleratorKey::Up`/`Down` | **no** |

**El contraste que lo demuestra**, en la misma sesión y el mismo borde: la letra `A` (código 65) y
el Tabulador (9) **sí** llegan al manejador; las flechas (38, 40, 36 y 35) no llegan por ninguna
vía.

### No es cosa de la revisión de Reactor

`XYFocusUp`, `XYFocusDown` y `XYFocusKeyboardNavigation` —la propiedad que en WinUI gobierna esto—
**solo existen en `native/bindings.rs`**, la capa privada del toolkit. La superficie pública de
`Border` tiene 36 métodos y **ninguno** es de navegación direccional. Y `declaration.rs` de la rama
`master` de windows-rs tampoco los menciona: **subir la revisión no lo arreglaría.**

Tampoco existe `AcceleratorKey::Home` ni `End`: su lista salta de las flechas al espacio.

### Lo que sí funciona

**Un control de lista nativo.** Las filas pasan a un `ListView` con `DataItem`, y el control
gestiona las flechas, `Inicio` y `Fin` por su cuenta. Dos detalles medidos que hay que respetar:

* **`SelectionMode` tiene que ser `Single`, no `None`.** En WinUI un `ListView` mueve la
  *selección* con las flechas; con `None` no hay selección que mover y el foco se queda clavado en
  el primer elemento. Se probó con las dos.
* **El nombre accesible del elemento sale vacío** en esta revisión: el `DataTemplate` enlaza el
  texto a un `TextBlock` que no llega al árbol, así que el lector diría «elemento 2». El anuncio va
  por **la región viva**, desde `on_selection_changed`, con la etiqueta compuesta donde se conocen
  los datos. El índice de cada lista empieza en cero: componer la etiqueta después, leyendo el
  estado, hace que la segunda lista anuncie el total de todas.

Y **`Tab` no se toca**: sigue siendo el mecanismo para entrar en los botones de dentro de una fila,
que es lo que el usuario espera. Las flechas recorren las filas; el tabulador entra en sus botones.

Está implementado en `apps/ultra-ai-settings/src/win_ui.rs` (las dos listas de la página del
servicio) y documentado en `docs/ultra-ai-settings-ui.md`.

### El nombre accesible va en la raíz del ítem, y la lista es un `ListBox`

**Medido el 4 de diciembre de 2026**, al probarlo el usuario con NVDA. El lector decía «Elemento de
lista 1 de 3» y nunca el nombre del proveedor. Eran **dos** fallos distintos:

**1. El nombre no llegaba al elemento de lista.** `ListView::items` exige `DataItem`, y `DataItem` **no tiene
`automation_name`: el nombre puesto en él —y el del `StackPanel` de dentro— no llega al nodo, que sale
con `ListItem Name=[]`. La regla de Microsoft es que el nombre va en **la raíz de lo que se
renderiza como ítem**; pero como `ListView` obliga a `DataItem`, la lista pasa a `ListBox::items`,
que acepta `Vec<View>`, y ahí el `Border` con `automation_name` **sí** llega. Se probó antes, en el
mismo binario, ponerlo en el contenido del `DataItem`: el nombre siguió saliendo vacío. **La puerta
es el tipo de ítem**, no dónde se ponga el nombre.

Detalle que cuesta un rato: `ListBoxItem` **no** implementa `IntoViews`, así que no sirve como
elemento; el que sirve es `Border`. Y `ListView::items` tiene un `compile_fail` que documenta que
tampoco acepta vistas.

**2. La región viva anunciaba la etiqueta fija.** El volcado lo dejaba claro:

```
Name = [Estado de la configuración]     Text = [Groq (1 de 3)]
```

NVDA anuncia **el nombre**, no el texto, así que el usuario oía «Estado de la configuración». Se le
pone el mensaje como nombre. Quitarlo del todo —lo primero que se intentó— **tampoco vale**: medido,
el `TextBlock` desaparece del árbol y con él la región viva, porque una región viva necesita nombre
para publicarse.

Verificado con UI Automation sobre el binario en marcha y confirmado con NVDA:

```
Groq (1 de 3) · Mistral (2 de 3) · Whisper en este equipo (3 de 3)
groq en speech-to-text+word · whisper-local en speech-to-text+word · mistral ...
mistral en text-generation · groq en text-generation
```

Y **`Tab` sigue igual**: entra en los botones de dentro de la fila, que es lo que el usuario espera.
