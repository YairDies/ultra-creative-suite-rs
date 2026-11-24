//! Lo que se puede preguntar al sistema en Windows.
//!
//! Se usa la API clásica de parámetros del sistema, que es la que los propios
//! lectores de pantalla activan al arrancar. Es la vía documentada por Microsoft
//! para esta pregunta exacta.
//!
//! Ventaja añadida: no compila nada de C, así que este crate se puede compilar
//! sin depender de que el entorno de Visual Studio esté bien puesto.

use std::ptr;
use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;

/// Consulta que responde si hay un lector de pantalla en marcha.
const SPI_GETSCREENREADER: u32 = 0x0046;
/// Consulta que devuelve la configuración de alto contraste.
const SPI_GETHIGHCONTRAST: u32 = 0x0042;
/// Marca, dentro de esa configuración, de que el alto contraste está activo.
const HCF_HIGHCONTRASTON: u32 = 0x0000_0001;

/// Lo que espera la consulta de alto contraste.
#[repr(C)]
struct HighContrast {
    /// Tamaño de la propia estructura; hay que rellenarlo antes de llamar.
    size: u32,
    /// Marcas de configuración.
    flags: u32,
    /// Juego de colores por defecto; no se usa.
    default_scheme: *mut u16,
}

/// Si hay un lector de pantalla activo.
///
/// Se permite `unsafe` aquí, y solo aquí: preguntar esto en Windows exige llamar
/// a la API del sistema, y no hay forma de hacerlo sin ello. El resto del
/// proyecto mantiene el aviso activo.
#[allow(unsafe_code)]
pub fn screen_reader_running() -> bool {
    let mut value: i32 = 0;

    // SAFETY: se pasa un puntero a un entero propio, que es lo que esta consulta
    // espera (un BOOL), y la llamada no guarda el puntero en ningún sitio.
    let ok = unsafe {
        SystemParametersInfoW(SPI_GETSCREENREADER, 0, ptr::addr_of_mut!(value).cast(), 0)
    };

    ok != 0 && value != 0
}

/// Si el sistema pide alto contraste.
#[allow(unsafe_code)]
pub fn high_contrast() -> bool {
    let mut info = HighContrast {
        size: size_of::<HighContrast>() as u32,
        flags: 0,
        default_scheme: ptr::null_mut(),
    };

    // SAFETY: el puntero apunta a una estructura propia del tipo y tamaño que
    // esta consulta espera, y su campo de tamaño ya está relleno.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            info.size,
            ptr::addr_of_mut!(info).cast(),
            0,
        )
    };

    ok != 0 && info.flags & HCF_HIGHCONTRASTON != 0
}
