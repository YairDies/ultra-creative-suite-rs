//! El servicio: qué contesta a cada ruta del contrato.
//!
//! La atención está aquí y **no** en el bucle de red, por una razón de pruebas: así se
//! puede comprobar qué responde el servicio a cada petición sin abrir un canal. El bucle
//! de red (aceptar conexión, leer sobre, llamar a [`handle`], contestar) es la parte
//! tonta; lo que hay que probar es esto.
//!
//! La revisión de la configuración viaja en cada respuesta que depende de ella. Es lo que
//! permite que una aplicación sepa que su copia quedó vieja sin volver a preguntar: hoy
//! la configuración se lee al arrancar, pero el número está desde el principio para que
//! añadir la recarga no cambie el contrato.
use arc_swap::ArcSwap;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use ultra_ai_bus::BusError;
use ultra_ai_bus::native::{Connection, Server};
use ultra_ai_config::{Capability, SuiteConfig};
use ultra_ai_proto::{Envelope, InferenceRequest, InferenceResponse, rutas};
use ultra_ai_providers::{ProviderError, prepare, provider_needs_credential};
use ultra_ai_router::{Backend, RouteError};
use ultra_ai_secrets::resolve;
/// Cómo se abre la interfaz de ajustes desde el servicio.
///
/// Es una función y no una llamada directa para poder probarlo: en una prueba no se quiere
/// que se abra una ventana de verdad, y sin embargo sí hay que comprobar que la ruta
/// contesta lo que debe.
pub type LanzadorDeAjustes = Arc<dyn Fn() -> Result<String, String> + Send + Sync>;
/// La revisión con la que arranca el servicio.
///
/// Es la 1 y no la 0: así «0» puede significar «no lo sé» en un cliente, sin ambigüedad.
pub const REVISION_INICIAL: u64 = 1;

/// Lo que se sustituye de golpe en una recarga: la configuración **y** con qué se atiende,
/// en el mismo paquete.
///
/// Van juntos a propósito. Si fueran dos campos sueltos habría un instante en el que la
/// configuración sería la nueva y el repartidor el viejo, y una petición que cayera justo ahí
/// elegiría un proveedor con las reglas de antes. Con un solo `Arc` inmutable ese estado
/// intermedio no existe: se ve el de antes o el de después.
pub struct Runtime {
    config: SuiteConfig,
    backend: Arc<dyn Backend + Send + Sync>,
    revision: u64,
}

impl Runtime {
    /// La configuración que este `Runtime` está sirviendo.
    #[must_use]
    pub fn config(&self) -> &SuiteConfig {
        &self.config
    }

    /// La revisión de esta configuración concreta.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

/// El estado que el servicio mantiene entre peticiones.
pub struct ServiceState {
    /// Lo que se está sirviendo ahora mismo.
    runtime: ArcSwap<Runtime>,
    /// Fuente de verdad de la revisión, **fuera** del `Runtime`.
    ///
    /// Está aquí y no dentro porque dos recargas a la vez leerían la misma revisión y las dos
    /// escribirían la misma: el número se quedaría corto. Con `fetch_add` cada recarga se lleva
    /// la suya y el `Runtime` que gana lleva la que le tocó.
    revision: AtomicU64,
    ajustes: LanzadorDeAjustes,
    /// El fichero que se relee al recargar.
    ruta: PathBuf,
}

impl ServiceState {
    /// Arma el estado con la configuración ya validada.
    #[must_use]
    pub fn new(
        config: SuiteConfig,
        ajustes: LanzadorDeAjustes,
        backend: Arc<dyn Backend + Send + Sync>,
        ruta: PathBuf,
    ) -> Self {
        Self {
            runtime: ArcSwap::from_pointee(Runtime {
                config,
                backend,
                revision: REVISION_INICIAL,
            }),
            revision: AtomicU64::new(REVISION_INICIAL),
            ajustes,
            ruta,
        }
    }

    /// La revisión actual de la configuración.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::SeqCst)
    }

    /// Lo que se está sirviendo, como instantánea.
    ///
    /// Devuelve el `Arc` entero y no una referencia: quien lo pida se queda con la
    /// configuración **y** el repartidor de ese momento hasta que lo suelte, aunque entre
    /// medias haya una recarga. Es lo que hace que una petición en vuelo termine con lo que
    /// empezó.
    #[must_use]
    pub fn runtime(&self) -> Arc<Runtime> {
        self.runtime.load_full()
    }

    /// El fichero del que se relee la configuración.
    #[must_use]
    pub fn ruta_de_configuracion(&self) -> &std::path::Path {
        &self.ruta
    }
}

/// Lo que responde la ruta de salud.
#[derive(Debug, Serialize)]
struct Salud {
    estado: &'static str,
    revision: u64,
    version_del_contrato: u32,
    /// Cuando se compilo este servicio, en segundos desde 1970.
    ///
    /// Va en la salud para que las aplicaciones puedan saber si el servicio que corre es **mas
    /// viejo** que ellas y relevarlo: recompilar no cambia el proceso que ya esta en marcha, y
    /// hasta ahora eso obligaba a matarlo a mano sin que nada lo dijera.
    compilado: u64,
    cadenas: usize,
    aplicaciones: usize,
    proveedores: Vec<SaludProveedor>,
}

/// La salud de un proveedor, con lo que hace falta para entender por qué no se usa.
#[derive(Debug, Serialize)]
struct SaludProveedor {
    id: String,
    nombre: String,
    /// Si podría atender ahora mismo (no desactivado y, si es local, con pesos).
    listo: bool,
    /// Si la credencial se pudo leer. Un proveedor remoto sin credencial no sirve.
    credencial_ok: bool,
    /// Qué le pasa, si le pasa algo.
    #[serde(skip_serializing_if = "Option::is_none")]
    detalle: Option<String>,
}

/// Lo que responde la ruta de enrutado.
#[derive(Debug, Serialize)]
struct Ruta {
    capacidad: String,
    revision: u64,
    /// Si hay cadena. Si no la hay, `pasos` va vacío y esto lo dice.
    enrutable: bool,
    pasos: Vec<PasoRuta>,
}

#[derive(Debug, Serialize)]
struct PasoRuta {
    proveedor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    modelo: Option<String>,
}

/// Un error del servicio, ya en forma de respuesta.
#[derive(Debug, Serialize)]
struct Fallo {
    error: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    intentos: Vec<String>,
}

/// Contesta a un sobre.
///
/// Nunca entra en pánico y nunca deja de contestar: un servicio que se cae porque le
/// mandan basura deja sin IA a las ocho aplicaciones. Todo lo que no se entiende sale
/// como un estado con el motivo.
#[must_use]
pub fn handle(state: &ServiceState, sobre: &Envelope) -> Envelope {
    // La ruta se compara sin la consulta: `/v1/route?capability=…` es la ruta
    // [`rutas::RESOLVER`] con un parámetro, no otra ruta.
    let ruta = sobre.path.split('?').next().unwrap_or_default();
    match ruta {
        rutas::SALUD => responder(200, &salud(&state.runtime())),
        rutas::RECARGAR => recargar(state),
        rutas::RESOLVER => resolver_ruta(state, sobre),
        rutas::INFERIR => inferir(state, sobre),
        rutas::ABRIR_AJUSTES => abrir_ajustes(state),
        otro => responder(
            404,
            &Fallo {
                error: format!("no conozco la ruta {otro}"),
                intentos: Vec::new(),
            },
        ),
    }
}

/// Monta la respuesta con un estado, en el sitio donde el transporte pone el método.
///
/// El transporte es de ida y vuelta, así que reutiliza el hueco del método para el estado
/// numérico: es la misma forma que usa HTTP y evita inventar un campo.
fn responder<T: Serialize>(estado: u16, cuerpo: &T) -> Envelope {
    let cuerpo = serde_json::to_vec(cuerpo).unwrap_or_default();
    Envelope {
        method: estado.to_string(),
        path: String::new(),
        body: cuerpo,
    }
}

/// La salud del servicio y de sus proveedores.
///
/// Recibe la **instantánea** y no el estado: así lo que cuenta de la configuración y la
/// revisión que anuncia son del mismo momento, aunque una recarga entre a mitad de armarlo.
fn salud(runtime: &Runtime) -> Salud {
    let proveedores = runtime
        .config
        .providers
        .iter()
        .map(|(id, proveedor)| {
            let mut detalle = None;
            let credencial_ok = if provider_needs_credential(proveedor) {
                match resolve(&proveedor.credential) {
                    Ok(_) => true,
                    Err(error) => {
                        detalle = Some(error.to_string());
                        false
                    }
                }
            } else {
                true
            };

            if proveedor.disabled {
                detalle = Some("desactivado a mano".to_string());
            } else if !proveedor.location.is_ready() && detalle.is_none() {
                detalle = Some("le faltan los pesos locales".to_string());
            }

            SaludProveedor {
                id: id.to_string(),
                nombre: proveedor.display_name.clone(),
                listo: proveedor.location.is_ready() && !proveedor.disabled && credencial_ok,
                credencial_ok,
                detalle,
            }
        })
        .collect();

    Salud {
        estado: "ok",
        revision: runtime.revision(),
        version_del_contrato: ultra_ai_proto::CONTRACT_VERSION,
        compilado: ultra_ai_bus::servicio::marca_de_compilacion(),
        cadenas: runtime.config.chains.len(),
        aplicaciones: runtime.config.apps.len(),
        proveedores,
    }
}

/// La ruta de una capacidad.
fn resolver_ruta(state: &ServiceState, sobre: &Envelope) -> Envelope {
    // Una sola instantánea para toda la respuesta: si se cargara dos veces, los pasos y la
    // revisión podrían venir de configuraciones distintas.
    let runtime = state.runtime();
    // La capacidad puede venir en el cuerpo (lo normal) o en la consulta de la ruta, que
    // es más cómodo para probar a mano desde la consola.
    let pedida = if sobre.body.is_empty() {
        capacidad_de_la_consulta(&sobre.path)
    } else {
        std::str::from_utf8(&sobre.body).ok().map(str::to_string)
    };

    let Some(nombre) = pedida else {
        return responder(
            400,
            &Fallo {
                error: "falta la capacidad".to_string(),
                intentos: Vec::new(),
            },
        );
    };

    let Some(capacidad) = Capability::from_slug(&nombre) else {
        return responder(
            400,
            &Fallo {
                error: format!("no conozco la capacidad {nombre}"),
                intentos: Vec::new(),
            },
        );
    };

    let pasos = runtime
        .config
        .chain_for(&capacidad)
        .map(|cadena| {
            cadena
                .steps
                .iter()
                .map(|paso| PasoRuta {
                    proveedor: paso.provider.to_string(),
                    modelo: paso.model.clone().or_else(|| {
                        runtime
                            .config
                            .providers
                            .get(&paso.provider)
                            .and_then(|p| p.default_model.clone())
                    }),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    responder(
        200,
        &Ruta {
            capacidad: capacidad.slug(),
            revision: runtime.revision(),
            enrutable: !pasos.is_empty(),
            pasos,
        },
    )
}

/// Saca la capacidad de una consulta tipo la que sigue a un interrogante.
fn capacidad_de_la_consulta(ruta: &str) -> Option<String> {
    let (_, consulta) = ruta.split_once('?')?;
    consulta
        .split('&')
        .find_map(|par| par.strip_prefix("capability="))
        .map(str::to_string)
}

/// Atiende una inferencia: recorre la cadena y devuelve qué pasó.
fn inferir(state: &ServiceState, sobre: &Envelope) -> Envelope {
    let Ok(peticion) = serde_json::from_slice::<InferenceRequest>(&sobre.body) else {
        return responder(
            400,
            &Fallo {
                error: "la petición de inferencia no se entiende".to_string(),
                intentos: Vec::new(),
            },
        );
    };

    let Some(capacidad) = Capability::from_slug(&peticion.capability) else {
        return responder(
            400,
            &Fallo {
                error: format!("no conozco la capacidad {}", peticion.capability),
                intentos: Vec::new(),
            },
        );
    };

    // El idioma se comprueba **aquí**, antes de gastar una llamada: un código que ninguna
    // API entiende no se arregla reintentando contra otro proveedor, así que no tiene
    // sentido que llegue a la cadena y la agote entera.
    let idioma = match ultra_ai_proto::idioma_de_la_tarea(peticion.language.as_deref()) {
        Ok(idioma) => idioma,
        Err(motivo) => {
            return responder(
                400,
                &Fallo {
                    error: motivo,
                    intentos: Vec::new(),
                },
            );
        }
    };

    // La conmutación la decide el enrutado, no este bucle: aquí solo se cuenta el
    // resultado.
    //
    // La instantánea se toma **aquí** y se mantiene durante el intento entero. Es lo que
    // hace que una inferencia en curso termine con la cadena con la que empezó aunque una
    // recarga entre a mitad: el `Arc` que se sostiene es el de antes.
    let runtime = state.runtime();
    let recorrido = ultra_ai_router::route(
        &runtime.config,
        &capacidad,
        runtime.backend.as_ref(),
        &peticion.body,
        idioma.as_deref(),
    );

    match recorrido {
        // La respuesta se arma con **la estructura del contrato** y no con un `json!` a mano.
        // Se hacía a mano, y esa copia se quedó sin el cambio de codificación de los bytes: el
        // cliente leía un array de números donde esperaba base64 y decía «respuesta ilegible»,
        // con la transcripción hecha y pagada. Con la estructura, la forma del mensaje se escribe
        // en un sitio solo.
        Ok(salida) => responder(
            200,
            &InferenceResponse {
                // La revisión con la que se atendió, para que el cliente sepa si su copia
                // quedó vieja sin volver a preguntar.
                revision: runtime.revision,
                served_by: salida.provider,
                attempts: salida.attempts,
                body: salida.body,
                failures: Vec::new(),
            },
        ),
        Err(RouteError::NoRoute { capability }) => responder(
            404,
            &Fallo {
                error: format!("ninguna cadena cubre {capability}"),
                intentos: Vec::new(),
            },
        ),
        Err(RouteError::Exhausted { attempts, failures }) => responder(
            503,
            &Fallo {
                error: format!("se intentó la cadena entera ({attempts} intento(s))"),
                intentos: failures,
            },
        ),
    }
}

/// Abre la interfaz de ajustes.
fn abrir_ajustes(state: &ServiceState) -> Envelope {
    match (state.ajustes)() {
        Ok(donde) => responder(
            200,
            &serde_json::json!({ "abierta": true, "programa": donde }),
        ),
        Err(error) => responder(
            503,
            &Fallo {
                error: format!("no se pudo abrir la configuración: {error}"),
                intentos: Vec::new(),
            },
        ),
    }
}

/// Por qué no se pudo aplicar una recarga.
#[derive(Debug)]
pub enum MotivoDeRecarga {
    /// El fichero no se pudo leer o no se entiende. La configuración anterior sigue.
    NoSePudoLeer(String),
    /// La configuración se leyó, pero no se sostiene. La anterior sigue.
    Invalida {
        /// Lo que impide que se sostenga.
        errores: Vec<String>,
        /// Lo que conviene saber aunque no impida nada.
        avisos: Vec<String>,
    },
}

/// Lo que se aplicó, para poder contestarlo.
#[derive(Debug, Serialize)]
pub struct Recarga {
    /// La revisión **nueva**, ya aplicada.
    pub revision: u64,
    /// Cuántos proveedores tiene la configuración nueva.
    pub proveedores: usize,
    /// Cuántas cadenas tiene.
    pub cadenas: usize,
    /// Lo que conviene saber de la configuración nueva.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub avisos: Vec<String>,
}

impl ServiceState {
    /// Aplica una configuración **ya leída**: valida, reconstruye y sustituye de golpe.
    ///
    /// Es la mitad pura de la recarga, y está separada de la lectura del fichero a propósito:
    /// así se puede probar el cambio —que es lo delicado— sin escribir en el disco ni depender
    /// del sistema de ficheros.
    ///
    /// # Errors
    ///
    /// [`MotivoDeRecarga::Invalida`] si la configuración no se sostiene. En ese caso **no se
    /// toca nada**: la validación entera ocurre antes del cambio, así que no hay forma de
    /// quedarse con media configuración nueva.
    pub fn aplicar(&self, config: SuiteConfig) -> Result<Recarga, MotivoDeRecarga> {
        let reporte = config.validate_with_models();
        if !reporte.errors.is_empty() {
            return Err(MotivoDeRecarga::Invalida {
                errores: reporte.errors.iter().map(ToString::to_string).collect(),
                avisos: reporte.warnings,
            });
        }

        let proveedores = config.providers.len();
        let cadenas = config.chains.len();
        // El repartidor se rehace entero con los proveedores nuevos. Clonar el viejo no
        // valdría: lleva dentro las direcciones y las credenciales de la configuración con la
        // que se construyó.
        let backend = Arc::new(ultra_ai_providers::repartidor::Repartidor::con_sistema(
            &config,
        ));

        // La revisión se pide **antes** del cambio y no del `Runtime` viejo: dos recargas a la
        // vez leerían el mismo número y las dos escribirían el mismo.
        let revision = self.revision.fetch_add(1, Ordering::SeqCst) + 1;
        self.runtime.store(Arc::new(Runtime {
            config,
            backend,
            revision,
        }));

        Ok(Recarga {
            revision,
            proveedores,
            cadenas,
            avisos: reporte.warnings,
        })
    }

    /// Relee el fichero de configuración y lo aplica.
    ///
    /// # Errors
    ///
    /// [`MotivoDeRecarga::NoSePudoLeer`] si el fichero no está o no se entiende, e
    /// [`MotivoDeRecarga::Invalida`] si no se sostiene. En los dos casos la configuración que se
    /// está sirviendo **no se toca**.
    pub fn recargar(&self) -> Result<Recarga, MotivoDeRecarga> {
        let texto = std::fs::read_to_string(&self.ruta).map_err(|error| {
            MotivoDeRecarga::NoSePudoLeer(format!("{}: {error}", self.ruta.display()))
        })?;
        let config = SuiteConfig::from_toml(&texto)
            .map_err(|error| MotivoDeRecarga::NoSePudoLeer(error.to_string()))?;
        self.aplicar(config)
    }
}

/// La ruta que relee la configuración y la aplica sin reiniciar.
///
/// Los estados que puede devolver son los mismos que usa el transporte: 200 si se aplicó, 422
/// si no. El 422 lleva el detalle para que quien lo pida pueda arreglar el fichero, y en los dos
/// casos la respuesta dice con qué revisión se está **quedando** el servicio, que es la de antes
/// cuando no se aplica nada.
fn recargar(state: &ServiceState) -> Envelope {
    // La revisión de partida se lee una vez: si la recarga se aplica, la respuesta lleva la
    // nueva; si no, esta, que es la que sigue sirviendo.
    let antes = state.revision();
    match state.recargar() {
        Ok(recarga) => responder(200, &recarga),
        Err(MotivoDeRecarga::NoSePudoLeer(motivo)) => responder(
            422,
            &serde_json::json!({
                "error": format!("no se pudo leer la configuración: {motivo}"),
                "revision": antes,
            }),
        ),
        Err(MotivoDeRecarga::Invalida { errores, avisos }) => responder(
            422,
            &serde_json::json!({
                "error": "configuración inválida",
                "revision": antes,
                "errors": errores,
                "warnings": avisos,
            }),
        ),
    }
}

/// Comprueba que los proveedores están listos, para avisar al arrancar.
///
/// # Errors
///
/// Devuelve el error de [`prepare`] si una credencial no se pudo resolver. El daemon lo
/// cuenta y **sigue**: un servicio no deja sin IA a ocho aplicaciones por una clave.
pub fn preparar_proveedores(config: &SuiteConfig) -> Result<usize, ProviderError> {
    prepare(config).map(|listos| listos.len())
}

/// Atiende una conexión hasta que el otro lado la cierra.
///
/// Devuelve cuántas peticiones se contestaron; el error del canal, si lo hubo, se
/// descarta a propósito: una conexión que se va no es un fallo del servicio.
pub fn atender(conexion: &mut Connection, state: &ServiceState) -> usize {
    let mut atendidas = 0;
    while let Ok(peticion) = conexion.receive() {
        let respuesta = handle(state, &peticion);
        if conexion.respond(&respuesta).is_err() {
            break;
        }
        atendidas += 1;
    }
    atendidas
}

/// El bucle del servicio: escucha y atiende cada conexión en su hilo.
///
/// Un hilo por conexión porque cada aplicación mantiene la suya abierta: si se atendiera
/// de una en una, una aplicación hablando dejaría mudas a las otras siete.
///
/// # Errors
///
/// [`BusError::Open`] si el canal no se puede abrir.
pub fn servir(servidor: Server, state: Arc<ServiceState>) -> Result<(), BusError> {
    loop {
        let mut conexion = servidor.accept()?;
        let state = Arc::clone(&state);
        std::thread::spawn(move || {
            // Si esta conexión falla, se pierde esta y nada más.
            let _ = atender(&mut conexion, &state);
        });
    }
}

#[cfg(test)]
mod pruebas {
    use std::collections::{BTreeMap, BTreeSet};

    use ultra_ai_config::{
        ApiFlavour, ChainStep, CredentialRef, FailureSet, FallbackChain, Provider, ProviderId,
        ProviderLocation,
    };

    use ultra_ai_providers::SinAdaptador;

    use super::*;

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }

    fn remoto(credential: CredentialRef) -> Provider {
        Provider {
            display_name: "Proveedor de prueba".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capabilities: BTreeSet::from([Capability::SpeechToText {
                timestamps: ultra_ai_config::TimestampNeed::Word,
            }]),
            credential,
            default_model: Some("modelo-por-defecto".to_string()),
            timeout_seconds: 30,
            disabled: false,
        }
    }

    /// Una configuración con una cadena de dos escalones para voz a texto por palabra.
    fn configuracion() -> SuiteConfig {
        let capacidad = Capability::SpeechToText {
            timestamps: ultra_ai_config::TimestampNeed::Word,
        };
        let mut providers = BTreeMap::new();
        providers.insert(
            id("groq"),
            remoto(CredentialRef::EnvVar {
                name: "ULTRA_AI_DAEMON_CLAVE_QUE_NO_EXISTE".to_string(),
            }),
        );
        providers.insert(id("local"), remoto(CredentialRef::None));

        SuiteConfig {
            providers,
            model_capabilities: BTreeMap::new(),
            chains: vec![
                FallbackChain::new(
                    capacidad,
                    vec![
                        ChainStep {
                            provider: id("groq"),
                            model: None,
                            on: FailureSet::default(),
                        },
                        ChainStep {
                            provider: id("local"),
                            model: Some("modelo-de-reserva".to_string()),
                            on: FailureSet::default(),
                        },
                    ],
                )
                .expect("tiene escalones"),
            ],
            apps: ultra_ai_config::AppRegistry::default(),
        }
    }

    fn estado() -> ServiceState {
        estado_con(Arc::new(|| Ok("ultra-ai-settings".to_string())))
    }

    fn estado_con(ajustes: LanzadorDeAjustes) -> ServiceState {
        ServiceState::new(
            configuracion(),
            ajustes,
            Arc::new(SinAdaptador),
            // No existe: estas pruebas no recargan del disco salvo las que lo preparan.
            std::path::PathBuf::from("no-existe-esta-prueba.toml"),
        )
    }

    fn cuerpo(respuesta: &Envelope) -> serde_json::Value {
        serde_json::from_slice(&respuesta.body).expect("la respuesta es JSON")
    }

    #[test]
    fn la_salud_cuenta_la_revision_y_lo_que_falta() {
        let respuesta = handle(&estado(), &Envelope::get(rutas::SALUD));
        assert_eq!(respuesta.method, "200");
        let json = cuerpo(&respuesta);
        assert_eq!(json["estado"], "ok");
        assert_eq!(json["revision"], 1);
        assert_eq!(json["cadenas"], 1);
        // El proveedor cuya clave no existe NO está listo, y se dice por qué: es lo que
        // hace falta para no perder media hora buscando el fallo.
        let groq = json["proveedores"]
            .as_array()
            .expect("hay proveedores")
            .iter()
            .find(|p| p["id"] == "groq")
            .expect("groq está");
        assert_eq!(groq["listo"], false);
        assert_eq!(groq["credencial_ok"], false);
        assert!(
            groq["detalle"]
                .as_str()
                .is_some_and(|d| d.contains("ULTRA_AI_DAEMON_CLAVE_QUE_NO_EXISTE"))
        );
    }

    #[test]
    fn la_ruta_devuelve_los_escalones_en_orden_y_con_su_modelo() {
        // El orden importa: es la preferencia. Y el modelo vacío se rellena con el del
        // proveedor, que es lo que el usuario espera ver.
        let respuesta = handle(
            &estado(),
            &Envelope::post(rutas::RESOLVER, b"speech-to-text+word".to_vec()),
        );
        assert_eq!(respuesta.method, "200");
        let json = cuerpo(&respuesta);
        assert_eq!(json["capacidad"], "speech-to-text+word");
        assert_eq!(json["enrutable"], true);
        let pasos = json["pasos"].as_array().expect("hay pasos");
        assert_eq!(pasos.len(), 2);
        assert_eq!(pasos[0]["proveedor"], "groq");
        assert_eq!(pasos[0]["modelo"], "modelo-por-defecto");
        assert_eq!(pasos[1]["proveedor"], "local");
        assert_eq!(pasos[1]["modelo"], "modelo-de-reserva");
    }

    #[test]
    fn la_capacidad_tambien_se_puede_pedir_en_la_consulta() {
        let respuesta = handle(
            &estado(),
            &Envelope::get("/v1/route?capability=speech-to-text+word"),
        );
        assert_eq!(respuesta.method, "200");
        assert_eq!(cuerpo(&respuesta)["enrutable"], true);
    }

    #[test]
    fn una_capacidad_sin_cadena_se_dice_y_no_se_finge() {
        let respuesta = handle(
            &estado(),
            &Envelope::post(rutas::RESOLVER, b"embeddings".to_vec()),
        );
        assert_eq!(respuesta.method, "200");
        let json = cuerpo(&respuesta);
        assert_eq!(json["enrutable"], false);
        assert_eq!(json["pasos"].as_array().map(Vec::len), Some(0));
    }

    #[test]
    fn una_capacidad_inventada_se_rechaza() {
        let respuesta = handle(
            &estado(),
            &Envelope::post(rutas::RESOLVER, b"traducir-a-marte".to_vec()),
        );
        assert_eq!(respuesta.method, "400");
        assert!(
            cuerpo(&respuesta)["error"]
                .as_str()
                .is_some_and(|e| e.contains("traducir-a-marte"))
        );
    }

    #[test]
    fn pedir_sin_capacidad_es_un_error_del_cliente() {
        let respuesta = handle(&estado(), &Envelope::post(rutas::RESOLVER, Vec::new()));
        assert_eq!(respuesta.method, "400");
        assert!(
            cuerpo(&respuesta)["error"]
                .as_str()
                .is_some_and(|e| e.contains("falta la capacidad"))
        );
    }

    #[test]
    fn una_inferencia_sin_adaptador_agota_la_cadena_y_lo_cuenta() {
        // No hay adaptador de proveedor conectado todavía. Lo correcto NO es fingir una
        // respuesta: es decir que se intentó la cadena entera y por qué falló cada paso.
        let peticion = ultra_ai_proto::InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "speech-to-text+word".to_string(),
            body: b"audio".to_vec(),
            explain: true,
            language: None,
        };
        let sobre = Envelope::post(
            rutas::INFERIR,
            serde_json::to_vec(&peticion).expect("serializa"),
        );
        let respuesta = handle(&estado(), &sobre);
        assert_eq!(respuesta.method, "503");
        let json = cuerpo(&respuesta);
        assert!(
            json["error"]
                .as_str()
                .is_some_and(|e| e.contains("cadena entera"))
        );
        // Dos escalones: los dos se intentaron.
        assert_eq!(json["intentos"].as_array().map(Vec::len), Some(2));
    }

    #[test]
    fn una_inferencia_de_una_capacidad_sin_cadena_es_404() {
        let peticion = ultra_ai_proto::InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "embeddings".to_string(),
            body: Vec::new(),
            explain: false,
            language: None,
        };
        let sobre = Envelope::post(
            rutas::INFERIR,
            serde_json::to_vec(&peticion).expect("serializa"),
        );
        assert_eq!(handle(&estado(), &sobre).method, "404");
    }

    #[test]
    fn una_peticion_de_inferencia_ilegible_no_tumba_el_servicio() {
        // Un servicio que se cae porque le mandan basura deja sin IA a ocho aplicaciones.
        let respuesta = handle(
            &estado(),
            &Envelope::post(rutas::INFERIR, b"no soy json".to_vec()),
        );
        assert_eq!(respuesta.method, "400");
    }

    #[test]
    fn abrir_ajustes_cuenta_lo_que_paso() {
        // Que la interfaz se abra o no es cosa del programa que la abre; el servicio tiene
        // que decir con claridad las dos cosas.
        let respuesta = handle(&estado(), &Envelope::post(rutas::ABRIR_AJUSTES, Vec::new()));
        assert_eq!(respuesta.method, "200");
        assert_eq!(cuerpo(&respuesta)["abierta"], true);

        let sin_interfaz = estado_con(Arc::new(|| Err("no está instalada".to_string())));
        let respuesta = handle(
            &sin_interfaz,
            &Envelope::post(rutas::ABRIR_AJUSTES, Vec::new()),
        );
        assert_eq!(respuesta.method, "503");
        assert!(
            cuerpo(&respuesta)["error"]
                .as_str()
                .is_some_and(|e| e.contains("no está instalada"))
        );
    }

    #[test]
    fn una_ruta_desconocida_lo_dice() {
        let respuesta = handle(&estado(), &Envelope::get("/v9/no-existe"));
        assert_eq!(respuesta.method, "404");
    }
    // ── La recarga en caliente ────────────────────────────────────────────────

    fn stt() -> Capability {
        Capability::SpeechToText {
            timestamps: ultra_ai_config::TimestampNeed::Word,
        }
    }

    /// La misma configuración con un proveedor más y un escalón más en la cadena.
    fn configuracion_con_dos() -> SuiteConfig {
        let mut config = configuracion();
        config
            .providers
            .insert(id("otro"), remoto(CredentialRef::None));
        if let Some(cadena) = config
            .chains
            .iter_mut()
            .find(|cadena| cadena.capability == stt())
        {
            cadena.steps.push(ChainStep {
                provider: id("otro"),
                model: Some("modelo-de-otro".to_string()),
                on: FailureSet::default(),
            });
        }
        config
    }

    /// Una configuración que **no** se sostiene, y por una razón que solo se ve con las
    /// capacidades por modelo: la cadena pide marcas por palabra y el único modelo que consta
    /// para ese proveedor transcribe sin tiempos.
    fn configuracion_invalida() -> SuiteConfig {
        let mut config = configuracion();
        // El proveedor declara que transcribe, que es lo que antes bastaba.
        if let Some(cadena) = config
            .chains
            .iter_mut()
            .find(|cadena| cadena.capability == stt())
        {
            cadena.steps[0].model = Some("sin-tiempos".to_string());
        }
        config.model_capabilities.insert(
            id("groq"),
            BTreeMap::from([(
                "sin-tiempos".to_string(),
                BTreeSet::from([Capability::SpeechToText {
                    timestamps: ultra_ai_config::TimestampNeed::None,
                }]),
            )]),
        );
        config
    }

    /// Un contador para que cada prueba escriba en **su** fichero.
    ///
    /// Con el identificador del proceso a secas, las pruebas que recargan comparten ruta y se
    /// pisan entre ellas: corren en paralelo dentro del mismo proceso, así que el fichero de
    /// una es el de otra. Se vio como una prueba que pasaba sola y fallaba en conjunto.
    static SIGUIENTE_FICHERO: AtomicU64 = AtomicU64::new(1);

    /// Un estado con un fichero de configuración de verdad, para la recarga.
    fn estado_con_fichero(config: &SuiteConfig) -> (ServiceState, std::path::PathBuf) {
        let marca = SIGUIENTE_FICHERO.fetch_add(1, Ordering::Relaxed);
        let ruta = std::env::temp_dir().join(format!(
            "ultra-daemon-recarga-{}-{marca}.toml",
            std::process::id()
        ));
        escribir_config(&ruta, config);
        let estado = ServiceState::new(
            configuracion(),
            Arc::new(|| Ok("ultra-ai-settings".to_string())),
            Arc::new(SinAdaptador),
            ruta.clone(),
        );
        (estado, ruta)
    }

    fn escribir_config(ruta: &std::path::Path, config: &SuiteConfig) {
        let texto = toml::to_string(config).expect("se serializa");
        std::fs::write(ruta, texto).expect("se escribe la configuración de prueba");
    }

    #[test]
    fn aplicar_una_configuracion_valida_cambia_lo_que_se_sirve() {
        let estado = estado();
        assert_eq!(estado.revision(), REVISION_INICIAL);
        assert_eq!(estado.runtime().config().providers.len(), 2);

        let recarga = estado.aplicar(configuracion_con_dos()).expect("se aplica");

        // La revisión sube y lo que se sirve es lo nuevo.
        assert_eq!(recarga.revision, REVISION_INICIAL + 1);
        assert_eq!(recarga.proveedores, 3);
        assert_eq!(estado.revision(), REVISION_INICIAL + 1);
        let runtime = estado.runtime();
        assert_eq!(runtime.config().providers.len(), 3);
        assert_eq!(runtime.revision(), REVISION_INICIAL + 1);
        assert_eq!(
            runtime
                .config()
                .chain_for(&stt())
                .expect("hay cadena")
                .steps
                .len(),
            3,
            "la cadena nueva tiene el escalón añadido"
        );
    }

    #[test]
    fn una_configuracion_invalida_no_toca_lo_que_se_sirve() {
        let estado = estado();
        let antes = estado.runtime();

        let motivo = estado
            .aplicar(configuracion_invalida())
            .expect_err("no debería aplicarse");
        match motivo {
            MotivoDeRecarga::Invalida { errores, .. } => {
                assert!(!errores.is_empty(), "el motivo tiene que traer el detalle");
                assert!(
                    errores.iter().any(|e| e.contains("sin-tiempos")),
                    "y tiene que señalar el modelo culpable: {errores:?}"
                );
            }
            otro => panic!("se esperaba una invalidación, y salió {otro:?}"),
        }

        // Nada cambió: ni la revisión, ni la configuración.
        assert_eq!(estado.revision(), REVISION_INICIAL);
        let despues = estado.runtime();
        assert_eq!(despues.revision(), antes.revision());
        assert_eq!(despues.config(), antes.config());
    }

    #[test]
    fn una_instantanea_retenida_sigue_viendo_lo_de_antes() {
        // Es la garantía que hace que una inferencia en vuelo termine con la cadena con la que
        // empezó: quien ya cargó, se queda con lo suyo.
        let estado = estado();
        let instantanea = estado.runtime();
        assert_eq!(instantanea.config().providers.len(), 2);

        estado.aplicar(configuracion_con_dos()).expect("se aplica");

        assert_eq!(
            instantanea.config().providers.len(),
            2,
            "la instantánea vieja no puede cambiar por debajo"
        );
        assert_eq!(estado.runtime().config().providers.len(), 3);
    }

    #[test]
    fn dos_instantaneas_seguidas_son_la_misma_si_nadie_recarga() {
        let estado = estado();
        assert!(Arc::ptr_eq(&estado.runtime(), &estado.runtime()));
    }

    #[test]
    fn la_revision_no_se_repite_entre_recargas() {
        // El número se pide con `fetch_add` y no del `Runtime`: dos recargas seguidas tienen que
        // llevar revisiones distintas, o un cliente no sabría cuál es la última.
        let estado = estado();
        let primera = estado.aplicar(configuracion_con_dos()).expect("se aplica");
        let segunda = estado.aplicar(configuracion_con_dos()).expect("se aplica");
        assert_eq!(primera.revision + 1, segunda.revision);
        assert_eq!(estado.revision(), segunda.revision);
    }

    #[test]
    fn recargar_del_fichero_cambia_lo_que_se_sirve() {
        let (estado, ruta) = estado_con_fichero(&configuracion());
        assert_eq!(estado.runtime().config().providers.len(), 2);

        // Se reescribe el fichero con un proveedor más, como haría la ventana de ajustes.
        escribir_config(&ruta, &configuracion_con_dos());

        let recarga = estado.recargar().expect("se aplica");
        assert_eq!(recarga.proveedores, 3);
        assert_eq!(estado.runtime().config().providers.len(), 3);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn recargar_de_un_fichero_que_no_esta_no_toca_nada() {
        // Este estado apunta a un fichero que no existe, que es como nace el de las demás
        // pruebas.
        let estado = estado();
        let motivo = estado.recargar().expect_err("no debería aplicarse");
        assert!(matches!(motivo, MotivoDeRecarga::NoSePudoLeer(_)));
        assert_eq!(estado.revision(), REVISION_INICIAL);
    }

    #[test]
    fn recargar_de_un_fichero_roto_deja_lo_anterior() {
        // Es el caso del fichero a medio escribir: se dice, y el servicio sigue con lo que tenía
        // en vez de quedarse sin configuración.
        let (estado, ruta) = estado_con_fichero(&configuracion());
        std::fs::write(&ruta, "esto no es toml {{{").expect("se reescribe roto");

        let motivo = estado.recargar().expect_err("no debería aplicarse");
        assert!(matches!(motivo, MotivoDeRecarga::NoSePudoLeer(_)));
        assert_eq!(estado.runtime().config().providers.len(), 2);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn la_ruta_de_recarga_contesta_200_y_422_como_toca() {
        let (estado, ruta) = estado_con_fichero(&configuracion());

        // Con una configuración válida: 200 y la revisión nueva.
        escribir_config(&ruta, &configuracion_con_dos());
        let respuesta = handle(&estado, &Envelope::post(rutas::RECARGAR, Vec::new()));
        assert_eq!(respuesta.method, "200");
        let json = cuerpo(&respuesta);
        assert_eq!(json["revision"], REVISION_INICIAL + 1);
        assert_eq!(json["proveedores"], 3);

        // Con una inválida: 422, el detalle, y la revisión que **sigue** sirviendo.
        escribir_config(&ruta, &configuracion_invalida());
        let respuesta = handle(&estado, &Envelope::post(rutas::RECARGAR, Vec::new()));
        assert_eq!(respuesta.method, "422");
        let json = cuerpo(&respuesta);
        assert_eq!(
            json["revision"],
            REVISION_INICIAL + 1,
            "la que sigue sirviendo"
        );
        assert_eq!(json["error"], "configuración inválida");
        assert!(json["errors"].as_array().is_some_and(|e| !e.is_empty()));

        // Y un fichero que no se entiende: también 422, con el motivo.
        std::fs::write(&ruta, "no es toml [[[").expect("se reescribe roto");
        let respuesta = handle(&estado, &Envelope::post(rutas::RECARGAR, Vec::new()));
        assert_eq!(respuesta.method, "422");
        let json = cuerpo(&respuesta);
        assert_eq!(json["revision"], REVISION_INICIAL + 1);
        assert!(json["error"].as_str().is_some_and(|e| e.contains("leer")));

        // El servicio sigue atendiendo con lo que tenía.
        assert_eq!(estado.runtime().config().providers.len(), 3);
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn la_salud_dice_la_revision_nueva_tras_recargar() {
        // La salud y lo que se sirve tienen que contar lo mismo: si la revisión viniera del
        // contador y la configuración del `Runtime`, podrían no coincidir.
        let estado = estado();
        estado.aplicar(configuracion_con_dos()).expect("se aplica");

        let respuesta = handle(&estado, &Envelope::get(rutas::SALUD));
        let json = cuerpo(&respuesta);
        assert_eq!(json["revision"], REVISION_INICIAL + 1);
        assert_eq!(json["proveedores"].as_array().expect("hay lista").len(), 3);
    }

    #[test]
    fn el_enrutado_contesta_con_la_revision_de_su_instantanea() {
        let estado = estado();
        let respuesta = handle(
            &estado,
            &Envelope::post(rutas::RESOLVER, stt().slug().into_bytes()),
        );
        assert_eq!(cuerpo(&respuesta)["revision"], REVISION_INICIAL);

        estado.aplicar(configuracion_con_dos()).expect("se aplica");
        let respuesta = handle(
            &estado,
            &Envelope::post(rutas::RESOLVER, stt().slug().into_bytes()),
        );
        assert_eq!(cuerpo(&respuesta)["revision"], REVISION_INICIAL + 1);
        let pasos = cuerpo(&respuesta)["pasos"]
            .as_array()
            .expect("hay pasos")
            .len();
        assert_eq!(pasos, 3, "y los pasos son los de la cadena nueva");
    }
    #[test]
    fn un_idioma_que_ninguna_api_entiende_es_400_antes_de_gastar_la_cadena() {
        // No se arregla reintentando contra otro proveedor, así que no tiene sentido dejar que
        // recorra la cadena y la agote: sería más lento y el motivo se perdería entre intentos.
        let estado = estado();
        let peticion = ultra_ai_proto::InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "speech-to-text+word".to_string(),
            body: b"audio".to_vec(),
            explain: true,
            language: Some("español".to_string()),
        };
        let sobre = Envelope::post(
            rutas::INFERIR,
            serde_json::to_vec(&peticion).expect("serializa"),
        );

        let respuesta = handle(&estado, &sobre);
        assert_eq!(respuesta.method, "400");
        let json = cuerpo(&respuesta);
        assert!(
            json["error"]
                .as_str()
                .is_some_and(|e| e.contains("español")),
            "el motivo tiene que decir qué llegó: {json}"
        );
    }

    #[test]
    fn un_idioma_valido_no_estorba_y_la_cadena_se_recorre_igual() {
        // Con `SinAdaptador` la cadena se agota: lo que se comprueba es que el idioma no la
        // corta antes ni la salta, que es lo único que podría romperse al validarlo.
        let estado = estado();
        let peticion = ultra_ai_proto::InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "speech-to-text+word".to_string(),
            body: b"audio".to_vec(),
            explain: true,
            language: Some("ES".to_string()),
        };
        let sobre = Envelope::post(
            rutas::INFERIR,
            serde_json::to_vec(&peticion).expect("serializa"),
        );

        let respuesta = handle(&estado, &sobre);
        assert_eq!(respuesta.method, "503", "se intentó la cadena entera");
        let json = cuerpo(&respuesta);
        assert_eq!(json["intentos"].as_array().map(Vec::len), Some(2));
    }
}
