//! Errores del descubrimiento.
//!
//! La lista es corta a propósito: **un catálogo que no responde no es un error**.
//! Que el proveedor no publique `/models`, o que conteste 401 o 429, deja un aviso en
//! el informe y los modelos en «desconocido». Aquí solo se devuelve lo que impide
//! seguir, que es bien poco.

use thiserror::Error;

/// Lo único que hace fracasar un descubrimiento entero.
#[derive(Debug, Error)]
pub enum DiscoveryError {
    /// La URL base quedó vacía, o reducida a `/v1`, al normalizarla: no hay a quién
    /// preguntar, y eso no se arregla sondeando.
    #[error("la URL base no sirve: {0}")]
    InvalidBaseUrl(String),

    /// El catálogo llegó, pero no era JSON.
    #[error("el catálogo no es JSON válido: {0}")]
    CatalogInvalidJson(#[from] serde_json::Error),

    /// Un fallo de red de los que impiden cualquier petición. Los fallos de un
    /// modelo concreto no llegan aquí: los resuelve la tabla de veredictos, que los
    /// deja en «desconocido».
    #[error("error de red: {0}")]
    Network(#[from] reqwest::Error),

    /// Quien llamó pidió parar. Solo lo devuelve `discover_with_cancel`.
    #[error("el sondeo se canceló")]
    Cancelled,
}
