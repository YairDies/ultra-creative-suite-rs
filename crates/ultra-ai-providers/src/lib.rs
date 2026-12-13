//! Los adaptadores que de verdad llaman a un proveedor.
//!
//! Aquí es donde entrarán `liter-llm` y `aimux-core`, y **no se ha escrito todavía
//! a propósito**. Los dos son bibliotecas grandes y ninguno de los dos está verificado
//! en este repositorio: sus firmas exactas y sus features hay que leerlas antes de
//! fijarlas como dependencia, o el andamiaje se apoyaría en una API imaginada.
//!
//! Lo que sí está es el **hueco** por donde entrarán, en forma de trait propio
//! ([`ultra_ai_router::Backend`]) y de una tabla de extremos ya resuelta. Sustituir
//! el relleno por la biblioteca real no toca ni una línea de las aplicaciones.
//!
//! ```text
//! `TODO(proveedores)` liter-llm   -> capas Tower de costo, caché, límite y salud.
//!                                   Encaja detrás de Backend: la cadena decide el
//!                                   orden y liter-llm aporta el control de tráfico.
//! `TODO(proveedores)` aimux-core  -> LanguageModel y SpeechModel, y su RouterModel
//!                                   para el caso multimodal (voz y texto juntos).
//! ```
pub mod adaptador;
pub mod local;
pub mod repartidor;

use ultra_ai_config::{Provider, ProviderId, ProviderLocation, SuiteConfig};
use ultra_ai_router::{Backend, BackendError, BackendResult};
use ultra_ai_secrets::resolve;
/// Lo que puede fallar al preparar un proveedor.
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    /// La credencial no se pudo leer.
    #[error("no se pudo preparar «{provider}»: {origen}")]
    Credential {
        /// Proveedor afectado.
        provider: String,
        /// Qué falló, ya explicado.
        origen: String,
    },
}
/// Un proveedor listo para usarse: dónde y con qué.
///
/// El secreto **no** se guarda aquí: se resuelve en el momento de la llamada. Guardarlo
/// lo dejaría vivo en memoria todo el tiempo que dure el servicio, que es justo lo que
/// se evita al no ponerlo en la configuración.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyProvider {
    /// Identificador.
    pub id: ProviderId,
    /// Dónde se ejecuta.
    pub location: ProviderLocation,
    /// Modelo por defecto, si lo tiene.
    pub default_model: Option<String>,
}
/// Si un proveedor necesita credencial para funcionar.
#[must_use]
pub fn provider_needs_credential(provider: &Provider) -> bool {
    match &provider.location {
        // Una API remota siempre la pide; un extremo de GPU remota también.
        ProviderLocation::RemoteApi { .. } | ProviderLocation::RemoteGpu { .. } => true,
        // En local, no.
        ProviderLocation::Local { .. } => false,
    }
}
/// Prepara todos los proveedores de una configuración que ya se validó.
///
/// # Errors
///
/// Devuelve [`ProviderError::Credential`] si un proveedor que necesita credencial
/// apunta a una que no existe. Es mejor saberlo al arrancar que en la primera petición.
pub fn prepare(config: &SuiteConfig) -> Result<Vec<ReadyProvider>, ProviderError> {
    let mut listos = Vec::new();

    for (id, provider) in &config.providers {
        if provider_needs_credential(provider)
            && let Err(error) = resolve(&provider.credential)
        {
            return Err(ProviderError::Credential {
                provider: id.to_string(),
                origen: error.to_string(),
            });
        }

        listos.push(ReadyProvider {
            id: id.clone(),
            location: provider.location.clone(),
            default_model: provider.default_model.clone(),
        });
    }

    Ok(listos)
}
/// Un relleno que **no** llama a ningún sitio y lo dice.
///
/// No es un simulacro que devuelve éxito: devuelve un fallo de red. Un andamiaje que
/// devolviera respuestas falsas acabaría dando por bueno un enrutado que no existe.
#[derive(Debug, Default, Clone, Copy)]
pub struct SinAdaptador;
impl Backend for SinAdaptador {
    fn call(
        &self,
        step: &ultra_ai_config::ChainStep,
        _request: &[u8],
        _idioma: Option<&str>,
    ) -> BackendResult {
        Err(BackendError {
            provider: step.provider.to_string(),
            kind: ultra_ai_config::FailureKind::Network,
            detail: "no hay ningún adaptador de proveedor conectado todavía".to_string(),
        })
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::BTreeSet;
    use ultra_ai_config::{
        ApiFlavour, Capability, CredentialRef, FailureKind, FailureSet, LocalRuntime,
        TimestampNeed, WeightsState,
    };
    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }
    fn remoto(credential: CredentialRef) -> Provider {
        Provider {
            display_name: "p".to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capabilities: BTreeSet::from([Capability::TextGeneration]),
            credential,
            default_model: None,
            timeout_seconds: 30,
            disabled: false,
        }
    }
    #[test]
    fn un_remoto_sin_credencial_avisa_al_preparar() {
        // Fallar al arrancar, y no en la primera petición del usuario.
        let mut cfg = SuiteConfig::default();
        cfg.providers.insert(
            id("remoto"),
            remoto(CredentialRef::EnvVar {
                name: "ULTRA_AI_NO_EXISTE_ESTA_VARIABLE".to_string(),
            }),
        );
        let error = prepare(&cfg).expect_err("debería avisar");
        assert!(matches!(error, ProviderError::Credential { .. }));
        assert!(
            error
                .to_string()
                .contains("ULTRA_AI_NO_EXISTE_ESTA_VARIABLE")
        );
    }
    #[test]
    fn un_local_no_pide_credencial() {
        let local = Provider {
            display_name: "local".to_string(),
            location: ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Ready,
                program: None,
            },
            capabilities: BTreeSet::from([Capability::SpeechToText {
                timestamps: TimestampNeed::Word,
            }]),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: 30,
            disabled: false,
        };
        assert!(!provider_needs_credential(&local));

        let mut cfg = SuiteConfig::default();
        cfg.providers.insert(id("local"), local);
        assert_eq!(prepare(&cfg).expect("no falla").len(), 1);
    }
    #[test]
    fn el_relleno_no_finge_exito() {
        let escalon = ultra_ai_config::ChainStep {
            provider: id("cualquiera"),
            model: None,
            on: FailureSet::default(),
        };
        let error = SinAdaptador
            .call(&escalon, b"peticion", None)
            .expect_err("no hay adaptador");
        assert_eq!(error.kind, FailureKind::Network);
    }
}
