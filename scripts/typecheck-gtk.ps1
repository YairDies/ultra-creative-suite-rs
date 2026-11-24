# Comprueba el código de la interfaz de Linux desde Windows.
#
# Por qué existe: `crates/ultra-ui-gtk` se compila solo en Linux, porque GTK no
# está en Windows... salvo que se instale. Y se puede: con MSYS2 y el paquete
# `mingw-w64-ucrt-x86_64-gtk4`, que además trae un GTK más nuevo que el del CI.
#
# Con eso, comprobar el código pasa de un ciclo de integración continua de minutos
# a algo más de un minuto aquí mismo.
#
# Cómo funciona: el crate se compila vacío fuera de Linux por dos motivos —una
# puerta `#![cfg(target_os = "linux")]` y unas dependencias declaradas solo para
# Linux—. Este guion los abre temporalmente, comprueba y **deja los ficheros como
# estaban**, pase lo que pase.
#
# Uso:
#   pwsh -File scripts/typecheck-gtk.ps1
#
# Requisitos (una sola vez):
#   1. MSYS2, con `pacman -S mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf`
#   2. `rustup target add x86_64-pc-windows-gnu`
#
# Si falta algo, el guion lo dice en vez de fallar por dentro.

$ErrorActionPreference = 'Stop'

$raiz = Split-Path -Parent $PSScriptRoot
$manifiesto = Join-Path $raiz 'crates/ultra-ui-gtk/Cargo.toml'
$fuente = Join-Path $raiz 'crates/ultra-ui-gtk/src/lib.rs'
$respaldo = Join-Path $env:TEMP 'ultra-gtk-typecheck'

$msys = 'C:\msys64'
if (-not (Test-Path $msys)) {
    Write-Host 'No se encuentra MSYS2 en C:\msys64.' -ForegroundColor Red
    Write-Host 'Sin él no hay GTK en Windows, y sin GTK esto no se puede comprobar.'
    exit 2
}

if (-not (Test-Path (Join-Path $msys 'ucrt64/bin/pkg-config.exe'))) {
    Write-Host 'MSYS2 está, pero le falta GTK4.' -ForegroundColor Red
    Write-Host 'Instálalo con:  pacman -S mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf'
    exit 2
}

New-Item -ItemType Directory -Force -Path $respaldo | Out-Null
Copy-Item $manifiesto (Join-Path $respaldo 'Cargo.toml') -Force
Copy-Item $fuente (Join-Path $respaldo 'lib.rs') -Force

try {
    # Las dependencias de Linux pasan a ser de siempre, y se quita el `[dependencies]`
    # vacío que quedaría duplicado.
    $texto = Get-Content $manifiesto -Raw
    $texto = $texto -replace '(?m)^\[dependencies\]\r?\n\r?\n(?=\[lints\])', ''
    $texto = $texto -replace '\[target\.''cfg\(target_os = "linux"\)''\.dependencies\]', '[dependencies]'
    Set-Content $manifiesto $texto -NoNewline

    # Y se abre la puerta que deja el crate vacío fuera de Linux.
    $codigo = Get-Content $fuente -Raw
    $codigo = $codigo -replace '#!\[cfg\(target_os = "linux"\)\]', '// comprobación local'
    Set-Content $fuente $codigo -NoNewline

    $env:PKG_CONFIG_PATH = Join-Path $msys 'ucrt64/lib/pkgconfig'
    $env:PATH = "$(Join-Path $msys 'ucrt64/bin');$env:PATH"
    # pkg-config se niega a trabajar en compilación cruzada salvo que se le diga
    # que sí, y esto lo es: la biblioteca es de Windows y el objetivo también.
    $env:PKG_CONFIG_ALLOW_CROSS = '1'

    Push-Location $raiz
    try {
        cargo check --package ultra-ui-gtk --target x86_64-pc-windows-gnu
        $codigo = $LASTEXITCODE
    }
    finally {
        Pop-Location
    }
}
finally {
    Copy-Item (Join-Path $respaldo 'Cargo.toml') $manifiesto -Force
    Copy-Item (Join-Path $respaldo 'lib.rs') $fuente -Force
    Write-Host 'Ficheros restaurados.' -ForegroundColor DarkGray
}

exit $codigo