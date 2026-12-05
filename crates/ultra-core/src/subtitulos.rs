//! Los formatos de subtítulo que el programa sabe leer y escribir.
//!
//! # Por qué un módulo y no tres ficheros sueltos
//!
//! Los tres formatos cuentan lo mismo —una línea con un principio, un final y un texto— y se
//! diferencian en la cabecera, el separador de los milisegundos y las etiquetas de estilo. Tener
//! el catálogo en un solo sitio es lo que permite que el diálogo de guardar ofrezca exactamente
//! lo que se sabe escribir, y que el de importar ofrezca exactamente lo que se sabe leer: una
//! lista en cada diálogo se separa en cuanto se añade un formato, y el desajuste se ve como un
//! fichero que se puede guardar y no abrir.
//!
//! # Lo que cada formato puede y no puede
//!
//! | Formato | Palabras | Estilos | Karaoke |
//! |---|---|---|---|
//! | SubRip (`.srt`) | no | no | no |
//! | WebVTT (`.vtt`) | no | limitado | sí, con etiquetas de tiempo |
//! | SubStation Alpha (`.ass`) | no | sí | sí, con `{\k}` |
//!
//! Ninguno guarda las marcas por palabra, y no es un olvido: el `.srt` no tiene dónde, y el `.ass`
//! las guarda como karaoke, que es un tiempo por sílaba y no por palabra. Las palabras se usan
//! para editar y para ajustar los cortes, no para guardar.
//!
//! # El `.ass` lleva `{\k}` cuando la línea tiene palabras
//!
//! El karaoke del `.ass` es una duración por trozo, en centésimas: `{\k30}En {\k14}vivo`. Se
//! escribe **solo si la línea trae palabras**, porque inventar los trozos a partir del texto
//! daría un karaoke que va a destiempo, y eso es peor que no llevarlo. Cuando no las trae, el
//! texto va limpio y el reproductor lo enseña entero, que es lo que hace un `.ass` sin karaoke.

use std::fs;
use std::io;
use std::path::Path;

use crate::CaptionEntry;
use crate::{ass, srt, vtt};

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
}

impl Formato {
    /// Todos los formatos, en el orden en que se ofrecen.
    pub const TODOS: [Self; 3] = [Self::Srt, Self::Vtt, Self::Ass];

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
        }
    }

    /// El nombre corto del formato, que es su nombre propio y no se traduce.
    #[must_use]
    pub const fn nombre(self) -> &'static str {
        match self {
            Self::Srt => "SRT",
            Self::Vtt => "VTT",
            Self::Ass => "ASS",
        }
    }

    /// El formato que corresponde a una extensión, sin punto y sin distinguir mayúsculas.
    #[must_use]
    pub fn desde_extension(extension: &str) -> Option<Self> {
        Self::TODOS
            .into_iter()
            .find(|formato| formato.extension().eq_ignore_ascii_case(extension))
    }

    /// Lo que se escribe en un fichero con este formato.
    #[must_use]
    pub fn componer(self, captions: &[CaptionEntry]) -> String {
        match self {
            Self::Srt => srt::write(captions),
            Self::Vtt => vtt::write(captions),
            Self::Ass => ass::write(captions),
        }
    }

    /// Lo que se lee de un fichero con este formato.
    #[must_use]
    pub fn analizar(self, texto: &str) -> Vec<CaptionEntry> {
        match self {
            Self::Srt => srt::parse(texto),
            Self::Vtt => vtt::parse(texto),
            Self::Ass => ass::parse(texto),
        }
    }
}

/// Escribe las líneas en un fichero, en el formato indicado.
///
/// El texto se escribe en UTF-8 sin marca de orden de bytes, que es lo que espera cualquiera de
/// los tres formatos y lo que hace que un fichero escrito en Windows se abra igual en Linux.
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

/// Lee un fichero de subtítulos, adivinando el formato por su extensión.
///
/// Si la extensión no es de ninguno de los que se saben leer, se prueba el SubRip: es el que
/// más abunda y el que menos daño hace si el fichero resulta no serlo de verdad —devuelve una
/// lista vacía, que se ve, en vez de un error que no explica nada—.
///
/// # Errors
///
/// Devuelve el error del sistema de ficheros tal cual.
pub fn importar(path: impl AsRef<Path>) -> io::Result<Vec<CaptionEntry>> {
    let path = path.as_ref();
    let formato = path
        .extension()
        .and_then(|extension| extension.to_str())
        .and_then(Formato::desde_extension)
        .unwrap_or_else(Formato::por_defecto);
    let texto = fs::read_to_string(path)?;
    Ok(formato.analizar(&texto))
}
