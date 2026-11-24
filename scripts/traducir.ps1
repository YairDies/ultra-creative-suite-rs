# Traduce la interfaz a los idiomas de la lista, con el traductor público de Google.
#
# ## Por qué se genera y no se escribe a mano
#
# Son unos 150 mensajes por idioma y 76 idiomas: doce mil textos. Se traducen
# automáticamente y cada fichero **lo dice en su cabecera**, para que nadie dé por buena una
# frase rara creyendo que la escribió una persona. Las correcciones se aceptan.
#
# ## Lo que este guion NO traduce
#
# Los mensajes con variantes (`{ $count -> ... }`, los plurales) se copian **tal cual del
# inglés**. El traductor los destrozaría —las variantes no son prosa, son sintaxis— y un
# plural roto no es una frase fea: es un error de análisis que deja la aplicación sin arrancar
# en ese idioma. Se copian y se listan al final, para traducirlos a mano cuando toque.
#
# ## Cómo se protegen los huecos
#
# Los huecos (`{ $count }`, `{ $file }`) se cambian por fichas (`ZQXJ0QZX`) antes de traducir
# y se devuelven después. Sin esto el traductor los traduce, los reordena o se los come, y el
# resultado no se puede ni analizar.
#
# Y **se comprueba**: si una sola ficha no vuelve, o si el fichero no tiene los mismos
# mensajes que el inglés, ese idioma **no se escribe** y se dice por qué. Fallar en voz alta es
# la única forma de que doce mil textos automáticos sean de fiar.
#
# Uso:
#   pwsh -File scripts/traducir.ps1                 # todos los idiomas que falten
#   pwsh -File scripts/traducir.ps1 -Solo it,de,fr  # unos pocos, para probar
#   pwsh -File scripts/traducir.ps1 -Repetir        # rehace también los que ya están

param(
    # Códigos a traducir, separados por comas. Sin esto, todos los que falten.
    [string]$Solo = '',
    # Vuelve a traducir idiomas que ya tienen fichero.
    [switch]$Repetir,
    # Cuántos mensajes van en cada solicitud. El extremo acepta varios `q`.
    [int]$Lote = 12,
    # Espera entre solicitudes. El extremo público tiene cuota por minuto.
    [double]$Espera = 1.2
)

$ErrorActionPreference = 'Stop'

# ── La lista ────────────────────────────────────────────────────────────────────
#
# `código nuestro`, `código del traductor`, `nombre en inglés`, `nombre en su idioma`.
#
# Los dos códigos no siempre coinciden: Google usa `no` para el noruego, `sr` para el serbio
# cirílico y `zh-CN` para el chino simplificado.
#
# **No hay idiomas de derecha a izquierda**: se quitaron a propósito (árabe, hebreo, persa,
# urdú y uigur). Soportarlos pide dar la vuelta a la ventana entera —en WinUI cambia hasta el
# significado de la columna 0 de una rejilla— y se decidió no complicar esto por cinco
# idiomas.
$idiomas = @(
    @('af', 'af', 'Afrikaans', 'Afrikaans'),
    @('sq', 'sq', 'Albanian', 'Shqip'),
    @('am', 'am', 'Amharic', 'አማርኛ'),
    @('hy', 'hy', 'Armenian', 'Հայերեն'),
    @('as', 'as', 'Assamese', 'অসমীয়া'),
    @('az', 'az', 'Azerbaijani', 'Azərbaycan'),
    @('bn', 'bn', 'Bangla', 'বাংলা'),
    @('eu', 'eu', 'Basque', 'Euskara'),
    @('be', 'be', 'Belarusian', 'Беларуская'),
    @('bs', 'bs', 'Bosnian', 'Bosanski'),
    @('bg', 'bg', 'Bulgarian', 'Български'),
    @('ca', 'ca', 'Catalan', 'Català'),
    @('chr', 'chr', 'Cherokee', 'ᏣᎳᎩ'),
    @('zh-CN', 'zh-CN', 'Chinese (Simplified)', '简体中文'),
    @('hr', 'hr', 'Croatian', 'Hrvatski'),
    @('cs', 'cs', 'Czech', 'Čeština'),
    @('da', 'da', 'Danish', 'Dansk'),
    @('nl', 'nl', 'Dutch', 'Nederlands'),
    @('et', 'et', 'Estonian', 'Eesti'),
    @('fil', 'fil', 'Filipino', 'Filipino'),
    @('fi', 'fi', 'Finnish', 'Suomi'),
    @('fr', 'fr', 'French (France)', 'Français (France)'),
    @('gl', 'gl', 'Galician', 'Galego'),
    @('ka', 'ka', 'Georgian', 'ქართული'),
    @('de', 'de', 'German', 'Deutsch'),
    @('el', 'el', 'Greek', 'Ελληνικά'),
    @('gu', 'gu', 'Gujarati', 'ગુજરાતી'),
    @('hi', 'hi', 'Hindi', 'हिन्दी'),
    @('hu', 'hu', 'Hungarian', 'Magyar'),
    @('is', 'is', 'Icelandic', 'Íslenska'),
    @('id', 'id', 'Indonesian', 'Bahasa Indonesia'),
    @('ga', 'ga', 'Irish', 'Gaeilge'),
    @('it', 'it', 'Italian', 'Italiano'),
    @('ja', 'ja', 'Japanese', '日本語'),
    @('kn', 'kn', 'Kannada', 'ಕನ್ನಡ'),
    @('kk', 'kk', 'Kazakh', 'Қазақ тілі'),
    @('km', 'km', 'Khmer', 'ខ្មែរ'),
    @('kok', 'kok', 'Konkani', 'कोंकणी'),
    @('ko', 'ko', 'Korean', '한국어'),
    @('lo', 'lo', 'Lao', 'ລາວ'),
    @('lv', 'lv', 'Latvian', 'Latviešu'),
    @('lt', 'lt', 'Lithuanian', 'Lietuvių'),
    @('lb', 'lb', 'Luxembourgish', 'Lëtzebuergesch'),
    @('mk', 'mk', 'Macedonian', 'Македонски'),
    @('ms', 'ms', 'Malay', 'Bahasa Melayu'),
    @('ml', 'ml', 'Malayalam', 'മലയാളം'),
    @('mt', 'mt', 'Maltese', 'Malti'),
    @('mi', 'mi', 'Maori', 'Māori'),
    @('mr', 'mr', 'Marathi', 'मराठी'),
    @('ne', 'ne', 'Nepali', 'नेपाली'),
    @('nb', 'no', 'Norwegian Bokmål', 'Norsk bokmål'),
    @('or', 'or', 'Odia', 'ଓଡ଼ିଆ'),
    @('pl', 'pl', 'Polish', 'Polski'),
    @('pt-BR', 'pt', 'Portuguese (Brazil)', 'Português (Brasil)'),
    @('pa', 'pa', 'Punjabi', 'ਪੰਜਾਬੀ'),
    @('qu', 'qu', 'Quechua', 'Runasimi'),
    @('ro', 'ro', 'Romanian', 'Română'),
    @('ru', 'ru', 'Russian', 'Русский'),
    @('gd', 'gd', 'Scottish Gaelic', 'Gàidhlig'),
    @('sr-Cyrl', 'sr', 'Serbian (Cyrillic)', 'Српски (ћирилица)'),
    @('sk', 'sk', 'Slovak', 'Slovenčina'),
    @('sl', 'sl', 'Slovenian', 'Slovenščina'),
    @('sw', 'sw', 'Swahili', 'Kiswahili'),
    @('sv', 'sv', 'Swedish', 'Svenska'),
    @('ta', 'ta', 'Tamil', 'தமிழ்'),
    @('tt', 'tt', 'Tatar', 'Татар'),
    @('te', 'te', 'Telugu', 'తెలుగు'),
    @('th', 'th', 'Thai', 'ไทย'),
    @('tr', 'tr', 'Turkish', 'Türkçe'),
    @('uk', 'uk', 'Ukrainian', 'Українська'),
    @('uz', 'uz', 'Uzbek', 'Oʻzbek'),
    @('vi', 'vi', 'Vietnamese', 'Tiếng Việt'),
    @('cy', 'cy', 'Welsh', 'Cymraeg')
)

$raiz = Split-Path -Parent $PSScriptRoot
$carpeta = Join-Path $raiz 'crates/ultra-i18n/i18n'
$origen = Join-Path $carpeta 'en-US.ftl'
if (-not (Test-Path $origen)) { throw "no está el fichero de origen: $origen" }

# ── Leer el inglés, mensaje a mensaje ───────────────────────────────────────────
#
# Se conserva el orden y se separan los que llevan variantes, que no se traducen.
$lineas = Get-Content $origen
$mensajes = New-Object System.Collections.ArrayList
$i = 0
while ($i -lt $lineas.Count) {
    $linea = $lineas[$i]
    if ($linea -match '^([A-Za-z0-9_-]+) *= *(.*)$') {
        $id = $Matches[1]
        $valor = $Matches[2]
        $bloque = @($linea)
        $i++
        while ($i -lt $lineas.Count -and $lineas[$i] -match '^\s+\S') {
            $valor += "`n" + $lineas[$i].Trim()
            $bloque += $lineas[$i]
            $i++
        }
        [void]$mensajes.Add([pscustomobject]@{
            Id = $id; Valor = $valor; Bloque = $bloque
            Variantes = ($valor -match '->')
        })
        continue
    }
    $i++
}

$traducibles = @($mensajes | Where-Object { -not $_.Variantes })
$conVariantes = @($mensajes | Where-Object { $_.Variantes })
"mensajes: $($mensajes.Count) ($($traducibles.Count) traducibles, $($conVariantes.Count) con variantes)"

# Traduce una lista de textos. Devuelve una lista de la misma longitud, o $null si falló.
function Traducir($textos, $destino) {
    $uri = 'https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl=en&tl=' + $destino
    foreach ($t in $textos) { $uri += '&q=' + [uri]::EscapeDataString($t) }

    for ($intento = 1; $intento -le 3; $intento++) {
        try {
            $respuesta = Invoke-RestMethod -Uri $uri -TimeoutSec 60 -Headers @{
                'User-Agent' = 'Mozilla/5.0'
            }
            # El extremo devuelve [["a","b"]] o ["a","b"] según el día.
            $lista = if ($respuesta.Count -eq 1 -and $respuesta[0] -is [array]) { $respuesta[0] } else { $respuesta }
            if ($lista.Count -ne $textos.Count) { throw "devolvió $($lista.Count) textos y se pidieron $($textos.Count)" }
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
    $destino = Join-Path $carpeta "$codigo.ftl"

    if ($Solo -and ($Solo -split ',') -notcontains $codigo) { continue }
    if ((Test-Path $destino) -and -not $Repetir) { continue }
    if ((Test-Path $destino) -and $Repetir -and $codigo -in @('en-US', 'es', 'sr-Latn')) { continue }

    Write-Host "→ $nombre ($codigo)" -ForegroundColor Cyan

    # Las fichas sustituyen a los huecos antes de traducir. Se guardan **por mensaje**: los
    # índices de uno no valen para otro, y mezclarlos devolvía el hueco equivocado.
    $textos = @()
    $huecosPorMensaje = @()
    foreach ($m in $traducibles) {
        $huecos = @([regex]::Matches($m.Valor, '\{[^}]*\}') | ForEach-Object { $_.Value })
        $t = $m.Valor
        for ($h = 0; $h -lt $huecos.Count; $h++) {
            $t = $t.Replace($huecos[$h], "ZQXJ${h}QZX")
        }
        $textos += $t
        $huecosPorMensaje += , $huecos
    }

    $traducido = @()
    try {
        for ($b = 0; $b -lt $textos.Count; $b += $Lote) {
            $fin = [Math]::Min($b + $Lote - 1, $textos.Count - 1)
            $trozo = $textos[$b..$fin]
            $traducido += Traducir $trozo $google
            Start-Sleep -Milliseconds ($Espera * 1000)
        }
    } catch {
        Write-Host "  FALLO: $($_.Exception.Message)" -ForegroundColor Red
        [void]$fallos.Add("$codigo ($nombre): $($_.Exception.Message)")
        continue
    }

    # Se devuelven las fichas y se comprueba que están todas.
    $salida = New-Object System.Collections.ArrayList
    [void]$salida.Add("# Traducción automática de Google Translate, para $nombre ($codigo).")
    [void]$salida.Add('# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.')
    [void]$salida.Add('# Los mensajes con variantes (plurales) están sin traducir, en inglés, a propósito.')
    [void]$salida.Add('')

    $problema = $null
    $indice = 0
    foreach ($m in $mensajes) {
        if ($m.Variantes) {
            foreach ($l in $m.Bloque) { [void]$salida.Add($l) }
        } else {
            $t = $traducido[$indice]
            $huecos = $huecosPorMensaje[$indice]
            $indice++
            for ($h = 0; $h -lt $huecos.Count; $h++) {
                $t = $t.Replace("ZQXJ${h}QZX", $huecos[$h])
            }
            if ($t -match 'ZQXJ') { $problema = "quedó una ficha sin devolver en '$($m.Id)'" }
            $partes = $t -split "`n"
            [void]$salida.Add("$($m.Id) = $($partes[0])")
            foreach ($p in $partes | Select-Object -Skip 1) {
                if ($p.Trim()) { [void]$salida.Add("    $($p.Trim())") }
            }
        }
        if ($problema) { break }
    }

    # Y la comprobación que de verdad importa: los mismos mensajes que el inglés.
    $idsSalida = @($salida | Where-Object { $_ -match '^([A-Za-z0-9_-]+) *=' } | ForEach-Object { ($_ -split '=')[0].Trim() })
    $idsOrigen = @($mensajes | ForEach-Object { $_.Id })
    $faltan = @($idsOrigen | Where-Object { $idsSalida -notcontains $_ })

    if ($problema -or $faltan.Count -gt 0) {
        $motivo = if ($problema) { $problema } else { "faltan $($faltan.Count) mensajes: $($faltan[0..([Math]::Min(3, $faltan.Count - 1))] -join ', ')" }
        Write-Host "  FALLO: $motivo" -ForegroundColor Red
        [void]$fallos.Add("$codigo ($nombre): $motivo")
        continue
    }

    # Sin marca de orden de bytes y con salto de línea al estilo del repositorio.
    $texto = ($salida -join "`n") + "`n"
    [System.IO.File]::WriteAllText($destino, $texto, (New-Object System.Text.UTF8Encoding($false)))

    Write-Host "  escrito $destino" -ForegroundColor Green
    [void]$hechos.Add("$codigo ($nombre)")
}

''
"idiomas escritos: $($hechos.Count)"
$hechos | ForEach-Object { "  $_" }
if ($fallos.Count -gt 0) {
    ''
    "FALLOS: $($fallos.Count) (no se escribió nada para ellos)"
    $fallos | ForEach-Object { "  $_" }
}
if ($conVariantes.Count -gt 0) {
    ''
    "sin traducir por llevar variantes: $($conVariantes.Count)"
    $conVariantes | ForEach-Object { "  $($_.Id)" }
}