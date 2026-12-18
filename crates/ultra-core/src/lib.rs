//! # ultra-core
//!
//! Núcleo de Ultra Creative Suite RS: el modelo de dominio y los formatos de
//! fichero, sin ninguna dependencia de interfaz, de sistema operativo ni de
//! idioma.
//!
//! Esta separación es deliberada. Las dos interfaces (Windows y Linux) y la
//! futura versión de línea de comandos consumen exactamente este crate, así que
//! el comportamiento de edición solo puede ser uno.
//!
//! De momento contiene lo que necesita Ultra Captions: el modelo de una línea
//! de subtítulo y el formato SubRip (`.srt`).

mod agrupar;
mod ass;
mod caption;
// `json` es el único módulo de formato que necesita dependencias —`serde` y `serde_json`—,
// porque es el único que guarda texto arbitrario y lo tiene que escapar bien. El porqué, entero,
// está en su cabecera.
mod json;
// `srt` sigue siendo el módulo de siempre, y `subtitulos` lo usa para el formato por
// defecto: no se duplica el analizador ni se mueve su prueba de paridad con el original.
pub(crate) mod srt;
mod subtitulos;
mod traduccion;
mod vtt;

pub use agrupar::en_lineas;
pub use caption::{CaptionEntry, CaptionWord, format_hhmmss, format_mmss_ff};
pub use srt::{export, format_timestamp, import, parse, write};
pub use subtitulos::{
    ErrorFormato, Formato, detectar_formato, exportacion_pierde_palabras, exportar, importar,
};
pub use traduccion::{
    Contexto, EncargoDeTraduccion, ErrorDeTraduccion, FalloDeTraduccion, Glosario,
    LOTE_POR_DEFECTO, Lote, ResultadoTraduccion, ResumenDeTraduccion, Tono, VENTANA_POR_DEFECTO,
    agrupar_lotes, aplicar_traduccion, construir_prompt, contexto_deslizante, mensaje_del_lote,
    parsear_respuesta,
};
