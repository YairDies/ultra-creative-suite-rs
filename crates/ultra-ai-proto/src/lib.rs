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
/// Versión del contrato. Se sube cuando un mensaje cambia de forma.
pub const CONTRACT_VERSION: u32 = 1;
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
}
/// Petición de inferencia tal como la manda una aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// Qué aplicación la pide. Sirve para el registro y para el diagnóstico.
    pub app: String,
    /// Capacidad pedida, por su nombre estable.
    pub capability: String,
    /// El cuerpo de la petición, ya serializado por quien la manda.
    pub body: Vec<u8>,
    /// Si el cliente quiere saber qué proveedor se usó.
    #[serde(default)]
    pub explain: bool,
}
/// Respuesta del servicio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// El resultado.
    pub body: Vec<u8>,
    /// Qué proveedor atendió al final, para poder explicarlo.
    pub served_by: String,
    /// Cuántos intentos se gastaron antes de acertar.
    pub attempts: u32,
    /// Los proveedores que se descartaron y por qué, en orden.
    #[serde(default)]
    pub failures: Vec<String>,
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
        assert_eq!(CONTRACT_VERSION, 1);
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
