//! Tipos compartidos: la logica ternaria (si / no / desconocido), el juicio de
//! una respuesta HTTP y el modelo de evidencia acumulada.

use serde::Serialize;

/// Resultado de tres estados. La distincion clave del proyecto: "desconocido"
/// nunca se colapsa en "no".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tri {
    Yes,
    No,
    #[default]
    Unknown,
}

impl Tri {
    pub fn is_unknown(self) -> bool {
        self == Tri::Unknown
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Tri::Yes => "si",
            Tri::No => "no",
            Tri::Unknown => "?",
        }
    }
}

pub fn tri(value: Option<&serde_json::Value>) -> Tri {
    match value {
        Some(serde_json::Value::Bool(true)) => Tri::Yes,
        Some(serde_json::Value::Bool(false)) => Tri::No,
        Some(serde_json::Value::String(s)) => match s.to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Tri::Yes,
            "false" | "no" | "0" => Tri::No,
            _ => Tri::Unknown,
        },
        _ => Tri::Unknown,
    }
}

/// Capacidades que el programa sabe comprobar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Vision,
    TextToSpeech,
    SpeechToText,
    /// Transcripcion con marcas de tiempo **por palabra** (`+word`).
    ///
    /// Va despues de `SpeechToText` a proposito, y el orden no es decorativo: sin
    /// transcripcion base no puede haber marcas por palabra, y tanto la planificacion de
    /// sondeos como la propia sonda se apoyan en esa dependencia. Ver `needs_probe` y
    /// `probe_model` en `discovery.rs`.
    SpeechToTextWords,
    Embeddings,
    ImageGeneration,
    ToolCalling,
    Reasoning,
    /// Traducir conservando la estructura del texto y con control de estilo.
    ///
    /// Va al final y no junto a las demás de texto porque su comprobación no es una sonda
    /// suelta: son cuatro criterios que se leen del catálogo —salida de texto, formato
    /// estructurado, temperatura y no ser un modelo especializado— y, cuando el proveedor no
    /// publica metadatos, un respaldo contra el catálogo de un tercero. Ver `translation.rs`.
    Translation,
}

impl Capability {
    pub fn label(self) -> &'static str {
        match self {
            Capability::Vision => "vision",
            Capability::TextToSpeech => "tts",
            Capability::SpeechToText => "stt",
            Capability::SpeechToTextWords => "stt_words",
            Capability::Embeddings => "embeddings",
            Capability::ImageGeneration => "image_gen",
            Capability::ToolCalling => "tools",
            Capability::Reasoning => "reasoning",
            Capability::Translation => "translation",
        }
    }
    pub fn column(self) -> &'static str {
        match self {
            Capability::Vision => "VIS",
            Capability::TextToSpeech => "TTS",
            Capability::SpeechToText => "STT",
            Capability::SpeechToTextWords => "WORDS",
            Capability::Embeddings => "EMB",
            Capability::ImageGeneration => "IMG",
            Capability::ToolCalling => "TOOLS",
            Capability::Reasoning => "REAS",
            Capability::Translation => "TRANSL",
        }
    }
}

/// Todas las capacidades que el programa comprueba, en orden de presentacion.
pub const ALL_CAPABILITIES: &[Capability] = &[
    Capability::Vision,
    Capability::TextToSpeech,
    // La base va **antes** que las marcas por palabra: hay codigo que se apoya en este orden.
    Capability::SpeechToText,
    Capability::SpeechToTextWords,
    Capability::Embeddings,
    Capability::ImageGeneration,
    Capability::ToolCalling,
    Capability::Reasoning,
    Capability::Translation,
];

/// Como se interpreto una respuesta HTTP concreta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Yes,
    No,
    Unknown,
}

/// Traduce (codigo, cuerpo del error) a un veredicto.
///
/// La regla que evita el error clasico: 401/402/403/429 significan
/// "desconocido", jamas "no soportado". Un 429 de Mistral con
/// x-ratelimit-limit-req-minute: 0 parece cuota agotada y en realidad es
/// "este modelo no esta en tu plan".
pub fn classify(status: u16, body: &str) -> (Verdict, String) {
    let lower = body.to_ascii_lowercase();
    match status {
        200..=299 => (Verdict::Yes, format!("HTTP {status}")),
        400 | 404 | 415 | 422 => {
            let negative_markers = [
                "does not accept image",
                "not support image",
                "unsupported image",
                "does not support vision",
                "image input",
                "text-only",
                "text only",
                "unsupported content",
                "invalid content",
                "does not accept audio",
                "does not support audio",
                "audio input",
                "not a multimodal",
                "no vision",
            ];
            if negative_markers.iter().any(|m| lower.contains(m)) {
                (Verdict::No, format!("HTTP {status}: rechaza la modalidad"))
            } else if status == 404 {
                (
                    Verdict::Unknown,
                    format!("HTTP {status}: modelo o ruta inexistente"),
                )
            } else {
                (
                    Verdict::Unknown,
                    format!("HTTP {status}: error de parametros"),
                )
            }
        }
        401 => (Verdict::Unknown, "HTTP 401: credencial rechazada".into()),
        402 => (Verdict::Unknown, "HTTP 402: sin saldo o plan".into()),
        403 => (Verdict::Unknown, "HTTP 403: sin permiso".into()),
        429 => (Verdict::Unknown, "HTTP 429: cuota o ritmo".into()),
        500..=599 => (
            Verdict::Unknown,
            format!("HTTP {status}: error del proveedor"),
        ),
        _ => (Verdict::Unknown, format!("HTTP {status}")),
    }
}

/// Una pieza de evidencia para una capacidad.
#[derive(Debug, Clone, Serialize)]
pub struct Evidence {
    /// "catalogo" o "prueba".
    pub source: String,
    pub verdict: Tri,
    pub note: String,
}

/// Estado acumulado de una capacidad: el valor final y de donde salio.
#[derive(Debug, Clone, Serialize)]
pub struct CapState {
    pub value: Tri,
    /// "catalogo" | "prueba" | "desconocido"
    pub origin: String,
    pub evidence: Vec<Evidence>,
}

impl Default for CapState {
    fn default() -> Self {
        Self {
            value: Tri::Unknown,
            origin: "desconocido".into(),
            evidence: Vec::new(),
        }
    }
}

impl CapState {
    /// Fija el valor desde el catalogo (el nombre describe el origen del dato,
    /// no el receptor, de ahi el allow) (solo si sigue desconocido).
    #[allow(clippy::wrong_self_convention)]
    pub fn from_catalog(&mut self, value: Tri, note: impl Into<String>) {
        let note = note.into();
        if !value.is_unknown() {
            self.evidence.push(Evidence {
                source: "catalogo".into(),
                verdict: value,
                note: note.clone(),
            });
            if self.value.is_unknown() {
                self.value = value;
                self.origin = "catalogo".into();
            }
        } else if !note.is_empty() {
            self.evidence.push(Evidence {
                source: "catalogo".into(),
                verdict: Tri::Unknown,
                note,
            });
        }
    }

    /// Registra el resultado de una prueba activa.
    pub fn apply_verdict(&mut self, verdict: Verdict, note: impl Into<String>) {
        let value = match verdict {
            Verdict::Yes => Tri::Yes,
            Verdict::No => Tri::No,
            Verdict::Unknown => Tri::Unknown,
        };
        // Un positivo siempre manda; un negativo solo si no habia un si previo.
        let takes = value == Tri::Yes || self.value.is_unknown();
        self.evidence.push(Evidence {
            source: "prueba".into(),
            verdict: value,
            note: note.into(),
        });
        if takes && !value.is_unknown() {
            self.value = value;
            self.origin = "prueba".into();
        }
    }
}
