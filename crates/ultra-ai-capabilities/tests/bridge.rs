//! El puente entre los dos vocabularios: pruebas puras, sin red.
//!
//! Lo que se comprueba aqui es la **regla conservadora**: de lo que el descubrimiento no
//! confirmo no se escribe nada, y los parametros se colapsan al minimo confirmado. Es la
//! diferencia entre una cadena que promete lo que puede cumplir y una que promete de mas.

use std::collections::{BTreeMap, BTreeSet};

use ultra_ai_capabilities::{
    CapState, Capability, DiscoveryReport, ModelCapabilities, Tri, Verdict,
    build_capabilities_for_model, from_discovery, model_capabilities_from_report,
};
use ultra_ai_config::{Capability as ConfigCapability, TimestampNeed};

/// Un estado con el valor pedido, por la via de verdad (`apply_verdict`), para no
/// construir a mano algo que en produccion se rellena de otra forma.
fn estado(valor: Tri) -> CapState {
    let mut estado = CapState::default();
    match valor {
        Tri::Yes => estado.apply_verdict(Verdict::Yes, "prueba"),
        Tri::No => estado.apply_verdict(Verdict::No, "prueba"),
        Tri::Unknown => {}
    }
    estado
}

/// Los estados de un modelo, a partir de los pares que interesen.
fn caps(pares: &[(Capability, Tri)]) -> BTreeMap<Capability, CapState> {
    let mut mapa = BTreeMap::new();
    // Todas empiezan desconocidas, como en el descubrimiento de verdad.
    for capacidad in ultra_ai_capabilities::ALL_CAPABILITIES {
        mapa.insert(*capacidad, CapState::default());
    }
    for (capacidad, valor) in pares {
        mapa.insert(*capacidad, estado(*valor));
    }
    mapa
}

#[test]
fn la_vision_se_traduce_a_comprension_de_imagenes() {
    assert_eq!(
        from_discovery(Capability::Vision),
        Some(ConfigCapability::ImageUnderstanding)
    );
}

#[test]
fn las_marcas_por_palabra_se_traducen_al_matiz_de_palabra() {
    assert_eq!(
        from_discovery(Capability::SpeechToTextWords),
        Some(ConfigCapability::SpeechToText {
            timestamps: TimestampNeed::Word
        })
    );
}

#[test]
fn lo_que_la_configuracion_no_tiene_no_se_inventa() {
    // Las tres que no existen en ultra-ai-config devuelven None en vez de forzar una
    // variante que no esta: anadirla afecta a la interfaz y merece su propia fase.
    assert_eq!(from_discovery(Capability::ToolCalling), None);
    assert_eq!(from_discovery(Capability::Reasoning), None);
    assert_eq!(from_discovery(Capability::ImageGeneration), None);
}

#[test]
fn la_clonacion_de_voz_nunca_se_deduce_del_modelo() {
    // Es del proveedor, no del modelo; el descubrimiento no puede saberlo.
    assert_eq!(
        from_discovery(Capability::TextToSpeech),
        Some(ConfigCapability::TextToSpeech {
            voice_cloning: false
        })
    );
}

#[test]
fn con_marcas_confirmadas_la_transcripcion_entra_con_palabra() {
    let conjunto = build_capabilities_for_model(&caps(&[
        (Capability::SpeechToText, Tri::Yes),
        (Capability::SpeechToTextWords, Tri::Yes),
    ]));
    assert_eq!(
        conjunto,
        BTreeSet::from([ConfigCapability::SpeechToText {
            timestamps: TimestampNeed::Word
        }])
    );
}

#[test]
fn sin_marcas_confirmadas_la_transcripcion_entra_sin_matiz() {
    // El minimo confirmado: transcribe, y de tiempos no consta nada.
    let conjunto = build_capabilities_for_model(&caps(&[
        (Capability::SpeechToText, Tri::Yes),
        (Capability::SpeechToTextWords, Tri::No),
    ]));
    assert_eq!(
        conjunto,
        BTreeSet::from([ConfigCapability::SpeechToText {
            timestamps: TimestampNeed::None
        }])
    );
}

#[test]
fn una_base_desconocida_no_produce_transcripcion() {
    // Es la regla de oro aplicada al puente: de un «no se pudo determinar» no sale un si.
    let conjunto = build_capabilities_for_model(&caps(&[
        (Capability::SpeechToText, Tri::Unknown),
        (Capability::SpeechToTextWords, Tri::Yes),
    ]));
    assert!(conjunto.is_empty(), "no deberia salir nada: {conjunto:?}");
}

#[test]
fn un_no_tampoco_produce_nada() {
    let conjunto = build_capabilities_for_model(&caps(&[
        (Capability::Vision, Tri::No),
        (Capability::Embeddings, Tri::No),
    ]));
    assert!(conjunto.is_empty(), "un no no se escribe: {conjunto:?}");
}

#[test]
fn varias_capacidades_confirmadas_conviven() {
    let conjunto = build_capabilities_for_model(&caps(&[
        (Capability::Vision, Tri::Yes),
        (Capability::SpeechToText, Tri::Yes),
        (Capability::SpeechToTextWords, Tri::Yes),
        (Capability::TextToSpeech, Tri::Yes),
        (Capability::Embeddings, Tri::Yes),
    ]));
    assert!(conjunto.contains(&ConfigCapability::ImageUnderstanding));
    assert!(conjunto.contains(&ConfigCapability::Embeddings));
    assert!(conjunto.contains(&ConfigCapability::TextToSpeech {
        voice_cloning: false
    }));
    assert!(conjunto.contains(&ConfigCapability::SpeechToText {
        timestamps: TimestampNeed::Word
    }));
    assert_eq!(
        conjunto.len(),
        4,
        "y no deberia haber nada mas: {conjunto:?}"
    );
}

/// Un modelo dentro de un informe.
fn modelo(id: &str, pares: &[(Capability, Tri)]) -> ModelCapabilities {
    ModelCapabilities {
        id: id.to_string(),
        name: None,
        context_window: None,
        extra: Vec::new(),
        caps: caps(pares),
    }
}

fn informe(models: Vec<ModelCapabilities>) -> DiscoveryReport {
    DiscoveryReport {
        base_url: "https://ejemplo.invalido/v1".to_string(),
        models,
        warnings: Vec::new(),
        trace: Vec::new(),
        elapsed_ms: 0,
    }
}

#[test]
fn los_modelos_sin_nada_confirmado_se_descartan() {
    let informe = informe(vec![
        modelo("con-vision", &[(Capability::Vision, Tri::Yes)]),
        // Todo desconocido: no aporta nada y no debe aparecer con el conjunto vacio.
        modelo("sin-datos", &[]),
        modelo("negado", &[(Capability::Vision, Tri::No)]),
    ]);

    let mapa = model_capabilities_from_report(&informe);
    assert_eq!(mapa.len(), 1, "solo el que tiene algo confirmado: {mapa:?}");
    assert!(mapa.contains_key("con-vision"));
    assert!(!mapa.contains_key("sin-datos"));
    assert!(!mapa.contains_key("negado"));
}

#[test]
fn un_informe_vacio_da_un_mapa_vacio() {
    assert!(model_capabilities_from_report(&informe(Vec::new())).is_empty());
}

// ── La traduccion ──────────────────────────────────────────────────────────

#[test]
fn la_traduccion_se_traduce_a_la_capacidad_de_configuracion() {
    // Sin matices: es la misma capacidad en los dos vocabularios, y ese es el contrato que
    // viaja entre procesos.
    assert_eq!(
        from_discovery(Capability::Translation),
        Some(ConfigCapability::Translation)
    );
}

#[test]
fn la_traduccion_entra_solo_si_se_confirmo() {
    // La regla conservadora: un desconocido no produce nada. Escribir la capacidad por si
    // acaso llenaria la cadena de modelos que no traducen.
    let con = build_capabilities_for_model(&caps(&[(Capability::Translation, Tri::Yes)]));
    assert!(con.contains(&ConfigCapability::Translation));

    let sin = build_capabilities_for_model(&caps(&[(Capability::Translation, Tri::No)]));
    assert!(!sin.contains(&ConfigCapability::Translation));

    let quiza = build_capabilities_for_model(&caps(&[(Capability::Translation, Tri::Unknown)]));
    assert!(!quiza.contains(&ConfigCapability::Translation));
}
