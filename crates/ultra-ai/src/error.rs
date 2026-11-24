//! Errores de la capa de proveedores.

use std::fmt;
use std::io;

/// Lo que puede salir mal al hablar con un proveedor.
#[derive(Debug)]
pub enum AiError {
    /// Falta un dato de configuración: la dirección base o el modelo.
    NotConfigured(String),
    /// No hay ninguna clave guardada para esa cuenta.
    MissingKey(String),
    /// Falló el almacén de secretos del sistema.
    Storage(String),
    /// El proveedor no ofrece esta operación.
    Unsupported(String),
    /// Falta una herramienta que el proveedor necesita para trabajar.
    ///
    /// Va aparte de [`Self::Unsupported`] porque no es lo mismo: el proveedor sí
    /// sabe hacerlo, solo que no encuentra con qué. Decir «no ofrece esto» cuando
    /// el problema es que falta instalar algo manda al usuario a buscar donde no
    /// está el problema.
    ToolMissing(String),
    /// No se pudo llegar al servicio.
    Network(String),
    /// El servicio respondió con un error; lleva su código y su mensaje.
    Http { status: u16, body: String },
    /// La respuesta llegó, pero no se entiende.
    Response(String),
    /// Error de fichero, por ejemplo al adjuntar el audio.
    Io(io::Error),
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured(detail) => write!(f, "falta configuración: {detail}"),
            Self::MissingKey(account) => write!(
                f,
                "no hay ninguna clave guardada para «{account}»; añádela en los ajustes"
            ),
            Self::Storage(detail) => write!(f, "no se pudo usar el almacén de claves: {detail}"),
            Self::Unsupported(detail) => write!(f, "el proveedor no ofrece esto: {detail}"),
            // El detalle ya dice qué falta y cómo instalarlo, así que no se le
            // añade ningún prefijo que lo alargue sin aclararlo.
            Self::ToolMissing(detail) => write!(f, "{detail}"),
            Self::Network(detail) => write!(f, "no se pudo contactar con el servicio: {detail}"),
            Self::Http { status, body } => {
                write!(f, "el servicio respondió {status}: {body}")
            }
            Self::Response(detail) => write!(f, "respuesta inesperada del servicio: {detail}"),
            Self::Io(error) => write!(f, "error de fichero: {error}"),
        }
    }
}

impl std::error::Error for AiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for AiError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
