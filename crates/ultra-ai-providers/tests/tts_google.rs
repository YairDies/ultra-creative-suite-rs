//! Prueba de extremo a extremo de la voz por el metodo nativo de Google.
//!
//! # Por que esta aparte y marcada
//!
//! Porque sale a internet, gasta cupo y necesita una clave de verdad. Se ejecuta a mano:
//!
//! ```text
//! ULTRA_AI_GOOGLE_KEY=... cargo test --ignored -p ultra-ai-providers --test tts_google -- --nocapture
//! ```
//!
//! Lo que comprueba no lo comprueba ninguna otra: que la peticion que arma el adaptador,
//! enviada por el transporte de verdad, devuelva **audio**, y no un 200 con texto ni un 404.

use std::sync::Arc;

use ultra_ai_config::{
    ApiFlavour, ChainStep, CredentialRef, FailureSet, Provider, ProviderId, ProviderLocation,
    SuiteConfig,
};
use ultra_ai_providers::adaptador::{AdaptadorOpenAi, Http, Peticion};
use ultra_ai_router::Backend;

/// Transcribe un audio de verdad por la API de interacciones de Google.
///
/// Necesita dos cosas del entorno: la clave y un audio. El audio se pasa por variable y no vive
/// en el repositorio, como en las demas pruebas que hablan con un proveedor.
#[test]
#[ignore = "sale a internet y gasta cupo; se ejecuta a mano con la clave puesta"]
fn google_transcribe_audio_de_verdad() {
    let Ok(clave) = std::env::var("ULTRA_AI_GOOGLE_KEY") else {
        eprintln!("sin ULTRA_AI_GOOGLE_KEY: se salta");
        return;
    };
    let Ok(ruta) = std::env::var("ULTRA_AI_GOOGLE_AUDIO") else {
        eprintln!("sin ULTRA_AI_GOOGLE_AUDIO: se salta");
        return;
    };
    let audio = std::fs::read(&ruta).expect("el audio se puede leer");
    let nombre = std::path::Path::new(&ruta).file_name().map_or_else(
        || "audio.mp3".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );

    let mut config = SuiteConfig::default();
    let proveedor = ProviderId::new("google").expect("identificador valido");
    config.providers.insert(
        proveedor.clone(),
        Provider {
            display_name: "Google".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
                flavour: ApiFlavour::Google,
            },
            capabilities: Default::default(),
            credential: CredentialRef::EnvVar {
                name: "ULTRA_AI_GOOGLE_KEY".to_string(),
            },
            // El que se comprobo que transcribe: con el otro, en modo literal, esta cuenta no
            // devolvio nada.
            default_model: Some("gemini-3.5-transcribe".to_string()),
            timeout_seconds: 300,
            disabled: false,
        },
    );

    let adaptador = AdaptadorOpenAi::new(&config, Arc::new(Http));
    let paso = ChainStep {
        provider: proveedor,
        model: None,
        on: FailureSet::default(),
    };
    let peticion = serde_json::to_vec(&Peticion::Transcribir {
        audio,
        nombre,
        idioma: None,
        modelo: None,
        por_palabra: true,
    })
    .expect("serializa");

    assert!(!clave.is_empty(), "ULTRA_AI_GOOGLE_KEY esta vacia");
    match adaptador.call(&paso, &peticion, Some("es")) {
        Ok(cuerpo) => {
            let texto = String::from_utf8(cuerpo).expect("es texto");
            println!("=== respuesta: {}", &texto[..texto.len().min(400)]);
            let json: serde_json::Value = serde_json::from_str(&texto).expect("es JSON");
            let palabras = json["words"].as_array().map_or(0, Vec::len);
            println!("=== palabras con tiempo: {palabras}");
            assert!(
                !json["text"].as_str().unwrap_or("").trim().is_empty(),
                "sin texto"
            );
            assert!(palabras > 0, "sin marcas por palabra");
        }
        Err(error) => panic!("la transcripcion fallo: {}", error.detail),
    }
}

#[test]
#[ignore = "sale a internet y gasta cupo; se ejecuta a mano con la clave puesta"]
fn google_sintetiza_voz_de_verdad() {
    let Ok(clave) = std::env::var("ULTRA_AI_GOOGLE_KEY") else {
        eprintln!("sin ULTRA_AI_GOOGLE_KEY: se salta");
        return;
    };

    let mut config = SuiteConfig::default();
    let proveedor = ProviderId::new("google").expect("identificador valido");
    config.providers.insert(
        proveedor.clone(),
        Provider {
            display_name: "Google".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://generativelanguage.googleapis.com/v1beta/openai".to_string(),
                flavour: ApiFlavour::Google,
            },
            capabilities: Default::default(),
            // La clave se resuelve del entorno, como en produccion: esta prueba no la escribe en
            // ningun fichero ni la mete en la configuracion.
            credential: CredentialRef::EnvVar {
                name: "ULTRA_AI_GOOGLE_KEY".to_string(),
            },
            default_model: Some("gemini-3.8-flash-tts".to_string()),
            timeout_seconds: 120,
            disabled: false,
        },
    );
    // La variable ya esta puesta: es la misma que resuelve la credencial del proveedor. Se
    // comprueba aqui para que el mensaje diga que falta cuando falte, y no un 401 mas adelante.
    assert!(!clave.is_empty(), "ULTRA_AI_GOOGLE_KEY esta vacia");

    let adaptador = AdaptadorOpenAi::new(&config, Arc::new(Http));
    let paso = ChainStep {
        provider: proveedor,
        model: None,
        on: FailureSet::default(),
    };

    let peticion = serde_json::to_vec(&Peticion::Sintetizar {
        texto: "Hola, esto es una prueba de voz.".to_string(),
        voz: None,
        modelo: None,
    })
    .expect("serializa");
    match adaptador.call(&paso, &peticion, Some("es")) {
        Ok(audio) => {
            println!("=== audio recibido: {} bytes", audio.len());
            println!("=== primeros bytes: {:02X?}", &audio[..audio.len().min(16)]);
            assert!(
                audio.len() > 1000,
                "un audio de una frase no puede ocupar {} bytes",
                audio.len()
            );
            // WAV empieza por las letras RIFF; mp3 por su cabecera. Se acepta cualquiera de los
            // dos porque el proveedor elige el formato, y lo que importa es que sea audio.
            let es_wav = audio.starts_with(b"RIFF");
            let es_mp3 =
                audio.starts_with(b"ID3") || (audio[0] == 0xFF && (audio[1] & 0xE0) == 0xE0);
            assert!(es_wav || es_mp3, "no parece ni WAV ni MP3");
            println!("=== formato: {}", if es_wav { "WAV" } else { "MP3" });
        }
        Err(error) => panic!("la sintesis fallo ({}): {}", error.kind as u8, error.detail),
    }
}
