//! Proveedor compatible con la API de OpenAI.
//!
//! Vale para OpenAI, y también para Groq, Mistral, Token Harbor y cualquier
//! otro servicio que hable el mismo protocolo: lo único que cambia es la
//! dirección base, la clave y el nombre del modelo.

use crate::chat::ChatMessage;
use crate::config::ProviderConfig;
use crate::error::AiError;
use crate::provider::{AiProvider, http_client, require_key};
use crate::secrets::SecretStore;
use serde::Deserialize;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use ultra_core::CaptionEntry;

/// Un proveedor que habla el protocolo de OpenAI.
pub struct OpenAiProvider {
    config: ProviderConfig,
    secrets: Arc<dyn SecretStore>,
    client: reqwest::blocking::Client,
}

impl OpenAiProvider {
    /// Prepara el proveedor. Falla si a la configuración le falta algo.
    pub fn new(config: ProviderConfig, secrets: Arc<dyn SecretStore>) -> Result<Self, AiError> {
        config.validate()?;
        let client = http_client(&config)?;
        Ok(Self {
            config,
            secrets,
            client,
        })
    }
}

impl AiProvider for OpenAiProvider {
    fn config(&self) -> &ProviderConfig {
        &self.config
    }

    fn chat(&self, messages: &[ChatMessage]) -> Result<String, AiError> {
        let key = require_key(&self.config, self.secrets.as_ref())?;

        let body = serde_json::json!({
            "model": self.config.chat_model,
            "messages": messages
                .iter()
                .map(|message| serde_json::json!({
                    "role": message.role.as_openai(),
                    "content": message.content,
                }))
                .collect::<Vec<_>>(),
        });

        let response = self
            .client
            .post(self.config.chat_endpoint())
            .bearer_auth(key)
            .json(&body)
            .send()
            .map_err(|error| AiError::Network(error.to_string()))?;

        let text = read_body(response)?;
        parse_chat_response(&text)
    }

    fn transcribe(
        &self,
        audio: &Path,
        language: Option<&str>,
    ) -> Result<Vec<CaptionEntry>, AiError> {
        let endpoint = self
            .config
            .transcription_endpoint()
            .ok_or_else(|| AiError::Unsupported("este proveedor no transcribe".to_string()))?;
        let key = require_key(&self.config, self.secrets.as_ref())?;

        let bytes = std::fs::read(audio)?;
        let file_name = audio.file_name().map_or_else(
            || "audio".to_string(),
            |name| name.to_string_lossy().into_owned(),
        );

        let mut form = reqwest::blocking::multipart::Form::new()
            .part(
                "file",
                reqwest::blocking::multipart::Part::bytes(bytes).file_name(file_name),
            )
            .text("model", self.config.transcription_model.clone())
            // Con tiempos por segmento, para poder montar los subtítulos con sus
            // marcas en vez de un bloque de texto sin referencia temporal.
            .text("response_format", "verbose_json");

        if let Some(language) = language.map(str::trim).filter(|l| !l.is_empty()) {
            form = form.text("language", language.to_string());
        }

        let response = self
            .client
            .post(endpoint)
            .bearer_auth(key)
            .multipart(form)
            .send()
            .map_err(|error| AiError::Network(error.to_string()))?;

        let text = read_body(response)?;
        parse_transcription_response(&text)
    }
}

/// Comprueba el estado y devuelve el cuerpo, sea cual sea.
///
/// Se lee el cuerpo en los dos casos a propósito: cuando el servicio responde
/// con un error, el motivo viene ahí, y perderlo convierte un problema
/// explicable («cuota agotada») en un simple número.
fn read_body(response: reqwest::blocking::Response) -> Result<String, AiError> {
    let status = response.status();
    let text = response
        .text()
        .map_err(|error| AiError::Network(error.to_string()))?;

    if !status.is_success() {
        return Err(AiError::Http {
            status: status.as_u16(),
            body: text,
        });
    }

    Ok(text)
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Option<Vec<Choice>>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Option<ResponseMessage>,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: Option<String>,
}

/// Extrae el texto de una respuesta de conversación.
pub fn parse_chat_response(body: &str) -> Result<String, AiError> {
    let parsed: ChatResponse = serde_json::from_str(body)
        .map_err(|error| AiError::Response(format!("{error}; se recibió: {body}")))?;

    parsed
        .choices
        .and_then(|choices| choices.into_iter().next())
        .and_then(|choice| choice.message)
        .and_then(|message| message.content)
        .ok_or_else(|| AiError::Response(format!("la respuesta no traía texto: {body}")))
}

#[derive(Debug, Deserialize)]
struct TranscriptionResponse {
    text: Option<String>,
    segments: Option<Vec<Segment>>,
    /// Las marcas por palabra, si el proveedor las devolvió.
    ///
    /// Vienen con tiempos **absolutos** al audio, no relativos al segmento, así que hay que
    /// repartirlas entre las líneas por su intervalo.
    #[serde(default)]
    words: Vec<Word>,
}

#[derive(Debug, Deserialize)]
struct Segment {
    start: f64,
    end: f64,
    text: String,
}

/// Una palabra con sus tiempos, tal como la devuelve el proveedor.
#[derive(Debug, Deserialize)]
struct Word {
    /// El texto. Algunos servicios incluyen el espacio; se recorta.
    word: String,
    start: f64,
    end: f64,
}

/// Convierte una respuesta de transcripción en líneas de subtítulo.
///
/// Si el servicio no devuelve segmentos, se aprovecha al menos el texto: una
/// sola línea sin tiempos es peor que varias con ellos, pero mucho mejor que
/// perder la transcripción entera.
pub fn parse_transcription_response(body: &str) -> Result<Vec<CaptionEntry>, AiError> {
    let parsed: TranscriptionResponse = serde_json::from_str(body)
        .map_err(|error| AiError::Response(format!("{error}; se recibió: {body}")))?;

    if let Some(segments) = parsed.segments.filter(|segments| !segments.is_empty()) {
        // Las palabras se reparten entre las líneas por su intervalo. Se recorre en orden y
        // no se vuelve atrás: tanto los segmentos como las palabras vienen ordenados, así que
        // es un recorrido lineal y no un producto de los dos.
        let mut palabras = parsed.words.into_iter().peekable();
        return Ok(segments
            .into_iter()
            .map(|segment| {
                let desde = seconds(segment.start);
                let hasta = seconds(segment.end);
                let mut de_esta = Vec::new();
                while let Some(palabra) = palabras.peek() {
                    let principio = seconds(palabra.start);
                    // Una palabra pertenece a la línea si empieza dentro de ella. Se usa el
                    // principio y no el centro: una palabra que cruza el corte se queda con la
                    // línea donde empieza a decirse, que es lo que ve quien lee.
                    if principio < desde {
                        let _ = palabras.next();
                        continue;
                    }
                    if principio > hasta {
                        break;
                    }
                    if let Some(palabra) = palabras.next() {
                        let texto = palabra.word.trim();
                        if !texto.is_empty() {
                            de_esta.push(ultra_core::CaptionWord::new(
                                seconds(palabra.start),
                                seconds(palabra.end),
                                texto,
                            ));
                        }
                    }
                }
                CaptionEntry::new(desde, hasta, segment.text.trim()).con_palabras(de_esta)
            })
            .collect());
    }

    match parsed.text.filter(|text| !text.trim().is_empty()) {
        Some(text) => Ok(vec![CaptionEntry::new(
            Duration::ZERO,
            Duration::ZERO,
            text.trim(),
        )]),
        None => Err(AiError::Response(format!(
            "la respuesta no traía ni segmentos ni texto: {body}"
        ))),
    }
}

/// Segundos decimales a duración, sin admitir valores imposibles.
fn seconds(value: f64) -> Duration {
    if value.is_finite() && value > 0.0 {
        Duration::from_secs_f64(value)
    } else {
        Duration::ZERO
    }
}
