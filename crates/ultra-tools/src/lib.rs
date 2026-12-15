//! Las herramientas locales que la suite se descarga sola.
//!
//! # La regla de esta crate
//!
//! **Nada de aquí compila C.** Es la diferencia entre que una aplicación de escritorio se pueda
//! instalar en cualquier equipo y que dependa de que el usuario tenga un compilador y un SDK
//! puestos. El proyecto ya tomó esa decisión una vez —está escrita en
//! `crates/ultra-ai/Cargo.toml`— y aquí se sostiene:
//!
//! * la descarga usa `reqwest` con `native-tls`, el TLS del sistema, y no `rustls`, cuyo
//!   proveedor criptográfico es C;
//! * el ZIP se abre con `zip` **sin sus features por defecto**, porque entre ellas vienen
//!   `bzip2`, `zstd` y `xz`, que son envoltorios de bibliotecas de C;
//! * el `.tar.xz` de Linux se abre con `lzma-rs` y `tar`, los dos en Rust puro.
//!
//! El día que alguien añada aquí una dependencia con C, esta nota explica por qué no.
//!
//! # Qué se descarga
//!
//! FFmpeg, que es lo que hace falta para leer audio y vídeo, y whisper.cpp, que es el motor de
//! transcripción local. La descarga propia deja las herramientas en la carpeta de datos del
//! usuario y las invoca por su ruta absoluta, que es lo que permite instalarlas sin ser
//! administrador.
//!
//! Desde la fase de los instaladores hay además dos caminos que **no** bajan nada:
//!
//! * buscar la herramienta donde ya esté —el PATH del sistema, que es el efectivo, o la carpeta
//!   de la aplicación— y no descargar nada si aparece (ver `programas`);
//! * dejar que el gestor de paquetes del sistema la instale (`instaladores`), que es lo que
//!   mantiene el paquete actualizable y en el PATH.
//!
//! Quien escribe en el PATH del usuario es la ventana de ajustes, no esta crate: aquí solo se
//! prepara y se lanza la orden.
pub mod audio_largo;
pub mod ffmpeg;
pub mod instaladores;
pub mod modelos;
pub mod programas;
pub mod ubicacion;
pub mod whisper_cpp;
