//! Sonda de diagnóstico de la bandeja. Se borra cuando el icono funcione.
//!
//! Imprime el código Win32 exacto de cada paso, **poniendo el último error a cero antes de
//! cada llamada**: si la función falla sin fijarlo, leer el anterior da una causa falsa —
//! que es justo lo que puede estar pasando. También imprime el nivel de integridad y las
//! restricciones de interfaz del job, que es la otra causa que no se ve leyendo el código.
#![allow(unsafe_code, unsafe_op_in_unsafe_fn)]

use std::io::Error;

use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, SetLastError, WPARAM};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenIntegrityLevel};
use windows_sys::Win32::System::JobObjects::{
    IsProcessInJob, JOB_OBJECT_UILIMIT_DESKTOP, JOB_OBJECT_UILIMIT_DISPLAYSETTINGS,
    JOB_OBJECT_UILIMIT_EXITWINDOWS, JOB_OBJECT_UILIMIT_GLOBALATOMS, JOB_OBJECT_UILIMIT_HANDLES,
    JOB_OBJECT_UILIMIT_READCLIPBOARD, JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS,
    JOB_OBJECT_UILIMIT_WRITECLIPBOARD, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JobObjectBasicUIRestrictions, QueryInformationJobObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::RemoteDesktop::{
    ProcessIdToSessionId, WTSGetActiveConsoleSessionId,
};
use windows_sys::Win32::System::StationsAndDesktops::{
    GetProcessWindowStation, GetThreadDesktop, GetUserObjectInformationW, UOI_NAME,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, OpenProcessToken,
};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NOTIFYICON_VERSION_4,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, LoadIconW, RegisterClassExW, WNDCLASSEXW,
    WS_OVERLAPPED,
};

/// El nombre de un objeto de usuario (una estación de ventanas o un escritorio).
unsafe fn nombre_del_objeto(objeto: HANDLE) -> String {
    if objeto.is_null() {
        return "(nulo)".to_string();
    }
    let mut buffer = vec![0u16; 256];
    let mut devuelto = 0u32;
    let ok = GetUserObjectInformationW(
        objeto,
        UOI_NAME,
        buffer.as_mut_ptr().cast(),
        (buffer.len() * 2) as u32,
        &mut devuelto,
    );
    if ok == 0 {
        return format!("(no se pudo leer: {:?})", Error::last_os_error());
    }
    let fin = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..fin])
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

/// El nombre del error de Win32, para no tener que buscarlo.
fn nombre(codigo: i32) -> &'static str {
    match codigo {
        0 => "sin error",
        5 => "ERROR_ACCESS_DENIED",
        87 => "ERROR_INVALID_PARAMETER",
        1400 => "ERROR_INVALID_WINDOW_HANDLE",
        1410 => "ERROR_CLASS_ALREADY_EXISTS",
        1460 => "ERROR_TIMEOUT",
        _ => "otro",
    }
}

/// Ejecuta algo poniendo el último error a cero, y devuelve (resultado, error).
unsafe fn con_error<T>(f: impl FnOnce() -> T) -> (T, i32) {
    SetLastError(0);
    let r = f();
    (r, Error::last_os_error().raw_os_error().unwrap_or(0))
}

fn main() {
    unsafe {
        let mut sesion = 0u32;
        ProcessIdToSessionId(std::process::id(), &mut sesion);
        println!(
            "sesion del proceso: {sesion}   sesion de consola: {}",
            WTSGetActiveConsoleSessionId()
        );

        // Nivel de integridad: alto (elevado) o medio (normal).
        let mut testigo: HANDLE = std::ptr::null_mut();
        let (_, err) =
            con_error(|| OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut testigo));
        if testigo.is_null() {
            println!("OpenProcessToken fallo: {err} ({})", nombre(err));
        } else {
            let mut tamano = 0u32;
            GetTokenInformation(
                testigo,
                TokenIntegrityLevel,
                std::ptr::null_mut(),
                0,
                &mut tamano,
            );
            let mut buffer = vec![0u8; tamano as usize];
            let (ok, err) = con_error(|| {
                GetTokenInformation(
                    testigo,
                    TokenIntegrityLevel,
                    buffer.as_mut_ptr().cast(),
                    tamano,
                    &mut tamano,
                )
            });
            if ok == 0 {
                println!("GetTokenInformation fallo: {err} ({})", nombre(err));
            } else {
                // TOKEN_MANDATORY_LABEL es { PSID Sid; DWORD Attributes }, y el nivel es el
                // ÚLTIMO subautoridad del SID: revisión (1 byte), cuántas (1), autoridad
                // (6) y luego las subautoridades, de 4 en 4. Leer el campo de al lado da un
                // número que parece un nivel y no lo es.
                let sid = *(buffer.as_ptr() as *const *const u8);
                let cuantas = *sid.add(1) as usize;
                let nivel = (sid.add(8 + (cuantas - 1) * 4) as *const u32).read_unaligned();
                let etiqueta = match nivel {
                    0x0000 => "sin etiqueta",
                    0x1000 => "BAJO (el área de notificación no se alcanza: UIPI)",
                    0x2000 => "MEDIO (normal)",
                    0x3000 => "ALTO (elevado)",
                    0x4000 => "SISTEMA",
                    _ => "otro",
                };
                println!("nivel de integridad: 0x{nivel:x} {etiqueta}");
            }
        }

        let mut en_job = 0;
        let (_, err) =
            con_error(|| IsProcessInJob(GetCurrentProcess(), std::ptr::null_mut(), &mut en_job));
        println!("en un job: {en_job} (error {err} {})", nombre(err));
        let mut restricciones: JOBOBJECT_BASIC_UI_RESTRICTIONS = std::mem::zeroed();
        let mut devuelto = 0u32;
        let (ok, err) = con_error(|| {
            QueryInformationJobObject(
                std::ptr::null_mut(),
                JobObjectBasicUIRestrictions,
                (&raw mut restricciones).cast(),
                std::mem::size_of::<JOBOBJECT_BASIC_UI_RESTRICTIONS>() as u32,
                &mut devuelto,
            )
        });
        if ok == 0 {
            println!("QueryInformationJobObject: error {err} ({})", nombre(err));
        } else {
            let r = restricciones.UIRestrictionsClass;
            println!("restricciones de interfaz del job: 0x{r:x}");
            let banderas = [
                (JOB_OBJECT_UILIMIT_HANDLES, "HANDLES"),
                (JOB_OBJECT_UILIMIT_READCLIPBOARD, "READCLIPBOARD"),
                (JOB_OBJECT_UILIMIT_WRITECLIPBOARD, "WRITECLIPBOARD"),
                (JOB_OBJECT_UILIMIT_SYSTEMPARAMETERS, "SYSTEMPARAMETERS"),
                (JOB_OBJECT_UILIMIT_DISPLAYSETTINGS, "DISPLAYSETTINGS"),
                (JOB_OBJECT_UILIMIT_GLOBALATOMS, "GLOBALATOMS"),
                (JOB_OBJECT_UILIMIT_DESKTOP, "DESKTOP"),
                (JOB_OBJECT_UILIMIT_EXITWINDOWS, "EXITWINDOWS"),
            ];
            for (bandera, texto) in banderas {
                if r & bandera != 0 {
                    println!("   ACTIVA: {texto}");
                }
            }
        }

        // Ésta es la causa que la sesión NO revela: dos procesos pueden estar en la misma
        // sesión y en escritorios distintos. El área de notificación pertenece al escritorio
        // del Explorador, y desde otro escritorio no se la alcanza: acceso denegado.
        let estacion = GetProcessWindowStation();
        let escritorio = GetThreadDesktop(GetCurrentThreadId());
        println!("estacion de ventanas: {}", nombre_del_objeto(estacion));
        println!("escritorio del hilo:  {}", nombre_del_objeto(escritorio));

        let inst = GetModuleHandleW(std::ptr::null());
        let clase: Vec<u16> = "SondaBandeja\0".encode_utf16().collect();
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = inst;
        wc.lpszClassName = clase.as_ptr();
        let (atomo, err) = con_error(|| RegisterClassExW(&wc));
        println!(
            "RegisterClassExW: atomo={atomo} error={err} ({})",
            nombre(err)
        );

        let titulo: Vec<u16> = "Sonda\0".encode_utf16().collect();
        let (hwnd, err) = con_error(|| {
            CreateWindowExW(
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
                inst,
                std::ptr::null(),
            )
        });
        println!(
            "CreateWindowExW: hwnd={hwnd:p} error={err} ({})",
            nombre(err)
        );
        if hwnd.is_null() {
            return;
        }

        println!(
            "tamano NOTIFYICONDATAW = {}",
            std::mem::size_of::<NOTIFYICONDATAW>()
        );
        let prestado = LoadIconW(std::ptr::null_mut(), 32512 as *const u16);
        println!("icono del sistema: {prestado:p}");

        let casos: [(&str, u32, isize); 3] = [
            (
                "message+icono+tip (icono del sistema)",
                NIF_MESSAGE | NIF_ICON | NIF_TIP,
                prestado as isize,
            ),
            ("solo message", NIF_MESSAGE, 0),
            ("message+tip, sin icono", NIF_MESSAGE | NIF_TIP, 0),
        ];

        for (i, (texto, flags, icono)) in casos.iter().enumerate() {
            let mut datos: NOTIFYICONDATAW = std::mem::zeroed();
            datos.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            datos.hWnd = hwnd;
            datos.uID = 100 + i as u32;
            datos.uFlags = *flags;
            datos.uCallbackMessage = 0x8001;
            datos.hIcon = *icono as *mut core::ffi::c_void;
            for (j, u) in "Sonda\0".encode_utf16().enumerate() {
                datos.szTip[j] = u;
            }

            let (r, err) = con_error(|| Shell_NotifyIconW(NIM_ADD, &datos));
            println!("NIM_ADD [{texto}] -> {r} error={err} ({})", nombre(err));

            if r != 0 {
                let mut version: NOTIFYICONDATAW = std::mem::zeroed();
                version.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                version.hWnd = hwnd;
                version.uID = datos.uID;
                version.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                let (rv, errv) = con_error(|| Shell_NotifyIconW(NIM_SETVERSION, &version));
                println!("   NIM_SETVERSION -> {rv} error={errv} ({})", nombre(errv));
                Shell_NotifyIconW(NIM_DELETE, &datos);
            }
        }

        DestroyWindow(hwnd);
    }
}
