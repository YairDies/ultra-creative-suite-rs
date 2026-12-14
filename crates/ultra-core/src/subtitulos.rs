//! Los formatos de subtítulo que el programa sabe leer y escribir.
//!
//! # Por qué un módulo y no cuatro ficheros sueltos
//!
//! Los cuatro formatos cuentan lo mismo —una línea con un principio, un final y un texto— y se
//! diferencian en la cabecera, el separador de los milisegundos y las etiquetas de estilo. Tener
//! el catálogo en un solo sitio es lo que permite que el diálogo de guardar ofrezca exactamente
//! lo que se sabe escribir, y que el de importar ofrezca exactamente lo que se sabe leer: una
//! lista en cada diálogo se separa en cuanto se añade un formato, y el desajuste se ve como un
//! fichero que se puede guardar y no abrir.
//!
//! # Lo que cada formato puede y no puede
//!
//! | Formato | Palabras | Estilos | Cómo las guarda |
//! |---|---|---|---|
//! | SubRip (`.srt`) | no | no | — |
//! | WebVTT (`.vtt`) | sí | limitado | un sello de tiempo delante de cada palabra |
//! | SubStation Alpha (`.ass`) | sí | sí | karaoke: `{\k30}`, la duración en centésimas |
//! | JSON (`.json`) | sí | no | campos, sin pérdida |
//!
//! El `.srt` no guarda las marcas por palabra porque **no tiene dónde**: el formato es un índice,
//! un intervalo y texto, y nada más. Los otros tres sí las guardan, cada uno a su manera: el
//! `.vtt` escribe el instante de cada palabra entre `<` y `>` dentro del propio texto, que es la
//! extensión del formato para el karaoke por palabra; el `.ass` escribe **cuánto dura** cada
//! palabra en centésimas, que es lo que un reproductor necesita para ir resaltándola; y el JSON
//! las guarda en campos, que es lo que permite devolverlas idénticas.
//!
//! # El `.ass` lleva `{\k}` cuando la línea tiene palabras
//!
//! El karaoke del `.ass` es una duración por trozo, en centésimas: `{\k30}En {\k14}vivo`. Se
//! escribe **solo si la línea trae palabras**, porque inventar los trozos a partir del texto
//! daría un karaoke que va a destiempo, y eso es peor que no llevarlo. Cuando no las trae, el
//! texto va limpio y el reproductor lo enseña entero, que es lo que hace un `.ass` sin karaoke.
//!
//! # El espacio entre palabras va al final de la palabra anterior
//!
//! Es la convención del modelo: `"Hola "` y `"mundo"`, y no `"Hola"` y `" mundo"`. Los formatos
//! que guardan las palabras lo respetan —el sello del `.vtt` y la etiqueta del `.ass` van
//! **entre** las dos, después del espacio—, porque moverlo cambiaría el texto de cada palabra al
//! leerlo y la ida y vuelta dejaría de ser exacta. Cuando el espacio no está por ninguno de los
//! dos lados se escribe uno, y solo entonces: ni se duplica ni se recorta.
//!
//! # El JSON necesita `serde`, y los otros tres no
//!
//! Un JSON guarda texto arbitrario —comillas, acentos, emoji, barras invertidas— y escribirlo a
//! mano es donde más caro se paga un fallo: un carácter mal escapado no estropea una línea,
//! estropea el fichero entero, y no se nota hasta que alguien lo abre. SubRip, WebVTT y ASS son
//! formatos de línea y texto plano, que este crate escribe sin ninguna dependencia, y así se
//! quedan: el JSON las trae, y solo para él.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use crate::CaptionEntry;
use crate::{ass, json, srt, vtt};

/// Los formatos que el programa sabe leer y escribir.
///
/// El orden es el del diálogo, y el primero es el de por defecto: SubRip, que es el que
/// entiende todo el mundo y el que la aplicación escribía antes de tener más.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// SubRip (`.srt`): el de siempre.
    Srt,
    /// WebVTT (`.vtt`): el de la web, con cabecera y puntos en los milisegundos.
    Vtt,
    /// SubStation Alpha (`.ass`): el de los reproductores de vídeo, con estilos y karaoke.
    Ass,
    /// JSON (`.json`): el de esta casa, que es el único que no pierde nada.
    Json,
}

impl Formato {
    /// Todos los formatos, en el orden en que se ofrecen.
    pub const TODOS: [Self; 4] = [Self::Srt, Self::Vtt, Self::Ass, Self::Json];

    /// El de por defecto, que es el primero de la lista.
    #[must_use]
    pub const fn por_defecto() -> Self {
        Self::Srt
    }

    /// La extensión sin punto, que es lo que piden los diálogos del sistema.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Ass => "ass",
            Self::Json => "json",
        }
    }

    /// El nombre corto del formato, que es su nombre propio y no se traduce.
    #[must_use]
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Srt => "SRT",
            Self::Vtt => "VTT",
            Self::Ass => "ASS",
            Self::Json => "JSON",
        }
    }

    /// El formato que corresponde a una extensión, sin punto y sin distinguir mayúsculas.
    ///
    /// `.ssa` es el nombre viejo de SubStation Alpha —la versión 4 sin el `+`—: es el mismo
    /// formato con otra extensión, y un fichero con ella se lee y se escribe igual.
    #[must_use]
    pub fn desde_extension(extension: &str) -> Option<Self> {
        if extension.eq_ignore_ascii_case("ssa") {
            return Some(Self::Ass);
        }

        Self::TODOS
            .into_iter()
            .find(|formato| formato.extension().eq_ignore_ascii_case(extension))
    }

    /// Adivina el formato de un texto por su extensión y, si esa no dice nada, por el contenido.
    ///
    /// La extensión manda porque es lo que el usuario eligió al guardar o al abrir: un `.ass`
    /// con texto de `.srt` dentro se lee como `.ass`, que es lo que dice su nombre. El contenido
    /// solo decide cuando no hay extensión o no es de las que se conocen, y es lo que hace que un
    /// `.txt` con un `.vtt` dentro no se quede sin abrir.
    #[must_use]
    pub fn detectar_formato(texto: &str, extension: Option<&str>) -> Option<Self> {
        if let Some(formato) = extension.and_then(Self::desde_extension) {
            return Some(formato);
        }

        Self::por_contenido(texto)
    }

    /// El formato que dice el texto, o `None` si no dice ninguno.
    fn por_contenido(texto: &str) -> Option<Self> {
        let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
        // Solo cuentan las líneas que tienen algo: un fichero puede empezar por una línea en
        // blanco, y el BOM ya se ha quitado.
        let lineas: Vec<&str> = texto
            .lines()
            .map(str::trim)
            .filter(|linea| !linea.is_empty())
            .collect();
        let primera = *lineas.first()?;

        // El `.vtt` empieza por su cabecera, que el formato exige.
        if primera == "WEBVTT" || primera.starts_with("WEBVTT ") || primera.starts_with("WEBVTT\t")
        {
            return Some(Self::Vtt);
        }

        // El `.ass` declara la sección de información del guion.
        if primera.contains("[Script Info]") {
            return Some(Self::Ass);
        }

        // El `.srt` lleva el índice de la entrada delante de su línea de tiempos. Se busca el
        // par —número, línea con `-->`— y no la primera línea sola: el fichero empieza por el
        // índice, así que la firma son **dos** líneas.
        if lineas
            .windows(2)
            .any(|par| es_indice(par[0]) && par[1].contains("-->"))
        {
            return Some(Self::Srt);
        }

        // Un JSON de subtítulos: el objeto y una de sus dos claves. Se busca en todo el texto y
        // no solo en la primera línea porque un documento con sangrado tiene la llave `{` sola
        // en su línea.
        if primera.starts_with('{')
            && (texto.contains("\"captions\"") || texto.contains("\"version\""))
        {
            return Some(Self::Json);
        }

        None
    }

    /// Lo que se escribe en un fichero con este formato.
    #[must_use]
    pub fn componer(self, captions: &[CaptionEntry]) -> String {
        match self {
            Self::Srt => srt::write(captions),
            Self::Vtt => vtt::write(captions),
            Self::Ass => ass::write(captions),
            Self::Json => json::write(captions),
        }
    }

    /// Lo que se lee de un fichero con este formato.
    ///
    /// Un fichero que no se entiende da una lista vacía, que se ve. Quien necesite el motivo
    /// —el JSON puede fallar, y dice por qué— usa [`Formato::analizar_con_error`].
    #[must_use]
    pub fn analizar(self, texto: &str) -> Vec<CaptionEntry> {
        self.analizar_con_error(texto).unwrap_or_default()
    }

    /// Lo mismo, con el motivo del fallo cuando lo hay.
    ///
    /// Solo el JSON falla: los otros tres son formatos de línea, y en ellos un fichero que no se
    /// entiende se lee como una lista vacía en vez de como un error, que es lo que se hacía antes
    /// de que existiera el JSON.
    ///
    /// # Errors
    ///
    /// Devuelve [`ErrorFormato`] si el texto es un JSON que no se puede leer.
    pub fn analizar_con_error(self, texto: &str) -> Result<Vec<CaptionEntry>, ErrorFormato> {
        Ok(match self {
            Self::Srt => srt::parse(texto),
            Self::Vtt => vtt::parse(texto),
            Self::Ass => ass::parse(texto),
            Self::Json => json::parse(texto)?,
        })
    }
}

/// Adivina el formato de un texto, igual que [`Formato::detectar_formato`].
///
/// Suelta, para quien tiene el texto delante y no necesita nombrar el tipo para preguntar qué es.
#[must_use]
pub fn detectar_formato(texto: &str, extension: Option<&str>) -> Option<Formato> {
    Formato::detectar_formato(texto, extension)
}

/// Si exportar estas líneas a este formato **pierde** las marcas por palabra.
///
/// # Por qué vive aquí y no en cada interfaz
///
/// Es una propiedad del formato y del documento, no de la ventana: con dos interfaces —hay dos—
/// la condición se escribe una vez y no puede divergir. Si algún día se añadiera otro formato que
/// descarta las palabras, se toca este sitio y las dos se enteran.
///
/// El SubRip es el único que las pierde: el formato es un índice, un intervalo y un texto, y no
/// tiene dónde escribir de quién es cada palabra. Los otros tres sí las guardan, cada uno a su
/// manera.
///
/// Es **la condición exacta**: un documento sin palabras no pierde nada al escribirse como
/// SubRip, y avisar entonces sería ruido que enseña a ignorar el aviso.
#[must_use]
pub fn exportacion_pierde_palabras(captions: &[CaptionEntry], formato: Formato) -> bool {
    matches!(formato, Formato::Srt) && captions.iter().any(|linea| !linea.words.is_empty())
}

/// Si una línea es el índice numérico de una entrada de SubRip.
fn es_indice(linea: &str) -> bool {
    !linea.is_empty() && linea.bytes().all(|byte| byte.is_ascii_digit())
}

/// Por qué no se pudo leer un texto.
///
/// Solo el JSON puede fallar, y estos motivos están escritos para que quien los lea sepa qué
/// hacer con el fichero: distinguen «está mal» de «es de una versión que no se entiende».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorFormato {
    /// El texto no es el JSON que el formato define: la sintaxis falla, falta la lista de
    /// líneas, o un tiempo no es un número de milisegundos que se pueda usar.
    JsonInvalido(String),
    /// El JSON declara una versión que no es un número entero.
    VersionNoEntera { declarada: String },
    /// El JSON declara una versión que este programa no sabe leer.
    VersionNoSoportada { declarada: String },
}

impl fmt::Display for ErrorFormato {
    fn fmt(&self, salida: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::JsonInvalido(detalle) => {
                write!(salida, "el JSON de subtítulos no se pudo leer: {detalle}")
            }
            Self::VersionNoEntera { declarada } => write!(
                salida,
                "la versión del JSON ({declarada}) no es un número entero: este formato numera sus versiones con enteros, y hoy escribe y lee la {}",
                json::VERSION
            ),
            Self::VersionNoSoportada { declarada } => write!(
                salida,
                "el fichero es un JSON de subtítulos de la versión {declarada} y este programa solo entiende la {}: actualiza el programa para abrirlo, o vuelve a exportarlo con la versión {}",
                json::VERSION,
                json::VERSION
            ),
        }
    }
}

impl std::error::Error for ErrorFormato {}

impl From<ErrorFormato> for io::Error {
    fn from(error: ErrorFormato) -> Self {
        // El fichero está, y no es lo que dice ser: eso es un dato inválido, no un fallo del
        // disco. Quien lo recoja enseña el mensaje tal cual, que para eso está escrito.
        io::Error::new(io::ErrorKind::InvalidData, error)
    }
}

/// Si entre lo ya escrito y lo que viene detrás hace falta un espacio de separación.
///
/// La convención del modelo pone el espacio al final de la palabra anterior, así que solo se
/// escribe cuando **no está por ninguno de los dos lados**: no se duplica el que ya hay ni se mete
/// otro donde el texto ya separa. Es la regla que hace que el texto de cada palabra vuelva igual
/// al leerlo.
pub(crate) fn separador_necesario(escrito: &str, siguiente: &str) -> bool {
    let Some(anterior) = escrito.chars().next_back() else {
        // El principio de la línea no lleva separador delante.
        return false;
    };
    let Some(posterior) = siguiente.chars().next() else {
        // Una palabra vacía no separa nada de nada.
        return false;
    };

    !anterior.is_whitespace() && !posterior.is_whitespace()
}

/// Junta el texto de las palabras con la convención del modelo.
///
/// Es lo que hace falta al **leer** un formato que guarda duraciones en vez de texto —el `.ass`—
/// y al reconstruir el `text` de la línea a partir de sus palabras.
pub(crate) fn juntar_palabras<'a, I: IntoIterator<Item = &'a str>>(palabras: I) -> String {
    let mut unido = String::new();

    for texto in palabras {
        if separador_necesario(&unido, texto) {
            unido.push(' ');
        }
        unido.push_str(texto);
    }

    unido
}

/// Escribe las líneas en un fichero, en el formato indicado.
///
/// El texto se escribe en UTF-8 sin marca de orden de bytes, que es lo que espera cualquiera de
/// los cuatro formatos y lo que hace que un fichero escrito en Windows se abra igual en Linux.
/// Los finales de línea son los del formato: `CRLF` en SubRip, y `LF` en el resto.
///
/// # Errors
///
/// Devuelve el error del sistema de ficheros tal cual: quien llama decide cómo contarlo.
pub fn exportar(
    path: impl AsRef<Path>,
    formato: Formato,
    captions: &[CaptionEntry],
) -> io::Result<()> {
    fs::write(path, formato.componer(captions))
}

/// Lee un fichero de subtítulos.
///
/// El formato sale de la extensión y, si la extensión no dice nada, del contenido. Cuando no se
/// reconoce ninguna de las dos cosas se cae al formato por defecto —SubRip—, que es lo que se
/// hacía antes de mirar el contenido: devuelve una lista vacía, que se ve, en vez de un error que
/// no explica nada. El JSON **sí** falla con un mensaje, porque ahí un error sí explica algo: que
/// el fichero está mal, o que es de una versión que no se entiende.
///
/// El fichero se lee siempre como texto UTF-8. Un `.srt` de Windows con los acentos en `cp1252`
/// no se lee: adivinar la codificación acierta casi siempre y estropea los acentos las veces que
/// no.
///
/// # Errors
///
/// Devuelve el error del sistema de ficheros, y el del formato —con el motivo— si el fichero es
/// un JSON que no se puede leer.
pub fn importar(path: impl AsRef<Path>) -> io::Result<Vec<CaptionEntry>> {
    let path = path.as_ref();
    let extension = path.extension().and_then(|extension| extension.to_str());

    // Siempre como texto: la detección por contenido necesita el texto entero, y leerlo dos
    // veces para adivinar el formato primero sería leer el doble por nada.
    let texto = fs::read_to_string(path)?;
    let formato = Formato::detectar_formato(&texto, extension).unwrap_or_else(Formato::por_defecto);

    formato.analizar_con_error(&texto).map_err(io::Error::from)
}
