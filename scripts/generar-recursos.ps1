# Genera `crates/ultra-i18n/src/recursos.rs`: la tabla de mensajes incrustados.
#
# ## Por qué un fichero generado y no una tabla a mano
#
# Es una línea por idioma —76— y a mano se queda vieja sin que nadie se entere: un idioma
# sin su línea no da error de compilación, simplemente no carga su traducción y la
# aplicación sigue en inglés. Eso se confunde con «falta traducir» cuando en realidad es
# «no se está leyendo lo que hay».
#
# ## Por qué no hay `build.rs`
#
# El fichero generado **está en el árbol y se revisa como cualquier otro**: se lee en la
# revisión y no añade un paso que tenga que funcionar en cada máquina y en cada
# plataforma. Lo que impide que se quede viejo no es la compilación: es la prueba de
# `recursos_pruebas.rs`, que compara la tabla con `idiomas.txt` y con el directorio de
# traducciones, y falla diciendo qué hay que regenerar.
#
# La lista **no está aquí**: vive en `i18n/idiomas.txt`, que leen también el guion de
# traducción y el registro de idiomas. Una lista sola, no tres.
#
# Uso:
#   pwsh -File scripts/generar-recursos.ps1

$ErrorActionPreference = 'Stop'

$raiz = Split-Path -Parent $PSScriptRoot
$carpeta = Join-Path $raiz 'crates/ultra-i18n/i18n'
$lista = Join-Path $carpeta 'idiomas.txt'
$destino = Join-Path $raiz 'crates/ultra-i18n/src/recursos.rs'

if (-not (Test-Path $lista)) { throw "no está la lista de idiomas: $lista" }

# La primera columna de cada fila es el código nuestro, que es también el nombre del
# fichero y la etiqueta BCP-47 del idioma.
$codigos = @(
    Get-Content -Path $lista |
        Where-Object { $_.Trim() -and -not $_.TrimStart().StartsWith('#') } |
        ForEach-Object { ($_ -split '\|')[0].Trim() }
)

if ($codigos.Count -lt 2) { throw "la lista de idiomas parece vacía: $($codigos.Count) filas" }

# Dos veces el mismo código sería un fichero cargado dos veces y un idioma que no se
# puede elegir, y la tabla lo escondería: aquí se para.
$repetidos = @($codigos | Group-Object | Where-Object { $_.Count -gt 1 } | ForEach-Object Name)
if ($repetidos.Count -gt 0) { throw "códigos repetidos en idiomas.txt: $($repetidos -join ', ')" }

$traducidos = @(
    $codigos | Where-Object { Test-Path (Join-Path $carpeta ($_ + '.ftl')) }
)

$lineas = New-Object System.Collections.ArrayList

[void]$lineas.Add('//! Los ficheros de mensajes que se incrustan en el binario.')
[void]$lineas.Add('//!')
[void]$lineas.Add('//! **Fichero generado: no se edita a mano.** Lo escribe')
[void]$lineas.Add('//! `scripts/generar-recursos.ps1` a partir de `i18n/idiomas.txt` y de los `.ftl` que haya')
[void]$lineas.Add('//! en `i18n/`. Al añadir un idioma a la lista o una traducción al directorio, se vuelve a')
[void]$lineas.Add('//! generar; la prueba de `recursos_pruebas.rs` falla si se olvida.')
[void]$lineas.Add('//!')
[void]$lineas.Add('//! La tabla cubre **los idiomas de la lista** desde hoy: el que todavía no tiene `.ftl`')
[void]$lineas.Add('//! aparece con `None`, y su fichero entra en su fila el día que se traduce. Un idioma sin')
[void]$lineas.Add('//! fichero se presenta entero en inglés (ver `Language::bundle`).')
[void]$lineas.Add('')
[void]$lineas.Add('/// Los códigos que cubre la tabla, en el mismo orden que `idiomas.txt`.')
[void]$lineas.Add('///')
[void]$lineas.Add('/// Existe para la prueba que ata la tabla a la lista: sin esto, un idioma añadido a')
[void]$lineas.Add('/// `idiomas.txt` pasaría inadvertido mientras su fila siga devolviendo `None`.')
[void]$lineas.Add('// La escribe este guion con una entrada por línea, y `#[rustfmt::skip]` impide que')
[void]$lineas.Add('// rustfmt la reempaquete: si la reempaquetara, volver a generar ensuciaría el árbol.')
[void]$lineas.Add('#[rustfmt::skip]')
[void]$lineas.Add("#[cfg(test)]")
[void]$lineas.Add("pub(crate) const CODIGOS: [&str; $($codigos.Count)] = [")
foreach ($codigo in $codigos) { [void]$lineas.Add('    "' + $codigo + '",') }
[void]$lineas.Add('];')
[void]$lineas.Add('')
[void]$lineas.Add('/// El texto de los mensajes de un idioma, si ya está traducido.')
[void]$lineas.Add('///')
[void]$lineas.Add('/// Se busca por la etiqueta BCP-47, que es también el nombre del fichero: `es.ftl`,')
[void]$lineas.Add('/// `sr-Latn.ftl`.')
[void]$lineas.Add("pub(crate) fn recurso(etiqueta: &str) -> Option<&'static str> {")
[void]$lineas.Add('    match etiqueta {')
foreach ($codigo in $codigos) {
    $fichero = Join-Path $carpeta ($codigo + '.ftl')
    if (Test-Path $fichero) {
        [void]$lineas.Add('        "' + $codigo + '" => Some(include_str!("../i18n/' + $codigo + '.ftl")),')
    } else {
        [void]$lineas.Add('        "' + $codigo + '" => None,')
    }
}
[void]$lineas.Add('        _ => None,')
[void]$lineas.Add('    }')
[void]$lineas.Add('}')

# Sin marca de orden de bytes y con LF, como el resto del repositorio.
$texto = ($lineas -join "`n") + "`n"
[System.IO.File]::WriteAllText($destino, $texto, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "escrito $destino"
Write-Host "  idiomas en la tabla:  $($codigos.Count)"
Write-Host "  con traducción:       $($traducidos.Count)"
Write-Host "  sin fichero (None):   $($codigos.Count - $traducidos.Count)"
