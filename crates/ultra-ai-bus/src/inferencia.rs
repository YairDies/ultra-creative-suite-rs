//! Pedir una transcripción al servicio central.
//!
//! # Qué hace y qué no
//!
//! Manda el audio y la capacidad, y **no dice qué proveedor usar**: eso lo decide el servicio.
//! Devuelve líneas de subtítulo ya montadas, con sus palabras si el proveedor las dio.
//!
//! # Por qué la capacidad se pide, en vez de suponerse
//!
//! Con marcas por palabra hace falta un proveedor que **de verdad** las devuelva, y hoy eso es
//! uno solo. Pedirlas cuando no hay nadie que las dé deja la cadena vacía y la aplicación sin
//! nada; por eso hay una consulta previa que dice quién atiende y si hay respaldo, y la interfaz
//! puede ofrecer la transcripción por líneas en vez de fallar.
use ultra_ai_config::{AppId, Capability, TimestampNeed};
use ultra_ai_proto::{Envelope, InferenceRequest, InferenceResponse, rutas};
use ultra_core::CaptionEntry;

use crate::native::Client;
use crate::respuesta;

/// La capacidad de transcripción, con o sin marcas por palabra.
#[must_use]
pub fn capacidad(por_palabra: bool) -> Capability {
    Capability::SpeechToText {
        timestamps: if por_palabra {
            TimestampNeed::Word
        } else {
            TimestampNeed::Segment
        },
    }
}

/// Quién atiende una capacidad, en orden de preferencia.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está o contesta algo que no se entiende.
pub fn pasos_de(app: &str, pedida: &Capability) -> Result<Vec<String>, String> {
    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::RESOLVER, pedida.slug().into_bytes()))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(format!(
            "el servicio contestó {}: {}",
            respuesta.method,
            String::from_utf8_lossy(&respuesta.body)
        ));
    }

    let json: serde_json::Value = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    let pasos = json
        .get("pasos")
        .and_then(|valor| valor.as_array())
        .ok_or("la respuesta no trae los pasos")?;

    Ok(pasos
        .iter()
        .filter_map(|paso| {
            let proveedor = paso.get("proveedor")?.as_str()?;
            Some(match paso.get("modelo").and_then(|m| m.as_str()) {
                Some(modelo) => format!("{proveedor} ({modelo})"),
                None => proveedor.to_string(),
            })
        })
        .collect())
}

/// Si la capacidad tiene respaldo: **dos o más proveedores distintos**, no modelos.
///
/// Dos modelos del mismo proveedor no son respaldo: protegen contra que un modelo desaparezca,
/// no contra que el proveedor falle. Decir lo contrario sería prometer algo que no hay.
#[must_use]
pub fn hay_respaldo(pasos: &[String]) -> bool {
    let proveedores: std::collections::BTreeSet<&str> = pasos
        .iter()
        // El nombre del paso viene como «proveedor (modelo)»: se queda el proveedor.
        .map(|paso| paso.split_whitespace().next().unwrap_or(paso.as_str()))
        .collect();
    proveedores.len() >= 2
}

/// Transcribe un audio y devuelve las líneas.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está, si la cadena no puede atender la
/// capacidad, o si la respuesta no se entiende.
pub fn transcribir(
    app: &str,
    audio: &[u8],
    nombre: &str,
    idioma: Option<&str>,
    por_palabra: bool,
) -> Result<Vec<CaptionEntry>, String> {
    let cuerpo = cuerpo_de_peticion(audio, nombre, idioma, por_palabra)?;
    let peticion = InferenceRequest {
        app: app.to_string(),
        capability: capacidad(por_palabra).slug(),
        body: cuerpo,
        explain: true,
    };
    let serializada =
        serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))?;

    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::INFERIR, serializada))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(describir_error(&respuesta.body));
    }

    let sobre: InferenceResponse = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    a_entradas(&sobre.body)
}

/// El cuerpo que viaja al servicio: la petición del adaptador, serializada.
fn cuerpo_de_peticion(
    audio: &[u8],
    nombre: &str,
    idioma: Option<&str>,
    por_palabra: bool,
) -> Result<Vec<u8>, String> {
    let peticion = serde_json::json!({
        "operacion": "transcribir",
        "audio": audio,
        "nombre": nombre,
        "idioma": idioma,
        "modelo": null,
        "por_palabra": por_palabra,
    });
    serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))
}

/// Convierte el cuerpo devuelto en líneas, sea JSON de proveedor o `.srt` del motor local.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no es ninguna de las dos cosas.
pub fn a_entradas(cuerpo: &[u8]) -> Result<Vec<CaptionEntry>, String> {
    let texto = String::from_utf8_lossy(cuerpo);
    let limpio = texto.trim_start();
    if limpio.starts_with('{') {
        return respuesta::a_entradas(limpio);
    }
    // El motor local devuelve un `.srt`, que ya sabe leer el núcleo: no se reimplementa.
    //
    // Y viene con **una palabra por subtítulo**, porque es así como el motor da los tiempos
    // finos. Se agrupan en líneas: el motor aporta el dato, la aplicación decide cómo se lee.
    let lineas = ultra_core::en_lineas(ultra_core::parse(limpio));
    if lineas.is_empty() {
        return Err("el servicio devolvió una transcripción vacía".to_string());
    }
    Ok(lineas)
}

/// El motivo de un error del servicio, ya en palabras.
fn describir_error(cuerpo: &[u8]) -> String {
    let texto = String::from_utf8_lossy(cuerpo).to_string();
    match serde_json::from_str::<serde_json::Value>(&texto) {
        Ok(valor) => valor
            .get("error")
            .and_then(|error| error.as_str())
            .map_or(texto, str::to_string),
        Err(_) => texto,
    }
}

/// Se conecta al canal de la aplicación, esperando un poco a que el servicio lo abra.
fn conectar(app: &str) -> Result<Client, String> {
    let id = AppId::new(app).ok_or("el identificador de la aplicación no vale")?;
    let canal = crate::ChannelName::for_app(&id);
    let _ = crate::servicio::asegurar();
    crate::servicio::esperar_cliente(&canal, std::time::Duration::from_secs(30))
        .map_err(|error| format!("sin servicio: {error}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_capacidad_lleva_el_matiz_que_corresponde() {
        assert_eq!(capacidad(true).slug(), "speech-to-text+word");
        assert_eq!(capacidad(false).slug(), "speech-to-text+segment");
    }

    #[test]
    fn dos_modelos_del_mismo_proveedor_no_son_respaldo() {
        // Es la distinción que evita prometer respaldo que no existe.
        let pasos = vec![
            "groq (whisper-large-v3)".to_string(),
            "groq (whisper-large-v3-turbo)".to_string(),
        ];
        assert!(!hay_respaldo(&pasos), "es el mismo proveedor");
    }

    #[test]
    fn dos_proveedores_si_son_respaldo() {
        let pasos = vec!["groq (a)".to_string(), "otro (b)".to_string()];
        assert!(hay_respaldo(&pasos));
    }

    #[test]
    fn uno_solo_no_es_respaldo() {
        assert!(!hay_respaldo(&["groq (a)".to_string()]));
        assert!(!hay_respaldo(&[]));
    }

    #[test]
    fn un_srt_de_una_palabra_por_linea_se_agrupa_y_conserva_sus_palabras() {
        // Es la forma exacta en que responde el motor local con `--max-len 1`: cada
        // subtítulo es una palabra. Leerlo tal cual daría una línea por palabra.
        let srt = b"1\n00:00:01,000 --> 00:00:01,400\nHola\n\n2\n00:00:01,450 --> 00:00:01,900\nque\n\n3\n00:00:04,000 --> 00:00:04,400\ntal\n";
        let lineas = a_entradas(srt).expect("se lee");
        // El hueco de dos segundos entre «que» y «tal» corta: dos líneas, no tres.
        assert_eq!(lineas.len(), 2, "{lineas:?}");
        assert_eq!(lineas[0].text, "Hola que");
        assert!(
            lineas[0].has_words(),
            "las palabras no se pueden perder al agrupar"
        );
        assert_eq!(lineas[0].words.len(), 2);
    }

    #[test]
    fn un_srt_de_una_sola_linea_sigue_leyendose() {
        let srt = b"1\n00:00:01,000 --> 00:00:02,500\nHola, que tal.\n";
        let lineas = a_entradas(srt).expect("se lee");
        assert_eq!(lineas.len(), 1);
        assert!(lineas[0].text.contains("Hola"));
    }

    #[test]
    fn una_respuesta_json_de_proveedor_se_lee_con_sus_palabras() {
        let cuerpo = br#"{"segments":[{"start":0.0,"end":1.0,"text":"hola"}],
            "words":[{"word":"hola","start":0.0,"end":0.8}]}"#;
        let lineas = a_entradas(cuerpo).expect("se lee");
        assert!(lineas[0].has_words());
    }

    #[test]
    fn un_srt_vacio_lo_dice() {
        let error = a_entradas(b"").expect_err("no hay nada");
        assert!(error.contains("vacía") || error.contains("ilegible"));
    }
}
