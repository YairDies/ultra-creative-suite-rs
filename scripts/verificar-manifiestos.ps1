<#
.SYNOPSIS
    Comprueba que los ejecutables de Windows llevan el manifiesto con asInvoker.

.DESCRIPTION
    Sin manifiesto, un ejecutable de Windows es asInvoker de facto y casi todo parece ir bien:
    el fallo no se nota hasta que alguien ve la interfaz borrosa en una pantalla de alta
    densidad, o hasta que un antivirus se queja de un binario sin declarar. Por eso se
    comprueba en la integración continua y no de vez en cuando.

    Se extrae el manifiesto con `mt.exe` cuando está disponible, que es lo que de verdad
    incrusta el enlazador. Si no lo está —no siempre viene en el `PATH`—, se comprueba el
    binario por dentro: el manifiesto viaja como texto XML en un recurso, así que buscar
    `requestedExecutionLevel` es una comprobación válida, solo que menos formal. Se dice cuál
    de los dos métodos se usó, para que nadie crea que se hizo la comprobación fuerte cuando
    se hizo la débil.

.PARAMETER Carpeta
    Dónde buscar los ejecutables. Por defecto `target/release`, que es lo que se empaqueta.
#>
param(
    [string] $Carpeta = 'target/release'
)

$ErrorActionPreference = 'Stop'
$fallos = 0

if (-not (Test-Path $Carpeta)) {
    Write-Host "no existe la carpeta ${Carpeta}: nada que comprobar"
    exit 1
}

$exes = @(Get-ChildItem -Path $Carpeta -Filter *.exe -File)
if ($exes.Count -eq 0) {
    Write-Host "no hay ningún .exe en ${Carpeta}"
    exit 1
}

# mt.exe vive en el SDK de Windows y no siempre está en el PATH.
#
# Y no basta con coger el primero que aparezca: el SDK trae una copia por arquitectura
# (x64, x86, arm64), y lanzar la de arm64 en un equipo x64 falla con «no es una aplicación
# válida para esta plataforma». Pasó en la integración continua, no aquí, porque esta máquina
# tenía la x64 primero. Se elige por arquitectura, de la más a la menos capaz de correr aquí.
function Buscar-Mt {
    $enPath = Get-Command 'mt.exe' -ErrorAction SilentlyContinue
    if ($enPath) { return $enPath.Source }

    $preferidas = switch ($env:PROCESSOR_ARCHITECTURE) {
        'AMD64' { @('x64', 'x86') }
        'ARM64' { @('arm64', 'x64', 'x86') }
        default { @('x86', 'x64') }
    }

    $raices = @(
        (Join-Path "${env:ProgramFiles(x86)}" 'Windows Kits/10/bin'),
        (Join-Path "${env:ProgramFiles}" 'Windows Kits/10/bin')
    ) | Where-Object { $_ -and (Test-Path $_) }

    foreach ($raiz in $raices) {
        # La versión más nueva del SDK primero: recorrer todo en orden alfabético puede
        # encontrar una 8.x vieja antes que la 10.0 actual.
        $versiones = Get-ChildItem -Path $raiz -Directory -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending
        foreach ($version in $versiones) {
            foreach ($arq in $preferidas) {
                $candidato = Join-Path $version.FullName "$arq/mt.exe"
                if (Test-Path $candidato) { return $candidato }
            }
        }
    }
    return $null
}

$mt = Buscar-Mt
if ($mt) { Write-Host "extrayendo el manifiesto con: $mt" }
else { Write-Host 'mt.exe no está disponible: se comprueba el binario por dentro' }

foreach ($exe in $exes) {
    $valido = $false
    $motivo = ''

    if ($mt) {
        $extraido = Join-Path $env:TEMP "$($exe.Name).manifest"
        Remove-Item $extraido -ErrorAction SilentlyContinue
        & $mt -nologo "-inputresource:$($exe.FullName)" "-out:$extraido" 2>$null | Out-Null
        if (-not (Test-Path $extraido) -or (Get-Item $extraido).Length -eq 0) {
            $motivo = 'no tiene manifiesto'
        } elseif (-not (Select-String -Path $extraido -Pattern 'requestedExecutionLevel' -Quiet)) {
            $motivo = 'tiene manifiesto pero sin requestedExecutionLevel'
        } elseif (-not (Select-String -Path $extraido -Pattern 'asInvoker' -Quiet)) {
            $motivo = 'el manifiesto no declara asInvoker (¿pide elevación al arrancar?)'
        } else {
            $valido = $true
        }
        Remove-Item $extraido -ErrorAction SilentlyContinue
    } else {
        $texto = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($exe.FullName))
        if (-not $texto.Contains('requestedExecutionLevel')) {
            $motivo = 'no lleva manifiesto incrustado'
        } elseif (-not $texto.Contains('asInvoker')) {
            $motivo = 'el manifiesto no declara asInvoker'
        } else {
            $valido = $true
        }
    }

    if ($valido) {
        Write-Host ("  OK    {0}" -f $exe.Name)
    } else {
        Write-Host ("  FALLO {0}: {1}" -f $exe.Name, $motivo)
        $fallos++
    }
}

if ($fallos -gt 0) {
    Write-Host ''
    Write-Host "$fallos ejecutable(s) sin el manifiesto que la suite exige."
    Write-Host 'Cada crate con ejecutable necesita build.rs con embed_manifest y la'
    Write-Host 'dependencia de construccion embed-manifest. El manifiesto es app.manifest.'
    exit 1
}

Write-Host ''
Write-Host "$($exes.Count) ejecutable(s) con manifiesto valido."
exit 0
