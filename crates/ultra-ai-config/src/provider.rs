//! Proveedores: de dónde sale la inferencia y cómo se referencia su credencial.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::capability::Capability;

/// Identificador de un proveedor dentro de la configuración.
///
/// Es una cadena y no un enumerado a propósito: un proveedor nuevo es una entrada
/// de configuración, no una versión nueva del programa.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProviderId(String);

impl ProviderId {
    /// Crea un identificador. Devuelve `None` si viene vacío o solo con espacios,
    /// porque un identificador en blanco no se puede nombrar ni diagnosticar.
    #[must_use]
    pub fn new(valor: impl Into<String>) -> Option<Self> {
        let valor = valor.into();
        let limpio = valor.trim();
        if limpio.is_empty() {
            return None;
        }
        // Mismo juego de caracteres que el identificador de una aplicación: este nombre
        // va en el fichero de configuración, en los mensajes de error y en la línea de
        // órdenes, y un espacio en medio lo vuelve inservible para las tres cosas.
        let valido = limpio
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
        if !valido {
            return None;
        }
        Some(Self(limpio.to_string()))
    }

    /// El identificador como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProviderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Forma de la API de un proveedor remoto.
///
/// Existe porque «compatible con OpenAI» es una familia entera: casi todos los
/// servicios autoalojados hablan su dialecto, y sin esta pista habría que elegir a
/// mano el adaptador de cada uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApiFlavour {
    /// El dialecto de OpenAI, que es el que hablan casi todos.
    ///
    /// Incluye a los proveedores que lo imitan, y por eso no tienen entrada propia:
    /// **Groq** y **Mistral** se usan por aquí. Groq lo dice en su documentación —«we
    /// designed Groq API to be mostly compatible with OpenAI's client libraries»— y ofrece
    /// el mismo esquema en `/openai/v1`; Mistral documenta «OpenAI compatibility» para las
    /// peticiones de conversación. Sus diferencias están en funciones de más (endpoints
    /// propios, parámetros suyos), no en la forma del mensaje que se envía, que es lo único
    /// que este campo decide.
    ///
    /// Antes había una entrada por cada uno, y no valía de nada: **ningún sitio del código
    /// las distinguía**. Eran una promesa que el código no cumplía, y en el desplegable se
    /// veían como tres formas de decir lo mismo. Lo que separa a dos proveedores aquí es su
    /// dirección base, su credencial y sus modelos, no esto.
    #[serde(alias = "groq", alias = "mistral")]
    OpenAiCompatible,
    /// La API de Anthropic.
    Anthropic,
    /// La API de Google.
    Google,
}

/// Motor de ejecución local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocalRuntime {
    /// Whisper en esta máquina.
    Whisper,
    /// Un servidor de inferencia local (llama.cpp, vLLM y similares).
    LocalServer,
}

/// Si los pesos están o no.
///
/// Un proveedor local sin pesos no debe estar disponible, pero tampoco debe borrar
/// la entrada: el usuario tiene que poder ver **por qué** no se usa y descargarlos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeightsState {
    /// Los pesos están y se puede ejecutar.
    Ready,
    /// Faltan los pesos, y hasta que estén este proveedor no cuenta.
    Missing,
    /// Los pesos están en un camino que no se ha podido comprobar.
    Unknown,
}

/// Dónde se ejecuta. Los tres casos que pide la suite, y son excluyentes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "where")]
pub enum ProviderLocation {
    /// Una API remota por HTTP.
    RemoteApi {
        base_url: String,
        flavour: ApiFlavour,
    },
    /// En esta máquina. No obliga a tener pesos si el usuario elige la nube.
    Local {
        runtime: LocalRuntime,
        weights: WeightsState,
    },
    /// Una GPU remota o serverless (Modal y similares) por HTTP.
    RemoteGpu {
        endpoint: String,
        /// Cuánto puede tardar en arrancar en frío, para no contarlo como caída.
        cold_start_seconds: Option<u32>,
    },
}

impl ProviderLocation {
    /// Si esta ubicación puede atenderse ahora mismo.
    ///
    /// Un proveedor local sin pesos **no** está listo: incluirlo en una cadena haría
    /// que cada petición fallara al llegar, después de gastar el intento.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        match self {
            Self::RemoteApi { .. } | Self::RemoteGpu { .. } => true,
            Self::Local { weights, .. } => !matches!(weights, WeightsState::Missing),
        }
    }
}

/// Una credencial se **referencia**, no se copia.
///
/// Es una decisión de seguridad, no de estilo: el fichero de configuración se
/// comparte, se versiona, se adjunta a un informe de fallo y acaba en una captura
/// de pantalla. Una clave dentro de él está perdida. Aquí solo viaja **dónde está**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "from")]
pub enum CredentialRef {
    /// Una variable de entorno.
    EnvVar { name: String },
    /// El almacén de credenciales del sistema, por nombre de entrada.
    Keyring { entry: String },
    /// Sin credencial: los servicios locales no la piden.
    None,
}

/// Un proveedor con lo que sabe hacer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    /// Nombre para el diagnóstico.
    pub display_name: String,
    /// Dónde se ejecuta.
    pub location: ProviderLocation,
    /// Qué capacidades cubre. Es lo que filtra las cadenas.
    pub capabilities: BTreeSet<Capability>,
    /// De dónde sale la credencial.
    pub credential: CredentialRef,
    /// Modelo por defecto, si el proveedor lo necesita.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
    /// Segundos antes de considerar que la petición se ha perdido.
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u32,
    /// Si está desactivado a mano, no entra en ninguna cadena.
    #[serde(default)]
    pub disabled: bool,
}

/// Treinta segundos: por debajo, una transcripción larga se corta sola.
#[must_use]
pub fn default_timeout_seconds() -> u32 {
    30
}

impl Provider {
    /// Si puede atender esta capacidad ahora mismo.
    #[must_use]
    pub fn serves(&self, capability: &Capability) -> bool {
        !self.disabled && self.location.is_ready() && self.capabilities.contains(capability)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn proveedor(ubicacion: ProviderLocation, capacidad: Capability) -> Provider {
        Provider {
            display_name: "de prueba".to_string(),
            location: ubicacion,
            capabilities: BTreeSet::from([capacidad]),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: default_timeout_seconds(),
            disabled: false,
        }
    }

    #[test]
    fn un_identificador_en_blanco_no_vale() {
        assert!(ProviderId::new("  ").is_none());
        assert!(ProviderId::new("").is_none());
    }

    #[test]
    fn un_identificador_con_espacios_o_barras_no_vale() {
        // Va en el fichero de configuración, en los mensajes y en la línea de órdenes: un
        // espacio en medio lo rompe para las tres.
        assert!(ProviderId::new("con espacios").is_none());
        assert!(ProviderId::new("con/barras").is_none());
        assert!(ProviderId::new("groq-principal").is_some());
        assert!(ProviderId::new("modal.europa").is_some());
        assert_eq!(
            ProviderId::new(" groq ").map(|p| p.as_str().to_string()),
            Some("groq".to_string())
        );
    }

    #[test]
    fn un_local_sin_pesos_no_sirve() {
        // Este es el caso que evita gastar el intento: está en la configuración, se
        // ve, y no se elige hasta que los pesos estén.
        let capacidad = Capability::TextGeneration;
        let sin_pesos = proveedor(
            ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Missing,
            },
            capacidad.clone(),
        );
        assert!(!sin_pesos.serves(&capacidad));

        let con_pesos = proveedor(
            ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Ready,
            },
            capacidad.clone(),
        );
        assert!(con_pesos.serves(&capacidad));
    }

    #[test]
    fn un_proveedor_desactivado_no_sirve_aunque_este_listo() {
        let capacidad = Capability::Embeddings;
        let mut p = proveedor(
            ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capacidad.clone(),
        );
        assert!(p.serves(&capacidad));
        p.disabled = true;
        assert!(!p.serves(&capacidad));
    }
}
