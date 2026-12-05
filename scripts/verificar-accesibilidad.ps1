# Comprueba automáticamente la parte **estructural** de la accesibilidad.
#
# ## Qué comprueba y qué no
#
# Comprueba lo que se puede comprobar sin oídos y sin teclado: que cada control que se
# puede usar tenga nombre, que las piezas esperadas estén, que estén habilitadas, y
# que ningún nombre sea un identificador de mensaje sin traducir o un hueco sin
# rellenar.
#
# **No comprueba** dos cosas, y las dos son importantes:
#
#  - Si el lector de pantalla dice lo que debe, con la entonación y el momento
#    adecuados. Eso solo se sabe con NVDA, JAWS u Orca delante.
#  - Si el tabulador recorre los controles. Se intentó con `IsKeyboardFocusable` y
#    **no sirve**: hay casos documentados de controles alcanzables con Tab para los
#    que esa propiedad informa `false`, y en esta interfaz leerla se cuelga. Una
#    comprobación que avisa de fallos que no existen es peor que ninguna.
#
# Las dos cosas son la Fase 7. Esto sirve para lo de después: vigilar que no se rompa.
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

# Lo que la ventana tiene que exponer, **por tipo** y como **mínimo**.
#
# Dos decisiones, y las dos vienen de haberse equivocado antes:
#
#  1. Se cuenta por tipo y no por el texto del nombre. Los nombres están en el idioma
#     del sistema y la aplicación los elige sola, así que una lista de nombres en
#     inglés falla en cuanto el sistema no está en inglés: el fallo sería del guion.
#  2. Se pide un **mínimo** y no un número exacto. UI Automation cuenta también los
#     botones del propio Windows (minimizar, maximizar, cerrar) y los internos de la
#     lista, que no son nuestros y cambian con la versión. Con mínimos, que un control
#     nuestro desaparezca sigue fallando; que Windows añada un botón interno, no.
#
# **Bajó en la fase 4A, y el motivo importa.** Antes se pedían cuatro cajas de edición: el
# texto de la línea elegida y los tres campos de configuración de proveedores. Esos tres se
# fueron a la ventana del servicio central cuando la configuración dejó de ser de cada
# aplicación, así que la ventana tiene una sola caja y el mínimo de cuatro fallaba siempre —
# el guion se quedó contando controles de una pantalla que ya no existe—. Un mínimo que falla
# siempre enseña a ignorar el guion, que es peor que no tenerlo.
#
# Y subió en la misma fase en lo que de verdad hay: el diálogo de formato añade su
# `ComboBox` cuando está abierto, que por eso no se cuenta aquí —solo existe mientras dura—.
$minimo = @{
    'Button'   = 9   # abrir, transcribir, reproducir, marcar dos, nueva, borrar, importar, exportar
    'ComboBox' = 1   # el selector de idioma
    'List'     = 1   # las líneas de subtítulo
    'Edit'     = 1   # el texto de la línea elegida
}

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

    # ── 1. Las piezas esperadas están, contadas por tipo ────────────────────────
    $porTipo = @{}
    foreach ($tipo in $minimo.Keys) {
        $porTipo[$tipo] = @($elementos | Where-Object {
            $_.Current.ControlType.ProgrammaticName -eq "ControlType.$tipo"
        }).Count
    }

    $descuadres = @()
    foreach ($tipo in $minimo.Keys) {
        if ($porTipo[$tipo] -lt $minimo[$tipo]) {
            $descuadres += "$tipo`: $($porTipo[$tipo]) de al menos $($minimo[$tipo])"
        }
    }
    if ($descuadres.Count -gt 0) {
        [void]$fallos.Add("faltan controles: $($descuadres -join '; ')")
    }
    Escribir "piezas por tipo: $(($minimo.Keys | ForEach-Object { "$_=$($porTipo[$_])" }) -join ', ')" ($descuadres.Count -eq 0)

    # ── 2. Todo control usable tiene nombre ─────────────────────────────────────
    $sinNombre = @($elementos | Where-Object {
        $tipo = $_.Current.ControlType.ProgrammaticName -replace 'ControlType\.', ''
        ($interactivos -contains $tipo) -and [string]::IsNullOrWhiteSpace($_.Current.Name)
    })
    if ($sinNombre.Count -gt 0) {
        [void]$fallos.Add("$($sinNombre.Count) controles usables sin nombre")
    }
    Escribir "controles usables con nombre: sin huecos" ($sinNombre.Count -eq 0)

    # ── 3. Los controles usables están habilitados ──────────────────────────────
    #
    # Aquí **no** se comprueba `IsKeyboardFocusable`, y conviene dejar dicho por qué,
    # porque es lo primero que uno intenta.
    #
    # Esa propiedad **no es fiable**: hay casos documentados de controles que se
    # alcanzan con Tab y se activan con espacio mientras ella informa `false`. Y en
    # esta interfaz, además, leerla se queda colgada. Una comprobación que avisa de
    # fallos que no existen es peor que ninguna: enseña a ignorar los avisos.
    #
    # Comprobar de verdad el recorrido del tabulador necesita enviar teclas de verdad
    # y ver por dónde pasa el foco, y eso pide una sesión con foco de entrada real.
    # Queda para la prueba manual de la Fase 7, que es donde toca.
    $deshabilitados = @($elementos | Where-Object {
        $tipo = $_.Current.ControlType.ProgrammaticName -replace 'ControlType\.', ''
        ($interactivos -contains $tipo) -and (-not $_.Current.IsEnabled)
    })
    if ($deshabilitados.Count -gt 0) {
        [void]$fallos.Add("$($deshabilitados.Count) controles usables deshabilitados")
    }
    Escribir 'controles usables habilitados: sin huecos' ($deshabilitados.Count -eq 0)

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

    # ── 6. El selector de idioma expone **el valor** que está puesto ────────────
    #
    # El papel y el nombre no bastan: lo que el lector dice al llegar es **qué está
    # puesto**. Se mira por los dos canales que UI Automation usa para esto, y se dice
    # cuál fue: un desplegable no editable —el caso— no publica patrón de valor, publica
    # la selección, y el elemento elegido lleva el nombre del idioma. Comprobar solo el
    # patrón de valor daría un fallo que no existe; comprobar solo el nombre, uno que se
    # merece: un desplegable sin nada elegido tiene nombre igual.
    $conValor = @()
    $combos = @($elementos | Where-Object {
        $_.Current.ControlType.ProgrammaticName -eq 'ControlType.ComboBox'
    })
    foreach ($combo in $combos) {
        $patron = $null
        if ($combo.TryGetCurrentPattern(
                [System.Windows.Automation.ValuePattern]::Pattern, [ref]$patron)) {
            $valor = ([System.Windows.Automation.ValuePattern]$patron).Current.Value
            if (-not [string]::IsNullOrWhiteSpace($valor)) { $conValor += $valor }
        }

        $seleccion = $null
        if ($combo.TryGetCurrentPattern(
                [System.Windows.Automation.SelectionPattern]::Pattern, [ref]$seleccion)) {
            foreach ($elegido in ([System.Windows.Automation.SelectionPattern]$seleccion).Current.GetSelection()) {
                if (-not [string]::IsNullOrWhiteSpace($elegido.Current.Name)) {
                    $conValor += $elegido.Current.Name
                }
            }
        }
    }
    if ($conValor.Count -eq 0) {
        [void]$fallos.Add('el selector de idioma no expone qué está puesto')
    }
    Escribir "el selector de idioma dice cuál está puesto: $($conValor -join ', ')" ($conValor.Count -gt 0)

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