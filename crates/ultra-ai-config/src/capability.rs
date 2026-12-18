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
    /// Traducir texto de un idioma a otro conservando la estructura del subtítulo.
    ///
    /// **Sin matices**, y no por dejarlo a medias: el trabajo que se le va a pedir es el mismo
    /// siempre —líneas de subtítulo de un idioma a otro, en un formato concreto—, y el glosario
    /// o el tono son parámetros de la **petición**, no de la capacidad. Si algún día hay dos
    /// formas de traducir que no se puedan pedir con los mismos parámetros, se separan entonces,
    /// como ya pasa con los tiempos de la transcripción.
    Translation,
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
            Self::Translation => "translation".to_string(),
        }
    }

    /// El camino de vuelta: de un nombre a la capacidad.
    ///
    /// Hace falta porque el nombre es lo que viaja por el canal: quien pregunta desde
    /// otro proceso no puede mandar un enumerado de Rust. Devuelve `None` si el
    /// nombre no es de este contrato, que es lo que permite contestar «no conozco esa
    /// capacidad» en vez de adivinar.
    #[must_use]
    pub fn from_slug(nombre: &str) -> Option<Self> {
        let nombre = nombre.trim();
        if let Some(minutos) = nombre.strip_prefix("video-understanding+") {
            let minutos = minutos.strip_suffix('m')?;
            return minutos
                .parse()
                .ok()
                .map(|max_minutes| Self::VideoUnderstanding {
                    max_minutes: Some(max_minutes),
                });
        }

        match nombre {
            "speech-to-text" => Some(Self::SpeechToText {
                timestamps: TimestampNeed::None,
            }),
            "speech-to-text+segment" => Some(Self::SpeechToText {
                timestamps: TimestampNeed::Segment,
            }),
            "speech-to-text+word" => Some(Self::SpeechToText {
                timestamps: TimestampNeed::Word,
            }),
            "text-to-speech" => Some(Self::TextToSpeech {
                voice_cloning: false,
            }),
            "text-to-speech+cloning" => Some(Self::TextToSpeech {
                voice_cloning: true,
            }),
            "image-understanding" => Some(Self::ImageUnderstanding),
            "video-understanding" => Some(Self::VideoUnderstanding { max_minutes: None }),
            "text-generation" => Some(Self::TextGeneration),
            "embeddings" => Some(Self::Embeddings),
            "translation" => Some(Self::Translation),
            _ => None,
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

    #[test]
    fn el_nombre_va_y_vuelve_sin_perder_nada() {
        // Es lo que viaja por el canal: si esto no cuadra, una aplicación pediría una
        // capacidad y le contestarían sobre otra.
        let todas = [
            Capability::SpeechToText {
                timestamps: TimestampNeed::None,
            },
            Capability::SpeechToText {
                timestamps: TimestampNeed::Segment,
            },
            Capability::SpeechToText {
                timestamps: TimestampNeed::Word,
            },
            Capability::TextToSpeech {
                voice_cloning: false,
            },
            Capability::TextToSpeech {
                voice_cloning: true,
            },
            Capability::ImageUnderstanding,
            Capability::VideoUnderstanding { max_minutes: None },
            Capability::VideoUnderstanding {
                max_minutes: Some(5),
            },
            Capability::TextGeneration,
            Capability::Embeddings,
            Capability::Translation,
        ];
        for capacidad in todas {
            let nombre = capacidad.slug();
            assert_eq!(
                Capability::from_slug(&nombre),
                Some(capacidad.clone()),
                "no volvió la misma capacidad para {nombre}"
            );
        }
    }

    #[test]
    fn un_nombre_desconocido_no_se_adivina() {
        // «Otra cosa» no es una capacidad nuestra, y decirlo es mejor que inventarla.
        assert_eq!(Capability::from_slug("traducir-a-marte"), None);
        assert_eq!(Capability::from_slug("video-understanding+mucho"), None);
    }

    #[test]
    fn traduccion_se_llama_translation_y_va_y_vuelve() {
        // El nombre viaja por el canal entre procesos: si no cuadra en los dos sentidos, una
        // aplicación pide traducir y le contestan sobre otra cosa.
        assert_eq!(Capability::Translation.slug(), "translation");
        assert_eq!(
            Capability::from_slug("translation"),
            Some(Capability::Translation)
        );
    }

    #[test]
    fn translation_no_admite_matices_pegados() {
        // Un nombre con sufijo es de otro contrato: adivinarlo daría por buena una capacidad que
        // no se pidió.
        assert_eq!(Capability::from_slug("translation+foo"), None);
        assert_eq!(Capability::from_slug("translation+glossary"), None);
    }
}
