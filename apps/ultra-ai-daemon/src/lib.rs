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
use serde::Serialize;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use ultra_ai_bus::BusError;
use ultra_ai_bus::native::{Connection, Server};
use ultra_ai_config::{Capability, SuiteConfig};
use ultra_ai_proto::{Envelope, InferenceRequest, rutas};
use ultra_ai_providers::{ProviderError, prepare, provider_needs_credential};
use ultra_ai_router::{Backend, RouteError};
use ultra_ai_secrets::resolve;
/// Cómo se abre la interfaz de ajustes desde el servicio.
///
/// Es una función y no una llamada directa para poder probarlo: en una prueba no se quiere
/// que se abra una ventana de verdad, y sin embargo sí hay que comprobar que la ruta
/// contesta lo que debe.
pub type LanzadorDeAjustes = Arc<dyn Fn() -> Result<String, String> + Send + Sync>;
/// El estado que el servicio mantiene entre peticiones.
pub struct ServiceState {
    config: SuiteConfig,
    revision: AtomicU64,
    ajustes: LanzadorDeAjustes,
    backend: Arc<dyn Backend + Send + Sync>,
}

impl ServiceState {
    /// Arma el estado con la configuración ya validada.
    #[must_use]
    pub fn new(
        config: SuiteConfig,
        ajustes: LanzadorDeAjustes,
        backend: Arc<dyn Backend + Send + Sync>,
    ) -> Self {
        Self {
            config,
            // La primera revisión es la 1, no la 0: así «0» puede significar «no lo sé»
            // en un cliente, sin ambigüedad.
            revision: AtomicU64::new(1),
            ajustes,
            backend,
        }
    }

    /// La revisión actual de la configuración.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    /// La configuración que se está sirviendo.
    #[must_use]
    pub fn config(&self) -> &SuiteConfig {
        &self.config
    }
}

/// Lo que responde la ruta de salud.
#[derive(Debug, Serialize)]
struct Salud {
    estado: &'static str,
    revision: u64,
    version_del_contrato: u32,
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
        rutas::SALUD => responder(200, &salud(state)),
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
fn salud(state: &ServiceState) -> Salud {
    let proveedores = state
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
        revision: state.revision(),
        version_del_contrato: ultra_ai_proto::CONTRACT_VERSION,
        cadenas: state.config.chains.len(),
        aplicaciones: state.config.apps.len(),
        proveedores,
    }
}

/// La ruta de una capacidad.
fn resolver_ruta(state: &ServiceState, sobre: &Envelope) -> Envelope {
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

    let pasos = state
        .config
        .chain_for(&capacidad)
        .map(|cadena| {
            cadena
                .steps
                .iter()
                .map(|paso| PasoRuta {
                    proveedor: paso.provider.to_string(),
                    modelo: paso.model.clone().or_else(|| {
                        state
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
            revision: state.revision(),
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

    // La conmutación la decide el enrutado, no este bucle: aquí solo se cuenta el
    // resultado.
    let recorrido = ultra_ai_router::route(
        &state.config,
        &capacidad,
        state.backend.as_ref(),
        &peticion.body,
    );

    match recorrido {
        Ok(salida) => responder(
            200,
            &serde_json::json!({
                "served_by": salida.provider,
                "attempts": salida.attempts,
                "body": salida.body,
            }),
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
        ServiceState::new(configuracion(), ajustes, Arc::new(SinAdaptador))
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
}
