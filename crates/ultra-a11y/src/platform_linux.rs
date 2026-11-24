//! Lo que se puede preguntar al sistema en Linux.
//!
//! Se pregunta al bus de accesibilidad por su propiedad de estado, que es lo que
//! el escritorio pone en marcha cuando hay un lector activo.
//!
//! **Lo que no se hace, y por qué**: existe la tentación de mirar si el átomo
//! X11 `AT_SPI_BUS` está en la ventana raíz, que es más corto. No sirve: ese
//! átomo lo crea el lanzador de AT-SPI al iniciar la sesión en cualquier
//! escritorio X11, haya lector o no, así que da falsos positivos y arrancaría la
//! aplicación en modo lector de pantalla para todo el mundo.

use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::Value;

/// El servicio que sabe dónde está el bus de accesibilidad.
const A11Y_BUS: &str = "org.a11y.Bus";
/// Su ruta de objeto.
const A11Y_PATH: &str = "/org/a11y/bus";
/// La interfaz donde vive el estado.
const STATUS_INTERFACE: &str = "org.a11y.Status";

/// Si hay un lector de pantalla activo.
pub fn screen_reader_running() -> bool {
    // El escritorio expone las dos: la primera dice específicamente si hay un
    // lector, y la segunda si la accesibilidad está habilitada en general.
    read_status("ScreenReaderEnabled")
        .or_else(|| read_status("IsEnabled"))
        .unwrap_or(false)
}

/// El alto contraste depende del juego de herramientas de la interfaz, que es
/// quien lo sabe; hasta que exista la ventana no se puede responder.
pub fn high_contrast() -> bool {
    false
}

/// Lee una propiedad booleana del estado de accesibilidad.
fn read_status(property: &str) -> Option<bool> {
    let bus = accessibility_bus()?;

    let reply = bus
        .call_method(
            Some(A11Y_BUS),
            A11Y_PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(STATUS_INTERFACE, property),
        )
        .ok()?;

    match reply.body().deserialize::<Value>() {
        Ok(Value::Bool(value)) => Some(value),
        _ => None,
    }
}

/// Se conecta al bus de accesibilidad.
///
/// No es el bus de sesión: primero hay que preguntarle al de sesión dónde está
/// el otro, que se levanta aparte.
fn accessibility_bus() -> Option<Connection> {
    let session = Connection::session().ok()?;

    let reply = session
        .call_method(Some(A11Y_BUS), A11Y_PATH, Some(A11Y_BUS), "GetAddress", &())
        .ok()?;

    let address: String = reply.body().deserialize().ok()?;

    Builder::address(address.as_str()).ok()?.build().ok()
}
