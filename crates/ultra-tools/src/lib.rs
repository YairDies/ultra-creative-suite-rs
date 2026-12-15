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
//! transcripción local. **No se toca el `PATH`
//! ni se instala nada en el sistema**: las herramientas van a la carpeta de datos del usuario y
//! se invocan por su ruta absoluta, que es lo que permite instalarlas sin ser administrador.
pub mod audio_largo;
pub mod ffmpeg;
pub mod modelos;
pub mod ubicacion;
pub mod whisper_cpp;
