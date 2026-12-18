//! Puente entre el vocabulario del descubrimiento y el de la configuración.
//!
//! Los dos `Capability` no son el mismo concepto y **no se unifican**:
//!
//! * el del descubrimiento es un **eje sin parámetros**: ¿puede o no?
//! * el de configuración es un **requisito con parámetros** (`timestamps`,
//!   `voice_cloning`) y su nombre viaja por el canal entre procesos, así que es
//!   contrato.
//!
//! Este módulo traduce de uno a otro con la regla conservadora del proyecto: **si el
//! descubrimiento no confirma el parámetro, se mapea al mínimo confirmado**, nunca al
//! máximo plausible. Y un `Unknown` no produce nada: no se inventa un «sí» a partir de un
//! «no se pudo determinar».
//!
//! La dirección de dependencia es deliberada: `ultra-ai-capabilities` depende de
//! `ultra-ai-config`, y **nunca al revés**. Así quien solo quiera leer la configuración no
//! arrastra `reqwest`, y el puente vive en el crate que ya conoce la red.

use std::collections::{BTreeMap, BTreeSet};

use ultra_ai_config::{Capability as ConfigCapability, TimestampNeed};

use crate::discovery::DiscoveryReport;
use crate::types::{CapState, Capability as DiscoveryCapability, Tri};

/// Traduce una capacidad del descubrimiento a la de configuración, **sin parámetros
/// resueltos**.
///
/// Devuelve `None` para las tres que no tienen equivalente hoy en `ultra-ai-config`
/// (`ImageGeneration`, `ToolCalling` y `Reasoning`): no se inventan variantes allí para
/// colar un dato, porque añadirlas afecta a la interfaz y a la validación y merece su
/// propia fase.
///
/// Las de voz a texto se traducen al mínimo —`TimestampNeed::None`— a propósito: quien
/// quiera el matiz de palabra tiene
/// [`build_capabilities_for_model`], que sí mira la capacidad de marcas.
#[must_use]
pub fn from_discovery(capacidad: DiscoveryCapability) -> Option<ConfigCapability> {
    match capacidad {
        DiscoveryCapability::Vision => Some(ConfigCapability::ImageUnderstanding),
        DiscoveryCapability::SpeechToText => Some(ConfigCapability::SpeechToText {
            timestamps: TimestampNeed::None,
        }),
        DiscoveryCapability::SpeechToTextWords => Some(ConfigCapability::SpeechToText {
            timestamps: TimestampNeed::Word,
        }),
        DiscoveryCapability::TextToSpeech => Some(ConfigCapability::TextToSpeech {
            // La clonación es del proveedor, no del modelo: ver el README.
            voice_cloning: false,
        }),
        DiscoveryCapability::Embeddings => Some(ConfigCapability::Embeddings),
        DiscoveryCapability::Translation => Some(ConfigCapability::Translation),
        DiscoveryCapability::ImageGeneration
        | DiscoveryCapability::ToolCalling
        | DiscoveryCapability::Reasoning => None,
    }
}

/// Si el descubrimiento **confirmó** esa capacidad para este modelo.
///
/// Solo `Yes` cuenta. `Unknown` y `No` no: uno es «no se sabe» y el otro es «no puede», y
/// ninguno de los dos justifica escribir una capacidad en la configuración.
fn esta_confirmada(
    caps: &BTreeMap<DiscoveryCapability, CapState>,
    capacidad: DiscoveryCapability,
) -> bool {
    caps.get(&capacidad)
        .is_some_and(|estado| estado.value == Tri::Yes)
}

/// Construye el conjunto de capacidades de configuración de **un** modelo.
///
/// El colapso de parámetros es la parte que importa: `SpeechToText` entra una sola vez,
/// con marcas por palabra **solo si** el descubrimiento las confirmó, y con `None` si no.
/// Es la regla conservadora: el mínimo confirmado, no el máximo plausible.
#[must_use]
pub fn build_capabilities_for_model(
    caps: &BTreeMap<DiscoveryCapability, CapState>,
) -> BTreeSet<ConfigCapability> {
    let mut salida = BTreeSet::new();

    if esta_confirmada(caps, DiscoveryCapability::Vision) {
        salida.insert(ConfigCapability::ImageUnderstanding);
    }
    if esta_confirmada(caps, DiscoveryCapability::SpeechToText) {
        let timestamps = if esta_confirmada(caps, DiscoveryCapability::SpeechToTextWords) {
            TimestampNeed::Word
        } else {
            TimestampNeed::None
        };
        salida.insert(ConfigCapability::SpeechToText { timestamps });
    }
    if esta_confirmada(caps, DiscoveryCapability::TextToSpeech) {
        salida.insert(ConfigCapability::TextToSpeech {
            voice_cloning: false,
        });
    }
    if esta_confirmada(caps, DiscoveryCapability::Embeddings) {
        salida.insert(ConfigCapability::Embeddings);
    }
    // La traduccion no tiene matices que colapsar: si el descubrimiento la confirmo, entra tal
    // cual. Y si no la confirmo, no entra: `Unknown` no es un si timido.
    if esta_confirmada(caps, DiscoveryCapability::Translation) {
        salida.insert(ConfigCapability::Translation);
    }

    salida
}

/// Construye el mapa `modelo -> capacidades` que se guardará junto a la configuración.
///
/// **Solo entran los modelos con al menos una capacidad confirmada.** Un modelo del que
/// no se pudo confirmar nada no aporta nada a una cadena, y dejarlo con el conjunto vacío
/// daría a entender que se comprobó y no sirve, que es distinto de no haberlo podido
/// comprobar.
#[must_use]
pub fn model_capabilities_from_report(
    informe: &DiscoveryReport,
) -> BTreeMap<String, BTreeSet<ConfigCapability>> {
    informe
        .models
        .iter()
        .filter_map(|modelo| {
            let caps = build_capabilities_for_model(&modelo.caps);
            if caps.is_empty() {
                None
            } else {
                Some((modelo.id.clone(), caps))
            }
        })
        .collect()
}
