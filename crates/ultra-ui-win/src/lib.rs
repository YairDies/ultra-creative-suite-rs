//! # ultra-ui-win
//!
//! Interfaz de Windows sobre controles nativos WinUI 3.
//!
//! **Estado: pendiente (Fase 6a).**
//!
//! ## Por qué `windows-reactor` y no otra cosa
//!
//! El requisito del proyecto no es «tener una ventana», es que **NVDA y JAWS
//! lean los controles sin plugins ni rodeos**. Eso descarta las bibliotecas que
//! dibujan su propia interfaz en un lienzo: `egui`, `iced` y `slint` quedan
//! fuera, y Slint además no implementa accesibilidad.
//!
//! Quedan dos caminos válidos, los dos sobre controles reales:
//!
//! * **`windows-reactor`**, elegido: interfaz declarativa sobre WinUI 3, con
//!   descripciones, regiones vivas y notificaciones de UI Automation ya
//!   incorporadas. Mucho menos código que escribir a mano.
//!   Aviso: es una versión preliminar, su API pública puede cambiar.
//! * `windows-rs` en crudo sobre controles Win32: APIs estables y control
//!   total, a cambio de bastante más código y `unsafe`.
//!
//! `native-windows-gui` se descartó: ya no tiene mantenimiento (última versión
//! de 2022) y depende de bibliotecas de 2020.
//!
//! Este crate compila vacío fuera de Windows, para que el mismo `cargo build`
//! valga en las dos plataformas.
