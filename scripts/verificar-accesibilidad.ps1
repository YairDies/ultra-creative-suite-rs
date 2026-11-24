# Comprueba automáticamente la parte **estructural** de la accesibilidad.
#
# ## Qué comprueba y qué no
#
# Comprueba lo que se puede comprobar sin oídos: que cada control que se puede usar
# tenga nombre, que se pueda alcanzar con el teclado, que las piezas esperadas estén,
# y que ningún nombre sea un identificador de mensaje sin traducir o un hueco sin
# rellenar.
#
# **No comprueba lo importante**: si el lector de pantalla dice lo que debe, con la
# entonación y el momento adecuados. Eso solo se sabe con NVDA, JAWS u Orca delante, y
# es la Fase 7.
#
# Sirve para lo de después: cuando esa prueba manual pase, esto vigila que no se
# rompa. Un nombre que desaparece no rompe nada visible, solo se oye mal.
#
# Uso:
#   pwsh -File scripts/verificar-accesibilidad.ps1
#   pwsh -File scripts/verificar-accesibilidad.ps1 -Ejecutable "dist\...\ultra-captions.exe"
#
# Sale con código distinto de cero si algo falla, para poder encadenarlo.

param(
    [string]$Ejecutable = "target\debug\ultra-captions.exe",
    [string]$Medio = ""
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$raiz = Split-Path -Parent $PSScriptRoot
$ruta = Join-Path $raiz $Ejecutable
if (-not (Test-Path $ruta)) {
    Write-Host "No existe el ejecutable: $ruta" -ForegroundColor Red
    Write-Host 'Compílalo antes:  cargo build --package ultra-captions'
    exit 2
}

# Los controles que la ventana tiene que exponer. Los nombres son los del idioma
# inglés, que es el que usa la aplicación cuando el sistema no dice otra cosa.
$esperados = @(
    'Open media file',
    'Transcribe media with Whisper',
    'Play or pause playback',
    'Mark start time at current playback position',
    'Mark end time at current playback position',
    'Add new caption line',
    'Delete selected caption line',
    'Import SRT file',
    'Export SRT file',
    'Caption lines',
    'Playback position',
    'Status',
    'Caption text for selected line'
)

# Tipos de control que el usuario puede usar y que por tanto **tienen que** tener
# nombre. Un `Pane` o un `Text` decorativo no lo necesitan.
$interactivos = @('Button', 'Edit', 'List', 'ComboBox', 'CheckBox', 'Hyperlink', 'MenuItem')

$argumentos = @()
if ($Medio) { $argumentos += $Medio }

# Imprime una comprobación con su resultado, para que el informe se lea de un vistazo.
function Escribir($texto, $bien) {
    if ($bien) {
        Write-Host "  OK    $texto" -ForegroundColor Green
    } else {
        Write-Host "  FALLO $texto" -ForegroundColor Red
    }
}

Write-Host "Arrancando $ruta ..." -ForegroundColor Cyan
$proc = if ($Medio) {
    Start-Process -FilePath $ruta -ArgumentList $Medio -PassThru
} else {
    Start-Process -FilePath $ruta -PassThru
}
Start-Sleep -Seconds 7

if ($proc.HasExited) {
    Write-Host 'La aplicación se cerró al arrancar.' -ForegroundColor Red
    exit 1
}

try {
    $escritorio = [System.Windows.Automation.AutomationElement]::RootElement
    $condicion = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $proc.Id)
    $ventana = $escritorio.FindFirst([System.Windows.Automation.TreeScope]::Children, $condicion)

    if (-not $ventana) {
        Write-Host 'No se encontró la ventana de la aplicación.' -ForegroundColor Red
        exit 1
    }

    # Se recorre con el caminante en lugar de `FindAll`: en esta máquina
    # `FindAll(Descendants, TrueCondition)` se queda colgado, y el caminante acotado
    # no.
    $elementos = New-Object System.Collections.ArrayList
    function Recorrer($elemento, $profundidad) {
        if ($profundidad -gt 6) { return }
        $caminante = [System.Windows.Automation.TreeWalker]::ControlViewWalker
        $hijo = $caminante.GetFirstChild($elemento)
        while ($hijo) {
            [void]$elementos.Add($hijo)
            Recorrer $hijo ($profundidad + 1)
            $hijo = $caminante.GetNextSibling($hijo)
        }
    }
    Recorrer $ventana 1

    $fallos = New-Object System.Collections.ArrayList
    $nombres = @($elementos | ForEach-Object { $_.Current.Name } | Where-Object { $_ })

    # ── 1. Los controles esperados están ────────────────────────────────────────
    $ausentes = @($esperados | Where-Object { $nombres -notcontains $_ })
    if ($ausentes.Count -gt 0) {
        [void]$fallos.Add("faltan $($ausentes.Count) controles esperados: $($ausentes -join ', ')")
    }
    Escribir "controles esperados presentes: $($esperados.Count - $ausentes.Count) de $($esperados.Count)" ($ausentes.Count -eq 0)

    # ── 2. Todo control usable tiene nombre ─────────────────────────────────────
    $sinNombre = @($elementos | Where-Object {
        $tipo = $_.Current.ControlType.ProgrammaticName -replace 'ControlType\.', ''
        ($interactivos -contains $tipo) -and [string]::IsNullOrWhiteSpace($_.Current.Name)
    })
    if ($sinNombre.Count -gt 0) {
        [void]$fallos.Add("$($sinNombre.Count) controles usables sin nombre")
    }
    Escribir "controles usables con nombre: sin huecos" ($sinNombre.Count -eq 0)

    # ── 3. Se alcanzan con el teclado ───────────────────────────────────────────
    $sinTeclado = @($elementos | Where-Object {
        $tipo = $_.Current.ControlType.ProgrammaticName -replace 'ControlType\.', ''
        ($interactivos -contains $tipo) -and
        $_.Current.IsEnabled -and
        (-not $_.GetCurrentPropertyValue([System.Windows.Automation.AutomationElement]::IsKeyboardFocusableProperty))
    })
    if ($sinTeclado.Count -gt 0) {
        [void]$fallos.Add("$($sinTeclado.Count) controles usables que no aceptan el foco de teclado")
    }
    Escribir "controles usables alcanzables con teclado: sin huecos" ($sinTeclado.Count -eq 0)

    # ── 4. Ningún nombre es un identificador sin traducir ───────────────────────
    # Un identificador de mensaje es minúsculas con guiones y sin espacios. Si el
    # lector lo dijera, sería un mensaje que no se encontró.
    $crudos = @($nombres | Where-Object { $_ -match '^[a-z][a-z0-9]*(-[a-z0-9]+)+$' })
    if ($crudos.Count -gt 0) {
        [void]$fallos.Add("nombres que parecen identificadores sin traducir: $($crudos -join ', ')")
    }
    Escribir 'ningun nombre es un identificador sin traducir' ($crudos.Count -eq 0)

    # ── 5. Ningún nombre lleva un hueco sin rellenar ────────────────────────────
    # `{ $count }` o `{ $error }` son huecos de un mensaje con valores. Si aparecen,
    # faltó pasar los argumentos.
    $huecos = @($nombres | Where-Object { $_ -match '\{\s*\$' })
    if ($huecos.Count -gt 0) {
        [void]$fallos.Add("nombres con huecos sin rellenar: $($huecos -join ' | ')")
    }
    Escribir 'ningun nombre lleva huecos sin rellenar' ($huecos.Count -eq 0)

    # ── Resumen ─────────────────────────────────────────────────────────────────
    Write-Host ''
    Write-Host "Elementos examinados: $($elementos.Count), con nombre: $($nombres.Count)" -ForegroundColor DarkGray

    if ($fallos.Count -gt 0) {
        Write-Host ''
        Write-Host 'FALLOS:' -ForegroundColor Red
        $fallos | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
        exit 1
    }

    Write-Host ''
    Write-Host 'La parte estructural de la accesibilidad está bien.' -ForegroundColor Green
    Write-Host 'Lo que esto NO comprueba: que el lector lo diga bien. Eso es la Fase 7.' -ForegroundColor Yellow
}
finally {
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
}