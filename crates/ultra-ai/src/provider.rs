//! El trait de proveedores y su construcción.

use crate::anthropic::AnthropicProvider;
use crate::chat::ChatMessage;
use crate::config::{ProviderConfig, ProviderKind};
use crate::error::AiError;
use crate::openai::OpenAiProvider;
use crate::secrets::SecretStore;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use ultra_core::CaptionEntry;

/// Lo que la aplicación le pide a un proveedor.
///
/// Son dos operaciones y no más. Transcripción y conversación son las dos cosas
/// que hacen falta para subtitular: pasar el audio a texto y, después, repasar
/// ese texto. Cualquier otra cosa que se añada aquí debería justificarse.
pub trait AiProvider: Send + Sync {
    /// Los ajustes con los que se construyó.
    fn config(&self) -> &ProviderConfig;

    /// Transcribe un fichero de audio y devuelve las líneas con sus tiempos.
    ///
    /// El resultado usa el mismo tipo que el núcleo, así que una transcripción
    /// entra directamente en la lista de subtítulos que se edita y se exporta.
    fn transcribe(
        &self,
        audio: &Path,
        language: Option<&str>,
    ) -> Result<Vec<CaptionEntry>, AiError>;

    /// Conversa y devuelve la respuesta del modelo.
    fn chat(&self, messages: &[ChatMessage]) -> Result<String, AiError>;
}

/// Construye el proveedor que corresponde a la configuración.
///
/// El almacén de claves se pasa desde fuera para que las pruebas puedan usar uno
/// en memoria y no toquen las credenciales reales de quien ejecuta.
pub fn build(
    config: ProviderConfig,
    secrets: Arc<dyn SecretStore>,
) -> Result<Box<dyn AiProvider>, AiError> {
    match config.kind {
        ProviderKind::OpenAiCompatible => Ok(Box::new(OpenAiProvider::new(config, secrets)?)),
        ProviderKind::Anthropic => Ok(Box::new(AnthropicProvider::new(config, secrets)?)),
        ProviderKind::LocalWhisper => {
            Ok(Box::new(crate::local::LocalWhisperProvider::new(config)?))
        }
    }
}

/// Crea el cliente HTTP con la espera máxima configurada.
pub(crate) fn http_client(config: &ProviderConfig) -> Result<reqwest::blocking::Client, AiError> {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(config.timeout_seconds))
        .build()
        .map_err(|error| AiError::Network(error.to_string()))
}

/// Lee una clave del almacén, o explica que falta.
pub(crate) fn require_key(
    config: &ProviderConfig,
    secrets: &dyn SecretStore,
) -> Result<String, AiError> {
    secrets
        .get(&config.account)?
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| AiError::MissingKey(config.account.clone()))
}
