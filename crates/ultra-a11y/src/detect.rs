//! Qué sabe el sistema sobre accesibilidad.

use crate::platform;

/// El tema de la aplicación.
///
/// Los tres temas son los mismos en toda la familia de aplicaciones, y vienen de
/// la obra original.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    /// Tema claro.
    Light,
    /// Tema oscuro.
    Dark,
    /// Alto contraste, para quien lo necesite para ver.
    HighContrast,
}

impl Theme {
    /// Todos los temas, en el orden en que los recorre el selector.
    pub const ALL: [Theme; 3] = [Theme::Light, Theme::Dark, Theme::HighContrast];

    /// Código corto, el que se guarda en la configuración.
    pub fn code(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::HighContrast => "high-contrast",
        }
    }

    /// Reconoce un código guardado.
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            "high-contrast" | "highcontrast" | "contrast" => Some(Theme::HighContrast),
            _ => None,
        }
    }
}

/// Si hay un lector de pantalla activo.
///
/// No se intenta averiguar **cuál**: eso obligaría a reconocer procesos y
/// ventanas por su nombre, que es frágil y cambia con cada versión. A la
/// aplicación le basta con saber si hay uno, para arrancar en el modo adecuado y
/// no gastar en anuncios que nadie va a oír.
pub fn screen_reader_running() -> bool {
    platform::screen_reader_running()
}

/// Si el sistema pide alto contraste.
pub fn high_contrast() -> bool {
    platform::high_contrast()
}

/// El tema que pide el sistema.
///
/// El alto contraste sí se puede consultar; distinguir claro de oscuro depende
/// del juego de herramientas de la interfaz, que es quien lo sabe, así que hasta
/// que exista la ventana esto devuelve claro salvo que el alto contraste esté
/// activo.
pub fn preferred_theme() -> Theme {
    if high_contrast() {
        Theme::HighContrast
    } else {
        Theme::Light
    }
}
