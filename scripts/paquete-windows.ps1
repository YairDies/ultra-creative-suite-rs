# Arma el paquete portable de Windows.
#
# ## Por qué un ZIP y no un MSIX
#
# Un MSIX es la forma «oficial» de distribuir en Windows, y no se ha descartado: está
# explicado en `docs/empaquetado.md` lo que le falta. Resumiendo: necesita el SDK de
# Windows -unos dos gigas- para `makeappx`, y **firmarse con un certificado** que hay
# que obtener aparte. Sin firma, Windows no deja instalarlo sin intervención manual,
# así que tampoco se puede verificar.
#
# Esto sí se puede construir y verificar aquí, y deja la aplicación usable: un
# directorio con el ejecutable y su FFmpeg al lado, que es justo donde la aplicación
# lo busca.
#
# Uso:
#   pwsh -File scripts/paquete-windows.ps1
#
# Deja el resultado en `dist/`.

$ErrorActionPreference = 'Stop'

$raiz = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $raiz 'dist'
$carpeta = Join-Path $dist 'ultra-captions-windows-x64'

# Misma compilación de FFmpeg que usa el CI, y por el mismo motivo: es la que publica
# sumas comprobables. Aquí **no** se fija la etiqueta con fecha porque el script es
# para uso local; el paquete que se publica es el de Linux, que sí la lleva fija.
$ffmpegUrl = 'https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-lgpl-shared.zip'

Write-Host 'Compilando en modo publicación...' -ForegroundColor Cyan
Push-Location $raiz
try {
    cargo build --release --package ultra-captions --locked
}
finally {
    Pop-Location
}

if (Test-Path $carpeta) { Remove-Item $carpeta -Recurse -Force }
New-Item -ItemType Directory -Force -Path $carpeta | Out-Null

Write-Host 'Copiando el ejecutable...' -ForegroundColor Cyan
Copy-Item (Join-Path $raiz 'target/release/ultra-captions.exe') $carpeta

# Los ficheros que acompañan a cualquier distribución.
foreach ($nombre in @('README.md', 'NOTICE', 'LICENSE')) {
    $origen = Join-Path $raiz $nombre
    if (Test-Path $origen) { Copy-Item $origen $carpeta }
}

Write-Host 'Descargando FFmpeg...' -ForegroundColor Cyan
$zip = Join-Path $env:TEMP 'ffmpeg-win64.zip'
if (-not (Test-Path $zip)) {
    Invoke-WebRequest -Uri $ffmpegUrl -OutFile $zip -MaximumRedirection 10
}

$extraido = Join-Path $env:TEMP 'ffmpeg-win64'
if (Test-Path $extraido) { Remove-Item $extraido -Recurse -Force }
Expand-Archive -Path $zip -DestinationPath $extraido -Force

# Solo los programas y las bibliotecas que necesitan. Se copia el directorio `bin`
# entero porque la compilación es «shared»: los `.exe` no funcionan sin sus `.dll`.
$bin = Get-ChildItem $extraido -Recurse -Directory -Filter 'bin' | Select-Object -First 1
if (-not $bin) { throw 'No se encontró el directorio bin dentro del paquete de FFmpeg.' }
Copy-Item (Join-Path $bin.FullName '*') $carpeta -Recurse

$tamano = [math]::Round((Get-ChildItem $carpeta -Recurse -File | Measure-Object -Property Length -Sum).Sum / 1MB, 1)
Write-Host "Contenido: $tamano MB" -ForegroundColor Cyan

$zipSalida = Join-Path $dist 'ultra-captions-windows-x64.zip'
if (Test-Path $zipSalida) { Remove-Item $zipSalida -Force }
Compress-Archive -Path $carpeta -DestinationPath $zipSalida

$tamanoZip = [math]::Round((Get-Item $zipSalida).Length / 1MB, 1)
Write-Host "Listo: $zipSalida ($tamanoZip MB)" -ForegroundColor Green