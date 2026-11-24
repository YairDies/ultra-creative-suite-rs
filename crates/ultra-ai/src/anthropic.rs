//! Proveedor de Anthropic (Claude).
//!
//! Va aparte del compatible con OpenAI porque no comparte ni el formato de los
//! mensajes, ni las cabeceras, ni la forma de la respuesta. Anthropic tampoco
//! ofrece punto de entrada de transcripción, así que aquí solo se conversa.

use crate::chat::ChatMessage;
use crate::config::ProviderConfig;
use crate::error::AiError;
use crate::provider::{AiProvider, http_client, require_key};
use crate::secrets::SecretStore;
use serde::Deserialize;
use std::path::Path;
use std::sync::Arc;
use ultra_core::CaptionEntry;

/// Versión del protocolo de mensajes de Anthropic.
///
/// Es una cabecera obligatoria; sin ella el servicio rechaza la petición.
const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Tope de tokens de la respuesta.
///
/// La API lo exige. Se elige un valor amplio porque el uso previsto es repasar
/// texto de subtítulos, que puede ser largo.
const MAX_TOKENS: u32 = 4096;

/// Un proveedor de Anthropic.
pub struct AnthropicProvider {
    config: ProviderConfig,
    secrets: Arc<dyn SecretStore>,
    client: reqwest::blocking::Client,
}

impl AnthropicProvider {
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

impl AiProvider for AnthropicProvider {
    fn config(&self) -> &ProviderConfig {
        &self.config
    }

    fn chat(&self, messages: &[ChatMessage]) -> Result<String, AiError> {
        let key = require_key(&self.config, self.secrets.as_ref())?;

        let body = serde_json::json!({
            "model": self.config.chat_model,
            "max_tokens": MAX_TOKENS,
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
            .header("x-api-key", key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(&body)
            .send()
            .map_err(|error| AiError::Network(error.to_string()))?;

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

        parse_messages_response(&text)
    }

    fn transcribe(
        &self,
        _audio: &Path,
        _language: Option<&str>,
    ) -> Result<Vec<CaptionEntry>, AiError> {
        Err(AiError::Unsupported(
            "Anthropic no ofrece transcripción de audio; usa otro proveedor para transcribir"
                .to_string(),
        ))
    }
}

#[derive(Debug, Deserialize)]
struct MessagesResponse {
    content: Option<Vec<Block>>,
}

#[derive(Debug, Deserialize)]
struct Block {
    #[serde(rename = "type")]
    kind: Option<String>,
    text: Option<String>,
}

/// Extrae el texto de una respuesta de Anthropic.
///
/// Se unen todos los bloques de texto: la respuesta puede traer varios, y
/// quedarse con el primero perdería parte de la contestación.
pub fn parse_messages_response(body: &str) -> Result<String, AiError> {
    let parsed: MessagesResponse = serde_json::from_str(body)
        .map_err(|error| AiError::Response(format!("{error}; se recibió: {body}")))?;

    let blocks = parsed
        .content
        .ok_or_else(|| AiError::Response(format!("la respuesta no traía contenido: {body}")))?;

    let text: String = blocks
        .into_iter()
        .filter(|block| block.kind.as_deref().is_none_or(|kind| kind == "text"))
        .filter_map(|block| block.text)
        .collect::<Vec<_>>()
        .join("");

    if text.trim().is_empty() {
        return Err(AiError::Response(format!(
            "la respuesta no traía texto: {body}"
        )));
    }

    Ok(text)
}
