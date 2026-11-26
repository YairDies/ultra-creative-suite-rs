//! Capacidades: lo que la suite pide, no quién lo sirve.

use serde::{Deserialize, Serialize};

/// Qué hace falta exactamente, con los matices que cambian de proveedor.
///
/// Los matices no son adorno: un modelo que transcribe sin marcas de tiempo no
/// sirve para subtitular, y un TTS sin clonación no sirve para doblar una voz
/// concreta. Si la capacidad no los llevara, el enrutado elegiría un proveedor que
/// responde 200 y no sirve para el trabajo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Capability {
    /// Voz a texto.
    SpeechToText { timestamps: TimestampNeed },
    /// Texto a voz.
    TextToSpeech { voice_cloning: bool },
    /// Comprender una imagen.
    ImageUnderstanding,
    /// Comprender un vídeo, con un tope opcional de duración en minutos.
    VideoUnderstanding { max_minutes: Option<u32> },
    /// Generar texto.
    TextGeneration,
    /// Vectores para búsqueda o agrupación.
    Embeddings,
}

/// Cuánta resolución temporal hace falta en una transcripción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TimestampNeed {
    /// No hacen falta tiempos: basta el texto.
    None,
    /// Un tiempo por línea, que es lo que necesita un SRT.
    Segment,
    /// Palabra a palabra, para resaltar o para un editor fino.
    Word,
}

impl Capability {
    /// Nombre estable, para el registro y para la línea de órdenes.
    ///
    /// Se construye a mano y no con `Debug`, porque este nombre viaja en el
    /// contrato entre procesos: cambiarlo rompe a los clientes, y `Debug` no
    /// promete estabilidad.
    #[must_use]
    pub fn slug(&self) -> String {
        match self {
            Self::SpeechToText { timestamps } => match timestamps {
                TimestampNeed::None => "speech-to-text".to_string(),
                TimestampNeed::Segment => "speech-to-text+segment".to_string(),
                TimestampNeed::Word => "speech-to-text+word".to_string(),
            },
            Self::TextToSpeech {
                voice_cloning: false,
            } => "text-to-speech".to_string(),
            Self::TextToSpeech {
                voice_cloning: true,
            } => "text-to-speech+cloning".to_string(),
            Self::ImageUnderstanding => "image-understanding".to_string(),
            Self::VideoUnderstanding { max_minutes: None } => "video-understanding".to_string(),
            Self::VideoUnderstanding {
                max_minutes: Some(minutos),
            } => format!("video-understanding+{minutos}m"),
            Self::TextGeneration => "text-generation".to_string(),
            Self::Embeddings => "embeddings".to_string(),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_nombre_distingue_los_matices() {
        // Dos subtitulados que no son el mismo trabajo no pueden compartir nombre:
        // si lo compartieran, el registro los trataría como una sola capacidad.
        let sin_tiempos = Capability::SpeechToText {
            timestamps: TimestampNeed::None,
        };
        let por_palabra = Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        };
        assert_ne!(sin_tiempos, por_palabra);
        assert_ne!(sin_tiempos.slug(), por_palabra.slug());
        assert_eq!(por_palabra.slug(), "speech-to-text+word");
    }

    #[test]
    fn el_video_distingue_el_tope_de_duracion() {
        let libre = Capability::VideoUnderstanding { max_minutes: None };
        let corto = Capability::VideoUnderstanding {
            max_minutes: Some(5),
        };
        assert_ne!(libre, corto);
        assert_eq!(corto.slug(), "video-understanding+5m");
    }
}
