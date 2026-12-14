//! Lectura y escritura del formato JSON interno.
//!
//! # Por qué este formato tiene dependencias y los otros tres no
//!
//! Un JSON guarda texto arbitrario: comillas, acentos, emoji, barras invertidas y saltos de
//! línea. Escribir eso a mano es donde más caro se paga un fallo, porque un carácter mal
//! escapado no estropea una línea: estropea **el fichero entero**, y no se nota hasta que
//! alguien lo abre. SubRip, WebVTT y ASS son formatos de línea y texto plano, y este crate ya
//! los escribe sin ninguna dependencia; por eso `serde` y `serde_json` entran aquí y no allí.
//!
//! # La versión va delante
//!
//! `{ "version": 1, "captions": [...] }`. Un fichero **sin** `version` se lee como la 1: los
//! primeros documentos que se guardaron no la llevaban, y rechazarlos dejaría ilegibles los
//! ficheros que ya existen. Un entero mayor que el que este programa conoce **no** se lee, y se
//! dice por qué: leerlo adivinando con campos que pueden significar otra cosa es como se
//! estropea un fichero sin que nadie se entere.
//!
//! # Los tiempos son milisegundos enteros
//!
//! `"start": 1500` son un segundo y medio. La unidad es **siempre** el milisegundo —`Duration`
//! guarda nanosegundos, así que un entero de milisegundos no pierde nada— y al leer se acepta
//! también un real, que es el mismo instante con más precisión (`1500.5`), nunca otra unidad:
//! adivinar si un número son segundos o milisegundos es como se lee mal un fichero entero.

use std::time::Duration;

use serde::{Deserialize, Deserializer, Serialize};

use crate::caption::{CaptionEntry, CaptionWord};
use crate::subtitulos::ErrorFormato;

/// La versión del formato que este programa escribe.
pub(crate) const VERSION: u32 = 1;

/// Escribe las líneas como un documento JSON.
///
/// La salida es la misma en Windows y en Linux: los finales de línea son `LF` y el sangrado lo
/// pone `serde_json`, que no depende del sistema operativo.
#[must_use]
pub(crate) fn write(captions: &[CaptionEntry]) -> String {
    let documento = Documento {
        version: VERSION,
        captions: captions.iter().map(Linea::de).collect(),
    };

    // No puede fallar: el documento es de números, cadenas y listas, y `Serialize` no falla
    // para ellos. Se escribe `expect` —en vez de un valor por defecto— para que, si algún día
    // deja de ser cierto, se sepa, en vez de guardar un fichero a medias en silencio.
    let mut texto = serde_json::to_string_pretty(&documento)
        .expect("un documento de números y cadenas siempre se puede escribir");
    // Un fichero de texto acaba en salto de línea, como los otros tres formatos.
    texto.push('\n');
    texto
}

/// Lee un documento JSON.
///
/// # Errors
///
/// Devuelve [`ErrorFormato::JsonInvalido`] si el texto no es el JSON que el formato define,
/// [`ErrorFormato::VersionNoEntera`] si la versión no es un número entero, y
/// [`ErrorFormato::VersionNoSoportada`] si es un entero que este programa no entiende.
pub(crate) fn parse(texto: &str) -> Result<Vec<CaptionEntry>, ErrorFormato> {
    // Un fichero guardado en Windows puede empezar por la marca de orden de bytes, y el
    // analizador de JSON no la admite. Se descarta aquí, como en los otros tres formatos.
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);

    let documento: DocumentoEntrada = serde_json::from_str(texto)
        .map_err(|error| ErrorFormato::JsonInvalido(error.to_string()))?;

    version_entendida(&documento.version)?;

    documento
        .captions
        .into_iter()
        .map(LineaEntrada::a_entrada)
        .collect()
}

/// Comprueba que la versión declarada es la que este programa entiende.
///
/// La versión se mira **a mano** y no con un `u32` de `serde` porque hay que distinguir tres
/// cosas que un error de tipos no distingue: que no venga —se asume la 1—, que venga y no sea un
/// entero, y que sea un entero que este programa no sabe leer.
fn version_entendida(declarada: &Option<serde_json::Value>) -> Result<(), ErrorFormato> {
    let Some(declarada) = declarada else {
        // Sin `version` se asume la 1, que es la que se escribía antes de que la hubiera.
        return Ok(());
    };

    let Some(entero) = declarada.as_u64() else {
        return Err(ErrorFormato::VersionNoEntera {
            declarada: declarada.to_string(),
        });
    };

    if entero == u64::from(VERSION) {
        return Ok(());
    }

    Err(ErrorFormato::VersionNoSoportada {
        declarada: declarada.to_string(),
    })
}

/// Los milisegundos enteros de un instante.
///
/// Se saturan en vez de dar la vuelta: una línea de más de quinientos millones de años no es un
/// caso que haya que acertar, pero tampoco uno que deba escribir mal los tiempos que sí existen.
fn milisegundos(t: Duration) -> u64 {
    u64::try_from(t.as_millis()).unwrap_or(u64::MAX)
}

// ── Lo que se escribe ───────────────────────────────────────────────────────

/// El documento tal y como se escribe.
#[derive(Serialize)]
struct Documento {
    version: u32,
    captions: Vec<Linea>,
}

/// Una línea del documento, con los tiempos en milisegundos enteros.
#[derive(Serialize)]
struct Linea {
    start: u64,
    end: u64,
    text: String,
    words: Vec<Palabra>,
}

/// Una palabra del documento, con los tiempos en milisegundos enteros.
#[derive(Serialize)]
struct Palabra {
    start: u64,
    end: u64,
    text: String,
}

impl Linea {
    /// La línea del documento que corresponde a una entrada.
    fn de(entrada: &CaptionEntry) -> Self {
        Self {
            start: milisegundos(entrada.start),
            end: milisegundos(entrada.end),
            text: entrada.text.clone(),
            words: entrada.words.iter().map(Palabra::de).collect(),
        }
    }
}

impl Palabra {
    /// La palabra del documento que corresponde a una palabra del modelo.
    fn de(palabra: &CaptionWord) -> Self {
        Self {
            start: milisegundos(palabra.start),
            end: milisegundos(palabra.end),
            text: palabra.text.clone(),
        }
    }
}

// ── Lo que se lee ───────────────────────────────────────────────────────────

/// El documento tal y como se lee.
#[derive(Deserialize)]
struct DocumentoEntrada {
    /// La versión, tal cual venía, para poder decir **cuál** trae cuando no vale.
    ///
    /// Se lee como valor crudo —ver [`leer_cruda`]— porque un `null` explícito tiene que ser un
    /// error, y con un `Option` a secas serde lo convertiría en «no venía».
    #[serde(default, deserialize_with = "leer_cruda")]
    version: Option<serde_json::Value>,
    captions: Vec<LineaEntrada>,
}

/// Una línea leída.
#[derive(Deserialize)]
struct LineaEntrada {
    start: Milisegundos,
    end: Milisegundos,
    text: String,
    /// Al leer son opcionales: un documento escrito a mano no tiene por qué repetir
    /// `"words": []` en todas las líneas. Al escribir sí se ponen siempre, para que la forma
    /// del fichero sea una sola.
    #[serde(default)]
    words: Vec<PalabraEntrada>,
}

/// Una palabra leída.
#[derive(Deserialize)]
struct PalabraEntrada {
    start: Milisegundos,
    end: Milisegundos,
    text: String,
}

/// Lee un valor tal cual, sin que `Option` convierta un `null` explícito en «no venía».
///
/// Es la diferencia entre un fichero que no lleva `version` —se lee como la 1— y uno que pone
/// `"version": null`, que es una versión que no es un número entero y por lo tanto un error.
fn leer_cruda<'de, D>(deserializador: D) -> Result<Option<serde_json::Value>, D::Error>
where
    D: Deserializer<'de>,
{
    serde_json::Value::deserialize(deserializador).map(Some)
}

/// Un instante en milisegundos: se acepta entero o real.
///
/// El real no cambia de unidad, es el mismo instante con más precisión: `1500.5` son un segundo y
/// medio. Adivinar otra unidad —segundos, fotogramas, lo que sea— es como se lee mal un fichero
/// entero sin que nadie se entere.
#[derive(Deserialize)]
struct Milisegundos(f64);

impl LineaEntrada {
    /// La entrada del modelo que corresponde a esta línea.
    fn a_entrada(self) -> Result<CaptionEntry, ErrorFormato> {
        let start = self.start.a_duracion("el principio de una línea")?;
        let end = self.end.a_duracion("el fin de una línea")?;
        let words = self
            .words
            .into_iter()
            .map(PalabraEntrada::a_palabra)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(CaptionEntry::new(start, end, self.text).con_palabras(words))
    }
}

impl PalabraEntrada {
    /// La palabra del modelo que corresponde a esta palabra.
    fn a_palabra(self) -> Result<CaptionWord, ErrorFormato> {
        Ok(CaptionWord::new(
            self.start.a_duracion("el principio de una palabra")?,
            self.end.a_duracion("el fin de una palabra")?,
            self.text,
        ))
    }
}

impl Milisegundos {
    /// La duración de este instante, o el motivo por el que no la tiene.
    ///
    /// Un tiempo negativo no existe —una línea no empieza antes de cero— y un real se convierte
    /// **sin redondear**: `1500.5` son 1 500 milisegundos y medio, no 1 500 ni 1 501.
    fn a_duracion(self, donde: &str) -> Result<Duration, ErrorFormato> {
        Duration::try_from_secs_f64(self.0 / 1_000.0).map_err(|_| {
            ErrorFormato::JsonInvalido(format!(
                "{donde} no es un número de milisegundos que se pueda usar: {}",
                self.0
            ))
        })
    }
}
