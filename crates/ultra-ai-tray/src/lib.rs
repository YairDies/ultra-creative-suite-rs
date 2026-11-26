//! La bandeja del sistema, y **qué pasa cuando no hay escritorio**.
//!
//! El servicio tiene que poder correr en un servidor sin pantalla y en un escritorio
//! con lector de pantalla, con el mismo binario. `ldtray` está hecho justo para eso:
//! carga el juego de herramientas de cada plataforma **en tiempo de ejecución** con
//! `libloading`, así que en un servidor el único fallo es un `Err` limpio de
//! `Tray::new` («the tray library could not be loaded») y nunca un fallo de enlace
//! ni una caída.
//!
//! Eso se traduce aquí en que **no tener bandeja no es un error del servicio**: es una
//! variante propia, [`TrayUnavailable::NoDesktop`], que el daemon apunta y sigue.
/// Un evento de la bandeja, reexportado de `ldtray`.
///
/// Se reexporta para que quien monte la bandeja no tenga que depender de `ldtray` por su
/// cuenta: el daemon habla con este crate y nada más.
pub use ldtray::Event;

/// Lo que la bandeja ofrece. Sin nombres de interfaz: los textos vienen de fuera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayMenu {
    /// Texto de la opción que abre la configuración.
    pub settings_label: String,
    /// Texto de la opción que cierra el servicio.
    pub quit_label: String,
    /// Texto que aparece al pasar por encima.
    pub tooltip: String,
}
/// Identificadores de las opciones del menú.
pub mod opciones {
    /// Abrir la configuración.
    pub const AJUSTES: u32 = 1;
    /// Cerrar el servicio.
    pub const SALIR: u32 = 2;
}
/// Qué opción pulsó el usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    /// Abrir la configuración.
    OpenSettings,
    /// Cerrar el servicio.
    Quit,
}
impl TrayAction {
    /// Traduce el identificador que devuelve la bandeja.
    ///
    /// Devuelve `None` para un identificador que no conocemos: una versión distinta de
    /// la bandeja no debe provocar que el servicio haga algo que no toca.
    #[must_use]
    pub fn from_id(id: u32) -> Option<Self> {
        match id {
            opciones::AJUSTES => Some(Self::OpenSettings),
            opciones::SALIR => Some(Self::Quit),
            _ => None,
        }
    }
}
/// Por qué no hay bandeja.
#[derive(Debug, thiserror::Error)]
pub enum TrayUnavailable {
    /// No hay entorno de escritorio. **No es un fallo del servicio.**
    #[error("no hay entorno de escritorio para la bandeja: {detalle}")]
    NoDesktop {
        /// Lo que dijo la biblioteca.
        detalle: String,
    },
}
/// Las entradas del menú, como pares de identificador y texto.
///
/// Es una función pura a propósito: así se comprueba el menú sin crear un icono en la
/// bandeja del desarrollador cada vez que se ejecutan las pruebas.
#[must_use]
pub fn entries(menu: &TrayMenu) -> Vec<(u32, String)> {
    vec![
        (opciones::AJUSTES, menu.settings_label.clone()),
        (opciones::SALIR, menu.quit_label.clone()),
    ]
}
/// Monta la bandeja.
///
/// # Errors
///
/// Devuelve [`TrayUnavailable::NoDesktop`] si no hay escritorio. El daemon **debe**
/// seguir arrancando en ese caso: es la diferencia entre un servicio y un programa de
/// escritorio.
pub fn attach(menu: &TrayMenu) -> Result<ldtray::Tray, TrayUnavailable> {
    // Un icono de un píxel: el servicio no trae arte propio, y un icono de color plano
    // es lo que evita inventarse un logotipo. `TODO(icono)` sustituir por el de la
    // suite cuando exista el paquete de iconos.
    let icono = ldtray::Icon::from_rgba(1, 1, vec![0x46, 0x6b, 0x8a, 0xff]).map_err(|error| {
        TrayUnavailable::NoDesktop {
            detalle: error.to_string(),
        }
    })?;

    let mut construido = ldtray::Menu::new();
    for (id, texto) in entries(menu) {
        construido = construido.item(ldtray::MenuItem::button(id, texto));
    }

    let config = ldtray::TrayConfig::new(icono)
        .tooltip(menu.tooltip.clone())
        .menu(construido);

    ldtray::Tray::new(config).map_err(|error| TrayUnavailable::NoDesktop {
        detalle: error.to_string(),
    })
}
#[cfg(test)]
mod pruebas {
    use super::*;
    fn menu() -> TrayMenu {
        TrayMenu {
            settings_label: "Configuración".to_string(),
            quit_label: "Salir".to_string(),
            tooltip: "Ultra IA".to_string(),
        }
    }
    #[test]
    fn el_menu_lleva_las_dos_opciones_en_orden() {
        let entradas = entries(&menu());
        assert_eq!(entradas.len(), 2);
        assert_eq!(entradas[0].0, opciones::AJUSTES);
        assert_eq!(entradas[1].0, opciones::SALIR);
        assert_eq!(entradas[0].1, "Configuración");
    }
    #[test]
    fn un_identificador_desconocido_no_hace_nada() {
        // Si la bandeja manda un identificador que no es nuestro, el servicio no debe
        // adivinar qué hacer con él.
        assert_eq!(
            TrayAction::from_id(opciones::AJUSTES),
            Some(TrayAction::OpenSettings)
        );
        assert_eq!(TrayAction::from_id(opciones::SALIR), Some(TrayAction::Quit));
        assert_eq!(TrayAction::from_id(99), None);
    }
    #[test]
    fn no_haber_escritorio_se_dice_sin_llamarlo_un_fallo_del_servicio() {
        // El texto se lee en el registro del servicio en un servidor; tiene que quedar
        // claro que no está roto nada.
        let error = TrayUnavailable::NoDesktop {
            detalle: "the tray library could not be loaded".to_string(),
        };
        let texto = error.to_string();
        assert!(texto.contains("no hay entorno de escritorio"));
    }
}
