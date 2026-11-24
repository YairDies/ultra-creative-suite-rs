//! Copiar texto al portapapeles del sistema.
//!
//! Existe para el botón «Copiar el número de cuenta» de la guía de apoyo. En la interfaz
//! de GTK eso lo hace el propio GTK; en Windows hay que hablar con Win32, y son cuatro
//! llamadas con una regla que conviene no saltarse.
//!
//! ## La regla: el bloque deja de ser tuyo
//!
//! `GlobalAlloc` reserva el bloque, `GlobalLock` lo fija para poder escribir en él y
//! `SetClipboardData` lo entrega al portapapeles. **Si `SetClipboardData` funciona, el
//! bloque pasa a ser del sistema y no se libera**: liberarlo deja el portapapeles
//! apuntando a memoria liberada, que es un fallo que aparece más tarde y lejos. Solo se
//! libera cuando falla, que es cuando sigue siendo nuestro.
//!
//! El bloque tiene que ser **movible** (`GMEM_MOVEABLE`), no de dirección fija: con
//! `GPTR` funciona a veces y termina rompiendo.
//!
//! Y el texto va en **UTF-16 con terminador nulo**, que es lo que dice `CF_UNICODETEXT`.

use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};

/// Texto Unicode con terminador nulo: el formato del portapapeles que entiende cualquier
/// aplicación de Windows.
///
/// Se declara aquí en vez de tomarlo de la crate porque es un valor estable del sistema y
/// así no depende de que el enlace lo exponga.
const CF_UNICODETEXT: u32 = 13;

/// Copia `text` al portapapeles.
///
/// Devuelve si se pudo, porque quien llama tiene que decirlo: copiar sin avisar cuando no
/// se ha copiado nada deja al usuario pegando lo de antes.
#[allow(unsafe_code)]
pub fn copy_to_clipboard(text: &str) -> bool {
    // UTF-16 con terminador: sin el cero final, lo que se pega lleva basura detrás.
    let mut utf16: Vec<u16> = text.encode_utf16().collect();
    utf16.push(0);

    // SAFETY: las cuatro llamadas se emparejan como pide Win32 (`OpenClipboard` abre y
    // `CloseClipboard` cierra, incluso en los caminos de error), el bloque se reserva con
    // el tamaño exacto que se escribe, y el puntero que devuelve `GlobalLock` solo se usa
    // mientras el bloque está fijado. El bloque se entrega al sistema en el único camino
    // en que eso ocurre, y se libera en los demás.
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }

        // Se vacía antes de escribir: si no, lo anterior sigue ahí y el pegado puede
        // traer lo de antes mezclado.
        let _ = EmptyClipboard();

        let bytes = utf16.len() * std::mem::size_of::<u16>();
        let bloque = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if bloque.is_null() {
            let _ = CloseClipboard();
            return false;
        }

        let destino = GlobalLock(bloque);
        if destino.is_null() {
            let _ = CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(utf16.as_ptr(), destino.cast::<u16>(), utf16.len());
        let _ = GlobalUnlock(bloque);

        // A partir de aquí, si funciona, el bloque es del sistema: no se libera.
        if SetClipboardData(CF_UNICODETEXT, bloque).is_null() {
            let _ = CloseClipboard();
            return false;
        }

        let _ = CloseClipboard();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Copiar y leer de vuelta es la única prueba que dice la verdad: prueba el camino
    /// entero, incluido el bloque que pasa a ser del sistema.
    ///
    /// Va `#[ignore]` porque necesita una sesión interactiva: en un agente de integración
    /// sin escritorio, abrir el portapapeles puede fallar sin que el código tenga nada
    /// malo, y una prueba que falla por el entorno enseña a desconfiar de las pruebas. Se
    /// comprueba a mano con `C:\b\probar-about-win.ps1`, que lee el resultado con
    /// `Get-Clipboard` —la API del sistema, no la nuestra—.
    #[test]
    #[ignore = "necesita una sesión interactiva; se comprueba con el guion"]
    fn lo_que_se_copia_se_puede_pegar() {
        let copiado = copy_to_clipboard("265000000618587728");
        assert!(copiado, "no se pudo copiar");

        // Se lee por PowerShell, que usa la API del sistema y no la nuestra: si esto
        // devuelve el número, el portapapeles lo tiene de verdad.
        let salida = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Clipboard"])
            .output()
            .expect("no se pudo leer el portapapeles");

        let texto = String::from_utf8_lossy(&salida.stdout);
        assert!(
            texto.contains("265000000618587728"),
            "el portapapeles no tiene el número: {texto:?}"
        );
    }
}
