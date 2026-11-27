// `allow(unsafe_code)`: esto es la frontera con la API del sistema, y ahí no hay forma de
// evitarlo. Está acotado a este fichero a propósito, en vez de relajar el aviso para todo
// el crate: el resto del código sigue sin una línea de `unsafe`.
//
// Y `unsafe_op_in_unsafe_fn`: las funciones de aquí son ya `unsafe fn` —el
// procedimiento de ventana lo es por contrato de Win32— y envolver cada cuerpo en otro
// `unsafe {}` no añadiría ni una comprobación, solo ruido.
#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Bandeja nativa de Windows.
//!
//! # Por qué no se usa `ldtray` aquí
//!
//! Se probó y falla en este equipo, con el error de la propia biblioteca:
//!
//! ```text
//! la bandeja se cerró: tray backend error: Shell_NotifyIcon(NIM_ADD) failed
//! ```
//!
//! El daemon lo imprimía solo después de dejar de usar `Tray::spawn`, porque `spawn`
//! descarta el error del bucle (`let _ = event_loop(...)`) y el fallo quedaba invisible.
//! Con `run` en un hilo propio se ve, y con eso se supo que el icono nunca llegaba a
//! añadirse: no era que no se viera, es que no existía.
//!
//! Se comprobó que no era el tamaño de la estructura (`NOTIFYICONDATAW` mide 976 bytes, lo
//! que Windows espera) ni el tamaño del icono. Así que aquí se habla con la API del sistema
//! directamente: `windows-sys` trae las estructuras tal cual, sin trasladarlas a mano, y
//! además permite **contar** el fallo en vez de tragárselo.
//!
//! En Linux y macOS se sigue usando `ldtray`, que allí funciona.
use std::cell::RefCell;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::RemoteDesktop::{
    ProcessIdToSessionId, WTSGetActiveConsoleSessionId,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, HICON, HMENU, ICONINFO,
    MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassExW,
    SetForegroundWindow, TPM_RETURNCMD, TrackPopupMenu, TranslateMessage, WM_APP, WM_DESTROY,
    WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSEXW, WS_OVERLAPPED,
};

use crate::{Event, MenuId, TrayMenu, entries};
/// El mensaje con el que el sistema avisa de lo que pasa con el icono.
const AVISO: u32 = WM_APP + 1;

/// El identificador del icono dentro de nuestra ventana.
const ID_ICONO: u32 = 1;

/// La ventana de la bandeja que hay viva, si hay alguna.
///
/// `TrackPopupMenu` necesita que la ventana esté en primer plano, y para eso hay que
/// llamar a `SetForegroundWindow` desde el procedimiento de ventana, que es una función
/// libre y no puede capturar el estado. De ahí el estático: en este proceso hay una sola
/// bandeja.
static VENTANA: AtomicU32 = AtomicU32::new(0);
static ESTADO: OnceLock<()> = OnceLock::new();
/// Lo que la ventana necesita para atender sus mensajes.
struct Estado {
    menu: TrayMenu,
    avisar: RefCell<Box<dyn FnMut(Event)>>,
}
thread_local! {
    /// El estado de la bandeja de **este** hilo, que es el que corre el bucle.
    static ESTADO_DEL_HILO: RefCell<Option<Rc<Estado>>> = const { RefCell::new(None) };
}
/// La bandeja ya montada.
pub struct Tray {
    hwnd: HWND,
    estado: Rc<Estado>,
}
impl Tray {
    /// Crea la ventana oculta y añade el icono.
    ///
    /// # Errors
    ///
    /// Devuelve el error del sistema tal cual, con el paso que falló: es lo que hace falta
    /// para no volver a perseguir un icono que «no aparece».
    pub fn nuevo(menu: &TrayMenu, avisar: Box<dyn FnMut(Event)>) -> Result<Self, String> {
        let estado = Rc::new(Estado {
            menu: menu.clone(),
            avisar: RefCell::new(avisar),
        });

        unsafe {
            let instancia = GetModuleHandleW(std::ptr::null());
            if instancia.is_null() {
                return Err("GetModuleHandleW devolvió nulo".to_string());
            }

            let clase: Vec<u16> = "UltraAiTray\0".encode_utf16().collect();
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(procedimiento);
            wc.hInstance = instancia;
            wc.lpszClassName = clase.as_ptr();
            // Registrar dos veces devuelve error, y no es un problema: la clase ya está.
            RegisterClassExW(&wc);

            let titulo: Vec<u16> = "Ultra IA\0".encode_utf16().collect();
            let hwnd = CreateWindowExW(
                0,
                clase.as_ptr(),
                titulo.as_ptr(),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instancia,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW falló".to_string());
            }

            VENTANA.store(hwnd as usize as u32, Ordering::Relaxed);
            ESTADO_DEL_HILO.with(|celda| {
                *celda.borrow_mut() = Some(Rc::clone(&estado));
            });

            let icono = crear_icono();
            if icono.is_null() {
                return Err("CreateIconIndirect falló al dibujar el icono".to_string());
            }

            let mut datos: NOTIFYICONDATAW = std::mem::zeroed();
            datos.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            datos.hWnd = hwnd;
            datos.uID = ID_ICONO;
            datos.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            datos.uCallbackMessage = AVISO;
            datos.hIcon = icono;
            copiar(&mut datos.szTip, &menu.tooltip);

            if Shell_NotifyIconW(NIM_ADD, &datos) == 0 {
                let codigo = std::io::Error::last_os_error();
                return Err(explicar(codigo));
            }

            let _ = ESTADO.set(());
            Ok(Self { hwnd, estado })
        }
    }

    /// Corre el bucle de mensajes hasta que se cierre la bandeja.
    ///
    /// # Errors
    ///
    /// Devuelve el error del sistema si el bucle falla.
    pub fn run(self) -> Result<(), String> {
        unsafe {
            let mut mensaje: MSG = std::mem::zeroed();
            while GetMessageW(&mut mensaje, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&mensaje);
                DispatchMessageW(&mensaje);
            }

            let mut datos: NOTIFYICONDATAW = std::mem::zeroed();
            datos.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            datos.hWnd = self.hwnd;
            datos.uID = ID_ICONO;
            Shell_NotifyIconW(NIM_DELETE, &datos);
            DestroyWindow(self.hwnd);
            let _ = &self.estado;
        }
        Ok(())
    }
}

/// Dibuja el icono del servicio y lo convierte en un asa de Windows.
///
/// Se hace aquí y no con un fichero .ico porque el icono se dibuja en código. El canal
/// alfa va en los propios píxeles y la máscara va vacía, que es lo correcto desde XP: el
/// alfa es la máscara de verdad.
unsafe fn crear_icono() -> HICON {
    let pixeles = crate::pixeles_del_icono();
    let lado = crate::LADO as i32;

    let mut cabecera: BITMAPINFO = std::mem::zeroed();
    cabecera.bmiHeader.biSize = std::mem::size_of_val(&cabecera.bmiHeader) as u32;
    cabecera.bmiHeader.biWidth = lado;
    // Alto negativo: mapa de arriba abajo, que es el orden en que vienen los píxeles.
    cabecera.bmiHeader.biHeight = -lado;
    cabecera.bmiHeader.biPlanes = 1;
    cabecera.bmiHeader.biBitCount = 32;
    cabecera.bmiHeader.biCompression = 0;

    let mut bits: *mut c_void = std::ptr::null_mut();
    let color = CreateDIBSection(
        std::ptr::null_mut(),
        &cabecera,
        DIB_RGB_COLORS,
        &mut bits,
        std::ptr::null_mut(),
        0,
    );
    if color.is_null() || bits.is_null() {
        return std::ptr::null_mut();
    }

    // RGBA a BGRA, que es el orden que espera el mapa de color.
    let destino = bits as *mut u8;
    let cuenta = (crate::LADO * crate::LADO) as usize;
    for i in 0..cuenta {
        let origen = i * 4;
        *destino.add(origen) = pixeles[origen + 2];
        *destino.add(origen + 1) = pixeles[origen + 1];
        *destino.add(origen + 2) = pixeles[origen];
        *destino.add(origen + 3) = pixeles[origen + 3];
    }

    let mascara = CreateBitmap(lado, lado, 1, 1, std::ptr::null());
    let mut info: ICONINFO = std::mem::zeroed();
    info.fIcon = 1;
    info.hbmMask = mascara;
    info.hbmColor = color;
    let icono = CreateIconIndirect(&info);
    DeleteObject(color as _);
    DeleteObject(mascara as _);
    icono
}

/// La sesión en la que corre este proceso.
unsafe fn sesion_actual() -> Option<u32> {
    let mut sesion = 0u32;
    let ok = ProcessIdToSessionId(GetCurrentProcessId(), &mut sesion);
    (ok != 0).then_some(sesion)
}

/// La sesión del escritorio que el usuario está viendo.
///
/// Es la de la consola, que es donde vive el Explorador con su área de notificación.
unsafe fn sesion_del_escritorio() -> Option<u32> {
    let consola = WTSGetActiveConsoleSessionId();
    // `0xFFFF_FFFF` significa que no hay sesión de consola interactiva.
    (consola != u32::MAX).then_some(consola)
}

/// Explica el fallo de `Shell_NotifyIcon` con lo que de verdad le pasa al usuario.
///
/// El caso que importa es el del proceso que corre **en otra sesión** que el escritorio: el
/// área de notificación pertenece a la sesión de la consola, y Windows no deja que un
/// proceso de otra sesión coloque nada allí. Devuelve acceso denegado, y sin esta
/// explicación parece un fallo del programa.
unsafe fn explicar(codigo: std::io::Error) -> String {
    let propia = sesion_actual().map_or_else(|| "?".to_string(), |n| n.to_string());

    // Se nombra la sesión en la que corremos porque es el dato que hace falta para
    // compararlo con la del Explorador. Compararla aquí no serviría: `WTSGetActiveConsoleSessionId`
    // devuelve la de la consola, y en este equipo el Explorador puede estar en otra
    // desconectada, que es justo el caso que rompe el icono.
    match (sesion_del_escritorio(), codigo.raw_os_error()) {
        // Acceso denegado es, con diferencia, el caso de «otra sesión».
        (_, Some(5)) => format!(
            "Shell_NotifyIcon(NIM_ADD) devolvió acceso denegado. Este proceso corre en la
 sesión {propia}; el área de notificación pertenece a la sesión del escritorio (la del
 Explorador). Si el Explorador está en otra sesión, ningún icono puesto desde aquí existe
 para nadie. Compruébalo con: Get-Process explorer | Select-Object Id,SessionId. Y lanza
 el servicio desde una consola de la sesión del escritorio."
        ),
        _ => format!("Shell_NotifyIcon(NIM_ADD) falló en la sesión {propia}: {codigo}"),
    }
}

/// Copia un texto a un búfer ancho, sin pasarse.
fn copiar(destino: &mut [u16], texto: &str) {
    let mut i = 0;
    for unidad in texto.encode_utf16() {
        if i + 1 >= destino.len() {
            break;
        }
        destino[i] = unidad;
        i += 1;
    }
    destino[i] = 0;
}

/// El procedimiento de ventana: todo lo de la bandeja pasa por aquí.
unsafe extern "system" fn procedimiento(
    hwnd: HWND,
    mensaje: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match mensaje {
        AVISO => {
            let raton = lparam as u32 & 0xffff;
            match raton {
                WM_LBUTTONUP => avisar(hwnd, Event::LeftClick),
                WM_RBUTTONUP => abrir_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, mensaje, wparam, lparam),
    }
}

/// Entrega un evento a quien lo esté escuchando.
unsafe fn avisar(_hwnd: HWND, evento: Event) {
    ESTADO_DEL_HILO.with(|celda| {
        if let Some(estado) = celda.borrow().as_ref()
            && let Ok(mut avisar) = estado.avisar.try_borrow_mut()
        {
            avisar(evento);
        }
    });
}

/// Muestra el menú contextual y entrega la opción elegida.
unsafe fn abrir_menu(hwnd: HWND) {
    let Some(estado) = ESTADO_DEL_HILO.with(|celda| celda.borrow().clone()) else {
        return;
    };

    let menu: HMENU = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    for (indice, (id, texto)) in entries(&estado.menu).into_iter().enumerate() {
        if indice == 1 {
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        }
        let etiqueta: Vec<u16> = texto.encode_utf16().chain(std::iter::once(0)).collect();
        AppendMenuW(menu, MF_STRING, id as usize, etiqueta.as_ptr());
    }

    let mut punto: POINT = std::mem::zeroed();
    GetCursorPos(&mut punto);

    // Sin esto el menú no se cierra al pulsar fuera: es el requisito clásico de
    // `TrackPopupMenu` con un icono de bandeja.
    SetForegroundWindow(hwnd);
    let elegido = TrackPopupMenu(
        menu,
        TPM_RETURNCMD,
        punto.x,
        punto.y,
        0,
        hwnd,
        std::ptr::null(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);

    if elegido != 0 {
        avisar(hwnd, Event::Menu(MenuId(elegido as u32)));
    }
}

/// Un puntero nulo del tipo que pide la API, sin depender del alias.
fn _nulo() -> *mut c_void {
    std::ptr::null_mut()
}
