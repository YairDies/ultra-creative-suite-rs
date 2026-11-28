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
