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
mod caption;
mod srt;

pub use agrupar::en_lineas;
pub use caption::{CaptionEntry, CaptionWord, format_hhmmss, format_mmss_ff};
pub use srt::{export, format_timestamp, import, parse, write};
