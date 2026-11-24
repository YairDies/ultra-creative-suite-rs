# Ejecuta la interfaz de **Linux** (GTK) desde Windows, para probarla de verdad.
#
# ## Por qué existe
#
# `crates/ultra-ui-gtk` no se puede compilar en Windows... salvo que se instale GTK
# para Windows, que es lo que hace `scripts/typecheck-gtk.ps1` para comprobarlo. Este
# guion va un paso más: **la ejecuta**.
#
# No sustituye a probarla en Linux. La integración con el escritorio —AT-SPI, los
# diálogos por el portal, PipeWire— es distinta, y la accesibilidad de GTK en Windows
# **no existe** en esta compilación (lo dice ella misma: «Unrecognized accessibility
# backend win32»). Lo que sí comprueba es que la capa de widgets arranca de verdad:
# que la ventana se crea, que los controles se montan y que no hay errores en tiempo
# de ejecución, que es justo lo que compilar no demuestra.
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
    [string]$Captura = ''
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
        $proc = if ($Medio) {
            Start-Process -FilePath $exe -ArgumentList "`"$Medio`"" -PassThru `
                -RedirectStandardError (Join-Path $env:TEMP 'gtk-run-err.txt')
        } else {
            Start-Process -FilePath $exe -PassThru `
                -RedirectStandardError (Join-Path $env:TEMP 'gtk-run-err.txt')
        }
        # Se le da tiempo a montar la ventana y, si hay medio, a leerlo y decodificar
        # la cabecera: es lo que tarda un fichero real.
        Start-Sleep -Seconds 10

        if ($proc.HasExited) {
            Write-Host "Se cerró al arrancar (código $($proc.ExitCode))." -ForegroundColor Red
            Get-Content (Join-Path $env:TEMP 'gtk-run-err.txt') | Select-Object -First 10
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

        Write-Host '  La aplicación está en marcha.' -ForegroundColor Green
        Write-Host ''
        Write-Host 'Recuerda lo que esto NO prueba: la integración con Linux ni la' -ForegroundColor Yellow
        Write-Host 'accesibilidad, que en Windows no existe para GTK.' -ForegroundColor Yellow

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