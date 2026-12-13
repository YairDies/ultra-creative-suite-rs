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

pub mod base64;

/// Versión del contrato. Se sube cuando un mensaje cambia de forma.
///
/// **La 2 cambió la forma de los bytes.** Los tres campos `body` —el del sobre, el de la
/// petición de inferencia y el de la respuesta— viajaban antes como un array de números, y ahora
/// viajan en base64 (ver el módulo `base64`): era el motivo de que un audio de 40 MiB produjera
/// un sobre de 1,85 GB. Un lado viejo y otro nuevo **no se entienden**, y por eso la versión se
/// publica en `/v1/health` y el cliente la comprueba antes de mandar nada, en vez de fallar con
/// un «no se entiende» que no dice qué pasa.
pub const CONTRACT_VERSION: u32 = 2;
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
    #[serde(default, with = "base64::en_base64")]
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
    #[serde(with = "base64::en_base64")]
    pub body: Vec<u8>,
    /// Si el cliente quiere saber qué proveedor se usó.
    #[serde(default)]
    pub explain: bool,
    /// Idioma esperado del resultado, en ISO-639-1 de dos letras (`es`, `en`, `sr`).
    ///
    /// Va aquí, en el contrato, y no dentro de `body`, por una razón de reparto: `body` es el
    /// formato del adaptador, que las aplicaciones no conocen ni deben conocer. El idioma, en
    /// cambio, es una decisión de quien pide la tarea, y el servicio la propaga.
    ///
    /// Si falta, **no se adivina**: el adaptador hace lo de siempre (que Whisper detecte el
    /// idioma del audio, y el modelo de visión conteste en el que le salga del prompt).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}
/// Comprueba y normaliza el idioma de una tarea.
///
/// Se acepta **solo** el código ISO-639-1 de dos letras, en minúsculas al devolverlo. No se
/// valida contra una lista cerrada a propósito: la interfaz habla 74 idiomas y las APIs
/// aceptan un conjunto amplio, así que una lista nuestra se quedaría corta el día que alguien
/// añada uno. Lo que sí se rechaza es lo que ninguna API entiende: `español`, `e`, o una
/// variante regional como `es-ES-extra`.
///
/// `None` y una cadena vacía significan «no se dijo», que es un caso legítimo y no un error.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si lo que llegó no es un código de dos letras.
pub fn idioma_de_la_tarea(lengua: Option<&str>) -> Result<Option<String>, String> {
    let Some(lengua) = lengua.map(str::trim).filter(|lengua| !lengua.is_empty()) else {
        return Ok(None);
    };

    if lengua.len() == 2 && lengua.chars().all(|letra| letra.is_ascii_alphabetic()) {
        return Ok(Some(lengua.to_ascii_lowercase()));
    }

    Err(format!(
        "«{lengua}» no es un código de idioma de dos letras: se espera ISO-639-1, como «es» o «en»"
    ))
}

/// Respuesta del servicio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// El resultado.
    #[serde(with = "base64::en_base64")]
    pub body: Vec<u8>,
    /// Qué proveedor atendió al final, para poder explicarlo.
    pub served_by: String,
    /// Cuántos intentos se gastaron antes de acertar.
    pub attempts: u32,
    /// Los proveedores que se descartaron y por qué, en orden.
    #[serde(default)]
    pub failures: Vec<String>,
    /// La revisión de la configuración con la que se atendió.
    ///
    /// Está **en la estructura** y no solo en el JSON porque este mensaje se construía a mano en
    /// el servicio con un `json!` y se leía con la estructura: dos formas de escribir lo mismo, y
    /// la del servicio se quedó sin la codificación nueva de los bytes. El cliente recibía un
    /// array de números donde esperaba una cadena y contestaba «respuesta ilegible». Mientras el
    /// mensaje se escriba desde aquí, no pueden discrepar.
    #[serde(default)]
    pub revision: u64,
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
        assert_eq!(CONTRACT_VERSION, 2);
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

#[cfg(test)]
mod pruebas_del_idioma {
    use super::*;

    #[test]
    fn un_codigo_de_dos_letras_vale_y_se_devuelve_en_minusculas() {
        assert_eq!(
            idioma_de_la_tarea(Some("es")).expect("vale"),
            Some("es".to_string())
        );
        assert_eq!(
            idioma_de_la_tarea(Some("ES")).expect("vale"),
            Some("es".to_string())
        );
        assert_eq!(
            idioma_de_la_tarea(Some(" sr ")).expect("vale"),
            Some("sr".to_string())
        );
    }

    #[test]
    fn sin_idioma_no_es_un_error() {
        // «No lo dijo» es un caso legítimo: el adaptador hace entonces lo de siempre. Tratarlo
        // como error obligaría a toda aplicación a mandar un idioma, aunque no lo sepa.
        assert_eq!(idioma_de_la_tarea(None).expect("vale"), None);
        assert_eq!(idioma_de_la_tarea(Some("")).expect("vale"), None);
        assert_eq!(idioma_de_la_tarea(Some("   ")).expect("vale"), None);
    }

    #[test]
    fn lo_que_ninguna_api_entiende_se_rechaza() {
        // Los tres casos que pidió la fase, y el motivo de cada uno: un nombre de idioma no
        // es un código, una letra sola no identifica nada, y una variante regional no es
        // ISO-639-1. Se rechazan aquí y no en el proveedor, para que el usuario lea qué pasó.
        for malo in ["español", "e", "es-ES-extra", "espanol", "12", "e5"] {
            assert!(
                idioma_de_la_tarea(Some(malo)).is_err(),
                "«{malo}» no debería valer"
            );
        }
    }

    #[test]
    fn el_motivo_del_rechazo_dice_que_se_esperaba() {
        let motivo = idioma_de_la_tarea(Some("español")).expect_err("no vale");
        assert!(motivo.contains("español"), "{motivo}");
        assert!(motivo.contains("dos letras"), "{motivo}");
    }

    #[test]
    fn una_peticion_sin_idioma_se_lee_como_sin_idioma() {
        // El campo es opcional en el contrato: una aplicación que no lo mande tiene que
        // seguir funcionando tal cual.
        let json = serde_json::json!({
            "app": "ultra-captions",
            "capability": "speech-to-text+word",
            "body": "",
        });
        let peticion: InferenceRequest = serde_json::from_value(json).expect("se lee");
        assert_eq!(peticion.language, None);
    }

    #[test]
    fn una_peticion_con_idioma_se_lee_con_idioma() {
        let json = serde_json::json!({
            "app": "ultra-captions",
            "capability": "speech-to-text+word",
            "body": "",
            "language": "es",
        });
        let peticion: InferenceRequest = serde_json::from_value(json).expect("se lee");
        assert_eq!(peticion.language.as_deref(), Some("es"));
    }

    #[test]
    fn sin_idioma_el_campo_no_se_serializa() {
        // No se manda `"language": null`: un campo que no se pidió no viaja, y así el
        // contrato que ya hablaban las aplicaciones no cambia de forma.
        let peticion = InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "speech-to-text+word".to_string(),
            body: Vec::new(),
            explain: false,
            language: None,
        };
        let texto = serde_json::to_string(&peticion).expect("serializa");
        assert!(!texto.contains("language"), "{texto}");
    }
}
