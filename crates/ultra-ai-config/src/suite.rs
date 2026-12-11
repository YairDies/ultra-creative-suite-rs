//! La configuración entera y su validación.
//!
//! La validación es la mitad del valor de este crate: una cadena que apunta a un
//! proveedor que no existe, o a uno que no declara esa capacidad, no falla al
//! cargarla —falla en mitad de una transcripción de dos horas—. Mejor fallar aquí.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::app::AppRegistry;
use crate::capability::Capability;
use crate::disponibilidad::satisface;
use crate::fallback::{ChainStep, FallbackChain};
use crate::provider::{Provider, ProviderId};

/// Capacidades confirmadas **por modelo**, agrupadas por proveedor.
///
/// Es la forma en que el descubrimiento entra en la configuración: proveedor -> (modelo ->
/// capacidades). Se guarda en la configuración de la suite y no dentro de cada proveedor,
/// porque el proveedor describe lo que el **usuario declara** y esto es lo que se **midió**,
/// que es otra cosa.
pub type ModelCapabilityMap = BTreeMap<ProviderId, BTreeMap<String, BTreeSet<Capability>>>;

/// Lo que puede salir mal al leer o validar la configuración.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// El texto no es la configuración que se espera.
    #[error("la configuración no se puede leer: {mensaje}")]
    Parse {
        /// Detalle del lector.
        mensaje: String,
    },

    /// Una cadena nombra un proveedor que no está definido.
    #[error("la cadena de «{capability}» nombra el proveedor «{provider}», que no existe")]
    UnknownProvider {
        /// Capacidad de la cadena.
        capability: String,
        /// Proveedor que falta.
        provider: String,
    },

    /// Un proveedor está en una cadena pero no declara esa capacidad.
    #[error("la cadena de «{capability}» usa «{provider}», que no declara esa capacidad")]
    CapabilityNotServed {
        /// Capacidad de la cadena.
        capability: String,
        /// Proveedor que no la declara.
        provider: String,
    },

    /// Un modelo concreto del escalón no satisface la capacidad pedida, según lo que consta
    /// del descubrimiento.
    ///
    /// Es distinto de [`ConfigError::CapabilityNotServed`]: allí el proveedor entero no la
    /// declara; aquí el proveedor sí sirve esa capacidad, pero **no con ese modelo**. Sin
    /// este matiz, el mensaje mandaría a buscar el problema en el proveedor equivocado.
    #[error(
        "la cadena de «{capability}» usa «{provider}» con el modelo «{model}», que no satisface esa capacidad"
    )]
    ModelCapabilityNotServed {
        /// Capacidad de la cadena.
        capability: String,
        /// Proveedor del escalón.
        provider: String,
        /// Modelo concreto que no la satisface.
        model: String,
    },

    /// Dos cadenas para la misma capacidad: no se sabría cuál vale.
    #[error("hay más de una cadena para «{capability}»")]
    DuplicateChain {
        /// Capacidad repetida.
        capability: String,
    },

    /// Un escalón repite **el mismo intento** dentro de la misma cadena.
    ///
    /// Se compara la pareja (proveedor, modelo) y no solo el proveedor: dos modelos distintos
    /// del mismo proveedor son dos intentos distintos, y de hecho es lo que quiere quien pone
    /// su modelo principal y su modelo de reserva en el mismo servicio. Antes se comparaba solo
    /// el proveedor, y eso venía de cuando un escalón era un proveedor y nada más.
    #[error("la cadena de «{capability}» repite «{provider}»{modelo}")]
    RepeatedStep {
        /// Capacidad de la cadena.
        capability: String,
        /// Proveedor repetido.
        provider: String,
        /// El modelo repetido, ya formateado para el mensaje. Vacío si el escalón va sin
        /// modelo, que es el caso de «el modelo por defecto del proveedor».
        modelo: String,
    },
}

/// Lo que salió de validar: los fallos y los avisos, **separados**.
///
/// La distinción importa porque no es lo mismo una configuración que no se sostiene que una
/// que se sostiene con algo que conviene mirar. La interfaz necesita poder decir lo segundo
/// sin pintarlo de rojo, y por eso los avisos no van dentro de los errores.
#[derive(Debug, Default)]
pub struct ValidationReport {
    /// Lo que impide que la configuración se sostenga.
    pub errors: Vec<ConfigError>,
    /// Lo que no impide nada pero conviene saber.
    pub warnings: Vec<String>,
}

impl ValidationReport {
    /// Si la configuración se sostiene.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Qué se pudo averiguar de un escalón al validarlo.
enum Juicio {
    /// Sirve para lo que la cadena le pide.
    Sirve,
    /// No sirve, y el motivo es el proveedor.
    NoSirve,
    /// No sirve, y el que consta que no puede es un modelo concreto.
    ModeloNoSirve(String),
}

/// La configuración del servicio: proveedores, cadenas y aplicaciones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuiteConfig {
    /// Los proveedores, por identificador.
    #[serde(default)]
    pub providers: BTreeMap<ProviderId, Provider>,
    /// Capacidades confirmadas **por modelo** por el descubrimiento, por proveedor.
    ///
    /// **Vacío significa «no se ha ejecutado el descubrimiento»** —o no se guardó—, y en ese
    /// caso la validación cae a lo que cada proveedor declara en `capabilities`, que es el
    /// comportamiento de siempre. Por eso `#[serde(default)]` **no se quita**: los ficheros
    /// que ya existen no traen este campo y tienen que seguir cargando igual.
    ///
    /// Con datos, la validación se vuelve más exigente y **por modelo**: una cadena que pide
    /// marcas de tiempo por palabra deja de conformarse con que el proveedor diga que
    /// transcribe, si consta que ese modelo concreto no da las marcas.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub model_capabilities: ModelCapabilityMap,
    /// Una cadena por capacidad.
    #[serde(default)]
    pub chains: Vec<FallbackChain>,
    /// Qué aplicaciones usan el servicio. Vacío es un catálogo vacío, no un error.
    #[serde(default)]
    pub apps: AppRegistry,
}

impl SuiteConfig {
    /// Lee la configuración desde TOML.
    ///
    /// # Errors
    ///
    /// Devuelve [`ConfigError::Parse`] si el texto no encaja con el esquema.
    /// La validación cruzada **no** se hace aquí: para eso está [`Self::validate`],
    /// para que cargar y comprobar sean dos decisiones separadas.
    pub fn from_toml(texto: &str) -> Result<Self, ConfigError> {
        toml::from_str(texto).map_err(|e| ConfigError::Parse {
            mensaje: e.to_string(),
        })
    }

    /// La cadena que cubre una capacidad, si hay alguna.
    #[must_use]
    pub fn chain_for(&self, capability: &Capability) -> Option<&FallbackChain> {
        self.chains
            .iter()
            .find(|cadena| &cadena.capability == capability)
    }

    /// Valida y devuelve **todos** los fallos y los avisos, por separado.
    ///
    /// Es la validación que mira las capacidades **por modelo** cuando el descubrimiento dejó
    /// datos, y la que cae a lo declarado cuando no los hay. La regla es progresiva a
    /// propósito, para que un fichero escrito antes de que existiera el descubrimiento siga
    /// validando igual:
    ///
    /// * **Sin datos de descubrimiento** para ese proveedor: manda `capabilities`, como
    ///   siempre.
    /// * **Con datos y el paso nombra un modelo**: ese modelo tiene que satisfacer la
    ///   capacidad pedida. Es el caso que cierra el agujero: que el proveedor diga que
    ///   transcribe no basta si consta que **ese modelo** no da las marcas.
    /// * **Con datos y el paso no nombra modelo**: vale que la satisfaga la unión de los
    ///   modelos, porque un paso sin modelo significa «el modelo por defecto del proveedor».
    /// * **Con datos y el paso nombra un modelo que no consta**: no se falla. Se avisa y se
    ///   comprueba contra lo declarado, porque que el descubrimiento no lo viera no es culpa
    ///   de la configuración del usuario.
    #[must_use]
    pub fn validate_with_models(&self) -> ValidationReport {
        let mut informe = ValidationReport::default();
        let mut vistas: Vec<String> = Vec::new();

        for cadena in &self.chains {
            let capacidad = cadena.capability.slug();

            if vistas.contains(&capacidad) {
                informe.errors.push(ConfigError::DuplicateChain {
                    capability: capacidad,
                });
                continue;
            }
            vistas.push(capacidad.clone());

            // Los intentos ya vistos, por pareja (proveedor, modelo): lo que no aporta un
            // intento nuevo es repetir **el mismo**, no usar otro modelo del mismo servicio.
            let mut usados: Vec<(String, Option<String>)> = Vec::new();
            for escalon in &cadena.steps {
                let nombre = escalon.provider.to_string();

                let Some(proveedor) = self.providers.get(&escalon.provider) else {
                    informe.errors.push(ConfigError::UnknownProvider {
                        capability: capacidad.clone(),
                        provider: nombre,
                    });
                    // Sin proveedor no hay nada mas que comprobar de este escalon.
                    break;
                };

                match self.juzgar_escalon(
                    proveedor,
                    escalon,
                    &cadena.capability,
                    &capacidad,
                    &mut informe.warnings,
                ) {
                    Juicio::Sirve => {}
                    Juicio::NoSirve => informe.errors.push(ConfigError::CapabilityNotServed {
                        capability: capacidad.clone(),
                        provider: nombre.clone(),
                    }),
                    Juicio::ModeloNoSirve(modelo) => {
                        informe.errors.push(ConfigError::ModelCapabilityNotServed {
                            capability: capacidad.clone(),
                            provider: nombre.clone(),
                            model: modelo,
                        });
                    }
                }

                let intento = (nombre.clone(), escalon.model.clone());
                if usados.contains(&intento) {
                    let con_modelo = match &escalon.model {
                        Some(modelo) => format!(" con el modelo «{modelo}»"),
                        None => String::new(),
                    };
                    informe.errors.push(ConfigError::RepeatedStep {
                        capability: capacidad.clone(),
                        provider: nombre.clone(),
                        modelo: con_modelo,
                    });
                }
                usados.push(intento);
            }
        }

        informe
    }

    /// Decide si un escalón sirve para la capacidad que pide su cadena.
    ///
    /// Se usa `satisface` y no una igualdad de capacidad, que es lo que había antes: quien
    /// declara marcas por **palabra** también sirve una petición de marcas por **línea**, y la
    /// igualdad lo rechazaba. Era una incoherencia con `disponibilidad`, que sí lo daba por
    /// bueno; ahora las dos miran lo mismo. La relajación solo acepta configuraciones que
    /// antes se rechazaban: ninguna que antes valiera deja de valer.
    fn juzgar_escalon(
        &self,
        proveedor: &Provider,
        escalon: &ChainStep,
        pedida: &Capability,
        capacidad: &str,
        avisos: &mut Vec<String>,
    ) -> Juicio {
        let Some(por_modelo) = self
            .model_capabilities
            .get(&escalon.provider)
            .filter(|modelos| !modelos.is_empty())
        else {
            return if proveedor.capabilities.iter().any(|c| satisface(c, pedida)) {
                Juicio::Sirve
            } else {
                Juicio::NoSirve
            };
        };

        match &escalon.model {
            Some(modelo) => match por_modelo.get(modelo) {
                Some(caps) => {
                    if caps.iter().any(|c| satisface(c, pedida)) {
                        Juicio::Sirve
                    } else {
                        Juicio::ModeloNoSirve(modelo.clone())
                    }
                }
                None => {
                    avisos.push(format!(
                        "la cadena de «{capacidad}» usa «{}» con el modelo «{modelo}», que no consta en el descubrimiento: se comprueba contra lo que declara el proveedor",
                        escalon.provider
                    ));
                    if proveedor.capabilities.iter().any(|c| satisface(c, pedida)) {
                        Juicio::Sirve
                    } else {
                        Juicio::NoSirve
                    }
                }
            },
            None => {
                if por_modelo.values().flatten().any(|c| satisface(c, pedida))
                    || proveedor.capabilities.iter().any(|c| satisface(c, pedida))
                {
                    Juicio::Sirve
                } else {
                    Juicio::NoSirve
                }
            }
        }
    }

    /// Comprueba que la configuración se sostiene.
    ///
    /// Lo que se comprueba, y por qué cada cosa:
    ///
    /// * **Sin cadenas duplicadas**: dos cadenas para la misma capacidad dejarían el
    ///   resultado a merced del orden del fichero.
    /// * **Sin proveedores inexistentes**: un nombre mal escrito en una cadena es un
    ///   fallo que solo aparecería al intentar usarla.
    /// * **Sin proveedores que no declaren la capacidad**: es el error más fácil de
    ///   cometer y el más caro, porque el proveedor responde bien y no sirve.
    /// * **Sin escalones repetidos**: repetir un proveedor en la misma cadena no añade
    ///   un intento nuevo, añade una espera nueva.
    ///
    /// # Errors
    ///
    /// Devuelve el primer problema encontrado, con el nombre que hace falta para
    /// arreglarlo.
    pub fn validate(&self) -> Result<(), ConfigError> {
        // El contrato de siempre, intacto: el **primer** problema, o nada. Se mantiene
        // porque hay cinco sitios fuera de este crate que lo llaman, tres de ellos en
        // aplicaciones, y cambiarle la firma los romperia a todos. Quien quiera los avisos
        // y todos los fallos, llama a `validate_with_models`.
        let informe = self.validate_with_models();
        match informe.errors.into_iter().next() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeSet;

    use super::*;
    use crate::capability::TimestampNeed;
    use crate::fallback::{ChainStep, FailureSet};
    use crate::provider::{ApiFlavour, CredentialRef, ProviderLocation};

    fn remoto() -> Provider {
        Provider {
            display_name: "remoto".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capabilities: BTreeSet::from([Capability::TextGeneration]),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: 30,
            disabled: false,
        }
    }

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador de prueba válido")
    }

    fn escalon(nombre: &str) -> ChainStep {
        ChainStep {
            provider: id(nombre),
            model: None,
            on: FailureSet::default(),
        }
    }

    fn cadena(proveedores: &[&str]) -> FallbackChain {
        FallbackChain::new(
            Capability::TextGeneration,
            proveedores.iter().map(|p| escalon(p)).collect(),
        )
        .expect("la cadena de prueba tiene escalones")
    }

    fn config(proveedores: &[&str], cadenas: Vec<FallbackChain>) -> SuiteConfig {
        let mut cfg = SuiteConfig::default();
        for nombre in proveedores {
            cfg.providers.insert(id(nombre), remoto());
        }
        cfg.chains = cadenas;
        cfg
    }

    #[test]
    fn una_configuracion_coherente_valida() {
        let cfg = config(&["uno", "dos"], vec![cadena(&["uno", "dos"])]);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn una_cadena_que_nombra_un_proveedor_inexistente_no_valida() {
        let cfg = config(&["uno"], vec![cadena(&["uno", "fantasma"])]);
        let error = cfg.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::UnknownProvider { .. }));
        // El mensaje tiene que nombrar al culpable, o no sirve para arreglarlo.
        assert!(error.to_string().contains("fantasma"));
    }

    #[test]
    fn un_proveedor_que_no_declara_la_capacidad_no_valida() {
        let mut cfg = config(&["uno"], Vec::new());
        // El proveedor existe, pero solo sabe generar texto.
        cfg.chains = vec![
            FallbackChain::new(Capability::Embeddings, vec![escalon("uno")]).expect("un escalón"),
        ];

        let error = cfg.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::CapabilityNotServed { .. }));
    }

    #[test]
    fn dos_cadenas_para_la_misma_capacidad_no_validan() {
        let cfg = config(&["uno", "dos"], vec![cadena(&["uno"]), cadena(&["dos"])]);
        let error = cfg.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::DuplicateChain { .. }));
    }

    #[test]
    fn repetir_el_mismo_intento_en_la_misma_cadena_no_valida() {
        // Dos escalones idénticos: mismo proveedor y mismo modelo (ninguno). Repetirlos no
        // añade un intento nuevo, añade una espera nueva.
        let cfg = config(&["uno"], vec![cadena(&["uno", "uno"])]);
        let error = cfg.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::RepeatedStep { .. }));
    }

    #[test]
    fn dos_modelos_del_mismo_proveedor_si_valen() {
        // Es lo que quiere quien pone su modelo principal y su reserva en el mismo servicio,
        // y hasta ahora se rechazaba por comparar solo el proveedor.
        let cfg = config(
            &["uno"],
            cadena_de(
                Capability::TextGeneration,
                vec![
                    escalon_con_modelo("uno", "grande"),
                    escalon_con_modelo("uno", "pequeno"),
                ],
            ),
        );
        assert!(cfg.validate().is_ok());

        // Pero el mismo modelo dos veces sí es repetirse.
        let repetido = config(
            &["uno"],
            cadena_de(
                Capability::TextGeneration,
                vec![
                    escalon_con_modelo("uno", "grande"),
                    escalon_con_modelo("uno", "grande"),
                ],
            ),
        );
        let error = repetido.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::RepeatedStep { .. }));
        assert!(error.to_string().contains("grande"), "{error}");
    }

    #[test]
    fn una_configuracion_vacia_es_valida() {
        // Un daemon recién instalado no tiene proveedores ni cadenas, y eso no es un
        // error: es el estado del que se parte.
        assert!(SuiteConfig::default().validate().is_ok());
    }

    #[test]
    fn el_toml_se_lee_con_las_cadenas_y_los_proveedores() {
        let texto = r#"
[[chains]]
capability = { kind = "text-generation" }

[[chains.steps]]
provider = "groq-principal"
model = "llama-3.1-8b-instant"

[[chains.steps]]
provider = "mistral-reserva"

[providers.groq-principal]
display_name = "Groq"
capabilities = [{ kind = "text-generation" }]
credential = { from = "env-var", name = "GROQ_API_KEY" }
location = { where = "remote-api", base_url = "https://api.groq.com/openai/v1", flavour = "open-ai-compatible" }

[providers.mistral-reserva]
display_name = "Mistral"
capabilities = [{ kind = "text-generation" }]
credential = { from = "keyring", entry = "ultra-ai/mistral" }
location = { where = "remote-api", base_url = "https://api.mistral.ai/v1", flavour = "mistral" }
"#;

        let cfg = SuiteConfig::from_toml(texto).expect("el TOML de prueba es válido");
        assert_eq!(cfg.providers.len(), 2);
        assert_eq!(cfg.chains.len(), 1);
        assert_eq!(cfg.chains[0].steps.len(), 2);
        // El orden es el que se escribió: el primero es el preferido.
        assert_eq!(cfg.chains[0].steps[0].provider.as_str(), "groq-principal");
        // Y la credencial que viaja es la REFERENCIA, no la clave.
        let groq = cfg.providers.get(&id("groq-principal")).expect("está");
        assert!(matches!(groq.credential, CredentialRef::EnvVar { .. }));
        assert!(cfg.validate().is_ok());
    }
    // ── Capacidades por modelo (el descubrimiento) ─────────────────────────────

    /// Un proveedor que declara transcripcion con el matiz que se le diga.
    fn con_marcas(marcas: TimestampNeed) -> Provider {
        Provider {
            display_name: "transcriptor".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capabilities: BTreeSet::from([Capability::SpeechToText { timestamps: marcas }]),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: 30,
            disabled: false,
        }
    }

    fn escalon_con_modelo(nombre: &str, modelo: &str) -> ChainStep {
        ChainStep {
            provider: id(nombre),
            model: Some(modelo.to_string()),
            on: FailureSet::default(),
        }
    }

    fn sin_matiz() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::None,
        }
    }

    fn por_palabra() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        }
    }

    /// Lo que el descubrimiento habria dejado: un modelo con sus capacidades.
    fn descubierto(
        proveedor: &str,
        modelo: &str,
        capacidades: &[Capability],
    ) -> ModelCapabilityMap {
        let conjunto: BTreeSet<Capability> = capacidades.iter().cloned().collect();
        ModelCapabilityMap::from([(
            id(proveedor),
            BTreeMap::from([(modelo.to_string(), conjunto)]),
        )])
    }

    fn cadena_de(capacidad: Capability, escalones: Vec<ChainStep>) -> Vec<FallbackChain> {
        vec![FallbackChain::new(capacidad, escalones).expect("la cadena tiene escalones")]
    }

    #[test]
    fn sin_descubrimiento_la_validacion_es_la_de_siempre() {
        let cfg = config(&["uno"], vec![cadena(&["uno"])]);
        assert!(cfg.model_capabilities.is_empty());
        assert!(cfg.validate().is_ok());
        assert!(cfg.validate_with_models().is_ok());

        // Y el campo vacio no ensucia el fichero: un fichero sin descubrimiento se escribe
        // igual que antes de que el campo existiera.
        let texto = toml::to_string(&cfg).expect("serializar");
        assert!(
            !texto.contains("model_capabilities"),
            "el campo vacio no deberia escribirse:\n{texto}"
        );

        // Y ese mismo texto vuelve a cargar, sin el campo.
        let vuelta = SuiteConfig::from_toml(&texto).expect("cargar");
        assert!(vuelta.model_capabilities.is_empty());
        assert!(vuelta.validate().is_ok());
    }

    #[test]
    fn un_modelo_con_marcas_satisface_la_cadena_que_las_pide() {
        let mut cfg = config(&["uno"], Vec::new());
        cfg.providers
            .insert(id("uno"), con_marcas(TimestampNeed::None));
        cfg.model_capabilities = descubierto("uno", "whisper-grande", &[por_palabra()]);
        cfg.chains = cadena_de(
            por_palabra(),
            vec![escalon_con_modelo("uno", "whisper-grande")],
        );

        assert!(cfg.validate_with_models().is_ok());
    }

    #[test]
    fn un_modelo_sin_marcas_no_satisface_la_cadena_que_las_pide() {
        // Es el agujero que cierra la Fase 2: el proveedor DICE que transcribe, y con eso
        // antes bastaba; ahora consta que ese modelo concreto no da las marcas.
        let mut cfg = config(&["uno"], Vec::new());
        cfg.providers
            .insert(id("uno"), con_marcas(TimestampNeed::Word));
        cfg.model_capabilities = descubierto("uno", "modelo-sin-marcas", &[sin_matiz()]);
        cfg.chains = cadena_de(
            por_palabra(),
            vec![escalon_con_modelo("uno", "modelo-sin-marcas")],
        );

        let informe = cfg.validate_with_models();
        assert!(!informe.is_ok(), "deberia fallar");
        assert!(
            matches!(
                informe.errors.first(),
                Some(ConfigError::ModelCapabilityNotServed { .. })
            ),
            "y el error tiene que senalar al modelo, no al proveedor: {:?}",
            informe.errors
        );
        // El contrato de siempre devuelve ese mismo error como primero.
        assert!(matches!(
            cfg.validate(),
            Err(ConfigError::ModelCapabilityNotServed { .. })
        ));
    }

    #[test]
    fn quien_da_marcas_por_linea_satisface_una_cadena_sin_matiz() {
        // La relajacion es correcta: quien puede mas puede menos. Antes esto fallaba por
        // comparar capacidades por igualdad, mientras `disponibilidad` ya lo daba por bueno.
        let mut cfg = config(&["uno"], Vec::new());
        let por_linea = Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        };
        cfg.providers.insert(id("uno"), remoto());
        cfg.model_capabilities = descubierto("uno", "modelo-por-linea", &[por_linea]);
        cfg.chains = cadena_de(
            sin_matiz(),
            vec![escalon_con_modelo("uno", "modelo-por-linea")],
        );

        assert!(cfg.validate_with_models().is_ok());
    }

    #[test]
    fn un_modelo_que_no_consta_avisa_pero_no_falla() {
        // Que el descubrimiento no viera un modelo escrito a mano no es culpa del usuario.
        let mut cfg = config(&["uno"], Vec::new());
        cfg.providers
            .insert(id("uno"), con_marcas(TimestampNeed::Word));
        cfg.model_capabilities = descubierto("uno", "otro-modelo", &[por_palabra()]);
        cfg.chains = cadena_de(
            por_palabra(),
            vec![escalon_con_modelo("uno", "modelo-escrito-a-mano")],
        );

        let informe = cfg.validate_with_models();
        assert!(informe.is_ok(), "no debe fallar: {:?}", informe.errors);
        assert_eq!(informe.warnings.len(), 1, "{:?}", informe.warnings);
        assert!(informe.warnings[0].contains("modelo-escrito-a-mano"));
        // Y el contrato de siempre sigue dando por buena la configuracion.
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn un_proveedor_sin_datos_en_el_mapa_cae_a_lo_que_declara() {
        // El mapa tiene datos, pero de OTRO proveedor: este no se descubrio, asi que se le
        // aplica la regla de siempre y no se le exige nada nuevo.
        let mut cfg = config(&["uno"], Vec::new());
        cfg.model_capabilities = descubierto("otro", "un-modelo", &[por_palabra()]);
        // El proveedor "uno" declara generacion de texto, y eso es lo que se le pide.
        cfg.chains = vec![
            FallbackChain::new(Capability::TextGeneration, vec![escalon("uno")])
                .expect("la cadena tiene escalones"),
        ];

        assert!(cfg.validate_with_models().is_ok());
        assert!(cfg.validate_with_models().warnings.is_empty());
    }

    #[test]
    fn un_escalon_sin_modelo_mira_la_union_de_los_modelos() {
        // Un paso sin modelo significa «el modelo por defecto del proveedor», asi que vale
        // que lo satisfaga cualquiera de sus modelos.
        let mut cfg = config(&["uno"], Vec::new());
        cfg.providers
            .insert(id("uno"), con_marcas(TimestampNeed::None));
        let mut por_modelo = BTreeMap::new();
        por_modelo.insert("sin-marcas".to_string(), BTreeSet::from([sin_matiz()]));
        por_modelo.insert("con-marcas".to_string(), BTreeSet::from([por_palabra()]));
        cfg.model_capabilities = ModelCapabilityMap::from([(id("uno"), por_modelo)]);
        cfg.chains = cadena_de(por_palabra(), vec![escalon("uno")]);

        assert!(cfg.validate_with_models().is_ok());
    }
}
