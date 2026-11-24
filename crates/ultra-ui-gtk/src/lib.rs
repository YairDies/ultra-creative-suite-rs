//! # ultra-ui-gtk
//!
//! Interfaz de Linux con GTK4.
//!
//! **Estado: pendiente (Fase 6b).**
//!
//! GTK4 es la opción madura en Linux y su accesibilidad va por AT-SPI, que es lo
//! que lee Orca. Se usa GTK4 y no GTK3 por dos motivos: la accesibilidad está
//! integrada en el propio toolkit y el ciclo de vida de GTK3 está terminado.
//!
//! ## Coste que hay que tener presente
//!
//! Todo lo que se construya en la interfaz se construye y se verifica dos veces,
//! y la accesibilidad no se puede comprobar en integración continua en ninguna
//! de las dos plataformas. Es el precio de tener las dos interfaces a la vez, y
//! está asumido en la hoja de ruta.
//!
//! Este crate compila vacío fuera de Linux.
