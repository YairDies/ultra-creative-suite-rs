//! La bandeja del sistema, y **qué pasa cuando no hay escritorio**.
//!
//! El servicio tiene que poder correr en un servidor sin pantalla y en un escritorio con
//! lector de pantalla, con el mismo binario. Por eso todo lo de aquí devuelve un error
//! limpio cuando no hay escritorio (`TrayUnavailable::NoDesktop`) en vez de caerse: no
//! tener bandeja **no** es un fallo del servicio.
//!
//! # Dos implementaciones, y por qué
//!
//! * **Linux y macOS**: `ldtray`, que carga el juego de herramientas del sistema en tiempo
//!   de ejecución con `libloading`. Funciona, y en un servidor su único fallo es un `Err`
//!   limpio.
//! * **Windows**: la API del sistema directamente (`windows_native`). `ldtray 0.1.2`
//!   devuelve `Shell_NotifyIcon(NIM_ADD) failed` desde dentro de la propia biblioteca, así
//!   que el icono no llega a existir; el detalle está en ese módulo.
//!
//! Lo que ve quien llama es lo mismo en las dos: [`attach`], [`Tray::run`] y un
//! [`Event`] propio, para no arrastrar el tipo de la biblioteca de turno.
use std::fmt;

/// El lado del icono, en píxeles.
///
/// 32 y no 1: un icono de un solo píxel es válido para la API y **no se ve** en la bandeja,
/// que es lo mismo que no tenerlo.
pub const LADO: u32 = 32;
/// El identificador de una opción del menú.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuId(pub u32);
/// Lo que el usuario hizo con el icono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Clic con el botón principal sobre el icono.
    LeftClick,
    /// Clic derecho, que pide el menú.
    RightClick,
    /// Doble clic.
    DoubleClick,
    /// Se eligió una opción del menú.
    Menu(MenuId),
}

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
    /// Devuelve `None` para un identificador que no conocemos: una versión distinta de la
    /// bandeja no debe provocar que el servicio haga algo que no toca.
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
        /// Lo que dijo el sistema.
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

/// El icono del servicio, dibujado aquí mismo.
///
/// Se dibuja en código y no se carga de un fichero por dos motivos: el servicio no trae
/// arte propio —inventarse un logotipo en una tarea de infraestructura es discutible— y un
/// fichero es un camino más que puede faltar en una instalación portátil. La forma es un
/// cuadrado con una banda diagonal, que se distingue a 16 píxeles.
#[must_use]
pub fn pixeles_del_icono() -> Vec<u8> {
    let mut pixeles = Vec::with_capacity((LADO * LADO * 4) as usize);
    for y in 0..LADO {
        for x in 0..LADO {
            let margen = 3;
            let dentro = x >= margen && x < LADO - margen && y >= margen && y < LADO - margen;
            if !dentro {
                pixeles.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            // La banda diagonal, un poco más clara, para que no sea un cuadrado plano.
            let en_banda = (x + y) % 10 < 4;
            let (r, g, b) = if en_banda {
                (0x9a, 0xc7, 0xe8)
            } else {
                (0x2c, 0x4a, 0x6e)
            };
            pixeles.extend_from_slice(&[r, g, b, 0xff]);
        }
    }
    pixeles
}

impl fmt::Display for MenuId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(windows)]
mod windows_native;

/// Informe de diagnóstico de la bandeja.
///
/// Existe porque este fallo se cobró dos diagnósticos equivocados: el icono no aparecía y no
/// había forma de saber si era el código o el entorno. Con esto se ve de un vistazo.
///
/// En Windows dice la sesión, el nivel de integridad (la causa de verdad del acceso
/// denegado), la estación, el escritorio y el resultado de añadir el icono. En el resto de
/// plataformas, donde la bandeja la pone `ldtray`, no hay nada que diagnosticar.
#[must_use]
pub fn diagnostico() -> String {
    #[cfg(windows)]
    {
        windows_native::diagnostico()
    }
    #[cfg(not(windows))]
    {
        "el diagnóstico de la bandeja solo aplica a Windows".to_string()
    }
}

/// Monta la bandeja y **no** la corre: eso lo hace [`Tray::run`] donde convenga.
///
/// # Errors
///
/// Devuelve [`TrayUnavailable::NoDesktop`] si no hay escritorio. El daemon **debe**
/// seguir arrancando en ese caso: es la diferencia entre un servicio y un programa de
/// escritorio.
#[cfg(windows)]
pub fn attach(menu: &TrayMenu) -> Result<Tray, TrayUnavailable> {
    // El manejador se conecta al correr la bandeja, no aquí: `run` recibe a quien escucha.
    Tray::nuevo(menu).map_err(|detalle| TrayUnavailable::NoDesktop { detalle })
}

/// La bandeja de Windows.
#[cfg(windows)]
pub struct Tray {
    menu: TrayMenu,
}

#[cfg(windows)]
impl Tray {
    fn nuevo(menu: &TrayMenu) -> Result<Self, String> {
        Ok(Self { menu: menu.clone() })
    }

    /// Corre el bucle de la bandeja, entregando cada evento a `avisar`.
    ///
    /// `al_montar` se llama **cuando el icono ya está añadido**, con el resultado. Es lo
    /// que permite decir «bandeja montada» solo cuando es verdad: antes se decía tras
    /// lanzar el hilo, que no es lo mismo, y por eso el fallo pasaba inadvertido.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo del sistema si el icono no se puede añadir. **No se descarta:**
    /// un icono que no aparece y nadie sabe por qué es lo que había antes.
    pub fn run(
        self,
        avisar: impl FnMut(Event) + 'static,
        al_montar: impl FnOnce(Result<(), String>),
    ) -> Result<(), String> {
        let tray = windows_native::Tray::nuevo(&self.menu, Box::new(avisar));
        match &tray {
            Ok(_) => al_montar(Ok(())),
            Err(motivo) => al_montar(Err(motivo.clone())),
        }
        tray?.run()
    }
}

/// Monta la bandeja y **no** la corre: eso lo hace [`Tray::run`] donde convenga.
///
/// # Errors
///
/// Devuelve [`TrayUnavailable::NoDesktop`] si no hay escritorio.
#[cfg(not(windows))]
pub fn attach(menu: &TrayMenu) -> Result<Tray, TrayUnavailable> {
    let icono = ldtray::Icon::from_rgba(LADO, LADO, pixeles_del_icono()).map_err(|error| {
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

    ldtray::Tray::new(config)
        .map(|tray| Tray { tray })
        .map_err(|error| TrayUnavailable::NoDesktop {
            detalle: error.to_string(),
        })
}

/// La bandeja de Linux y macOS, sobre `ldtray`.
#[cfg(not(windows))]
pub struct Tray {
    tray: ldtray::Tray,
}

#[cfg(not(windows))]
impl Tray {
    /// Corre el bucle de la bandeja, entregando cada evento a `avisar`.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo de la biblioteca si el bucle falla.
    pub fn run(
        self,
        mut avisar: impl FnMut(Event),
        al_montar: impl FnOnce(Result<(), String>),
    ) -> Result<(), String> {
        // En Linux la bandeja ya se creó en `attach`, así que el icono está puesto.
        al_montar(Ok(()));
        self.tray
            .run(|evento| {
                let traducido = match evento {
                    ldtray::Event::LeftClick => Event::LeftClick,
                    ldtray::Event::RightClick => Event::RightClick,
                    ldtray::Event::DoubleClick => Event::DoubleClick,
                    ldtray::Event::Menu(id) => Event::Menu(MenuId(id.0)),
                    // El resto de eventos de `ldtray` no los usamos; no rompen nada.
                    _ => Event::RightClick,
                };
                avisar(traducido);
            })
            .map_err(|error| error.to_string())
    }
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
    fn el_icono_tiene_el_tamano_que_dice_y_no_es_transparente() {
        // Un icono de 1 píxel era válido para la API y no se veía: por eso ahora se
        // comprueba el tamaño **y** que haya píxeles opacos, que es lo que hace que se
        // distinga en la bandeja.
        let pixeles = pixeles_del_icono();
        assert_eq!(pixeles.len(), (LADO * LADO * 4) as usize);
        let opacos = pixeles.chunks(4).filter(|p| p[3] > 0).count();
        assert!(
            opacos > 100,
            "el icono quedó casi transparente: {opacos} píxeles"
        );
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
