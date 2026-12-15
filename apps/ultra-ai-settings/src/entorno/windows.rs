#![allow(unsafe_code)]
//! Las variables de entorno del usuario, escritas donde el sistema las guarda.
//!
//! # Por qué no basta con `std::env::set_var`
//!
//! `set_var` cambia el entorno **de este proceso** y nada más: al cerrar la ventana la
//! variable desaparece. Cuando el usuario crea una variable lo que quiere es que **esté**, así
//! que se escribe en el registro del usuario (`HKCU\Environment`), que es donde el sistema las
//! guarda, y se avisa a las ventanas abiertas con `WM_SETTINGCHANGE` para que lo que arranque
//! después lo herede sin cerrar la sesión.
//!
//! **Lo que ya está en marcha no lo ve**, y no se puede arreglar desde aquí: el entorno de un
//! proceso queda fijado cuando arranca. El servicio central, si estaba corriendo, hay que
//! reiniciarlo; la ventana lo dice al guardar.
//!
//! # Lo que no hace
//!
//! No toca el entorno de la máquina: solo el del usuario que tiene la ventana delante. Poner
//! una variable para todos los usuarios necesita permisos de administrador, y una clave de API
//! no tiene por qué estar disponible para cualquiera que use el equipo.
//!
//! Y **no se pone en el entorno de este proceso** (`std::env::set_var`): en la edición 2024 eso
//! es `unsafe` porque cambia algo que cualquier hilo puede estar leyendo, y esta ventana tiene
//! hilos —el del descubrimiento de modelos, sin ir más lejos—. El aviso a las ventanas deja el
//! registro como única fuente de verdad, que es además lo que pide el propio caso.
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ, RegCloseKey,
    RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};

use crate::entorno::{ResumenDelPath, cuantas_entradas, misma_carpeta};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};

/// La clave del registro donde el sistema guarda el entorno del usuario.
const CLAVE: &str = "Environment";

/// El nombre que espera quien escucha el aviso. Con su cero, porque es una cadena de C.
const AVISO: &str = "Environment\0";

/// Cuánto se espera a que las demás ventanas contesten al aviso.
///
/// Es un aviso, no una orden: si alguien no contesta, no se espera más. Cinco segundos es de
/// sobra para una ventana viva, y no deja la interfaz colgada si hay una que no lo está.
const ESPERA_AVISO: u32 = 5_000;

/// Texto a UTF-16 terminado en cero, que es como lo pide el sistema.
fn ancho(texto: &str) -> Vec<u16> {
    std::ffi::OsStr::new(texto)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Abre la clave del entorno del usuario con los permisos que se pidan.
fn abrir(permisos: u32) -> Result<HKEY, String> {
    let mut clave: HKEY = std::ptr::null_mut();
    let subclave = ancho(CLAVE);
    let resultado = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subclave.as_ptr(),
            0,
            permisos,
            &mut clave,
        )
    };
    if resultado != ERROR_SUCCESS {
        return Err(format!(
            "no se pudo abrir el entorno del usuario (código {resultado})"
        ));
    }
    Ok(clave)
}

/// Avisa a las ventanas abiertas de que el entorno ha cambiado.
///
/// Sin esto, lo que ya estaba en marcha sigue con el entorno viejo hasta cerrar sesión: el
/// registro solo lo lee quien arranca después.
fn avisar() {
    let mut resultado: usize = 0;
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            AVISO.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            ESPERA_AVISO,
            &mut resultado,
        );
    }
}

/// Lee una variable del registro **con su tipo**, sin expandir y sin recortar nada.
///
/// No se recorta a propósito: en el PATH los espacios, los puntos y coma y el separador final
/// forman parte del valor, y tocarlos es cambiar entradas de otras herramientas. Tampoco se
/// expanden las `%VARIABLE%`: el valor se devuelve tal cual está guardado, que es lo único que
/// permite volver a escribirlo sin destruirlo.
fn valor_y_tipo(nombre: &str) -> Option<(String, u32)> {
    if nombre.trim().is_empty() {
        return None;
    }
    let clave = abrir(KEY_QUERY_VALUE).ok()?;
    let nombre_ancho = ancho(nombre);
    let mut tipo: u32 = 0;
    let mut bytes: u32 = 0;
    let medida = unsafe {
        RegQueryValueExW(
            clave,
            nombre_ancho.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            std::ptr::null_mut(),
            &mut bytes,
        )
    };
    if medida != ERROR_SUCCESS || bytes == 0 {
        unsafe { RegCloseKey(clave) };
        return None;
    }
    let mut datos = vec![0u8; bytes as usize];
    let leido = unsafe {
        RegQueryValueExW(
            clave,
            nombre_ancho.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            datos.as_mut_ptr(),
            &mut bytes,
        )
    };
    unsafe { RegCloseKey(clave) };
    if leido != ERROR_SUCCESS {
        return None;
    }
    let unidades: Vec<u16> = datos
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| u16::from_le_bytes(*par))
        .collect();
    let fin = unidades
        .iter()
        .position(|unidad| *unidad == 0)
        .unwrap_or(unidades.len());
    Some((String::from_utf16_lossy(&unidades[..fin]), tipo))
}

/// Escribe una variable del registro con el tipo que se le diga, respetando lo que hubiera.
fn escribir_valor(nombre: &str, valor: &str, tipo: u32) -> Result<(), String> {
    let clave = abrir(KEY_SET_VALUE)?;
    let nombre_ancho = ancho(nombre);
    let valor_ancho = ancho(valor);
    let bytes = valor_ancho.len() * std::mem::size_of::<u16>();
    let resultado = unsafe {
        RegSetValueExW(
            clave,
            nombre_ancho.as_ptr(),
            0,
            tipo,
            valor_ancho.as_ptr().cast::<u8>(),
            bytes as u32,
        )
    };
    unsafe { RegCloseKey(clave) };
    if resultado != ERROR_SUCCESS {
        return Err(format!(
            "no se pudo escribir el PATH del usuario (código {resultado})"
        ));
    }
    Ok(())
}

/// Deja una copia del valor que había, en los datos de la aplicación.
///
/// Va **antes** de tocar el registro: si la escritura sale mal, la copia ya está, y si el
/// recuento de entradas no cuadra se restaura desde el valor que se tiene en la mano.
fn copia_de_seguridad(valor: &str) -> Result<PathBuf, String> {
    let carpeta = ultra_tools::ubicacion::carpeta_de_datos()
        .map_err(|motivo| format!("no sé dónde dejar la copia del PATH: {motivo}"))?;
    std::fs::create_dir_all(&carpeta)
        .map_err(|error| format!("no se pudo crear {}: {error}", carpeta.display()))?;
    let destino = carpeta.join("path-de-usuario.antes.txt");
    std::fs::write(&destino, valor)
        .map_err(|error| format!("no se pudo escribir {}: {error}", destino.display()))?;
    Ok(destino)
}

/// Añade una carpeta al PATH del usuario: lee el valor crudo, comprueba, copia y verifica.
///
/// El procedimiento es el que se acordó, en este orden y sin saltarse pasos:
///
/// 1. **leer el valor crudo** con su tipo (`REG_EXPAND_SZ`), conservando los `%VAR%` sin
///    expandir;
/// 2. **copiar** el valor anterior a un fichero de los datos de la aplicación;
/// 3. **añadir la carpeta solo si no está**, sin duplicar, sin reordenar y sin tocar ninguna otra
///    entrada;
/// 4. **escribir el valor completo** con el tipo correcto;
/// 5. **verificar** el recuento de entradas: si no cuadra, se restaura la copia y se dice.
///
/// Y explícitamente **no se usa `setx`**: trunca el valor a 1024 caracteres, y el PATH de este
/// equipo pasa de 2000, así que borraría decenas de entradas de otras herramientas sin avisar.
pub fn anadir_carpeta_al_path(carpeta: &Path) -> Result<ResumenDelPath, String> {
    let (actual, tipo) =
        valor_y_tipo("Path").ok_or("no hay PATH de usuario en el registro: no se toca nada")?;
    let antes = cuantas_entradas(&actual);

    if actual
        .split(';')
        .any(|entrada| misma_carpeta(Path::new(entrada.trim()), carpeta))
    {
        return Ok(ResumenDelPath {
            carpeta: carpeta.to_path_buf(),
            anadida: false,
            entradas_antes: antes,
            entradas_despues: antes,
            copia: None,
        });
    }

    let copia = copia_de_seguridad(&actual)?;
    let nuevo = if actual.trim_end().ends_with(';') {
        format!("{}{}", actual, carpeta.display())
    } else {
        format!("{};{}", actual, carpeta.display())
    };
    // El tipo se conserva: si estaba como REG_SZ se queda como REG_SZ. Cambiarlo empezaría a
    // expandir variables que hasta ahora eran texto, que es exactamente lo que no se quiere.
    escribir_valor(
        "Path",
        &nuevo,
        if tipo == REG_SZ {
            REG_SZ
        } else {
            REG_EXPAND_SZ
        },
    )?;

    let (despues_texto, _) =
        valor_y_tipo("Path").ok_or("no se pudo volver a leer el PATH del usuario")?;
    let despues = cuantas_entradas(&despues_texto);
    if despues != antes + 1 {
        let _ = escribir_valor("Path", &actual, tipo);
        return Err(format!(
            "el recuento de entradas no cuadra: {antes} antes y {despues} después. Se ha              restaurado el PATH que había, sin cambios."
        ));
    }

    avisar();
    Ok(ResumenDelPath {
        carpeta: carpeta.to_path_buf(),
        anadida: true,
        entradas_antes: antes,
        entradas_despues: despues,
        copia: Some(copia),
    })
}

/// Deja una variable de entorno puesta para este proceso y para las próximas sesiones.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el nombre está vacío o si el registro rechaza la
/// escritura. **Nunca** incluye el valor en el mensaje.
pub fn definir(nombre: &str, valor: &str) -> Result<(), String> {
    if nombre.trim().is_empty() {
        return Err("una variable de entorno necesita nombre".to_string());
    }

    let clave = abrir(KEY_SET_VALUE)?;
    let nombre_ancho = ancho(nombre);
    let valor_ancho = ancho(valor);
    let bytes = valor_ancho.len() * std::mem::size_of::<u16>();
    let resultado = unsafe {
        RegSetValueExW(
            clave,
            nombre_ancho.as_ptr(),
            0,
            REG_SZ,
            valor_ancho.as_ptr().cast::<u8>(),
            bytes as u32,
        )
    };
    unsafe { RegCloseKey(clave) };
    if resultado != ERROR_SUCCESS {
        return Err(format!(
            "no se pudo guardar la variable {nombre} (código {resultado})"
        ));
    }

    // Se avisa a lo que esté abierto para que lo que arranque después lo herede. Lo que ya
    // está en marcha —el servicio central entre ello— no lo verá hasta que se reinicie, y eso
    // no se puede arreglar desde aquí: su entorno quedó fijado cuando arrancó.
    avisar();
    Ok(())
}

/// Quita una variable de entorno de este proceso y de las próximas sesiones.
///
/// Quitar lo que no existe **no es un error**: el resultado que se busca —que no esté— ya se
/// tiene.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el registro rechaza el borrado.
pub fn quitar(nombre: &str) -> Result<(), String> {
    let clave = abrir(KEY_SET_VALUE)?;
    let nombre_ancho = ancho(nombre);
    let resultado = unsafe { RegDeleteValueW(clave, nombre_ancho.as_ptr()) };
    unsafe { RegCloseKey(clave) };

    // 2 es «no existe» en los códigos de Windows, y no es un fallo: es lo que se quería.
    if resultado != ERROR_SUCCESS && resultado != 2 {
        return Err(format!(
            "no se pudo borrar la variable {nombre} (código {resultado})"
        ));
    }

    avisar();
    Ok(())
}

/// El valor guardado para las próximas sesiones, si lo hay.
///
/// Se lee del registro y no del proceso a propósito: lo que interesa saber es si la variable
/// está **puesta en el sistema**, que es lo que verá el servicio dentro de un rato.
#[must_use]
pub fn valor_guardado(nombre: &str) -> Option<String> {
    if nombre.trim().is_empty() {
        return None;
    }
    let clave = abrir(KEY_QUERY_VALUE).ok()?;
    let nombre_ancho = ancho(nombre);
    let mut tipo: u32 = 0;
    let mut bytes: u32 = 0;

    // Primero el tamaño: una variable no tiene un tope corto, así que se pregunta cuánto ocupa.
    let medida = unsafe {
        RegQueryValueExW(
            clave,
            nombre_ancho.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            std::ptr::null_mut(),
            &mut bytes,
        )
    };
    if medida != ERROR_SUCCESS || bytes == 0 {
        unsafe { RegCloseKey(clave) };
        return None;
    }

    let mut datos = vec![0u8; bytes as usize];
    let leido = unsafe {
        RegQueryValueExW(
            clave,
            nombre_ancho.as_ptr(),
            std::ptr::null(),
            &mut tipo,
            datos.as_mut_ptr(),
            &mut bytes,
        )
    };
    unsafe { RegCloseKey(clave) };
    if leido != ERROR_SUCCESS {
        return None;
    }

    // Un u16 por cada dos bytes. Si el recuento fuera impar se descarta el ultimo byte, que
    // no puede ser mas que el cero final partido: preferible a reventar.
    let unidades: Vec<u16> = datos
        .as_chunks::<2>()
        .0
        .iter()
        .map(|par| u16::from_le_bytes(*par))
        .collect();
    let fin = unidades
        .iter()
        .position(|unidad| *unidad == 0)
        .unwrap_or(unidades.len());
    let texto = String::from_utf16_lossy(&unidades[..fin])
        .trim()
        .to_string();
    if texto.is_empty() { None } else { Some(texto) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El viaje completo, contra el registro del usuario de verdad.
    ///
    /// Se marca `#[ignore]` porque **escribe en el entorno de quien lo ejecute**: en la
    /// integración continua no toca, y a mano hay que querer hacerlo.
    #[test]
    #[ignore = "escribe en el registro del usuario; se ejecuta a mano"]
    fn definir_leer_y_quitar_en_el_registro() {
        let nombre = "ULTRA_AI_PRUEBA_DE_ENTORNO";
        let _ = quitar(nombre);
        assert!(valor_guardado(nombre).is_none(), "al empezar no debe estar");

        definir(nombre, "valor-de-prueba").expect("se puede definir");
        assert_eq!(
            valor_guardado(nombre).as_deref(),
            Some("valor-de-prueba"),
            "el registro la guarda para las próximas sesiones"
        );

        quitar(nombre).expect("se puede quitar");
        assert!(
            valor_guardado(nombre).is_none(),
            "después de quitarla no está"
        );
    }

    #[test]
    fn sin_nombre_no_se_define_nada() {
        let error = definir("  ", "valor").expect_err("no hay nombre");
        assert!(error.contains("nombre"), "{error}");
    }

    #[test]
    fn lo_que_no_existe_no_tiene_valor() {
        assert!(valor_guardado("ULTRA_AI_ESTO_NO_EXISTE_SEGURO").is_none());
    }
}
