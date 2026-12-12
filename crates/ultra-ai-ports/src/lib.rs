//! La interfaz que ven las aplicaciones de la suite.
//!
//! Esta es la frontera del servicio: a un lado, las ocho aplicaciones (y las que
//! vengan); al otro, el transporte de memoria compartida, los proveedores y la
//! biblioteca de enrutado. **Ninguna aplicación importa nada del otro lado.**
//!
//! La razón es práctica: si mañana `liter-llm` o `aimux-core` no sirven, o si se
//! cambia `slotbus` por otra cosa, se sustituye el adaptador y las aplicaciones no
//! se recompilan. Por eso aquí solo hay traits y los tipos del contrato.
use ultra_ai_config::AppId;
use ultra_ai_proto::{InferenceRequest, InferenceResponse, ServiceError};
/// Qué puede fallar al hablar con el servicio.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// El servicio no está levantado, o no se le puede alcanzar.
    #[error("el servicio de IA no está disponible: {detalle}")]
    Unavailable {
        /// Qué pasó al intentar alcanzarlo.
        detalle: String,
    },
    /// El servicio respondió con un error del contrato.
    #[error("el servicio respondió con un error: {0}")]
    Service(#[from] ServiceError),
}
/// Pedir inferencia.
///
/// La conmutación la hace el servicio, no la aplicación: si cada aplicación tuviera
/// su propia política de reintentos, ocho aplicaciones podrían discrepar sobre qué
/// proveedor está caído, y el estado de salud viviría duplicado ocho veces.
pub trait InferencePort {
    /// Atiende una petición, conmutando por dentro si hace falta.
    ///
    /// # Errors
    ///
    /// Devuelve [`PortError::Service`] con el motivo, que incluye los intentos que se
    /// hicieron y por qué falló cada uno.
    fn infer(&self, peticion: &InferenceRequest) -> Result<InferenceResponse, PortError>;
}
/// Lo que una aplicación hace con el servicio cuando no hay ninguna: nada.
///
/// Existe para que una aplicación pueda arrancar sin el servicio levantado, que es el
/// caso normal en un escritorio: la aplicación **no** debe fallar al abrirse porque el
/// daemon no esté. Devuelve [`PortError::Unavailable`] y la aplicación lo cuenta y
/// sigue.
#[derive(Debug, Default, Clone, Copy)]
pub struct SinServicio;
impl InferencePort for SinServicio {
    fn infer(&self, _peticion: &InferenceRequest) -> Result<InferenceResponse, PortError> {
        Err(PortError::Unavailable {
            detalle: "no se ha conectado ningún servicio de IA".to_string(),
        })
    }
}
/// Identifica la aplicación que habla, para el registro del servicio.
pub trait Identified {
    /// El identificador con el que se da de alta en el catálogo.
    fn app_id(&self) -> AppId;
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn sin_servicio_se_avisa_y_no_se_cae() {
        // Es el caso del escritorio recién encendido: la aplicación tiene que poder
        // abrirse sin el daemon y decir que no está, en vez de fallar.
        let puerto = SinServicio;
        let peticion = InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: "speech-to-text+word".to_string(),
            body: Vec::new(),
            explain: false,
            language: None,
        };
        let error = puerto.infer(&peticion).expect_err("no hay servicio");
        assert!(matches!(error, PortError::Unavailable { .. }));
    }
}
