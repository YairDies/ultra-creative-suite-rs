//! Las dos fases del descubrimiento, sin linea de ordenes y sin imprimir nada.
//!
//! Esto es la traduccion de la herramienta de la que sale: se lee el catalogo, se
//! decide que queda sin resolver y se sondea **solo eso**. Lo que aqui no hay es nada
//! de presentacion: los formatos de salida (tabla, JSON, CSV) eran del binario, y los
//! datos salen ahora en un informe serializable.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use futures::stream::{self, StreamExt};
use serde::Serialize;
use serde_json::Value;

use crate::catalog::{self, CatalogModel};
use crate::error::DiscoveryError;
use crate::probe::{Prober, probe_capability};
use crate::types::{ALL_CAPABILITIES, CapState, Capability, Evidence, Tri, Verdict, classify};

/// Los nombres que entiende [`capability_by_name`], en orden de presentacion.
pub const ALL_CAPABILITY_NAMES: &[&str] = &[
    "vision",
    "tts",
    "stt",
    "stt_words",
    "embeddings",
    "image_gen",
    "tools",
    "reasoning",
];

/// Traduce un nombre escrito a mano a una capacidad.
///
/// Se aceptan los sinonimos que la gente escribe de verdad (`imagen`, `voice`,
/// `functions`), no solo el nombre canonico: quien lo teclea es una persona editando
/// un fichero de configuracion.
#[must_use]
pub fn capability_by_name(name: &str) -> Option<Capability> {
    match name.trim().to_ascii_lowercase().as_str() {
        "vision" | "imagen" | "image" => Some(Capability::Vision),
        "tts" | "audio_speech" | "voice" => Some(Capability::TextToSpeech),
        "stt" | "audio_transcription" | "transcribe" => Some(Capability::SpeechToText),
        "stt_words" | "words" | "timestamps_words" => Some(Capability::SpeechToTextWords),
        "embeddings" | "embedding" | "emb" => Some(Capability::Embeddings),
        "image_gen" | "images" | "text_to_image" => Some(Capability::ImageGeneration),
        "tools" | "tool_calling" | "functions" => Some(Capability::ToolCalling),
        "reasoning" | "reason" => Some(Capability::Reasoning),
        _ => None,
    }
}

/// Normaliza la direccion base: sin barra final y con el `/v1`.
///
/// Se admite lo que la gente pega en el formulario, que casi nunca es lo que la API
/// espera: con `/v1`, sin el, con la barra final o con `/models` de mas.
#[must_use]
pub fn normalize_base(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches("/");
    // El `/models` se quita **antes** de mirar el `/v1`, y el orden no es un detalle: la
    // version que se copio lo miraba despues, asi que una direccion pegada con
    // `.../v1/models` entraba por la rama de "ya trae /v1" y se quedaba tal cual. El
    // resultado era pedir `.../v1/models/models`, que no existe. Lo destapo la prueba de
    // este crate.
    if let Some(stripped) = trimmed.strip_suffix("/models") {
        return stripped.to_string();
    }
    if trimmed.ends_with("/v1") || trimmed.contains("/v1/") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/v1")
    }
}
/// Como se quiere la ejecucion.
#[derive(Debug, Clone)]
pub struct DiscoveryOptions {
    /// Direccion base, con o sin `/v1`: se normaliza aqui.
    pub base_url: String,
    /// Clave de API. Este crate no la guarda ni la escribe en ningun sitio.
    pub api_key: String,
    /// Tiempo limite por peticion. Por debajo de 5 s se sube a 5 s.
    pub timeout: Duration,
    /// Modelos sondeados a la vez. `1` es secuencial; lo razonable es 3-6.
    pub concurrency: usize,
    /// Sondea solo lo que el catalogo dejo desconocido.
    pub probe: bool,
    /// Sondea todas las capacidades de todos los modelos: lento y caro.
    pub probe_all: bool,
    /// Capacidades a considerar. Vacio equivale a [`ALL_CAPABILITIES`].
    pub capabilities: Vec<Capability>,
    /// Si el catalogo no sirve, probar solo estos modelos (coincidencia por
    /// subcadena, sin distinguir mayusculas).
    pub models_filter: Option<Vec<String>>,
    /// No leer el catalogo: trabajar solo con `models_filter`.
    pub no_catalog: bool,
    /// Guarda en el informe una traza de lo que se fue pidiendo.
    pub verbose: bool,
}

impl DiscoveryOptions {
    /// El caso corriente: descubrir todo lo que quede sin resolver.
    #[must_use]
    pub fn for_provider(base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            timeout: Duration::from_secs(30),
            concurrency: 4,
            probe: true,
            probe_all: false,
            capabilities: ALL_CAPABILITIES.to_vec(),
            models_filter: None,
            no_catalog: false,
            verbose: false,
        }
    }
}

/// Lo que se averiguo de un modelo.
#[derive(Debug, Clone, Serialize)]
pub struct ModelCapabilities {
    /// Identificador con el que se llama al modelo.
    pub id: String,
    /// Nombre para ensenar, si el proveedor lo publica.
    pub name: Option<String>,
    /// Ventana de contexto, si el proveedor la publica.
    pub context_window: Option<u64>,
    /// Datos sueltos que merece la pena no perder (`owned_by`, precio, alias...).
    pub extra: Vec<(String, String)>,
    /// Estado de cada capacidad, con su evidencia.
    pub caps: BTreeMap<Capability, CapState>,
}
impl ModelCapabilities {
    /// Parte del catalogo: todo lo que el proveedor declara, y desconocido en lo que
    /// no dice nada.
    fn from_catalog(model: &CatalogModel) -> Self {
        let mut caps = BTreeMap::new();
        for capability in ALL_CAPABILITIES {
            caps.insert(*capability, CapState::default());
        }
        let c = &model.caps;
        for (capability, value, note) in [
            (Capability::Vision, c.vision, "capabilities.vision"),
            (
                Capability::TextToSpeech,
                c.text_to_speech,
                "capabilities.audio_speech",
            ),
            (
                Capability::SpeechToText,
                c.speech_to_text,
                "capabilities.audio_transcription",
            ),
            (
                Capability::Embeddings,
                c.embeddings,
                "capabilities.embedding",
            ),
            (
                Capability::ImageGeneration,
                c.image_generation,
                "modalidades de salida",
            ),
            (
                Capability::ToolCalling,
                c.tool_calling,
                "capabilities.function_calling",
            ),
            (Capability::Reasoning, c.reasoning, "capabilities.reasoning"),
        ] {
            if let Some(state) = caps.get_mut(&capability) {
                state.from_catalog(value, note);
            }
        }
        Self {
            id: model.id.clone(),
            name: model.name.clone(),
            context_window: model.context_window,
            extra: model.extra.clone(),
            caps,
        }
    }

    /// El valor de una capacidad. Lo que no esta, esta desconocido.
    #[must_use]
    pub fn value(&self, capability: Capability) -> Tri {
        self.caps
            .get(&capability)
            .map_or(Tri::Unknown, |state| state.value)
    }

    /// De donde salio ese valor: catalogo, prueba o desconocido.
    #[must_use]
    pub fn origin(&self, capability: Capability) -> &str {
        self.caps
            .get(&capability)
            .map_or("desconocido", |state| state.origin.as_str())
    }

    /// Si por el nombre del modelo es verosimil que sea de esa familia.
    ///
    /// Es lo que evita sondear los embeddings en un modelo de conversacion: en modo
    /// dirigido solo se prueban las familias cuyo nombre lo insinua.
    fn looks_like_family(&self, capability: Capability) -> bool {
        let id = self.id.to_ascii_lowercase();
        match capability {
            Capability::TextToSpeech => {
                id.contains("tts") || id.contains("speech") || id.contains("audio")
            }
            Capability::SpeechToText => {
                id.contains("whisper")
                    || id.contains("transcribe")
                    || id.contains("stt")
                    || id.contains("asr")
            }
            Capability::Embeddings => {
                id.contains("embed") || id.contains("bge") || id.contains("gte")
            }
            Capability::ImageGeneration => {
                id.contains("dall-e")
                    || id.contains("flux")
                    || id.contains("image")
                    || id.contains("sd")
            }
            _ => false,
        }
    }
}

/// El resultado completo de una ejecucion.
#[derive(Debug, Clone, Serialize)]
pub struct DiscoveryReport {
    /// Direccion base ya normalizada, que es la que se uso.
    pub base_url: String,
    /// Los modelos, ordenados por identificador.
    pub models: Vec<ModelCapabilities>,
    /// Lo que no salio bien pero no impidio seguir (catalogo caido, familia ausente).
    pub warnings: Vec<String>,
    /// Traza de lo que se pidio. Vacia salvo que se pida con `verbose`.
    pub trace: Vec<String>,
    /// Cuanto tardo, en milisegundos.
    pub elapsed_ms: u128,
}
/// Decide si una capacidad necesita sonda.
fn needs_probe(report: &ModelCapabilities, capability: Capability, probe_all: bool) -> bool {
    let Some(state) = report.caps.get(&capability) else {
        return false;
    };
    if probe_all {
        return true;
    }
    if !state.value.is_unknown() {
        return false;
    }
    match capability {
        // Las familias caras solo se prueban si el nombre las insinua.
        Capability::TextToSpeech
        | Capability::SpeechToText
        | Capability::Embeddings
        | Capability::ImageGeneration => report.looks_like_family(capability),
        // Las marcas por palabra heredan la verosimilitud de la transcripcion base, y
        // ademas se callan si la base ya se nego: sin transcripcion no hay marcas.
        Capability::SpeechToTextWords => {
            report.looks_like_family(Capability::SpeechToText)
                && report
                    .caps
                    .get(&Capability::SpeechToText)
                    .is_none_or(|state| state.value != Tri::No)
        }
        // Vision, herramientas y razonamiento son baratos y del chat: siempre.
        _ => true,
    }
}

/// Sondea un modelo, en secuencia, solo lo que siga sin resolverse.
///
/// En secuencia dentro del modelo a proposito: las peticiones de un mismo modelo
/// seguidas disparan antes los limites de ritmo del proveedor que unas pocas en
/// paralelo entre modelos distintos.
async fn probe_model(
    prober: Prober,
    mut report: ModelCapabilities,
    wanted: Vec<Capability>,
) -> ModelCapabilities {
    for capability in wanted {
        let pending = report
            .caps
            .get(&capability)
            .is_some_and(|state| state.value.is_unknown());
        if !pending {
            continue;
        }
        // Dependencia entre capacidades: sin transcripcion base no puede haber marcas por
        // palabra, asi que no se gasta una peticion en comprobarlo. Se apoya en que la base
        // va antes en `ALL_CAPABILITIES`, que es el orden en que llega `wanted`.
        if capability == Capability::SpeechToTextWords {
            let base = report
                .caps
                .get(&Capability::SpeechToText)
                .map(|state| state.value);
            match base {
                Some(Tri::Yes) => {}
                // La base se nego: no hay transcripcion, asi que tampoco marcas. Este si es
                // un no de verdad.
                Some(Tri::No) => {
                    if let Some(state) = report.caps.get_mut(&capability) {
                        state.apply_verdict(
                            Verdict::No,
                            "sin transcripcion base no hay marcas por palabra",
                        );
                    }
                    continue;
                }
                // La base quedo **sin determinar**. Aqui no se puede decir que no: no se sabe.
                // Marcarlo como no seria justo el error que este crate existe para impedir
                // —colapsar desconocido en no—, asi que se deja en desconocido con el motivo.
                _ => {
                    if let Some(state) = report.caps.get_mut(&capability) {
                        state.apply_verdict(
                            Verdict::Unknown,
                            "la transcripcion base quedo sin determinar, asi que las marcas por palabra tampoco se pudieron comprobar",
                        );
                    }
                    continue;
                }
            }
        }
        let (verdict, note) = probe_capability(&prober, &report.id, capability).await;
        if let Some(state) = report.caps.get_mut(&capability) {
            state.apply_verdict(verdict, note);
        }
    }
    report
}
/// Punto de entrada: descubre que sabe hacer cada modelo del proveedor.
///
/// Es `async` porque reune sondeos en vuelo, pero **no** crea ningun runtime: quien
/// llama decide donde se ejecuta. En esta suite es un hilo propio.
///
/// # Errors
///
/// Solo si la direccion base no sirve o si el catalogo no es JSON. Que el catalogo no
/// responda, o que un modelo conteste 401, no es un error: queda en `warnings` o en la
/// evidencia, con la capacidad en desconocido.
pub async fn discover(options: DiscoveryOptions) -> Result<DiscoveryReport, DiscoveryError> {
    let started = Instant::now();
    let base = normalize_base(&options.base_url);
    if base.is_empty() || base == "/v1" {
        return Err(DiscoveryError::InvalidBaseUrl(options.base_url.clone()));
    }

    let timeout = options.timeout.max(Duration::from_secs(5));
    let prober = Prober::new(&base, &options.api_key, timeout);
    let mut warnings: Vec<String> = Vec::new();
    let mut trace: Vec<String> = Vec::new();
    let verbose = options.verbose;
    macro_rules! trazar {
        ($($arg:tt)*) => {
            if verbose {
                trace.push(format!($($arg)*));
            }
        };
    }

    // ---- Fase 1: el catalogo -------------------------------------------------
    let mut catalog_models: Vec<CatalogModel> = Vec::new();
    if !options.no_catalog {
        let (status, body) = prober.get("models").await;
        trazar!("GET {base}/models -> {status}");
        if !(200..300).contains(&status) {
            let (_, note) = classify(status, &body);
            warnings.push(format!("el catalogo no respondio ({note})"));
        } else {
            match serde_json::from_str::<Value>(&body) {
                Ok(parsed) => {
                    catalog_models = catalog::parse_catalog(&parsed);
                    trazar!("catalogo: {} modelos", catalog_models.len());
                }
                Err(error) => {
                    warnings.push(format!("el catalogo no es JSON valido ({error})"));
                }
            }
        }
    }

    // Sin catalogo, los modelos salen de la lista que se haya pasado a mano.
    if catalog_models.is_empty() {
        match &options.models_filter {
            Some(lista) => {
                for id in lista {
                    if !id.trim().is_empty() {
                        catalog_models.push(CatalogModel {
                            id: id.trim().to_string(),
                            ..CatalogModel::default()
                        });
                    }
                }
            }
            None => {
                if !options.probe && !options.probe_all {
                    // Sin catalogo y sin nada que sondear no hay trabajo: un informe
                    // vacio es la respuesta honesta, no un error.
                    return Ok(DiscoveryReport {
                        base_url: base,
                        models: Vec::new(),
                        warnings,
                        trace,
                        elapsed_ms: started.elapsed().as_millis(),
                    });
                }
            }
        }
    }

    // El filtro por nombre se aplica tambien cuando el catalogo si respondio.
    if let Some(filtro) = &options.models_filter {
        let agujas: Vec<String> = filtro
            .iter()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        if !agujas.is_empty() {
            catalog_models.retain(|modelo| {
                let id = modelo.id.to_ascii_lowercase();
                agujas.iter().any(|aguja| id.contains(aguja))
            });
        }
    }

    let wanted: Vec<Capability> = if options.capabilities.is_empty() {
        ALL_CAPABILITIES.to_vec()
    } else {
        options.capabilities.clone()
    };

    let mut reports: Vec<ModelCapabilities> = catalog_models
        .iter()
        .map(ModelCapabilities::from_catalog)
        .collect();
    // ---- Fase 2: los sondeos -------------------------------------------------
    if options.probe || options.probe_all {
        // Las familias de endpoints se comprueban UNA vez por proveedor: si
        // /audio/speech no existe, ninguna capacidad TTS puede existir, y eso ahorra
        // una peticion por modelo.
        let mut disabled: Vec<Capability> = Vec::new();
        for capability in [
            Capability::TextToSpeech,
            Capability::SpeechToText,
            Capability::Embeddings,
            Capability::ImageGeneration,
        ] {
            if !wanted.contains(&capability) {
                continue;
            }
            let path = match capability {
                Capability::TextToSpeech => "audio/voices",
                Capability::SpeechToText => "audio/transcriptions",
                Capability::Embeddings => "embeddings",
                Capability::ImageGeneration => "images/generations",
                _ => continue,
            };
            let (status, body) = prober.get(path).await;
            trazar!("GET {base}/{path} -> {status}");
            let lower = body.to_ascii_lowercase();
            let missing = status == 404
                && (lower.contains("unknown endpoint") || lower.contains("not found"));
            if missing {
                disabled.push(capability);
                for report in &mut reports {
                    if let Some(state) = report.caps.get_mut(&capability) {
                        state.apply_verdict(Verdict::No, format!("el proveedor no expone /{path}"));
                    }
                }
                warnings.push(format!("familia /{path}: no existe, se omite"));
            } else if !(200..300).contains(&status) {
                for report in &mut reports {
                    if let Some(state) = report.caps.get_mut(&capability) {
                        state.evidence.push(Evidence {
                            source: "prueba".into(),
                            verdict: Tri::Unknown,
                            note: format!("la familia /{path} respondio {status}"),
                        });
                    }
                }
            }
        }

        let concurrency = options.concurrency.max(1);
        let planned: Vec<(usize, Vec<Capability>)> = reports
            .iter()
            .enumerate()
            .map(|(indice, report)| {
                let lista: Vec<Capability> = wanted
                    .iter()
                    .copied()
                    .filter(|c| !disabled.contains(c))
                    .filter(|c| needs_probe(report, *c, options.probe_all))
                    .collect();
                (indice, lista)
            })
            .filter(|(_, lista)| !lista.is_empty())
            .collect();

        let total: usize = planned.iter().map(|(_, lista)| lista.len()).sum();
        trazar!(
            "sondeando {} modelos, {} peticiones de prueba ({} a la vez)",
            planned.len(),
            total,
            concurrency
        );

        let results = stream::iter(planned.into_iter().map(|(indice, lista)| {
            let prober = prober.clone();
            let report = reports[indice].clone();
            async move { (indice, probe_model(prober, report, lista).await) }
        }))
        .buffer_unordered(concurrency)
        .collect::<Vec<_>>()
        .await;

        for (indice, report) in results {
            reports[indice] = report;
        }
    }

    reports.sort_by(|a, b| a.id.cmp(&b.id));

    Ok(DiscoveryReport {
        base_url: base,
        models: reports,
        warnings,
        trace,
        elapsed_ms: started.elapsed().as_millis(),
    })
}

/// Como [`discover`], pero deja de sondear si quien llama se lo pide.
///
/// No se mete dentro de [`discover`] para no obligar a todo el mundo a pasar un testigo
/// de cancelacion: quien no lo necesite, llama a la otra. El caso que lo justifica: la
/// ventana que pidio el descubrimiento se cierra antes de que termine.
///
/// # Errors
///
/// Las mismas que [`discover`], mas [`DiscoveryError::Cancelled`] si se pidio parar
/// antes de terminar.
#[cfg(feature = "cancel")]
pub async fn discover_with_cancel(
    options: DiscoveryOptions,
    cancel: tokio_util::sync::CancellationToken,
) -> Result<DiscoveryReport, DiscoveryError> {
    tokio::select! {
        biased;
        () = cancel.cancelled() => Err(DiscoveryError::Cancelled),
        report = discover(options) => report,
    }
}
