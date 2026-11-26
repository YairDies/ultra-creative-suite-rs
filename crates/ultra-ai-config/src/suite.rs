//! La configuración entera y su validación.
//!
//! La validación es la mitad del valor de este crate: una cadena que apunta a un
//! proveedor que no existe, o a uno que no declara esa capacidad, no falla al
//! cargarla —falla en mitad de una transcripción de dos horas—. Mejor fallar aquí.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::app::AppRegistry;
use crate::capability::Capability;
use crate::fallback::FallbackChain;
use crate::provider::{Provider, ProviderId};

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

    /// Dos cadenas para la misma capacidad: no se sabría cuál vale.
    #[error("hay más de una cadena para «{capability}»")]
    DuplicateChain {
        /// Capacidad repetida.
        capability: String,
    },

    /// Un escalón repite proveedor dentro de la misma cadena.
    #[error("la cadena de «{capability}» repite el proveedor «{provider}»")]
    RepeatedStep {
        /// Capacidad de la cadena.
        capability: String,
        /// Proveedor repetido.
        provider: String,
    },
}

/// La configuración del servicio: proveedores, cadenas y aplicaciones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuiteConfig {
    /// Los proveedores, por identificador.
    #[serde(default)]
    pub providers: BTreeMap<ProviderId, Provider>,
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
        let mut vistas: Vec<String> = Vec::new();

        for cadena in &self.chains {
            let capacidad = cadena.capability.slug();

            if vistas.contains(&capacidad) {
                return Err(ConfigError::DuplicateChain {
                    capability: capacidad,
                });
            }
            vistas.push(capacidad.clone());

            let mut usados: Vec<String> = Vec::new();
            for escalon in &cadena.steps {
                let nombre = escalon.provider.to_string();

                let Some(proveedor) = self.providers.get(&escalon.provider) else {
                    return Err(ConfigError::UnknownProvider {
                        capability: capacidad,
                        provider: nombre,
                    });
                };

                if !proveedor.capabilities.contains(&cadena.capability) {
                    return Err(ConfigError::CapabilityNotServed {
                        capability: capacidad,
                        provider: nombre,
                    });
                }

                if usados.contains(&nombre) {
                    return Err(ConfigError::RepeatedStep {
                        capability: capacidad,
                        provider: nombre,
                    });
                }
                usados.push(nombre);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use std::collections::BTreeSet;

    use super::*;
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
    fn repetir_un_proveedor_en_la_misma_cadena_no_valida() {
        let cfg = config(&["uno"], vec![cadena(&["uno", "uno"])]);
        let error = cfg.validate().expect_err("debería fallar");
        assert!(matches!(error, ConfigError::RepeatedStep { .. }));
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
}
