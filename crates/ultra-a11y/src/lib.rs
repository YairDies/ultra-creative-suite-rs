//! # ultra-a11y
//!
//! Anuncios, detección de lector de pantalla y temas.
//!
//! Esta es la pieza que en la obra original aporta el paquete NuGet
//! `UltraAccessibleKit`, y es imprescindible: sin ella la aplicación no es la
//! misma aplicación. No es un extra de accesibilidad, es el motivo por el que el
//! proyecto existe.
//!
//! ## Qué se reparte, y con quién
//!
//! Aquí vive **el contrato y la política**:
//!
//! * [`Announcer`], el trait que sabe entregar un anuncio;
//! * [`LiveRegion`], que decide *qué* se anuncia y qué no (véase su
//!   documentación: es la diferencia entre una aplicación usable y una que no
//!   para de hablar);
//! * [`screen_reader_running`] y [`high_contrast`], que preguntan al sistema;
//! * [`Theme`], los tres temas compartidos por toda la familia.
//!
//! La **entrega** concreta la hace la interfaz, y no por dejadez: quien posee la
//! ventana posee su árbol de accesibilidad. En Windows el anuncio se hace con la
//! región viva del propio elemento y en Linux con la de AT-SPI, y en los dos
//! casos hace falta el elemento, que solo conoce quien lo creó. Por eso
//! [`Announcer`] es un trait: la interfaz lo implementa, y las pruebas y los
//! entornos sin lector usan [`RecordingAnnouncer`].
//!
//! ## Lo que no se puede comprobar en integración continua
//!
//! La accesibilidad de verdad no se puede verificar sola: el flujo de Windows no
//! puede probar AT-SPI y el de Linux no puede probar UI Automation. Lo que sí se
//! comprueba aquí es la política de anuncios, que es donde están los errores que
//! hacen inservible una aplicación accesible. La entrega se verifica a mano, con
//! NVDA y JAWS en Windows y con Orca en Linux.

mod announce;
mod detect;
mod error;
mod live;

#[cfg(target_os = "linux")]
use platform_linux as platform;
#[cfg(not(any(windows, target_os = "linux")))]
use platform_other as platform;
#[cfg(windows)]
use platform_windows as platform;

#[cfg(target_os = "linux")]
mod platform_linux;
#[cfg(not(any(windows, target_os = "linux")))]
mod platform_other;
#[cfg(windows)]
mod platform_windows;

pub use announce::{Announcement, Announcer, Priority, RecordingAnnouncer};
pub use detect::{Theme, high_contrast, preferred_theme, screen_reader_running};
pub use error::A11yError;
pub use live::LiveRegion;
