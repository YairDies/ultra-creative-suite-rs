//! Decidir qué proveedor atiende y cuándo se pasa al siguiente.
//!
//! Aquí está la parte que más fácil se rompe en silencio, y por eso vive aparte, sin
//! red ni estado global: **la conmutación es una función de la cadena y del fallo**.
//! Con un proveedor falso se prueba entera, incluidos los casos que en producción
//! cuestan dinero (un 503, un tiempo agotado, una cadena que se acaba).
//!
//! La política está en la configuración, no aquí: este módulo **obedece** el
//! `FailureSet` de cada escalón. Si un fallo no conmuta, se para y se informa, en vez
//! de seguir gastando intentos.
use ultra_ai_config::{Capability, ChainStep, FailureKind, FallbackChain, SuiteConfig};
use ultra_ai_proto::ServiceError;
/// El resultado de un intento.
pub type BackendResult = Result<Vec<u8>, BackendError>;
/// Un fallo de un proveedor, ya clasificado.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind:?} en {provider}: {detail}")]
pub struct BackendError {
    /// El proveedor que falló.
    pub provider: String,
    /// Cómo falló. Es lo que decide si se conmuta.
    pub kind: FailureKind,
    /// Detalle para el diagnóstico.
    pub detail: String,
}
/// Quien sabe llamar a un proveedor.
///
/// Es síncrono a propósito en este andamiaje: la conmutación es lógica pura y se prueba
/// sin ejecutor asíncrono. El daemon llama a esta cadena desde fuera de su bucle
/// asíncrono, que es donde de verdad hay que decidir si el adaptador bloquea o no.
/// `@TODO(transporte)`: cuando entre el primer adaptador real por HTTP, decidir si
/// esta llamada pasa a asíncrona o si el daemon la ejecuta en un hilo aparte.
pub trait Backend {
    /// Ejecuta un escalón de la cadena.
    ///
    /// # Errors
    ///
    /// Devuelve [`BackendError`] con el fallo **clasificado**, porque de la clase
    /// depende que se conmute o no.
    /// `idioma` es el que pidió la tarea, en ISO-639-1, o `None` si no dijo ninguno.
    ///
    /// Viaja como argumento y no dentro de `request` a propósito: `request` es el cuerpo que
    /// la aplicación escribió, y el idioma es una decisión suya que el servicio propaga.
    /// Mezclarlos obligaría a cada adaptador a rebuscar en un cuerpo que no es suyo qué
    /// campos son del proveedor y cuáles del servicio.
    fn call(&self, step: &ChainStep, request: &[u8], idioma: Option<&str>) -> BackendResult;
}
/// Lo que se consiguió, y a costa de cuántos intentos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// El cuerpo devuelto por el proveedor que atendió.
    pub body: Vec<u8>,
    /// El proveedor que atendió.
    pub provider: String,
    /// Intentos gastados, contando el que acertó.
    pub attempts: u32,
    /// Los intentos descartados y por qué, en orden.
    pub failures: Vec<String>,
}
/// Qué puede salir mal al resolver.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RouteError {
    /// No hay ninguna cadena para esa capacidad.
    #[error("ninguna cadena cubre la capacidad «{capability}»")]
    NoRoute {
        /// La capacidad pedida.
        capability: String,
    },
    /// Se probó la cadena y no quedó nadie.
    #[error("la cadena se agotó tras {attempts} intento(s)")]
    Exhausted {
        /// Intentos gastados.
        attempts: u32,
        /// Motivo de cada uno.
        failures: Vec<String>,
    },
}
impl From<RouteError> for ServiceError {
    fn from(error: RouteError) -> Self {
        match error {
            RouteError::NoRoute { capability } => Self::NoRoute { capability },
            RouteError::Exhausted { attempts, failures } => {
                Self::ChainExhausted { attempts, failures }
            }
        }
    }
}
/// Recorre una cadena hasta que alguien atienda.
///
/// # Errors
///
/// Devuelve [`RouteError::Exhausted`] si se probaron todos los escalones. **No** lo
/// devuelve si un fallo no conmuta: en ese caso se para en el primer intento y se
/// informa de él, que es lo que pide la política.
pub fn run_chain(
    chain: &FallbackChain,
    backend: &dyn Backend,
    request: &[u8],
    idioma: Option<&str>,
) -> Result<Outcome, RouteError> {
    let mut failures = Vec::new();
    let mut attempts: u32 = 0;

    for step in &chain.steps {
        attempts += 1;
        match backend.call(step, request, idioma) {
            Ok(body) => {
                return Ok(Outcome {
                    body,
                    provider: step.provider.to_string(),
                    attempts,
                    failures,
                });
            }
            Err(error) => {
                let descripcion = error.to_string();
                failures.push(descripcion);

                if !step.on.switches_on(error.kind) {
                    // El fallo no está en la lista: seguir sería gastar cuota del
                    // respaldo para nada, y esconder el problema.
                    return Err(RouteError::Exhausted { attempts, failures });
                }
            }
        }
    }

    Err(RouteError::Exhausted { attempts, failures })
}
/// Resuelve la cadena de una capacidad y la recorre.
///
/// # Errors
///
/// [`RouteError::NoRoute`] si la configuración no tiene cadena para esa capacidad.
pub fn route(
    config: &SuiteConfig,
    capability: &Capability,
    backend: &dyn Backend,
    request: &[u8],
    idioma: Option<&str>,
) -> Result<Outcome, RouteError> {
    let Some(chain) = config.chain_for(capability) else {
        return Err(RouteError::NoRoute {
            capability: capability.slug(),
        });
    };
    run_chain(chain, backend, request, idioma)
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use ultra_ai_config::{
        ApiFlavour, CredentialRef, FailureSet, Provider, ProviderId, ProviderLocation,
    };
    /// Un proveedor falso que devuelve lo que se le diga, en orden.
    struct Falso {
        respuestas: RefCell<Vec<BackendResult>>,
        llamadas: RefCell<Vec<String>>,
        /// El idioma con el que se llamó a cada escalón.
        idiomas: RefCell<Vec<Option<String>>>,
    }
    impl Falso {
        fn nuevo(respuestas: Vec<BackendResult>) -> Self {
            Self {
                respuestas: RefCell::new(respuestas),
                llamadas: RefCell::new(Vec::new()),
                idiomas: RefCell::new(Vec::new()),
            }
        }
    }
    impl Backend for Falso {
        fn call(&self, step: &ChainStep, _request: &[u8], idioma: Option<&str>) -> BackendResult {
            // Se anota también el idioma: es lo que comprueba que `route` lo propaga y no se
            // queda por el camino.
            self.idiomas.borrow_mut().push(idioma.map(str::to_string));
            self.llamadas.borrow_mut().push(step.provider.to_string());
            let mut respuestas = self.respuestas.borrow_mut();
            if respuestas.is_empty() {
                return Err(BackendError {
                    provider: step.provider.to_string(),
                    kind: FailureKind::Network,
                    detail: "el proveedor falso se quedó sin respuestas".to_string(),
                });
            }
            respuestas.remove(0)
        }
    }
    fn fallo(provider: &str, kind: FailureKind) -> BackendResult {
        Err(BackendError {
            provider: provider.to_string(),
            kind,
            detail: format!("{kind:?} simulado"),
        })
    }
    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }
    fn cadena_de(dos_proveedores: bool) -> SuiteConfig {
        let mut cfg = SuiteConfig::default();
        let capacidad = Capability::TextGeneration;
        for nombre in ["principal", "reserva"] {
            cfg.providers.insert(
                id(nombre),
                Provider {
                    display_name: nombre.to_string(),
                    location: ProviderLocation::RemoteApi {
                        base_url: "https://ejemplo.invalido".to_string(),
                        flavour: ApiFlavour::OpenAiCompatible,
                    },
                    capabilities: BTreeSet::from([capacidad.clone()]),
                    credential: CredentialRef::None,
                    default_model: None,
                    timeout_seconds: 30,
                    disabled: false,
                },
            );
        }
        let escalones = if dos_proveedores {
            vec!["principal", "reserva"]
        } else {
            vec!["principal"]
        };
        cfg.chains = vec![
            FallbackChain::new(
                capacidad,
                escalones
                    .into_iter()
                    .map(|p| ChainStep {
                        provider: id(p),
                        model: None,
                        on: FailureSet::default(),
                    })
                    .collect(),
            )
            .expect("tiene escalones"),
        ];
        cfg
    }
    #[test]
    fn conmuta_cuando_el_primero_devuelve_503() {
        let cfg = cadena_de(true);
        let backend = Falso::nuevo(vec![
            fallo("principal", FailureKind::ServerError),
            Ok(b"respuesta de la reserva".to_vec()),
        ]);
        let salida = route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            None,
        )
        .expect("la reserva atiende");
        assert_eq!(salida.provider, "reserva");
        assert_eq!(salida.body, b"respuesta de la reserva".to_vec());
        assert_eq!(salida.attempts, 2);
        assert_eq!(salida.failures.len(), 1);
        assert!(salida.failures[0].contains("ServerError"));
    }
    #[test]
    fn conmuta_cuando_el_primero_agota_el_tiempo() {
        let cfg = cadena_de(true);
        let backend = Falso::nuevo(vec![
            fallo("principal", FailureKind::Timeout),
            Ok(b"a la segunda".to_vec()),
        ]);
        let salida = route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            None,
        )
        .expect("la reserva atiende");

        assert_eq!(salida.provider, "reserva");
        assert_eq!(salida.attempts, 2);
        assert_eq!(*backend.llamadas.borrow(), vec!["principal", "reserva"]);
    }
    #[test]
    fn falla_limpio_cuando_la_cadena_se_agota() {
        let cfg = cadena_de(true);
        let backend = Falso::nuevo(vec![
            fallo("principal", FailureKind::ServerError),
            fallo("reserva", FailureKind::Timeout),
        ]);
        let error = route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            None,
        )
        .expect_err("no queda nadie");
        match error {
            RouteError::Exhausted { attempts, failures } => {
                // Se probaron los DOS escalones: ni uno menos ni uno de más.
                assert_eq!(attempts, 2);
                assert_eq!(failures.len(), 2);
                assert!(failures[0].contains("principal"));
                assert!(failures[1].contains("reserva"));
            }
            otro => panic!("se esperaba cadena agotada, salió {otro:?}"),
        }
    }
    #[test]
    fn un_fallo_que_no_conmuta_para_la_cadena() {
        // El 429 no conmuta por defecto: si conmutara, la petición acabaría gastando
        // también la cuota del respaldo.
        let cfg = cadena_de(true);
        let backend = Falso::nuevo(vec![
            fallo("principal", FailureKind::RateLimited),
            Ok(b"no deberia llegarse".to_vec()),
        ]);

        let error = route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            None,
        )
        .expect_err("para en el primero");
        match error {
            RouteError::Exhausted { attempts, .. } => assert_eq!(attempts, 1),
            otro => panic!("se esperaba parada en el primer intento, salió {otro:?}"),
        }
        assert_eq!(*backend.llamadas.borrow(), vec!["principal"]);
    }
    #[test]
    fn una_capacidad_sin_cadena_lo_dice() {
        let cfg = cadena_de(true);
        let backend = Falso::nuevo(Vec::new());
        let error = route(&cfg, &Capability::Embeddings, &backend, b"peticion", None)
            .expect_err("no hay cadena");
        assert!(matches!(error, RouteError::NoRoute { .. }));
        assert!(error.to_string().contains("embeddings"));
    }
    #[test]
    fn el_idioma_de_la_tarea_llega_a_cada_escalon() {
        let cfg = cadena_de(true);
        // Es la garantía que hace útil todo lo demás: da igual que el contrato lo acepte y que
        // el adaptador sepa usarlo, si el enrutado se lo queda por el camino. Se comprueba en
        // los **dos** escalones, porque la conmutación no puede perderlo al reintentar.
        let backend = Falso::nuevo(vec![
            fallo("uno", FailureKind::Network),
            Ok(b"respuesta".to_vec()),
        ]);
        let salida = route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            Some("es"),
        )
        .expect("atina el segundo");

        assert_eq!(salida.attempts, 2);
        assert_eq!(
            backend.idiomas.borrow().clone(),
            vec![Some("es".to_string()), Some("es".to_string())],
            "los dos escalones tienen que ver el idioma"
        );
    }

    #[test]
    fn sin_idioma_los_escalones_reciben_nada() {
        let cfg = cadena_de(false);
        // No se inventa un idioma por defecto: `None` significa «no lo dijo», y el adaptador
        // hace entonces lo que hacía antes.
        let backend = Falso::nuevo(vec![Ok(b"respuesta".to_vec())]);
        route(
            &cfg,
            &Capability::TextGeneration,
            &backend,
            b"peticion",
            None,
        )
        .expect("va bien");
        assert_eq!(backend.idiomas.borrow().clone(), vec![None]);
    }
}
