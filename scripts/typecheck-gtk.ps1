# Comprueba el código de GTK desde Windows.
#
# Por qué existe: las interfaces de Linux se compilan solo en Linux, porque GTK no está
# en Windows... salvo que se instale. Y se puede: con MSYS2 y el paquete
# `mingw-w64-ucrt-x86_64-gtk4`, que además trae un GTK más nuevo que el del CI.
#
# Con eso, comprobar el código pasa de un ciclo de integración continua de minutos a algo
# más de un minuto aquí mismo. No es un lujo: escribir una ventana de GTK sin poder
# compilarla hasta el final es la forma más fiable de subir un rojo.
#
# Comprueba DOS crates:
#
#   ultra-ui-gtk          la ventana de subtítulos
#   ultra-ai-settings     la ventana de configuración del servicio de IA
#
# Cómo funciona: cada crate se compila vacío fuera de Linux por dos motivos —una puerta
# `cfg(target_os = "linux")` en el código y unas dependencias declaradas solo para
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

# Las comprobaciones que hace falta poder ejecutar sin esperar a la CI.
#
#  - Puerta: el texto que deja el crate vacío fuera de Linux y que hay que quitar.
#  - Modo: si el manifiesto tiene la sección de Linux descolgada (renombrar) o si sus
#    dependencias hay que moverlas a la sección normal, que ya existe (mover).
$objetivos = @(
    @{
        Paquete = 'ultra-ui-gtk'
        Manifiesto = 'crates/ultra-ui-gtk/Cargo.toml'
        Fuente = 'crates/ultra-ui-gtk/src/lib.rs'
        Puerta = '#![cfg(target_os = "linux")]'
        Modo = 'renombrar'
    },
    @{
        Paquete = 'ultra-ai-settings'
        Manifiesto = 'apps/ultra-ai-settings/Cargo.toml'
        Fuente = 'apps/ultra-ai-settings/src/lib.rs'
        Puerta = '#[cfg(target_os = "linux")]'
        Modo = 'mover'
    }
)

New-Item -ItemType Directory -Force -Path $respaldo | Out-Null

$env:PKG_CONFIG_PATH = Join-Path $msys 'ucrt64/lib/pkgconfig'
$env:PATH = "$(Join-Path $msys 'ucrt64/bin');$env:PATH"
# pkg-config se niega a trabajar en compilación cruzada salvo que se le diga que sí, y
# esto lo es: la biblioteca es de Windows y el objetivo también.
$env:PKG_CONFIG_ALLOW_CROSS = '1'

$codigo = 0
try {
    foreach ($objetivo in $objetivos) {
        $manifiesto = Join-Path $raiz $objetivo.Manifiesto
        $fuente = Join-Path $raiz $objetivo.Fuente
        $copiaManifiesto = Join-Path $respaldo "$($objetivo.Paquete)-Cargo.toml"
        $copiaFuente = Join-Path $respaldo "$($objetivo.Paquete)-lib.rs"

        Copy-Item $manifiesto $copiaManifiesto -Force
        Copy-Item $fuente $copiaFuente -Force

        try {
            $texto = Get-Content $manifiesto -Raw

            if ($objetivo.Modo -eq 'renombrar') {
                # La sección de Linux pasa a ser la de siempre, y se quita la vacía que
                # quedaría duplicada.
                $texto = $texto -replace '(?m)^\[dependencies\]\r?\n\r?\n(?=\[lints\])', ''
                $texto = $texto -replace '\[target\.''cfg\(target_os = "linux"\)''\.dependencies\]', '[dependencies]'
            } else {
                # Aquí la sección normal ya existe y tiene contenido, así que las
                # dependencias de Linux se **mueven** a ella y la sección se borra.
                $patron = '(?ms)\[target\.''cfg\(target_os = "linux"\)''\.dependencies\]\r?\n(.*?)(?=\r?\n\[|\z)'
                $bloque = [regex]::Match($texto, $patron)
                if (-not $bloque.Success) {
                    throw "no se encontró la sección de Linux en $($objetivo.Manifiesto)"
                }
                $lineas = $bloque.Groups[1].Value.TrimEnd()
                $texto = $texto.Remove($bloque.Index, $bloque.Length)
                $texto = $texto -replace '(?m)^\[dependencies\]\r?$', "[dependencies]`r`n$lineas"
            }

            Set-Content $manifiesto $texto -NoNewline

            # Y se abre la puerta que deja el crate vacío fuera de Linux.
            $codigoFuente = Get-Content $fuente -Raw
            $codigoFuente = $codigoFuente.Replace($objetivo.Puerta, '')
            Set-Content $fuente $codigoFuente -NoNewline

            Write-Host "Comprobando $($objetivo.Paquete)..." -ForegroundColor Cyan
            Push-Location $raiz
            try {
                # `clippy` y no `check`, y **con los avisos como errores**, que es lo que hace la CI.
#
# Con `check` a secas se coló un `clippy::type_complexity` que solo ve el clippy de Linux: el
# crate de GTK no se compila en Windows, así que el gate de aquí es la única red que lo caza
# antes de empujar. Un gate que comprueba menos que la CI no es un gate.
cargo clippy --package $objetivo.Paquete --target x86_64-pc-windows-gnu --all-targets -- -D warnings
                if ($LASTEXITCODE -ne 0) { $codigo = $LASTEXITCODE }
            }
            finally {
                Pop-Location
            }
        }
        finally {
            Copy-Item $copiaManifiesto $manifiesto -Force
            Copy-Item $copiaFuente $fuente -Force
        }
    }
}
finally {
    Write-Host 'Ficheros restaurados.' -ForegroundColor DarkGray
}

exit $codigo
