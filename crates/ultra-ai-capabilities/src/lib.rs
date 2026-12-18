//! Descubre qué sabe hacer cada modelo de un proveedor compatible con OpenAI.
//!
//! Dos fases, igual que la herramienta de línea de órdenes de la que sale:
//!
//! 1. Leer el catálogo (`GET {base_url}/models`) y quedarse con lo que declare.
//! 2. Sondear **solo lo que quedó desconocido**, probando el modelo de verdad.
//!
//! La regla que gobierna todo: **«desconocido» nunca se colapsa en «no»**. Un 401,
//! 402, 403, 429 o 5xx significan «no se pudo determinar», no «no lo soporta». El caso
//! real que la inspiró: Mistral contesta 429 con `x-ratelimit-limit-req-minute: 0` para
//! los modelos que no están en tu plan, y 402 cuando la cuenta no tiene presupuesto.
//! Nada de eso es «este modelo no hace TTS».
//!
//! El crate es una biblioteca: **no** escribe por la salida estándar, **no** crea un
//! runtime de Tokio y **no** imprime por la salida de error. Los motivos viajan como
//! notas de la evidencia o como avisos del informe.

pub mod bridge;
pub mod catalog;
pub mod discovery;
pub mod error;
pub mod probe;
pub mod translation;
pub mod types;

pub use bridge::{build_capabilities_for_model, from_discovery, model_capabilities_from_report};
pub use catalog::{CatalogCaps, CatalogModel, parse_catalog};
pub use discovery::{
    ALL_CAPABILITY_NAMES, DiscoveryOptions, DiscoveryReport, ModelCapabilities, capability_by_name,
    discover, normalize_base,
};
pub use error::DiscoveryError;
pub use probe::{Prober, TINY_PNG, probe_capability};
pub use translation::{
    CATALOGO_DE_OPENROUTER, el_catalogo_es_mudo, es_modelo_de_traduccion, juicio_de_openrouter,
    mapa_de_traduccion, normalizar_id,
};
pub use types::{ALL_CAPABILITIES, CapState, Capability, Evidence, Tri, Verdict, classify};

#[cfg(feature = "cancel")]
pub use discovery::discover_with_cancel;
