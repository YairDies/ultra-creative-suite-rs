//! Configuración de los proveedores.
//!
//! Todo lo que aquí se guarda es **público**: la dirección, los nombres de los
//! modelos y el nombre de la cuenta. La clave de API no vive en este fichero,
//! sino en el almacén de credenciales del sistema (véase [`crate::secrets`]).

use crate::error::AiError;

/// Nombre del servicio con el que se guardan las claves.
pub const SERVICE: &str = "UltraCaptions";

/// Espera máxima por defecto, en segundos.
///
/// Transcribir una hora de audio puede tardar varios minutos, así que el margen
/// es amplio a propósito.
pub const DEFAULT_TIMEOUT_SECONDS: u64 = 600;

/// Qué proveedor se está usando.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderKind {
    /// Un servicio compatible con la API de OpenAI: cubre OpenAI, Groq,
    /// Mistral, Token Harbor y cualquier otro que hable el mismo protocolo.
    OpenAiCompatible,
    /// Anthropic, cuyo formato de mensajes y de cabeceras no es el de OpenAI.
    Anthropic,
    /// Whisper en la propia máquina, sin red ni clave.
    LocalWhisper,
}

impl ProviderKind {
    /// Todos los proveedores, para el selector de ajustes.
    pub const ALL: [ProviderKind; 3] = [
        ProviderKind::OpenAiCompatible,
        ProviderKind::Anthropic,
        ProviderKind::LocalWhisper,
    ];

    /// Código corto, el que se escribe en la configuración.
    pub fn code(self) -> &'static str {
        match self {
            ProviderKind::OpenAiCompatible => "openai",
            ProviderKind::Anthropic => "anthropic",
            ProviderKind::LocalWhisper => "local",
        }
    }

    /// Reconoce un código guardado.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "openai" => Some(ProviderKind::OpenAiCompatible),
            "anthropic" => Some(ProviderKind::Anthropic),
            "local" => Some(ProviderKind::LocalWhisper),
            _ => None,
        }
    }

    /// Si este proveedor sabe transcribir audio.
    ///
    /// Anthropic no tiene punto de entrada de transcripción, y decirlo aquí
    /// evita que la aplicación ofrezca un botón que solo puede fallar.
    pub fn can_transcribe(self) -> bool {
        !matches!(self, ProviderKind::Anthropic)
    }

    /// Si este proveedor sabe conversar.
    ///
    /// Whisper solo transcribe: exigirle un modelo de conversación daría un aviso
    /// que no se puede resolver de ninguna manera.
    pub fn can_chat(self) -> bool {
        !matches!(self, ProviderKind::LocalWhisper)
    }

    /// Si este proveedor necesita una clave.
    pub fn needs_key(self) -> bool {
        !matches!(self, ProviderKind::LocalWhisper)
    }
}

/// Ajustes completos de un proveedor.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProviderConfig {
    /// Qué proveedor es.
    pub kind: ProviderKind,
    /// Raíz de la API. La ruta concreta se le añade al llamar.
    pub base_url: String,
    /// Modelo para transcribir audio.
    pub transcription_model: String,
    /// Modelo para conversar.
    pub chat_model: String,
    /// Cuenta bajo la que se guarda la clave en el almacén del sistema.
    pub account: String,
    /// Espera máxima de una petición, en segundos.
    pub timeout_seconds: u64,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self::for_kind(ProviderKind::OpenAiCompatible)
    }
}

impl ProviderConfig {
    /// Compone una configuración a partir de una dirección y un modelo.
    ///
    /// Es lo que hay detrás de la pantalla de ajustes, y vive aquí y no en cada
    /// interfaz para que las dos hagan exactamente lo mismo y se pruebe una sola
    /// vez, en las dos plataformas.
    ///
    /// **Sin dirección se usa Whisper local**, que no pide nada: así no hay un modo
    /// que elegir, ni se puede elegir mal.
    pub fn from_fields(url: &str, model: &str) -> Self {
        let kind = if url.trim().is_empty() {
            ProviderKind::LocalWhisper
        } else {
            ProviderKind::OpenAiCompatible
        };

        let mut config = Self::for_kind(kind);
        config.base_url = url.trim().to_string();
        config.transcription_model = model.trim().to_string();
        // Esta aplicación todavía no conversa; el campo se rellena con el mismo
        // modelo para que los ajustes sean válidos sin pedir un dato que no se usa.
        config.chat_model = model.trim().to_string();
        config
    }

    /// Los ajustes por defecto de un proveedor.
    ///
    /// Se dan la dirección y la cuenta, que son datos estables y públicos, pero
    /// **no** nombres de modelo: los modelos cambian de nombre y de versión cada
    /// pocos meses, y un valor por defecto equivocado es peor que un hueco que
    /// hay que rellenar.
    pub fn for_kind(kind: ProviderKind) -> Self {
        let base_url = match kind {
            ProviderKind::OpenAiCompatible => "https://api.openai.com/v1",
            ProviderKind::Anthropic => "https://api.anthropic.com",
            ProviderKind::LocalWhisper => "",
        };
        Self {
            kind,
            base_url: base_url.to_string(),
            transcription_model: String::new(),
            chat_model: String::new(),
            account: kind.code().to_string(),
            timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
        }
    }

    /// Comprueba que los ajustes permiten trabajar.
    ///
    /// Devuelve todos los problemas a la vez, y no solo el primero: quien está
    /// rellenando los ajustes prefiere ver de una vez todo lo que le falta.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();

        if self.kind != ProviderKind::LocalWhisper {
            if self.base_url.trim().is_empty() {
                problems.push("falta la dirección base".to_string());
            } else if !looks_like_url(&self.base_url) {
                problems.push(format!(
                    "la dirección base no parece una dirección: {}",
                    self.base_url
                ));
            }
            if self.account.trim().is_empty() {
                problems.push("falta el nombre de la cuenta de la clave".to_string());
            }
        }

        // El modelo de transcripción solo lo usa el camino compatible con
        // OpenAI: Whisper local elige su propio modelo y Anthropic no transcribe.
        if self.kind == ProviderKind::OpenAiCompatible && self.transcription_model.trim().is_empty()
        {
            problems.push("falta el modelo de transcripción".to_string());
        }
        if self.kind.can_chat() && self.chat_model.trim().is_empty() {
            problems.push("falta el modelo de conversación".to_string());
        }
        if self.timeout_seconds == 0 {
            problems.push("la espera máxima no puede ser cero".to_string());
        }

        problems
    }

    /// Falla si los ajustes no permiten trabajar.
    pub fn validate(&self) -> Result<(), AiError> {
        let problems = self.problems();
        if problems.is_empty() {
            Ok(())
        } else {
            Err(AiError::NotConfigured(problems.join("; ")))
        }
    }

    /// Dirección completa para conversar.
    ///
    /// La ruta se añade a lo que haya escrito el usuario, así que sirve igual
    /// para `https://api.openai.com/v1` que para la dirección de una instalación
    /// propia.
    pub fn chat_endpoint(&self) -> String {
        match self.kind {
            ProviderKind::OpenAiCompatible => join_url(&self.base_url, "chat/completions"),
            ProviderKind::Anthropic => join_url(&self.base_url, "v1/messages"),
            ProviderKind::LocalWhisper => String::new(),
        }
    }

    /// Dirección completa para transcribir, si el proveedor sabe.
    pub fn transcription_endpoint(&self) -> Option<String> {
        match self.kind {
            ProviderKind::OpenAiCompatible => {
                Some(join_url(&self.base_url, "audio/transcriptions"))
            }
            ProviderKind::Anthropic | ProviderKind::LocalWhisper => None,
        }
    }
}

/// Compone una dirección sin duplicar ni perder la barra.
///
/// Parece una tontería y no lo es: `https://x/v1` y `https://x/v1/` son la
/// misma dirección, y unir mal las partes produce `//` o pierde un segmento.
/// Es la clase de fallo que solo se ve contra el servicio de verdad.
pub fn join_url(base: &str, path: &str) -> String {
    let base = base.trim_end_matches('/');
    let path = path.trim_start_matches('/');
    if path.is_empty() {
        return base.to_string();
    }
    format!("{base}/{path}")
}

/// Si el texto parece una dirección con esquema.
fn looks_like_url(value: &str) -> bool {
    let value = value.trim();
    (value.starts_with("http://") || value.starts_with("https://"))
        && value.len() > "https://".len()
        && !value.contains(' ')
}

#[cfg(test)]
mod pruebas {
    use super::*;

    // Estas pruebas vivían en la interfaz de Windows, que era donde se componía esta
    // configuración. Al retirar de la aplicación la configuración de proveedores —que
    // pasa al servicio central—, se han traído aquí: la función se conserva porque es
    // el puente de transcripción de la aplicación, y dejar sin cubrir una función que se
    // conserva es la forma más silenciosa de romperla.

    #[test]
    fn sin_direccion_se_usa_whisper_local() {
        let config = ProviderConfig::from_fields("", "");
        assert_eq!(config.kind, ProviderKind::LocalWhisper);
        assert!(config.base_url.is_empty());
        // Y es válida sin modelos, que es lo que permite arrancar sin configurar nada.
        assert!(
            config.problems().is_empty(),
            "unos ajustes locales no deberían tener avisos: {:?}",
            config.problems()
        );
    }

    #[test]
    fn con_direccion_se_usa_un_proveedor_remoto() {
        let config =
            ProviderConfig::from_fields("https://api.mistral.ai/v1", "voxtral-mini-latest");
        assert_eq!(config.kind, ProviderKind::OpenAiCompatible);
        assert_eq!(config.base_url, "https://api.mistral.ai/v1");
        assert_eq!(config.transcription_model, "voxtral-mini-latest");
        // El modelo de conversación se rellena con el mismo, porque esta aplicación
        // todavía no conversa pero los ajustes tienen que ser válidos.
        assert_eq!(config.chat_model, "voxtral-mini-latest");
        assert!(
            config.problems().is_empty(),
            "unos ajustes remotos completos no deberían tener avisos: {:?}",
            config.problems()
        );
    }

    #[test]
    fn los_espacios_sobran() {
        // Pegar una cadena con un espacio delante no debe convertir en remoto un
        // proveedor local.
        let config = ProviderConfig::from_fields("   ", "  ");
        assert_eq!(config.kind, ProviderKind::LocalWhisper);
        assert!(config.base_url.is_empty());

        let config = ProviderConfig::from_fields("  https://x/v1  ", "  modelo  ");
        assert_eq!(config.base_url, "https://x/v1");
        assert_eq!(config.transcription_model, "modelo");
    }

    #[test]
    fn una_direccion_sin_modelo_no_vale() {
        // Si no se avisara, se guardaría una configuración que falla después, al
        // transcribir, y el usuario no sabría por qué.
        let config = ProviderConfig::from_fields("https://x/v1", "");
        assert!(
            !config.problems().is_empty(),
            "sin modelo, los ajustes remotos deberían avisar"
        );
    }
}
