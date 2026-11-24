# Ejecuta la interfaz de **Linux** (GTK) desde Windows, para probarla de verdad.
#
# ## Por qué existe
#
# `crates/ultra-ui-gtk` no se puede compilar en Windows... salvo que se instale GTK
# para Windows, que es lo que hace `scripts/typecheck-gtk.ps1` para comprobarlo. Este
# guion va un paso más: **la ejecuta**.
#
# No sustituye a probarla en Linux. La integración con el escritorio —AT-SPI, los
# diálogos por el portal, PipeWire— es distinta. Lo que sí comprueba es que la capa de
# widgets arranca de verdad: que la ventana se crea, que los controles se montan y que
# no hay errores en tiempo de ejecución, que es justo lo que compilar no demuestra.
#
# ## La accesibilidad de GTK en Windows
#
# Aquí se dijo primero que «no existe», porque la ventana no salía en el árbol de
# Automatización de la interfaz (UIA) y GTK se quejaba de un backend «win32» que no
# reconoce. Mirando GTK por dentro (`GTK_A11Y=help`) la razón es otra y más concreta:
#
#   accesskit - Disabled during GTK build      <- es el que habla UIA en Windows
#   atspi     - Not available on this platform
#   test      - Use the test accessibility backend
#
# Es decir: la compilación de MSYS2 trae AccessKit **desactivado**, así que no hay
# nadie que publique el árbol y UIA no ve nada. No es un fallo de esta interfaz.
#
# Lo que sí se puede hacer desde Windows es pedirle a GTK que **cuente** lo que va
# haciendo (`-AuditarFoco`): con `GTK_A11Y=test` y `GTK_DEBUG=accessibility`, el
# backend de prueba escribe en la salida estándar cada cambio de estado accesible, con
# el papel y las propiedades, incluido el nombre. Como los contextos accesibles se
# crean **a petición** —al arrancar solo los tienen la ventana y el widget con el
# foco—, la auditoría pulsa el tabulador: así salen, de paso, el orden de tabulación
# real y el nombre de cada parada.
#
# La clave está en `gtk/gtktestatcontext.c`: `gtk_test_accessible_*` solo funciona
# dentro del proceso que tiene los widgets, y lo que se imprime es el aviso de
# `gtk_test_at_context_state_change`. No hay fichero de volcado ni forma de leerlo
# desde fuera; la única vía externa es esta salida.
#
# Se escribió después de comprobarlo a mano, paso por paso.
#
# Uso:
#   pwsh -File scripts/probar-gtk-en-windows.ps1
#
# Requisitos: los mismos que `typecheck-gtk.ps1`, más el objetivo GNU de Rust.

param(
    # No espera a que pulses una tecla: arranca, comprueba que la ventana está y
    # cierra. Sirve para encadenarlo o para probar el propio guion.
    [switch]$SinEspera,
    # Un fichero de medios que abrir al arrancar, para ver la interfaz con contenido.
    [string]$Medio = '',
    # Guarda una captura de la ventana en esa ruta.
    [string]$Captura = '',
    # Vuelca lo que GTK cuenta de su árbol accesible y lo recorre con el tabulador.
    # Ver «La accesibilidad de GTK en Windows», en la cabecera.
    [switch]$AuditarFoco,
    # Cuántas veces pulsar el tabulador al auditar.
    [int]$Tabuladores = 24
)

$ErrorActionPreference = 'Stop'

# Captura una ventana **aunque esté tapada por otras**.
#
# `CopyFromScreen` copia lo que se ve en esas coordenadas, así que si otra ventana
# está encima se captura la otra —que es exactamente lo que pasó la primera vez—.
# `PrintWindow` con `PW_RENDERFULLCONTENT` pide a la ventana que se dibuje a sí misma
# en un contexto aparte, y funciona incluso tapada.
function Capturar-Ventana($handle, $ruta) {
    Add-Type -AssemblyName System.Drawing
    if (-not ('CapturaWin32' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class CapturaWin32 {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
}
'@
    }

    $r = New-Object CapturaWin32+RECT
    [void][CapturaWin32]::GetWindowRect($handle, [ref]$r)
    $ancho = $r.Right - $r.Left
    $alto = $r.Bottom - $r.Top
    if ($ancho -le 0 -or $alto -le 0) { return $false }

    $bmp = New-Object System.Drawing.Bitmap($ancho, $alto)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $dc = $g.GetHdc()
    # El 2 es `PW_RENDERFULLCONTENT`.
    $ok = [CapturaWin32]::PrintWindow($handle, $dc, 2)
    $g.ReleaseHdc($dc)
    $g.Dispose()
    $bmp.Save($ruta, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    return $ok
}

# Manda el tabulador **a la ventana**, sin tocar el foco del escritorio.
#
# Lo primero fue `SendKeys` con `AppActivate`, y funciona mientras la consola esté
# delante: Windows no deja quitar el primer plano a quien no lo tiene, esa llamada falla
# en silencio y el tabulador se va a otra ventana. Pasó, y produjo una tabla con dos
# filas diciendo «todas las paradas tienen nombre accesible»: un falso verde.
#
# Con `PostMessage` el primer plano deja de importar: GTK lleva su propio foco dentro de
# la ventana y procesa `WM_KEYDOWN` aunque no esté activa. Se comprobó que llega al mismo
# sitio que `SendKeys` cuando sí había foco: 24 bloques con papel, con las mismas
# paradas.
function Enviar-Tabuladores($handle, $cuantas) {
    if (-not ('TeclasWin32' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class TeclasWin32 {
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
}
'@
    }

    # WM_KEYDOWN = 0x100, WM_KEYUP = 0x101, VK_TAB = 0x09.
    for ($i = 1; $i -le $cuantas; $i++) {
        [void][TeclasWin32]::PostMessage($handle, 0x100, [IntPtr]0x09, [IntPtr]0)
        Start-Sleep -Milliseconds 120
        [void][TeclasWin32]::PostMessage($handle, 0x101, [IntPtr]0x09, [IntPtr]0)
        Start-Sleep -Milliseconds 380
    }
}

# Añade una parada a la lista, saltándose las que ya estaban.
#
# El backend avisa de **cambios**, no de elementos: al pasar por una fila imprime un
# bloque por cada cambio de estado (elegida, no elegida…), así que la misma parada sale
# varias veces, y no siempre seguidas. Se colapsa para que la tabla sea el recorrido y
# no el registro de cambios: lo que se audita es a qué controles se llega y con qué
# nombre, no cuántas veces cambió su estado.
function Anadir-Parada($lista, $papel, $nombre, $porRelacion) {
    foreach ($parada in $lista) {
        if ($parada.Papel -eq $papel -and $parada.Nombre -eq $nombre -and
            $parada.PorRelacion -eq $porRelacion) {
            return
        }
    }
    $lista.Add([pscustomobject]@{ Papel = $papel; Nombre = $nombre; PorRelacion = $porRelacion })
}

# Saca del volcado de GTK la lista de paradas, con su papel y su nombre accesible.
#
# Cada bloque empieza por «*** Accessible state changed for accessible "Tipo", with
# role "papel" (n):» y dentro lleva `properties = { label: ..., }` y, si el nombre sale
# del rótulo que el control tiene dentro, `relations = { labelledby: ... }`. Los bloques
# salen en el orden en que GTK crea cada contexto accesible, que al auditar es el orden
# en que el tabulador va llegando a cada control.
#
# Las dos formas de tener nombre cuentan: un botón creado con `set_label` no lleva la
# propiedad `label`, sino la relación con su rótulo, y lo que anuncia el lector es esa
# relación. Contarlas por separado fue lo que hizo falta para no dar por bueno un
# «sin nombre» que sí tenía nombre.
function Analizar-Volcado($ruta) {
    $paradas = New-Object System.Collections.Generic.List[object]
    $papel = $null
    $nombre = ''
    $porRelacion = $false

    foreach ($linea in Get-Content $ruta) {
        if ($linea -match 'with role “(?<papel>[^”]+)”') {
            if ($papel) { Anadir-Parada $paradas $papel $nombre $porRelacion }
            $papel = $Matches['papel']
            $nombre = ''
            $porRelacion = $false
            continue
        }
        if ($linea -match '^\s+label: (?<nombre>.*),$') {
            $nombre = $Matches['nombre']
        } elseif ($linea -match 'labelledby') {
            $porRelacion = $true
        }
    }
    if ($papel) { Anadir-Parada $paradas $papel $nombre $porRelacion }

    return $paradas
}

$raiz = Split-Path -Parent $PSScriptRoot
$msys = 'C:\msys64'
if (-not (Test-Path (Join-Path $msys 'ucrt64/bin/libgtk-4-1.dll'))) {
    Write-Host 'No hay GTK4 para Windows en MSYS2.' -ForegroundColor Red
    Write-Host 'Instálalo con:  pacman -S mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf'
    exit 2
}

# Los tres ficheros que hay que abrir temporalmente, y por qué:
#   1. `ultra-ui-gtk/Cargo.toml`: sus dependencias están declaradas solo para Linux.
#   2. `ultra-ui-gtk/src/lib.rs`: empieza con `#![cfg(target_os = "linux")]`.
#   3. `ultra-captions/Cargo.toml` y `main.rs`: la aplicación elige la interfaz con
#      `#[cfg(windows)]`, así que sin esto ejecutaría la de Windows —que es lo que
#      pasó la primera vez que lo intenté, y me llevó a creer que ya la había
#      ejecutado—.
$ficheros = @(
    'crates/ultra-ui-gtk/Cargo.toml',
    'crates/ultra-ui-gtk/src/lib.rs',
    'apps/ultra-captions/Cargo.toml',
    'apps/ultra-captions/src/main.rs'
)

$respaldo = Join-Path $env:TEMP 'ultra-gtk-run'
New-Item -ItemType Directory -Force -Path $respaldo | Out-Null

# El nombre del respaldo se saca de la **ruta entera**, no del nombre del fichero:
# hay dos `Cargo.toml` en la lista, y con el nombre a secas el segundo pisaba al
# primero y la restauración devolvía el fichero equivocado. Pasó, y así se arregló.
function Respaldo($ruta) {
    Join-Path $respaldo ($ruta.Replace('/', '_').Replace('\', '_'))
}

foreach ($f in $ficheros) {
    Copy-Item (Join-Path $raiz $f) (Respaldo $f) -Force
}

function Sustituir($ruta, $buscar, $poner) {
    $texto = Get-Content $ruta -Raw
    if (-not $texto.Contains($buscar)) { throw "No se encontró en $ruta : $buscar" }
    Set-Content $ruta $texto.Replace($buscar, $poner) -NoNewline
}

try {
    Write-Host 'Abriendo las puertas que dejan el crate vacío fuera de Linux...' -ForegroundColor Cyan
    # Primero se quita la sección `[dependencies]` **vacía** que ya tiene el
    # manifiesto: al renombrar la de Linux queda otra igual y cargo se niega a leerlo
    # («failed to load manifest»). El guion de comprobación ya lo hacía; este no, y
    # ese fue el fallo.
    $manifiestoGtk = Join-Path $raiz 'crates/ultra-ui-gtk/Cargo.toml'
    $t = Get-Content $manifiestoGtk -Raw
    $t = $t -replace '(?m)^\[dependencies\]\r?\n\r?\n(?=\[lints\])', ''
    Set-Content $manifiestoGtk $t -NoNewline

    Sustituir $manifiestoGtk `
        '[target.''cfg(target_os = "linux")''.dependencies]' '[dependencies]'
    Sustituir (Join-Path $raiz 'crates/ultra-ui-gtk/src/lib.rs') `
        '#![cfg(target_os = "linux")]' '// ejecución de prueba en Windows'

    Write-Host 'Haciendo que la aplicación use la interfaz de GTK...' -ForegroundColor Cyan
    Sustituir (Join-Path $raiz 'apps/ultra-captions/src/main.rs') `
        'ultra_ui_win::run(open_path.clone())' 'ultra_ui_gtk::run(open_path.clone())'
    # Y que dependa de ella en Windows, no solo en Linux.
    $manifiestoApp = Join-Path $raiz 'apps/ultra-captions/Cargo.toml'
    $t = Get-Content $manifiestoApp -Raw
    Set-Content $manifiestoApp ($t.Replace(
        '[dependencies]', "[dependencies]`nultra-ui-gtk = { workspace = true }")) -NoNewline

    $env:PKG_CONFIG_PATH = Join-Path $msys 'ucrt64/lib/pkgconfig'
    $env:PKG_CONFIG_ALLOW_CROSS = '1'
    $env:PATH = "$(Join-Path $msys 'ucrt64/bin');$env:PATH"
    $env:GDK_BACKEND = 'win32'

    Push-Location $raiz
    try {
        Write-Host 'Compilando...' -ForegroundColor Cyan
        cargo build --package ultra-captions --target x86_64-pc-windows-gnu
        if ($LASTEXITCODE -ne 0) { throw 'No compiló.' }

        $exe = Join-Path $raiz 'target/x86_64-pc-windows-gnu/debug/ultra-captions.exe'
        $exe = Join-Path $raiz 'target/x86_64-pc-windows-gnu/debug/ultra-captions.exe'
        Write-Host 'Ejecutando la interfaz de GTK...' -ForegroundColor Cyan
        $errGtk = Join-Path $env:TEMP 'gtk-run-err.txt'
        $parametros = @{
            PassThru              = $true
            RedirectStandardError = $errGtk
        }
        if ($AuditarFoco) {
            # GTK no deja el volcado en ningún fichero: lo imprime, así que hay que
            # recoger la salida estándar (no la de error: se comprobó).
            $env:GTK_A11Y = 'test'
            $env:GTK_DEBUG = 'accessibility'
            $parametros.RedirectStandardOutput = (Join-Path $env:TEMP 'gtk-run-out.txt')
        }

        $proc = if ($Medio) {
            Start-Process -FilePath $exe -ArgumentList "`"$Medio`"" @parametros
        } else {
            Start-Process -FilePath $exe @parametros
        }
        # Se le da tiempo a montar la ventana y, si hay medio, a leerlo y decodificar
        # la cabecera: es lo que tarda un fichero real.
        Start-Sleep -Seconds 10

        if ($proc.HasExited) {
            Write-Host "Se cerró al arrancar (código $($proc.ExitCode))." -ForegroundColor Red
            Get-Content $errGtk | Select-Object -First 10
            exit 1
        }

        $ventana = Get-Process -Id $proc.Id
        Write-Host "  Ventana: '$($ventana.MainWindowTitle)'" -ForegroundColor Green

        if ($Captura) {
            $ventana.Refresh()
            if (Capturar-Ventana $ventana.MainWindowHandle $Captura) {
                Write-Host "  Captura guardada en $Captura" -ForegroundColor Green
            } else {
                Write-Host '  La ventana no se pudo capturar.' -ForegroundColor Yellow
            }
        }

        if ($AuditarFoco) {
            $ventana.Refresh()
            Write-Host "Recorriendo el tabulador ($Tabuladores paradas)..." -ForegroundColor Cyan
            Enviar-Tabuladores $ventana.MainWindowHandle $Tabuladores
            Start-Sleep -Milliseconds 900

            $volcado = Join-Path $env:TEMP 'gtk-run-out.txt'
            $paradas = @(Analizar-Volcado $volcado)
            $tabla = $paradas | Select-Object Papel, @{
                N = 'Nombre'
                E = {
                    if ($_.Nombre) { $_.Nombre }
                    elseif ($_.PorRelacion) { '(por su rótulo)' }
                    else { '(SIN NOMBRE)' }
                }
            }
            Write-Host ''
            Write-Host "  Paradas: $($paradas.Count)" -ForegroundColor Green
            ($tabla | Format-Table -AutoSize | Out-String).TrimEnd() | Write-Host

            # Un control al que se llega con el tabulador y no tiene nombre accesible es
            # un control que un lector anuncia como «botón» y nada más.
            $sinNombre = @($paradas | Where-Object {
                [string]::IsNullOrWhiteSpace($_.Nombre) -and -not $_.PorRelacion
            })
            if ($sinNombre.Count -gt 0) {
                Write-Host "  Sin nombre accesible: $($sinNombre.Count)" -ForegroundColor Red
                ($sinNombre | Format-Table -AutoSize | Out-String).TrimEnd() | Write-Host
            } else {
                Write-Host '  Todas las paradas tienen nombre accesible.' -ForegroundColor Green
            }

            # Dos paradas son la ventana y el primer control: no se ha recorrido nada, y
            # decir «todas tienen nombre» con eso sería un falso verde.
            if ($paradas.Count -lt 5) {
                Write-Host '  Aviso: se recorrieron muy pocas paradas. Revisa el volcado' -ForegroundColor Yellow
                Write-Host '  antes de fiarte de la tabla.' -ForegroundColor Yellow
            }
            Write-Host "  Volcado completo en $volcado" -ForegroundColor DarkGray
        }

        Write-Host '  La aplicación está en marcha.' -ForegroundColor Green
        Write-Host ''
        Write-Host 'Recuerda lo que esto NO prueba: la integración con Linux (AT-SPI,' -ForegroundColor Yellow
        Write-Host 'los diálogos por el portal, PipeWire), que es donde se comporta' -ForegroundColor Yellow
        Write-Host 'distinto. La accesibilidad sí se puede mirar aquí, con -AuditarFoco.' -ForegroundColor Yellow

        # Se deja abierta a propósito: lo útil es poder mirarla. Con `-SinEspera` se
        # cierra sola, que es como se prueba el propio guion.
        if ($SinEspera) {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        } else {
            Write-Host ''
            Write-Host 'Pulsa una tecla para cerrarla...' -ForegroundColor DarkGray
            [void]$Host.UI.RawUI.ReadKey('NoEcho,IncludeKeyDown')
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        }
        $codigo = 0
    }
    finally {
        Pop-Location
    }
}
finally {
    foreach ($f in $ficheros) {
        Copy-Item (Respaldo $f) (Join-Path $raiz $f) -Force
    }
    Write-Host 'Ficheros restaurados.' -ForegroundColor DarkGray
}

exit $codigo