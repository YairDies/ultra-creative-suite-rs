//! El repartidor: manda cada escalón al adaptador que le corresponde.
//!
//! # Por qué hace falta
//!
//! Un escalón de la cadena dice **qué proveedor**, y nada más. Quien sabe si ese proveedor está
//! en la nube o en esta máquina es la configuración, y quien sabe llamarlo es un adaptador
//! distinto en cada caso: por HTTP al remoto, por un proceso al local.
//!
//! Este tipo es el que une las dos cosas y evita que el daemon tenga que saberlo: él recibe un
//! `Backend` y punto. Si mañana entra un tercer tipo de proveedor, se añade aquí un brazo y
//! nadie más se entera.
use std::sync::Arc;

use ultra_ai_config::{ChainStep, ProviderLocation, SuiteConfig};
use ultra_ai_router::{Backend, BackendError, BackendResult};

use crate::adaptador::{AdaptadorOpenAi, Http, Transporte};
use crate::local::{Ejecutor, Proceso, WhisperLocal};

/// Reparte cada llamada entre el adaptador remoto y el motor local.
pub struct Repartidor {
    remoto: AdaptadorOpenAi,
    local: WhisperLocal,
    /// Dónde vive cada proveedor, para saber a quién pasarle la llamada.
    donde: std::collections::BTreeMap<ultra_ai_config::ProviderId, ProviderLocation>,
}

impl std::fmt::Debug for Repartidor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Repartidor")
            .field("proveedores", &self.donde.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl Repartidor {
    /// Prepara el repartidor con los transportes que se le den.
    ///
    /// Se piden desde fuera para que las pruebas puedan poner dobles en los dos: el de la red y
    /// el del proceso.
    #[must_use]
    pub fn new(
        config: &SuiteConfig,
        transporte: Arc<dyn Transporte>,
        ejecutor: Arc<dyn Ejecutor>,
    ) -> Self {
        Self {
            remoto: AdaptadorOpenAi::new(config, transporte),
            local: WhisperLocal::new(config, ejecutor),
            donde: config
                .providers
                .iter()
                .map(|(id, proveedor)| (id.clone(), proveedor.location.clone()))
                .collect(),
        }
    }

    /// Prepara el repartidor con la red y el proceso de verdad.
    #[must_use]
    pub fn con_sistema(config: &SuiteConfig) -> Self {
        Self::new(config, Arc::new(Http), Arc::new(Proceso))
    }

    /// Fija a mano el ejecutable del motor local, que es lo que hace el campo de ruta de los
    /// ajustes.
    #[must_use]
    pub fn con_motor(mut self, programa: Option<std::path::PathBuf>) -> Self {
        self.local = self.local.con_programa(programa);
        self
    }

    /// Si el motor local está disponible, para poder decirlo en el estado del servicio.
    #[must_use]
    pub fn motor_local_disponible(&self) -> bool {
        self.local.disponible()
    }
}

impl Backend for Repartidor {
    fn call(&self, paso: &ChainStep, peticion: &[u8], idioma: Option<&str>) -> BackendResult {
        match self.donde.get(&paso.provider) {
            // El idioma viaja a los dos lados: el motor local lo pasa como `--language` a
            // Whisper, y el remoto en el multipart. El repartidor no decide nada, solo
            // reparte.
            Some(ProviderLocation::Local { .. }) => self.local.call(paso, peticion, idioma),
            // Un remoto de GPU habla HTTP igual que uno de API: lo que cambia es dónde corre,
            // no cómo se le pide.
            Some(ProviderLocation::RemoteApi { .. } | ProviderLocation::RemoteGpu { .. }) => {
                self.remoto.call(paso, peticion, idioma)
            }
            None => Err(BackendError {
                provider: paso.provider.to_string(),
                kind: ultra_ai_config::FailureKind::Unhealthy,
                detail: "el proveedor no está en la configuración".to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::Mutex;
    use ultra_ai_config::{
        ApiFlavour, Capability, CredentialRef, FailureKind, FailureSet, LocalRuntime, Provider,
        ProviderId, TimestampNeed, WeightsState,
    };

    /// Un transporte de red que no sale a la red y apunta qué se le pidió.
    struct RedDoble {
        visto: Mutex<Vec<String>>,
    }

    impl Transporte for RedDoble {
        fn enviar(
            &self,
            solicitud: &crate::adaptador::Solicitud,
        ) -> Result<crate::adaptador::Respuesta, String> {
            if let Ok(mut hueco) = self.visto.lock() {
                hueco.push(solicitud.url.clone());
            }
            Ok(crate::adaptador::Respuesta {
                estado: 200,
                cuerpo: "{\"text\":\"hola\"}".to_string(),
            })
        }
    }

    /// Un ejecutor que no lanza nada y apunta que se le llamó.
    struct ProcesoDoble {
        visto: Mutex<usize>,
    }

    impl Ejecutor for ProcesoDoble {
        fn ejecutar(
            &self,
            _motor: crate::local::Motor<'_>,
            _audio: &std::path::Path,
            _idioma: Option<&str>,
            salida: &std::path::Path,
        ) -> Result<(), String> {
            if let Ok(mut hueco) = self.visto.lock() {
                *hueco += 1;
            }
            // El motor escribe `salida.json`, con el nombre que se le pidió.
            std::fs::write(
                // JSON, como el motor de verdad: el daemon no monta subtítulos.
                salida.join("salida.json"),
                "{\"transcription\":[{\"offsets\":{\"from\":0,\"to\":1000},\"text\":\" Hola\"}]}",
            )
            .map_err(|error| error.to_string())
        }
    }

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("válido")
    }

    fn con_los_dos() -> SuiteConfig {
        let mut cfg = SuiteConfig::default();
        cfg.providers.insert(
            id("groq"),
            Provider {
                display_name: "Groq".to_string(),
                location: ProviderLocation::RemoteApi {
                    base_url: "https://api.groq.com/openai/v1".to_string(),
                    flavour: ApiFlavour::OpenAiCompatible,
                },
                capabilities: [Capability::SpeechToText {
                    timestamps: TimestampNeed::Word,
                }]
                .into_iter()
                .collect(),
                credential: CredentialRef::None,
                default_model: Some("whisper-large-v3".to_string()),
                timeout_seconds: 60,
                disabled: false,
            },
        );
        cfg.providers.insert(
            id("local"),
            Provider {
                display_name: "Whisper local".to_string(),
                location: ProviderLocation::Local {
                    runtime: LocalRuntime::Whisper,
                    weights: WeightsState::Ready,
                    program: None,
                },
                capabilities: [Capability::SpeechToText {
                    timestamps: TimestampNeed::Segment,
                }]
                .into_iter()
                .collect(),
                credential: CredentialRef::None,
                // El modelo por defecto, como en la configuración de verdad: el motor necesita
                // que se le diga cuál usar, y si no se le dice no se inventa ninguno.
                default_model: Some("base".to_string()),
                timeout_seconds: 60,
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
        serde_json::to_vec(&crate::adaptador::Peticion::Transcribir {
            audio: b"audio".to_vec(),
            nombre: "a.wav".to_string(),
            idioma: None,
            modelo: None,
            por_palabra: true,
        })
        .expect("serializa")
    }

    #[test]
    fn un_proveedor_remoto_va_por_http() {
        let red = Arc::new(RedDoble {
            visto: Mutex::new(Vec::new()),
        });
        let cfg = con_los_dos();
        let repartidor = Repartidor::new(
            &cfg,
            red.clone(),
            Arc::new(ProcesoDoble {
                visto: Mutex::new(0),
            }),
        );
        repartidor
            .call(&paso("groq"), &transcripcion(), None)
            .expect("atendido");
        let visto = red.visto.lock().expect("sin envenenar").clone();
        assert_eq!(visto.len(), 1);
        assert!(visto[0].contains("groq.com"), "{visto:?}");
    }

    #[test]
    fn un_proveedor_local_va_por_el_proceso_y_no_por_la_red() {
        // Es la prueba que justifica el repartidor: si el local acabara yendo por HTTP, se
        // estaría mandando el audio de alguien a un servidor sin que lo pidiera.
        let red = Arc::new(RedDoble {
            visto: Mutex::new(Vec::new()),
        });
        let proceso = Arc::new(ProcesoDoble {
            visto: Mutex::new(0),
        });
        // El motor de mentira necesita **su modelo**: el proveedor comprueba que los pesos estén
        // antes de arrancar nada, y sin el fichero no se llega ni al doble. Va dentro de target,
        // para no escribir en el repositorio ni en el disco de nadie.
        let raiz = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("pruebas-repartidor");
        let motor = raiz.join("whisper-cli.exe");
        let modelo = raiz.join("models").join("ggml-base.bin");
        std::fs::create_dir_all(modelo.parent().expect("tiene carpeta")).expect("se crea");
        std::fs::write(&modelo, b"pesos de mentira").expect("se escribe");

        let cfg = con_los_dos();
        let repartidor = Repartidor::new(&cfg, red.clone(), proceso.clone());
        repartidor
            .con_motor(Some(motor))
            .call(&paso("local"), &transcripcion(), None)
            .expect("atendido");
        assert!(
            red.visto.lock().expect("sin envenenar").is_empty(),
            "el audio local no puede salir a la red"
        );
        assert_eq!(*proceso.visto.lock().expect("sin envenenar"), 1);
    }

    #[test]
    fn un_proveedor_desconocido_avisa() {
        let cfg = con_los_dos();
        let repartidor = Repartidor::new(
            &cfg,
            Arc::new(RedDoble {
                visto: Mutex::new(Vec::new()),
            }),
            Arc::new(ProcesoDoble {
                visto: Mutex::new(0),
            }),
        );
        let error = repartidor
            .call(&paso("no-existe"), &transcripcion(), None)
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
    }
}
