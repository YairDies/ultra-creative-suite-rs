# Añade claves nuevas a todos los idiomas, traduciendo **solo esas claves**.
#
# El guion de al lado, traducir.ps1, rehace un fichero de idioma entero a partir del inglés. Eso
# sirve para arrancar un idioma, pero no para añadir seis mensajes: reescribiría las trescientas
# traducciones que ya están y que nadie ha revisado dos veces.
#
# Este hace lo mínimo: lee del inglés el valor de cada clave pedida, lo traduce, y lo inserta
# detrás de la clave que se le diga, sin tocar nada más. Y comprueba lo de siempre: que los
# huecos ({ $frame }) vuelven intactos y que el fichero acaba con las mismas claves que el inglés.
#
# Uso:
#   pwsh -File scripts/traducir-claves.ps1 -Claves section-media,section-frame -QueMirar
#   pwsh -File scripts/traducir-claves.ps1 -Claves section-media,section-frame
#
#   -QueMirar   no escribe nada: dice qué falta en cada idioma.
#   -Solo       limita a unos códigos (para probar): -Solo it,de

param(
    [Parameter(Mandatory = $true)][string]$Claves,
    [string]$Solo = '',
    # La clave detrás de la cual se insertan. Es el ancla que hace legible el diff.
    [string]$Detras = 'frame-description',
    [double]$Espera = 1.2,
    [switch]$QueMirar
)

$ErrorActionPreference = 'Stop'

$raiz = Split-Path -Parent $PSScriptRoot
$carpeta = Join-Path $raiz 'crates/ultra-i18n/i18n'
$ficheroIdiomas = Join-Path $carpeta 'idiomas.txt'
if (-not (Test-Path $ficheroIdiomas)) { throw "no está la lista de idiomas: $ficheroIdiomas" }
if (-not (Test-Path (Join-Path $carpeta 'en-US.ftl'))) { throw 'no está el inglés' }

# Los idiomas que se escriben a mano nunca se tocan aquí.
$aMano = @('en-US', 'es', 'sr-Latn')

$idiomas = @(
    Get-Content -Path $ficheroIdiomas |
        Where-Object { $_ -and -not $_.StartsWith('#') } |
        ForEach-Object { , ($_ -split '\|' | ForEach-Object { $_.Trim() }) }
)

# El valor inglés de cada clave pedida.
$pedidas = @($Claves -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$lineasIngles = Get-Content (Join-Path $carpeta 'en-US.ftl')
$valores = @{}
for ($i = 0; $i -lt $lineasIngles.Count; $i++) {
    if ($lineasIngles[$i] -match '^([A-Za-z0-9_-]+) *= *(.*)$' -and $pedidas -contains $Matches[1]) {
        $valores[$Matches[1]] = $Matches[2]
    }
}
$faltanEnIngles = @($pedidas | Where-Object { -not $valores.ContainsKey($_) })
if ($faltanEnIngles.Count -gt 0) { throw "no están en en-US.ftl: $($faltanEnIngles -join ', ')" }

function Traducir($textos, $destino) {
    $uri = 'https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl=en&tl=' + $destino
    foreach ($t in $textos) { $uri += '&q=' + [uri]::EscapeDataString($t) }
    for ($intento = 1; $intento -le 3; $intento++) {
        try {
            $respuesta = Invoke-RestMethod -Uri $uri -TimeoutSec 60 -Headers @{ 'User-Agent' = 'Mozilla/5.0' }
            $lista = if ($respuesta.Count -eq 1 -and $respuesta[0] -is [array]) { $respuesta[0] } else { $respuesta }
            if ($lista.Count -ne $textos.Count) { throw "devolvió $($lista.Count) y se pidieron $($textos.Count)" }
            return @($lista)
        } catch {
            if ($intento -eq 3) { throw }
            Start-Sleep -Seconds (3 * $intento)
        }
    }
}

$hechos = New-Object System.Collections.ArrayList
$fallos = New-Object System.Collections.ArrayList

foreach ($fila in $idiomas) {
    $codigo = $fila[0]; $google = $fila[1]; $nombre = $fila[2]
    if ($aMano -contains $codigo) { continue }
    if ($Solo -and ($Solo -split ',') -notcontains $codigo) { continue }

    $ruta = Join-Path $carpeta "$codigo.ftl"
    if (-not (Test-Path $ruta)) { [void]$fallos.Add("$codigo ($nombre): no hay fichero"); continue }

    $lineas = @(Get-Content $ruta)
    $yaEstan = @($pedidas | Where-Object { $lineas -match ('^' + [regex]::Escape($_) + ' *=') })
    $faltan = @($pedidas | Where-Object { $yaEstan -notcontains $_ })
    if ($faltan.Count -eq 0) { Write-Host "· $codigo ya los tiene" -ForegroundColor DarkGray; continue }
    if ($QueMirar) { Write-Host "→ $codigo ($nombre): faltan $($faltan -join ', ')"; continue }

    Write-Host "→ $nombre ($codigo): $($faltan.Count) claves" -ForegroundColor Cyan

    # Los huecos se cambian por fichas antes de traducir y se devuelven después: si no, el
    # traductor los traduce y el mensaje queda sin poder ni analizarse.
    #
    # La ficha es **signos y nada más** —`@@0@@`— desde el 18 de diciembre de 2026, y ha ido
    # cambiando por lo que se fue midiendo: con letras, el chino y el serbio cirílico la
    # trataban como una palabra o la transliteraban; con números, el jemer y el konkani los
    # convertían a sus propios dígitos (៩៤៧១…, ९४७…). Los signos no los toca ninguna escritura, y
    # se comprobó con las tres que fallaban.
    $textos = @()
    $huecos = @{}
    foreach ($clave in $faltan) {
        $t = $valores[$clave]
        $encontrados = @([regex]::Matches($t, '\{[^}]*\}') | ForEach-Object { $_.Value })
        $huecos[$clave] = $encontrados
        for ($h = 0; $h -lt $encontrados.Count; $h++) { $t = $t.Replace($encontrados[$h], "@@${h}@@") }
        $textos += $t
    }

    try { $traducido = @(Traducir $textos $google) } catch {
        Write-Host "  FALLO: $($_.Exception.Message)" -ForegroundColor Red
        [void]$fallos.Add("$codigo ($nombre): $($_.Exception.Message)")
        continue
    }
    Start-Sleep -Milliseconds ($Espera * 1000)

    $nuevasLineas = @()
    $problema = $null
    for ($k = 0; $k -lt $faltan.Count; $k++) {
        $clave = $faltan[$k]
        $t = $traducido[$k]
        $lista = @($huecos[$clave])
        for ($h = 0; $h -lt $lista.Count; $h++) { $t = $t.Replace("@@${h}@@", $lista[$h]) }
        # Se comprueba que el hueco **está**, y no que la ficha siga puesta: un idioma que no
        # se escribe en alfabeto latino puede transliterar la ficha —el serbio cirílico la
        # convirtió en «ЗККСЈ0КЗКС»—, y entonces no queda ficha que buscar y el hueco se
        # perdía sin que nadie se enterara. Un mensaje sin su hueco no es una frase fea: dice
        # otra cosa, y la aplicación la lee como si estuviera completa.
        $perdido = @($lista | Where-Object { -not $t.Contains($_) })
        if ($perdido.Count -gt 0 -or $t -match '@@[0-9]+@@') {
            $problema = "el hueco no volvió en '$clave'"
            break
        }
        $nuevasLineas += "$clave = $t"
    }
    if ($problema) {
        Write-Host "  FALLO: $problema" -ForegroundColor Red
        [void]$fallos.Add("$codigo ($nombre): $problema")
        continue
    }

    $ancla = -1
    for ($i = 0; $i -lt $lineas.Count; $i++) {
        if ($lineas[$i] -match ('^' + [regex]::Escape($Detras) + ' *=')) { $ancla = $i; break }
    }

    $salida = New-Object System.Collections.ArrayList
    for ($i = 0; $i -lt $lineas.Count; $i++) {
        [void]$salida.Add($lineas[$i])
        if ($i -eq $ancla) { foreach ($l in $nuevasLineas) { [void]$salida.Add($l) } }
    }
    if ($ancla -lt 0) { foreach ($l in $nuevasLineas) { [void]$salida.Add($l) } }

    # La comprobación que importa: las mismas claves que el inglés, o la paridad falla y la
    # aplicación no arranca en ese idioma.
    $idsSalida = @($salida | Where-Object { $_ -match '^[A-Za-z0-9_-]+ *=' } | ForEach-Object { ($_ -split '=')[0].Trim() })
    $idsIngles = @($lineasIngles | Where-Object { $_ -match '^[A-Za-z0-9_-]+ *=' } | ForEach-Object { ($_ -split '=')[0].Trim() })
    $sinSalida = @($idsIngles | Where-Object { $idsSalida -notcontains $_ })
    if ($sinSalida.Count -gt 0) {
        Write-Host "  FALLO: faltarían $($sinSalida.Count) claves" -ForegroundColor Red
        [void]$fallos.Add("$codigo ($nombre): faltarían claves")
        continue
    }

    $crudo = [System.IO.File]::ReadAllText($ruta)
    $lf = [string][char]10
    $salto = if ($crudo.Contains([string][char]13)) { [string][char]13 + $lf } else { $lf }
    [System.IO.File]::WriteAllText($ruta, (($salida -join $salto) + $salto), (New-Object System.Text.UTF8Encoding($false)))
    Write-Host '  escrito' -ForegroundColor Green
    [void]$hechos.Add($codigo)
}

''
"idiomas actualizados: $($hechos.Count)"
if ($fallos.Count -gt 0) {
    ''
    "FALLOS: $($fallos.Count) (no se escribió nada para ellos)"
    $fallos | ForEach-Object { "  $_" }
}
