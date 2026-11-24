//! Errores de la capa de accesibilidad.

use std::fmt;
use std::io;

/// Lo que puede salir mal al hablar con el sistema.
#[derive(Debug)]
pub enum A11yError {
    /// El sistema no ofrece esta capacidad.
    Unsupported(String),
    /// Falló la comunicación con el sistema.
    Platform(String),
    /// Error de entrada o salida.
    Io(io::Error),
}

impl fmt::Display for A11yError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(detail) => write!(f, "el sistema no ofrece esto: {detail}"),
            Self::Platform(detail) => write!(f, "falló la comunicación con el sistema: {detail}"),
            Self::Io(error) => write!(f, "error de entrada/salida: {error}"),
        }
    }
}

impl std::error::Error for A11yError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for A11yError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
