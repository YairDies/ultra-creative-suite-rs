//! Plataformas sin backend propio.
//!
//! Queda dicho en vez de disimulado: aquí la aplicación no sabe si hay un lector
//! de pantalla ni si el sistema pide alto contraste. Devolver `false` es
//! honesto; inventarse una respuesta sería peor, porque llevaría a arrancar en
//! el modo equivocado.

/// Nunca se sabe.
pub fn screen_reader_running() -> bool {
    false
}

/// Nunca se sabe.
pub fn high_contrast() -> bool {
    false
}
