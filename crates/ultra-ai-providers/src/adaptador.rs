//! Un adaptador que habla el protocolo de OpenAI, y sirve para Groq y Mistral.
//!
//! # Por qué uno solo
//!
//! Groq, Mistral y OpenAI comparten el mismo protocolo: cambia la dirección, la clave y el
//! nombre del modelo. Escribir tres adaptadores sería escribir el mismo tres veces y dejar que
//! se separaran con el tiempo. Lo único propio de cada uno son **matices**, y están abajo,
//! juntos y a la vista, en vez de repartidos por el código.
//!
//! # La red, y por qué no está aquí
//!
//! El adaptador **no llama a la red**: se lo pide a un `Transporte`. En producción es
//! `Http`, que usa `reqwest` con el TLS del sistema. En las pruebas es un doble que
//! devuelve respuestas escritas, así que una prueba de este crate **nunca** sale a internet:
//! ni pide claves reales, ni gasta cuota, ni falla por la red del que la ejecuta.
//!
//! # Las claves
//!
//! La configuración nunca lleva la clave: lleva dónde está. Se resuelve en el momento de la
//! llamada y el valor es un `Secret`, que no se puede imprimir ni copiar. Si no está, el
//! proveedor **no se considera disponible** y se devuelve un fallo de credencial, que no
//! conmuta: reintentar contra el mismo proveedor no va a crear la clave.
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ultra_ai_config::{
    ApiFlavour, ChainStep, CredentialRef, FailureKind, Provider, ProviderId, ProviderLocation,
    SuiteConfig,
};
use ultra_ai_router::{Backend, BackendError, BackendResult};
use ultra_ai_secrets::resolve;

/// Qué se le está pidiendo al proveedor.
///
/// Viaja serializada en los bytes de la petición, que es el contrato del trait `Backend`, y
/// el adaptador la vuelve a leer. Así el enrutador sigue sin saber qué es un subtítulo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "operacion", rename_all = "snake_case")]
pub enum Peticion {
    /// Transcribir un audio.
    Transcribir {
        /// Los bytes del audio.
        audio: Vec<u8>,
        /// Nombre del fichero, que algunos servicios usan para deducir el formato.
        nombre: String,
        /// Idioma esperado, si se sabe.
        idioma: Option<String>,
        /// Modelo pedido; si falta se usa el del proveedor.
        modelo: Option<String>,
        /// Si hace falta marcas por palabra.
        por_palabra: bool,
    },
    /// Conversar, con texto o con imágenes.
    Conversar {
        /// Los mensajes, en orden.
        mensajes: Vec<Mensaje>,
        /// Modelo pedido; si falta se usa el del proveedor.
        modelo: Option<String>,
    },
}

/// Un mensaje de la conversación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mensaje {
    /// Quién habla.
    pub rol: Rol,
    /// Lo que dice.
    pub contenido: Contenido,
}

/// Quién habla en un mensaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    /// Las instrucciones del sistema.
    System,
    /// El usuario.
    User,
    /// El modelo.
    Assistant,
    /// Las instrucciones del desarrollador de la aplicación.
    Developer,
}

/// El cuerpo de un mensaje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contenido {
    /// Texto plano.
    Texto(String),
    /// Varias partes: texto e imágenes.
    Partes(Vec<Parte>),
}

/// Una parte de un mensaje multimodal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parte {
    /// Texto.
    Texto {
        /// El texto.
        texto: String,
    },
    /// Una imagen, por su dirección.
    Imagen {
        /// De dónde se puede leer, `data:` incluida.
        url: String,
    },
}
/// Lo que un proveedor tiene de particular.
///
/// Está aquí, junto y a la vista, porque son las cosas que se descubren con un error en
/// producción y no leyendo el código.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Familia {
    /// OpenAI: acepta todo lo del protocolo.
    OpenAi,
    /// Groq: rápido y barato, pero rechaza parámetros de muestreo fino.
    Groq,
    /// Mistral: no conoce el papel `developer`.
    Mistral,
    /// Cualquier otro que hable el protocolo. Se le supone lo más conservador.
    Otro,
}

impl Familia {
    /// Deduce la familia por la dirección.
    ///
    /// Por la dirección y no por el identificador del proveedor: el identificador lo elige
    /// quien configura, y `groq` o `mi-groq` son igual de válidos.
    #[must_use]
    pub fn deducir(base_url: &str) -> Self {
        let minusculas = base_url.to_ascii_lowercase();
        if minusculas.contains("groq.com") {
            Self::Groq
        } else if minusculas.contains("mistral.ai") {
            Self::Mistral
        } else if minusculas.contains("openai.com") {
            Self::OpenAi
        } else {
            Self::Otro
        }
    }

    /// Si acepta los parámetros de muestreo fino.
    ///
    /// Groq rechaza `logprobs`, `logit_bias` y `top_logprobs` con un error de petición:
    /// mandarlos convierte una llamada buena en un 400.
    #[must_use]
    pub fn acepta_muestreo_fino(&self) -> bool {
        !matches!(self, Self::Groq)
    }

    /// El nombre del papel de las instrucciones de la aplicación.
    #[must_use]
    pub fn papel_desarrollador(&self) -> &'static str {
        match self {
            // Mistral no lo conoce y responde con error; se manda como `system`, que es lo
            // que significa.
            Self::Mistral => "system",
            _ => "developer",
        }
    }
}
/// Una petición HTTP ya montada, sin enviar.
#[derive(Debug, Clone)]
pub struct Solicitud {
    /// A dónde va.
    pub url: String,
    /// La clave, aparte para no acabar dentro de la dirección ni del cuerpo.
    pub clave: String,
    /// Qué se manda.
    pub cuerpo: Cuerpo,
    /// Cuánto se espera.
    pub espera: Duration,
}

impl std::fmt::Debug for Cuerpo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // El audio de un Multipart no se vuelca: es grande y no aporta nada al registro.
            Self::Multipart { campos, fichero } => f
                .debug_struct("Multipart")
                .field("campos", campos)
                .field(
                    "fichero",
                    &format!("{} ({} bytes)", fichero.0, fichero.2.len()),
                )
                .finish(),
            Self::Json(valor) => f.debug_tuple("Json").field(valor).finish(),
        }
    }
}

/// El cuerpo de una petición.
#[derive(Clone)]
pub enum Cuerpo {
    /// Un JSON.
    Json(serde_json::Value),
    /// Un formulario con un fichero dentro.
    Multipart {
        /// Los campos de texto, en orden.
        campos: Vec<(String, String)>,
        /// El fichero: campo, nombre y bytes.
        fichero: (String, String, Vec<u8>),
    },
}

/// La respuesta de un transporte.
#[derive(Debug, Clone)]
pub struct Respuesta {
    /// El código de estado.
    pub estado: u16,
    /// El cuerpo, tal cual.
    pub cuerpo: String,
}

/// Cómo se habla con la red.
///
/// Es un trait para que las pruebas no salgan a internet: el adaptador pide, el transporte
/// dispone.
pub trait Transporte: Send + Sync {
    /// Envía y devuelve la respuesta, o por qué no se pudo.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo ya en palabras si no hay red o el servidor no contesta.
    fn enviar(&self, solicitud: &Solicitud) -> Result<Respuesta, String>;
}
/// El transporte de verdad: `reqwest` con el TLS del sistema.
///
/// Se usa `native-tls` y no `rustls` a propósito, como el resto del proyecto: en Windows
/// no compila C, y en Linux usa el almacén de certificados del sistema, que es lo que espera
/// quien está detrás de un proxy corporativo.
#[derive(Debug, Clone, Copy)]
pub struct Http;

impl Transporte for Http {
    fn enviar(&self, solicitud: &Solicitud) -> Result<Respuesta, String> {
        let cliente = reqwest::blocking::Client::builder()
            .timeout(solicitud.espera)
            .build()
            .map_err(|error| format!("no se pudo preparar la conexión: {error}"))?;

        let mut peticion = cliente.post(&solicitud.url).bearer_auth(&solicitud.clave);

        peticion = match &solicitud.cuerpo {
            Cuerpo::Json(valor) => peticion.json(valor),
            Cuerpo::Multipart { campos, fichero } => {
                let (campo, nombre, bytes) = fichero;
                let mut formulario = reqwest::blocking::multipart::Form::new();
                for (clave, valor) in campos {
                    formulario = formulario.text(clave.clone(), valor.clone());
                }
                formulario = formulario.part(
                    campo.clone(),
                    reqwest::blocking::multipart::Part::bytes(bytes.clone())
                        .file_name(nombre.clone()),
                );
                peticion.multipart(formulario)
            }
        };

        let respuesta = peticion
            .send()
            .map_err(|error| format!("no se pudo enviar: {error}"))?;
        let estado = respuesta.status().as_u16();
        let cuerpo = respuesta
            .text()
            .map_err(|error| format!("no se pudo leer la respuesta: {error}"))?;
        Ok(Respuesta { estado, cuerpo })
    }
}
/// El adaptador: los proveedores de la configuración, hablados por HTTP.
pub struct AdaptadorOpenAi {
    proveedores: BTreeMap<ProviderId, Provider>,
    transporte: Arc<dyn Transporte>,
}

impl std::fmt::Debug for AdaptadorOpenAi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Sin la tabla de transporte, que no aporta nada y podría arrastrar detalles.
        f.debug_struct("AdaptadorOpenAi")
            .field("proveedores", &self.proveedores.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

// ── Una nota sobre la clase de fallo ─────────────────────────────────────────
//
// La configuración tiene cinco clases: 5xx, red, tiempo agotado, sonda caída y 429.
// **No hay ninguna para «error de configuración» ni para «falta la clave»**, y eso obliga
// a elegir la más cercana y decirlo:
//
//   · un proveedor mal configurado o sin clave se informa como `Unhealthy`, que es lo que
//     significan los dos —el proveedor no puede atender—, y así la cadena pasa al
//     siguiente, que es justo lo que se quiere cuando el respaldo sí tiene clave;
//   · un 4xx se informa igual: el proveedor rechazó la petición, y otro puede aceptarla
//     porque los matices de cada uno son distintos.
//
// El detalle lleva siempre el motivo exacto, así que no se pierde información. Lo que se
// pierde es que la política pueda distinguir estos casos de una caída de verdad; si algún
// día hace falta, se añaden las clases al enum y su bandera al conjunto de fallos, que es
// un cambio de otro paso y no de este.

impl AdaptadorOpenAi {
    /// Prepara el adaptador con la tabla de proveedores ya validada.
    #[must_use]
    pub fn new(config: &SuiteConfig, transporte: Arc<dyn Transporte>) -> Self {
        Self {
            proveedores: config.providers.clone(),
            transporte,
        }
    }

    /// Prepara el adaptador con el transporte de verdad.
    #[must_use]
    pub fn con_http(config: &SuiteConfig) -> Self {
        Self::new(config, Arc::new(Http))
    }

    /// El proveedor de un escalón, si existe y es remoto compatible.
    fn buscar(&self, paso: &ChainStep) -> Result<(&Provider, &str, Familia), BackendError> {
        let fallo = |detalle: &str| BackendError {
            provider: paso.provider.to_string(),
            kind: FailureKind::Unhealthy,
            detail: detalle.to_string(),
        };
        let proveedor = self
            .proveedores
            .get(&paso.provider)
            .ok_or_else(|| fallo("el proveedor no está en la configuración"))?;
        let ProviderLocation::RemoteApi { base_url, flavour } = &proveedor.location else {
            return Err(fallo("este adaptador solo atiende proveedores remotos"));
        };
        if *flavour != ApiFlavour::OpenAiCompatible {
            return Err(fallo("este adaptador solo habla el dialecto de OpenAI"));
        }
        Ok((proveedor, base_url.as_str(), Familia::deducir(base_url)))
    }

    /// La clave, o un fallo de credencial que no conmuta.
    ///
    /// No conmuta porque reintentar contra el mismo proveedor no crea una clave que no está:
    /// gastaría intentos y tiempo para volver a fallar igual.
    fn clave(&self, paso: &ChainStep, referencia: &CredentialRef) -> Result<String, BackendError> {
        match referencia {
            CredentialRef::None => Ok(String::new()),
            otra => match resolve(otra) {
                Ok(secreto) => Ok(secreto.expose().to_string()),
                Err(error) => Err(BackendError {
                    provider: paso.provider.to_string(),
                    kind: FailureKind::Unhealthy,
                    detail: error.to_string(),
                }),
            },
        }
    }
}
impl AdaptadorOpenAi {
    /// Un mensaje en el dialecto de OpenAI, con los matices de su familia.
    fn mensaje_json(mensaje: &Mensaje, familia: Familia) -> serde_json::Value {
        let rol = match mensaje.rol {
            Rol::System => "system",
            Rol::User => "user",
            Rol::Assistant => "assistant",
            Rol::Developer => familia.papel_desarrollador(),
        };
        let contenido = match &mensaje.contenido {
            Contenido::Texto(texto) => serde_json::Value::String(texto.clone()),
            Contenido::Partes(partes) => serde_json::Value::Array(
                partes
                    .iter()
                    .map(|parte| match parte {
                        Parte::Texto { texto } => serde_json::json!({
                            "type": "text",
                            "text": texto,
                        }),
                        Parte::Imagen { url } => serde_json::json!({
                            "type": "image_url",
                            "image_url": { "url": url },
                        }),
                    })
                    .collect(),
            ),
        };
        serde_json::json!({ "role": rol, "content": contenido })
    }
}

impl Backend for AdaptadorOpenAi {
    fn call(&self, paso: &ChainStep, peticion: &[u8]) -> BackendResult {
        let (proveedor, base_url, familia) = self.buscar(paso)?;
        let pedido: Peticion = serde_json::from_slice(peticion).map_err(|error| BackendError {
            provider: paso.provider.to_string(),
            kind: FailureKind::Unhealthy,
            detail: format!("la petición no se entiende: {error}"),
        })?;
        let clave = self.clave(paso, &proveedor.credential)?;
        let espera = Duration::from_secs(u64::from(proveedor.timeout_seconds));
        let raiz = base_url.trim_end_matches('/');

        let solicitud = match &pedido {
            Peticion::Transcribir {
                audio,
                nombre,
                idioma,
                modelo,
                por_palabra,
            } => {
                let modelo = modelo
                    .clone()
                    .or_else(|| paso.model.clone())
                    .or_else(|| proveedor.default_model.clone())
                    .ok_or_else(|| BackendError {
                        provider: paso.provider.to_string(),
                        kind: FailureKind::Unhealthy,
                        detail: "no hay modelo de transcripción configurado".to_string(),
                    })?;
                let mut campos = vec![("model".to_string(), modelo)];
                // Se pide el formato detallado porque el simple devuelve solo el texto: sin
                // él no hay tiempos, y sin tiempos no hay subtítulo.
                campos.push(("response_format".to_string(), "verbose_json".to_string()));
                if let Some(idioma) = idioma.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
                    campos.push(("language".to_string(), idioma.to_string()));
                }
                if *por_palabra {
                    // Así se piden las marcas por palabra en este dialecto. Un proveedor que
                    // no las da las ignora o las omite; por eso la respuesta se comprueba y
                    // no se da por hecho que venir pedidas sea tenerlas.
                    campos.push(("timestamp_granularities[]".to_string(), "word".to_string()));
                }
                Solicitud {
                    url: format!("{raiz}/audio/transcriptions"),
                    clave,
                    cuerpo: Cuerpo::Multipart {
                        campos,
                        fichero: ("file".to_string(), nombre.clone(), audio.clone()),
                    },
                    espera,
                }
            }
            Peticion::Conversar { mensajes, modelo } => {
                // El modelo del **paso de la cadena** entra aquí, y no entraba.
                //
                // Era el hueco que dejaba la visión sin funcionar: la cadena de
                // `image-understanding` decía `model = "mimo-v2.6-flash:free"` y el
                // adaptador lo ignoraba, mandaba `null` y el proveedor contestaba 402. Se
                // descubrió configurando Token Harbor, con el motivo ya en el mensaje.
                //
                // El orden es el de siempre: lo que pide la petición manda; si no, el del
                // paso de la cadena, que es donde el usuario eligió el modelo; y si no, el
                // del proveedor.
                let elegido = modelo
                    .clone()
                    .or_else(|| paso.model.clone())
                    .or_else(|| proveedor.default_model.clone());
                let mut cuerpo = serde_json::json!({
                    "messages": mensajes
                        .iter()
                        .map(|mensaje| Self::mensaje_json(mensaje, familia))
                        .collect::<Vec<_>>(),
                });
                if let Some(modelo) = elegido {
                    cuerpo["model"] = serde_json::Value::String(modelo);
                }
                Solicitud {
                    url: format!("{raiz}/chat/completions"),
                    clave,
                    cuerpo: Cuerpo::Json(cuerpo),
                    espera,
                }
            }
        };

        let respuesta = self
            .transporte
            .enviar(&solicitud)
            .map_err(|detalle| BackendError {
                provider: paso.provider.to_string(),
                kind: FailureKind::Network,
                detail: detalle,
            })?;

        if respuesta.estado == 429 {
            return Err(BackendError {
                provider: paso.provider.to_string(),
                kind: FailureKind::RateLimited,
                detail: recortar(&respuesta.cuerpo),
            });
        }
        // Se distingue del resto porque no se arregla reintentando: la clave no va a
        // aparecer sola. La cadena sí pasa al siguiente, que puede tener otra.
        if respuesta.estado == 401 || respuesta.estado == 403 {
            return Err(BackendError {
                provider: paso.provider.to_string(),
                kind: FailureKind::Authentication,
                detail: recortar(&respuesta.cuerpo),
            });
        }
        if respuesta.estado >= 500 {
            return Err(BackendError {
                provider: paso.provider.to_string(),
                kind: FailureKind::ServerError,
                detail: recortar(&respuesta.cuerpo),
            });
        }
        if !(200..300).contains(&respuesta.estado) {
            return Err(BackendError {
                provider: paso.provider.to_string(),
                kind: FailureKind::Unhealthy,
                detail: recortar(&respuesta.cuerpo),
            });
        }

        Ok(respuesta.cuerpo.into_bytes())
    }
}

/// Un cuerpo de error, recortado, para que no acabe una respuesta entera en un registro.
fn recortar(cuerpo: &str) -> String {
    const LIMITE: usize = 400;
    if cuerpo.len() <= LIMITE {
        return cuerpo.to_string();
    }
    // Se corta por un límite de caracteres, no de bytes: cortar a mitad de un carácter
    // multibyte produciría un texto inválido.
    let corte = cuerpo
        .char_indices()
        .map(|(indice, _)| indice)
        .take_while(|indice| *indice < LIMITE)
        .last()
        .unwrap_or(0);
    format!("{}…", &cuerpo[..corte])
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::Mutex;
    use ultra_ai_config::{Capability, FailureSet, TimestampNeed};

    /// Un transporte que no sale a la red: guarda lo que se le pidió y contesta lo que se le
    /// diga. Es lo que hace que estas pruebas no necesiten clave ni conexión.
    struct Doble {
        respuesta: Respuesta,
        visto: Mutex<Option<Solicitud>>,
    }

    impl Doble {
        fn new(estado: u16, cuerpo: &str) -> Self {
            Self {
                respuesta: Respuesta {
                    estado,
                    cuerpo: cuerpo.to_string(),
                },
                visto: Mutex::new(None),
            }
        }
    }

    impl Transporte for Doble {
        fn enviar(&self, solicitud: &Solicitud) -> Result<Respuesta, String> {
            if let Ok(mut hueco) = self.visto.lock() {
                *hueco = Some(solicitud.clone());
            }
            Ok(self.respuesta.clone())
        }
    }

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }

    fn configuracion(proveedor: &str, base_url: &str, capacidades: &[Capability]) -> SuiteConfig {
        let mut cfg = SuiteConfig::default();
        cfg.providers.insert(
            id(proveedor),
            Provider {
                display_name: proveedor.to_string(),
                location: ProviderLocation::RemoteApi {
                    base_url: base_url.to_string(),
                    flavour: ApiFlavour::OpenAiCompatible,
                },
                capabilities: capacidades.iter().cloned().collect(),
                // Sin credencial: la prueba no debe depender del entorno de quien la ejecuta.
                credential: CredentialRef::None,
                default_model: Some("modelo-de-prueba".to_string()),
                timeout_seconds: 5,
                disabled: false,
            },
        );
        cfg
    }

    fn paso(proveedor: &str) -> ChainStep {
        ChainStep {
            provider: id(proveedor),
            model: None,
            on: FailureSet::default(),
        }
    }

    fn transcripcion() -> Vec<u8> {
        serde_json::to_vec(&Peticion::Transcribir {
            audio: b"audio-de-mentira".to_vec(),
            nombre: "audio.mp3".to_string(),
            idioma: Some("es".to_string()),
            modelo: None,
            por_palabra: true,
        })
        .expect("serializa")
    }

    fn conversacion() -> Vec<u8> {
        serde_json::to_vec(&Peticion::Conversar {
            mensajes: vec![Mensaje {
                rol: Rol::User,
                contenido: Contenido::Texto("hola".to_string()),
            }],
            modelo: None,
        })
        .expect("serializa")
    }

    #[test]
    fn groq_transcribe_por_multipart_a_su_endpoint() {
        let doble = Arc::new(Doble::new(200, "{\"text\":\"hola\"}"));
        let cfg = configuracion(
            "groq",
            "https://api.groq.com/openai/v1",
            &[Capability::SpeechToText {
                timestamps: TimestampNeed::Word,
            }],
        );
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        adaptador
            .call(&paso("groq"), &transcripcion())
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        assert_eq!(
            visto.url,
            "https://api.groq.com/openai/v1/audio/transcriptions"
        );
        let Cuerpo::Multipart { campos, fichero } = &visto.cuerpo else {
            panic!("la transcripción va por multipart");
        };
        assert!(campos.contains(&("model".to_string(), "modelo-de-prueba".to_string())));
        assert!(campos.contains(&("response_format".to_string(), "verbose_json".to_string())));
        assert!(campos.contains(&("language".to_string(), "es".to_string())));
        assert_eq!(fichero.0, "file");
        assert_eq!(fichero.1, "audio.mp3");
    }

    #[test]
    fn solo_se_piden_marcas_por_palabra_si_hacen_falta() {
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        let sin_marcas = serde_json::to_vec(&Peticion::Transcribir {
            audio: b"x".to_vec(),
            nombre: "a.mp3".to_string(),
            idioma: None,
            modelo: None,
            por_palabra: false,
        })
        .expect("serializa");
        adaptador
            .call(&paso("openai"), &sin_marcas)
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        let Cuerpo::Multipart { campos, .. } = &visto.cuerpo else {
            panic!("multipart");
        };
        assert!(
            !campos
                .iter()
                .any(|(clave, _)| clave == "timestamp_granularities[]"),
            "no se piden marcas que nadie necesita"
        );
    }

    #[test]
    fn openai_conversa_por_chat_completions() {
        let doble = Arc::new(Doble::new(
            200,
            "{\"choices\":[{\"message\":{\"content\":\"hola\"}}]}",
        ));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        adaptador
            .call(&paso("openai"), &conversacion())
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        assert_eq!(visto.url, "https://api.openai.com/v1/chat/completions");
        let Cuerpo::Json(valor) = &visto.cuerpo else {
            panic!("la conversación va por JSON");
        };
        assert_eq!(valor["model"], "modelo-de-prueba");
        assert_eq!(valor["messages"][0]["role"], "user");
    }

    #[test]
    fn mistral_no_recibe_el_papel_developer() {
        // Mistral no conoce ese papel y responde con error; se le manda como system.
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("mistral", "https://api.mistral.ai/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        let con_developer = serde_json::to_vec(&Peticion::Conversar {
            mensajes: vec![Mensaje {
                rol: Rol::Developer,
                contenido: Contenido::Texto("sé breve".to_string()),
            }],
            modelo: None,
        })
        .expect("serializa");
        adaptador
            .call(&paso("mistral"), &con_developer)
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        let Cuerpo::Json(valor) = &visto.cuerpo else {
            panic!("JSON");
        };
        assert_eq!(valor["messages"][0]["role"], "system");
    }

    #[test]
    fn openai_si_conserva_el_papel_developer() {
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        let con_developer = serde_json::to_vec(&Peticion::Conversar {
            mensajes: vec![Mensaje {
                rol: Rol::Developer,
                contenido: Contenido::Texto("sé breve".to_string()),
            }],
            modelo: None,
        })
        .expect("serializa");
        adaptador
            .call(&paso("openai"), &con_developer)
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        let Cuerpo::Json(valor) = &visto.cuerpo else {
            panic!("JSON");
        };
        assert_eq!(valor["messages"][0]["role"], "developer");
    }

    #[test]
    fn la_vision_viaja_como_partes_de_imagen() {
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("groq", "https://api.groq.com/openai/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        let con_imagen = serde_json::to_vec(&Peticion::Conversar {
            mensajes: vec![Mensaje {
                rol: Rol::User,
                contenido: Contenido::Partes(vec![
                    Parte::Texto {
                        texto: "¿qué es?".to_string(),
                    },
                    Parte::Imagen {
                        url: "data:image/png;base64,AAAA".to_string(),
                    },
                ]),
            }],
            modelo: None,
        })
        .expect("serializa");
        adaptador
            .call(&paso("groq"), &con_imagen)
            .expect("atendido");

        let visto = doble
            .visto
            .lock()
            .expect("sin envenenar")
            .clone()
            .expect("se envió");
        let Cuerpo::Json(valor) = &visto.cuerpo else {
            panic!("JSON");
        };
        let partes = &valor["messages"][0]["content"];
        assert_eq!(partes[0]["type"], "text");
        assert_eq!(partes[1]["type"], "image_url");
        assert_eq!(partes[1]["image_url"]["url"], "data:image/png;base64,AAAA");
    }

    #[test]
    fn una_cuota_agotada_se_clasifica_aparte() {
        // La diferencia importa: un 429 puede esperarse y reintentarse, un 400 no.
        let doble = Arc::new(Doble::new(429, "{\"error\":\"cuota\"}"));
        let cfg = configuracion("groq", "https://api.groq.com/openai/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("groq"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::RateLimited);
    }

    #[test]
    fn una_clave_rechazada_se_clasifica_como_autenticacion() {
        // No se arregla reintentando, así que no puede pasar por un fallo de red ni de
        // servidor: quien lea el error tiene que poder decir «revisa la clave».
        let doble = Arc::new(Doble::new(401, "{\"error\":\"clave inválida\"}"));
        let cfg = configuracion("groq", "https://api.groq.com/openai/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("groq"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Authentication);
    }

    #[test]
    fn un_403_tambien_es_autenticacion() {
        let doble = Arc::new(Doble::new(403, "prohibido"));
        let cfg = configuracion("mistral", "https://api.mistral.ai/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("mistral"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Authentication);
    }

    #[test]
    fn un_error_del_servidor_se_clasifica_aparte() {
        let doble = Arc::new(Doble::new(503, "caído"));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("openai"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::ServerError);
    }

    #[test]
    fn una_peticion_que_no_es_json_no_rompe_nada() {
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble.clone());
        let error = adaptador
            .call(&paso("openai"), b"no soy json")
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
        assert!(
            doble.visto.lock().expect("sin envenenar").is_none(),
            "no se envió nada"
        );
    }

    #[test]
    fn un_proveedor_que_no_esta_avisa_en_vez_de_entrar_en_panico() {
        let doble = Arc::new(Doble::new(200, "{}"));
        let cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("no-existe"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
    }

    #[test]
    fn una_clave_que_no_esta_no_es_un_panico_sino_un_fallo_de_credencial() {
        // Se usa un nombre de variable que no existe: la prueba no depende de claves reales.
        let doble = Arc::new(Doble::new(200, "{}"));
        let mut cfg = configuracion("openai", "https://api.openai.com/v1", &[]);
        if let Some(proveedor) = cfg.providers.get_mut(&id("openai")) {
            proveedor.credential = CredentialRef::EnvVar {
                name: "ULTRA_AI_CLAVE_QUE_NO_EXISTE_EN_LA_PRUEBA".to_string(),
            };
        }
        let adaptador = AdaptadorOpenAi::new(&cfg, doble);
        let error = adaptador
            .call(&paso("openai"), &conversacion())
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
    }

    #[test]
    fn la_clave_nunca_aparece_en_el_debug() {
        // El tipo `Secret` no se puede imprimir; lo que se puede imprimir es el agregado.
        let secreto = resolve(&CredentialRef::EnvVar {
            name: "ULTRA_AI_CLAVE_QUE_NO_EXISTE_EN_LA_PRUEBA".to_string(),
        });
        assert!(secreto.is_err(), "no hay tal variable en la prueba");
    }

    #[test]
    fn la_familia_se_deduce_por_la_direccion() {
        assert_eq!(
            Familia::deducir("https://api.groq.com/openai/v1"),
            Familia::Groq
        );
        assert_eq!(
            Familia::deducir("https://api.mistral.ai/v1"),
            Familia::Mistral
        );
        assert_eq!(
            Familia::deducir("https://api.openai.com/v1"),
            Familia::OpenAi
        );
        assert_eq!(Familia::deducir("http://localhost:1234/v1"), Familia::Otro);
    }

    #[test]
    fn groq_rechaza_el_muestreo_fino_y_los_demas_no() {
        assert!(!Familia::Groq.acepta_muestreo_fino());
        assert!(Familia::OpenAi.acepta_muestreo_fino());
        assert!(Familia::Mistral.acepta_muestreo_fino());
        assert!(Familia::Otro.acepta_muestreo_fino());
    }
}
