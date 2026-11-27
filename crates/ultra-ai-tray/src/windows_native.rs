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

use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, SetLastError, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject,
};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenIntegrityLevel};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows_sys::Win32::System::StationsAndDesktops::{
    GetProcessWindowStation, GetThreadDesktop, GetUserObjectInformationW, UOI_NAME,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, OpenProcess, OpenProcessToken,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetShellWindow,
    GetWindowThreadProcessId, HICON, HMENU, ICONINFO, MF_SEPARATOR, MF_STRING, MSG, PostMessageW,
    PostQuitMessage, RegisterClassExW, SetForegroundWindow, TPM_RETURNCMD, TrackPopupMenu,
    TranslateMessage, WM_APP, WM_DESTROY, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSEXW,
    WS_OVERLAPPED,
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
///
/// No guarda el estado: lo tiene la variable de hilo, que es de donde lo coge el
/// procedimiento de ventana. Aquí solo va lo que hace falta para retirar el icono.
pub struct Tray {
    hwnd: HWND,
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
            // Se mira de todas formas, porque un fallo real aquí se notaría después, en la
            // creación de la ventana, y el mensaje culparía al sitio equivocado.
            SetLastError(0);
            if RegisterClassExW(&wc) == 0 {
                let codigo = std::io::Error::last_os_error();
                if codigo.raw_os_error() != Some(1410) {
                    // 1410 es «la clase ya existe»: eso no es un fallo.
                    return Err(describir("RegisterClassExW"));
                }
            }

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
                return Err(describir("CreateWindowExW"));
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

            // Se pone el último error a cero **antes** de la llamada: si la función falla sin
            // fijarlo, leer el anterior da una causa falsa, y eso ya nos costó dos hipótesis
            // equivocadas (la sesión y el escritorio).
            SetLastError(0);
            if Shell_NotifyIconW(NIM_ADD, &datos) == 0 {
                return Err(describir("Shell_NotifyIcon(NIM_ADD)"));
            }

            let _ = ESTADO.set(());
            Ok(Self { hwnd })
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
            // El bucle termina cuando se destruye la ventana, cosa que hace `Drop`.
            while GetMessageW(&mut mensaje, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&mensaje);
                DispatchMessageW(&mensaje);
            }
        }
        Ok(())
    }
}

impl Drop for Tray {
    /// Retira el icono y destruye la ventana.
    ///
    /// Vive en `Drop` y no al final de `run` para que el icono desaparezca **pase lo que
    /// pase**: si el bucle sale por un error, o si el servicio se cierra por cualquier otra
    /// vía, un icono sin dueño se queda en la bandeja hasta que el usuario pasa por encima.
    fn drop(&mut self) {
        unsafe {
            let mut datos: NOTIFYICONDATAW = std::mem::zeroed();
            datos.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            datos.hWnd = self.hwnd;
            datos.uID = ID_ICONO;
            Shell_NotifyIconW(NIM_DELETE, &datos);
            DestroyWindow(self.hwnd);
        }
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

/// El nombre de un error de Win32, para no tener que buscarlo.
fn nombre_del_error(codigo: i32) -> &'static str {
    match codigo {
        0 => "sin error",
        5 => "ERROR_ACCESS_DENIED",
        87 => "ERROR_INVALID_PARAMETER",
        1400 => "ERROR_INVALID_WINDOW_HANDLE",
        1460 => "ERROR_TIMEOUT",
        _ => "otro",
    }
}

/// La sesión en la que corre este proceso.
unsafe fn sesion_actual() -> Option<u32> {
    let mut sesion = 0u32;
    let ok = ProcessIdToSessionId(GetCurrentProcessId(), &mut sesion);
    (ok != 0).then_some(sesion)
}

/// El nivel de integridad del proceso.
///
/// Es el dato que explica el acceso denegado de verdad: **UIPI** no deja que un proceso de
/// integridad baja envíe mensajes a una ventana de integridad media, y el área de
/// notificación es del Explorador, que va a media. Con la sesión y el escritorio correctos,
/// y la ventana creada, sigue fallando por esto.
unsafe fn integridad() -> Option<u32> {
    let mut testigo: HANDLE = std::ptr::null_mut();
    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut testigo) == 0 {
        return None;
    }
    integridad_del_testigo(testigo)
}

/// El nivel de integridad de un testigo de acceso.
unsafe fn integridad_del_testigo(testigo: HANDLE) -> Option<u32> {
    let mut tamano = 0u32;
    GetTokenInformation(
        testigo,
        TokenIntegrityLevel,
        std::ptr::null_mut(),
        0,
        &mut tamano,
    );
    if tamano == 0 {
        return None;
    }
    let mut buffer = vec![0u8; tamano as usize];
    if GetTokenInformation(
        testigo,
        TokenIntegrityLevel,
        buffer.as_mut_ptr().cast(),
        tamano,
        &mut tamano,
    ) == 0
    {
        return None;
    }

    // `TOKEN_MANDATORY_LABEL` es { PSID, atributos }; el nivel es la ÚLTIMA subautoridad
    // del SID. Leer el campo de al lado da un número que lo parece y no lo es, que es el
    // error que cometí la primera vez.
    let sid = *(buffer.as_ptr() as *const *const u8);
    let cuantas = *sid.add(1) as usize;
    Some(((sid.add(8 + (cuantas - 1) * 4)) as *const u32).read_unaligned())
}

/// El nivel de integridad de otro proceso, si se deja leer.
///
/// Sirve para comparar con el nuestro: la integridad **se hereda** del proceso padre, así que
/// un programa lanzado desde una consola restringida nace bajo aunque el escritorio vaya a
/// media. Verlo escrito evita seguir buscando en el sitio equivocado.
unsafe fn integridad_de(pid: u32) -> Option<u32> {
    let proceso = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if proceso.is_null() {
        return None;
    }
    let mut testigo: HANDLE = std::ptr::null_mut();
    if OpenProcessToken(proceso, TOKEN_QUERY, &mut testigo) == 0 {
        return None;
    }
    integridad_del_testigo(testigo)
}

/// El identificador del proceso del Explorador, que es quien pone el área de notificación.
///
/// Se pregunta por la ventana del escritorio —que es suya— y no recorriendo la lista de
/// procesos: es una llamada en vez de un recorrido, y funciona igual desde un proceso de
/// integridad baja, que es justo el caso que hay que diagnosticar.
unsafe fn pid_del_explorador() -> Option<u32> {
    let escritorio = GetShellWindow();
    if escritorio.is_null() {
        return None;
    }
    let mut pid = 0u32;
    if GetWindowThreadProcessId(escritorio, &mut pid) == 0 {
        return None;
    }
    (pid != 0).then_some(pid)
}

/// Explica un fallo con lo que hace falta para entenderlo: la operación, el código exacto de
/// Win32, y las tres cosas que pueden impedir un icono aunque todo lo demás esté bien.
///
/// Se lee el último error aquí, de modo que quien llama tiene que haber llamado justo antes.
unsafe fn describir(operacion: &str) -> String {
    let codigo = std::io::Error::last_os_error();
    let numero = codigo.raw_os_error().unwrap_or(0);
    let sesion = sesion_actual().map_or_else(|| "?".to_string(), |n| n.to_string());
    let nivel = match integridad() {
        Some(0x1000) => "BAJA".to_string(),
        Some(0x2000) => "media".to_string(),
        Some(0x3000) => "alta".to_string(),
        Some(otro) => format!("0x{otro:x}"),
        None => "?".to_string(),
    };

    let mut texto = format!(
        "{operacion} falló: {numero} ({}) en la sesión {sesion}, integridad {nivel}",
        nombre_del_error(numero)
    );

    // La explicación se añade solo cuando encaja con el código, porque una causa inventada
    // es peor que ninguna: ya se perdieron dos hipótesis (la sesión y el escritorio) por
    // suponer en vez de medir.
    if numero == 5 && nivel == "BAJA" {
        // La integridad se hereda: si la consola desde la que se lanzó es baja, el proceso
        // nace bajo. No se puede arreglar desde dentro —sería una escalada de privilegios—,
        // así que lo único útil es decir exactamente cómo arrancarlo bien.
        texto.push_str(
            ". El proceso corre con integridad BAJA y el área de notificación es del
 Explorador, que va a integridad media: UIPI no deja enviarle el mensaje. La integridad se
 hereda del proceso padre, así que no se arregla desde dentro. Ciérralo y arráncalo desde
 el Explorador (doble clic en iniciar-daemon.cmd o en el .exe) o desde Inicio > Ejecutar,
 que nacen a integridad media.",
        );
    }
    texto
}

/// Informe de diagnóstico de la bandeja, para cuando el icono no aparece.
///
/// Dice todo lo que hace falta para saber por qué: la sesión, el nivel de integridad, la
/// estación y el escritorio, y el resultado exacto de añadir el icono. Es lo que distingue
/// «el código está mal» de «este entorno no deja».
#[must_use]
pub fn diagnostico() -> String {
    let mut informe = String::new();
    unsafe {
        informe.push_str(&format!(
            "sesión del proceso: {}\n",
            sesion_actual().map_or_else(|| "?".to_string(), |n| n.to_string())
        ));
        informe.push_str(&format!(
            "nivel de integridad: {}\n",
            match integridad() {
                Some(0x1000) => "BAJA — UIPI impide alcanzar el área de notificación".to_string(),
                Some(0x2000) => "media (normal)".to_string(),
                Some(0x3000) => "alta (elevada)".to_string(),
                Some(otro) => format!("0x{otro:x}"),
                None => "no se pudo leer".to_string(),
            }
        ));

        // La comparación que de verdad explica el acceso denegado: el Explorador pone el
        // área de notificación, y si él va a media y nosotros a baja, UIPI no deja hablarle.
        match pid_del_explorador() {
            Some(pid) => informe.push_str(&format!(
                "Explorador (pid {pid}), integridad: {}\n",
                match integridad_de(pid) {
                    Some(0x1000) => "BAJA".to_string(),
                    Some(0x2000) => "media".to_string(),
                    Some(0x3000) => "alta".to_string(),
                    Some(otro) => format!("0x{otro:x}"),
                    None => "no se dejó leer el testigo".to_string(),
                }
            )),
            None => informe.push_str("no se encontró el proceso del Explorador para comparar\n"),
        }

        // Estación y escritorio: dos procesos pueden estar en la misma sesión y en
        // escritorios distintos, y entonces tampoco se alcanza el área de notificación.
        for (titulo, objeto) in [
            ("estación de ventanas", GetProcessWindowStation()),
            ("escritorio", GetThreadDesktop(GetCurrentThreadId())),
        ] {
            let mut buffer = vec![0u16; 256];
            let mut devuelto = 0u32;
            let nombre = if objeto.is_null() {
                "(nulo)".to_string()
            } else if GetUserObjectInformationW(
                objeto,
                UOI_NAME,
                buffer.as_mut_ptr().cast(),
                (buffer.len() * 2) as u32,
                &mut devuelto,
            ) != 0
            {
                let fin = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
                String::from_utf16_lossy(&buffer[..fin])
            } else {
                "(no se pudo leer)".to_string()
            };
            informe.push_str(&format!("{titulo}: {nombre}\n"));
        }

        informe.push_str(&format!(
            "tamaño de NOTIFYICONDATAW: {}\n",
            std::mem::size_of::<NOTIFYICONDATAW>()
        ));

        // Y el intento de verdad, con su código exacto.
        let menu = TrayMenu {
            settings_label: String::new(),
            quit_label: String::new(),
            tooltip: "diagnóstico".to_string(),
        };
        match Tray::nuevo(&menu, Box::new(|_| {})) {
            Ok(tray) => {
                informe.push_str("añadir el icono: correcto (y se retira ahora)\n");
                drop(tray);
            }
            Err(motivo) => informe.push_str(&format!("añadir el icono: {motivo}\n")),
        }
    }
    informe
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
