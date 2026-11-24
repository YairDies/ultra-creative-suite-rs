//! # ultra-ai
//!
//! Transcripción y conversación con proveedores configurables.
//!
//! ## Lo que resuelve
//!
//! La obra original lanza un `whisper.exe` local y no conoce ninguna API. Aquí
//! el requisito es que el usuario elija **dirección base, clave y modelo**, y
//! que funcionen tanto un servicio propio como los de siempre.
//!
//! ## Los proveedores
//!
//! * **Compatible con OpenAI**: un solo cliente cubre OpenAI, Groq, Mistral,
//!   Token Harbor y cualquier otro servicio que hable el mismo protocolo. Lo
//!   único que cambia es la dirección base, la clave y el nombre del modelo, que
//!   es exactamente lo que se configura.
//! * **Anthropic**: va aparte porque no comparte ni el formato de los mensajes
//!   ni las cabeceras, y porque no ofrece transcripción de audio.
//! * **Whisper local**: se busca un ejecutable instalado y se le pide un `.srt`,
//!   igual que hacía la obra original. Sin red, sin clave y sin que nada salga
//!   de la máquina.
//!
//! ## Las claves
//!
//! Nunca se escriben en un fichero de configuración. Van al almacén de
//! credenciales del sistema: el Administrador de credenciales en Windows
//! (protegido por DPAPI) y el servicio de secretos del escritorio en Linux.
//!
//! ## Decisión ya tomada
//!
//! Se descartó apoyarse en un cliente multiproveedor de terceros y se hace un
//! trait propio sobre `reqwest`: el formato de la petición de transcripción es
//! justo donde los clientes genéricos no encajan, y el control de la espera
//! máxima importa en ficheros largos.

mod anthropic;
mod chat;
mod config;
mod error;
mod local;
mod openai;
mod provider;
mod secrets;
mod settings;

pub use anthropic::{AnthropicProvider, parse_messages_response};
pub use chat::{ChatMessage, Role};
pub use config::{DEFAULT_TIMEOUT_SECONDS, ProviderConfig, ProviderKind, SERVICE, join_url};
pub use error::AiError;
pub use local::{LocalWhisperProvider, find_whisper, whisper_available};
pub use openai::{OpenAiProvider, parse_chat_response, parse_transcription_response};
pub use provider::{AiProvider, build};
pub use secrets::{MemoryStore, SecretStore, SystemStore};
pub use settings::{SETTINGS_FILE, load, load_from, save, save_to, settings_path};
