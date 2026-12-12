//! El contrato entre las aplicaciones de la suite y el servicio central.
//!
//! Esto es lo único que una aplicación necesita para hablar con el servicio, y es
//! deliberadamente pequeño y **versionado**: el transporte (memoria compartida) y los
//! proveedores quedan detrás. Una aplicación nueva de la suite no elige proveedor ni
//! sabe que existe slotbus; pide una capacidad.
//!
//! El transporte que usa el servicio hoy habla en forma de HTTP (método, ruta, cuerpo
//! → estado, cuerpo), así que las rutas de abajo se leen como rutas de verdad y el
//! mismo enrutado podría servirse por HTTP sin cambiar el contrato.
use serde::{Deserialize, Serialize};
/// Versión del contrato. Se sube cuando un mensaje cambia de forma.
pub const CONTRACT_VERSION: u32 = 1;
/// El identificador de la ventana de configuración.
///
/// Vive en el contrato y no en cada lado por una razón: el servicio abre el canal con este
/// nombre y la ventana se conecta con él. Si cada uno tuviera su copia, un día dejarían de
/// coincidir y la ventana se quedaría sin poder pedirle nada al servicio, con un «el canal
/// no existe» que no dice por qué.
pub const APP_AJUSTES: &str = "ultra-ai-settings";
/// Las rutas del servicio.
pub mod rutas {
    /// Consultar la ruta resuelta de una capacidad.
    pub const RESOLVER: &str = "/v1/route";
    /// Pedir una inferencia.
    pub const INFERIR: &str = "/v1/infer";
    /// Dar de alta una aplicación en el catálogo.
    pub const REGISTRAR: &str = "/v1/apps";
    /// Pedir que se abra la interfaz de configuración.
    pub const ABRIR_AJUSTES: &str = "/v1/settings/open";
    /// Comprobar que el servicio está vivo.
    pub const SALUD: &str = "/v1/health";
    /// Volver a leer la configuración y aplicarla **sin reiniciar**.
    ///
    /// Es `POST` porque tiene efectos: la configuración que se está sirviendo cambia. Va en
    /// su propia ruta y no dentro de `/v1/health` para que se pueda pedir explícitamente y
    /// para que un sondeo de salud no dispare recargas sin querer.
    pub const RECARGAR: &str = "/v1/reload";
}

/// El sobre que viaja por el canal local, con la misma forma que una petición HTTP.
///
/// Se eligió esta forma por dos razones: es la que usa el transporte de memoria compartida
/// que `slotbus` expone (método, ruta, cuerpo → estado, cuerpo), y permite servir el mismo
/// enrutado por HTTP real sin cambiar el contrato ni los mensajes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    /// Método: `GET` o `POST`, como en HTTP.
    pub method: String,
    /// Ruta, de las de [`rutas`].
    pub path: String,
    /// Cuerpo, ya serializado por quien manda.
    #[serde(default)]
    pub body: Vec<u8>,
}

impl Envelope {
    /// Una petición sin cuerpo.
    #[must_use]
    pub fn get(path: &str) -> Self {
        Self {
            method: "GET".to_string(),
            path: path.to_string(),
            body: Vec::new(),
        }
    }

    /// Una petición con cuerpo.
    #[must_use]
    pub fn post(path: &str, body: Vec<u8>) -> Self {
        Self {
            method: "POST".to_string(),
            path: path.to_string(),
            body,
        }
    }
}

/// Petición de inferencia tal como la manda una aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// Qué aplicación la pide. Sirve para el registro y para el diagnóstico.
    pub app: String,
    /// Capacidad pedida, por su nombre estable.
    pub capability: String,
    /// El cuerpo de la petición, ya serializado por quien la manda.
    pub body: Vec<u8>,
    /// Si el cliente quiere saber qué proveedor se usó.
    #[serde(default)]
    pub explain: bool,
}
/// Respuesta del servicio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// El resultado.
    pub body: Vec<u8>,
    /// Qué proveedor atendió al final, para poder explicarlo.
    pub served_by: String,
    /// Cuántos intentos se gastaron antes de acertar.
    pub attempts: u32,
    /// Los proveedores que se descartaron y por qué, en orden.
    #[serde(default)]
    pub failures: Vec<String>,
}
/// Por qué no se pudo atender.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum ServiceError {
    /// El contrato no cuadra: versión distinta o mensaje mal formado.
    #[error("el contrato no cuadra: {detail}")]
    Contract {
        /// Qué no cuadra.
        detail: String,
    },
    /// No hay ninguna cadena que cubra la capacidad pedida.
    #[error("ninguna cadena cubre la capacidad «{capability}»")]
    NoRoute {
        /// La capacidad pedida.
        capability: String,
    },
    /// Se intentó la cadena entera y ningún proveedor respondió.
    #[error("la cadena se agotó tras {attempts} intento(s): {failures:?}")]
    ChainExhausted {
        /// Intentos gastados.
        attempts: u32,
        /// Motivo de cada intento fallido.
        failures: Vec<String>,
    },
    /// El servicio no está levantado.
    #[error("el servicio de IA no está disponible")]
    Unavailable,
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn las_rutas_llevan_version() {
        // Si una ruta cambia sin subir la versión, un cliente viejo falla de formas
        // raras; el prefijo deja claro que hay contrato y que se versiona.
        assert!(rutas::RESOLVER.starts_with("/v1/"));
        assert!(rutas::INFERIR.starts_with("/v1/"));
        assert_eq!(CONTRACT_VERSION, 1);
    }
    #[test]
    fn el_error_de_cadena_agotada_dice_cuantos_intentos_y_por_que() {
        // Es el mensaje que se lee en un informe de fallo; si no dice los motivos,
        // obliga a reproducir el problema para saber qué pasó.
        let error = ServiceError::ChainExhausted {
            attempts: 2,
            failures: vec![
                "groq: server-error".to_string(),
                "mistral: timeout".to_string(),
            ],
        };
        let texto = error.to_string();
        assert!(texto.contains('2'));
        assert!(texto.contains("timeout"));
    }
}
/// La respuesta de una transcripción, tal como llega del proveedor.
///
/// # Qué es y qué no es
///
/// Es el **cuerpo del proveedor, sin interpretar**: `body` lleva sus bytes tal cual, y esta
/// estructura solo dice qué se puede esperar de ellos. El servicio **no lo convierte en
/// subtítulos**: no agrupa palabras en líneas, no decide cortes y no produce `.srt`. Eso es
/// edición, y la edición es de la aplicación.
///
/// # Las dos formas que hay que saber leer
///
/// * la de los proveedores compatibles con OpenAI, con `segments` y —si se pidieron—
///   `words`;
/// * la de `whisper.cpp` con `--output_format json`, que trae `transcription` con
///   `offsets` en milisegundos.
///
/// El cliente acepta las dos. Aquí solo queda escrito el contrato, para que no haya que
/// adivinarlo leyendo los adaptadores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscriptionBody {
    /// El cuerpo del proveedor, sin tocar.
    pub body: Vec<u8>,
    /// Qué forma tiene `body`, para que el cliente no tenga que adivinarlo.
    pub shape: ResponseShape,
}

/// La forma del cuerpo de una transcripción.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResponseShape {
    /// El dialecto de OpenAI: `segments` y, si se pidieron, `words`.
    OpenAiVerboseJson,
    /// El JSON de `whisper.cpp`: `transcription` con `offsets`.
    WhisperCppJson,
    /// No se reconoce: el cliente decide qué hacer, y lo mínimo es no romperse.
    Unknown,
}

impl TranscriptionBody {
    /// Reconoce la forma mirando el cuerpo, sin analizarlo del todo.
    ///
    /// Mira si el texto trae `transcription` o `segments`: es suficiente para saber por dónde
    /// empezar, y no cuesta analizar megabytes de audio solo para elegir el analizador.
    #[must_use]
    pub fn detectar(body: Vec<u8>) -> Self {
        let texto = String::from_utf8_lossy(&body);
        let shape = if texto.contains("\"transcription\"") {
            ResponseShape::WhisperCppJson
        } else if texto.contains("\"segments\"") || texto.contains("\"words\"") {
            ResponseShape::OpenAiVerboseJson
        } else {
            ResponseShape::Unknown
        };
        Self { body, shape }
    }
}
