//! # ultra-a11y
//!
//! Anuncios, nombres accesibles, foco y detección de lector de pantalla.
//!
//! **Estado: pendiente (Fase 5).** Es la pieza que en la obra original aporta el
//! paquete NuGet `UltraAccessibleKit`, y es imprescindible: sin ella la
//! aplicación no es la misma aplicación. No es un extra de accesibilidad, es el
//! motivo por el que el proyecto existe.
//!
//! ## Qué tiene que cubrir
//!
//! * **Anuncios sin mover el foco.** Es el equivalente de
//!   `RaiseNotificationEvent`: el estado, el progreso, los errores y las
//!   confirmaciones se anuncian solos. En Windows se hará con
//!   `UiaRaiseNotificationEvent`; en Linux, con una región viva de AT-SPI.
//! * **Nombres y textos de ayuda** en cada control, incluidos los que no tienen
//!   etiqueta visible.
//! * **Gestión del foco**, con orden de tabulación lógico y foco predecible al
//!   abrir y cerrar diálogos.
//! * **Detección de lector de pantalla**, para poder arrancar directamente en el
//!   modo adecuado.
//! * **Temas** claro, oscuro y alto contraste.
//!
//! ## Lo que no se puede automatizar
//!
//! La accesibilidad no se puede verificar en integración continua: el flujo de
//! Windows no puede probar AT-SPI y el de Linux no puede probar UI Automation.
//! Cada fase de interfaz termina por tanto con una prueba manual: NVDA y JAWS en
//! Windows, Orca en Linux.
