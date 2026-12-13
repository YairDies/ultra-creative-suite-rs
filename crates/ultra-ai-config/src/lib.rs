//! Configuración del servicio central de IA: **qué sabe hacer la suite** y con qué
//! orden se intenta.
//!
//! Este crate no hace E/S de red ni abre ninguna conexión: solo describe y valida.
//! Esa separación es deliberada, porque es lo que permite probar la política entera
//! —incluida la cadena de respaldo— sin levantar un servidor.
//!
//! Las dos ideas que sostienen el resto:
//!
//! * Una **capacidad** es lo que una aplicación pide («voz a texto con marcas por
//!   palabra»), no el proveedor que lo sirve. Las aplicaciones no eligen proveedor.
//! * Una **cadena de respaldo** es el orden en que se intenta y **qué fallo hace
//!   pasar al siguiente**. Lo segundo importa tanto como lo primero: conmutar ante
//!   cualquier error gasta cuota del respaldo y esconde el problema.

pub mod app;
pub mod capability;
pub mod disponibilidad;
pub mod fallback;
pub mod provider;
pub mod suite;
pub mod ubicacion;

pub use app::{AppId, AppRecord, AppRegistry};
pub use capability::{Capability, TimestampNeed};
pub use disponibilidad::{Disponibilidad, disponibilidad, satisface};
pub use fallback::{ChainStep, FailureKind, FailureSet, FallbackChain};
pub use provider::{
    ApiFlavour, CARPETA_DE_MODELOS, CredentialRef, LocalRuntime, Provider, ProviderId,
    ProviderLocation, WeightsState, archivo_del_modelo_del_motor, carpeta_de_modelos_del_motor,
    carpeta_del_motor, default_timeout_seconds, fichero_del_modelo,
};
pub use suite::{ConfigError, ModelCapabilityMap, SuiteConfig, ValidationReport};
pub use ubicacion::{carpeta, ruta_efectiva, ruta_por_defecto};
