//! El servicio central: lee la configuración, abre los canales y atiende.
//!
//! Dos reglas que no se negocian, y que son la diferencia entre un servicio y un
//! programa de escritorio:
//!
//! * **Un fallo de bandeja no impide arrancar.** En un servidor no hay escritorio, y el
//!   servicio tiene que funcionar igual.
//! * **Un fallo de proveedor tampoco.** Una clave que falta se cuenta y se sigue: un
//!   daemon que se niega a arrancar por una credencial deja a las ocho aplicaciones sin
//!   servicio por un problema de una.
//!
//! Con `--una-vez` monta todo, lo cuenta y sale; sin él, se queda sirviendo.
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use ultra_ai_bus::channel_plan;
use ultra_ai_bus::native::Server;
use ultra_ai_config::SuiteConfig;
use ultra_ai_daemon::{ServiceState, preparar_proveedores, servir};

use ultra_ai_tray::{TrayMenu, TrayUnavailable, attach};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let valor_de = |bandera: &str| -> Option<String> {
        args.iter()
            .position(|a| a == bandera)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let ruta = valor_de("--config").unwrap_or_else(|| {
        // La ruta de usuario y no el directorio actual: el daemon se abre desde la bandeja
        // y desde un servicio, donde ese directorio es cualquiera.
        ultra_ai_config::ruta_efectiva().display().to_string()
    });
    let una_vez = args.iter().any(|a| a == "--una-vez");
    // Diagnóstico de la bandeja: se atiende antes que nada, porque sirve justo cuando el
    // servicio arranca pero el icono no aparece.
    if args.iter().any(|a| a == "--bandeja-diagnostico") {
        println!("{}", ultra_ai_tray::diagnostico());
        return ExitCode::SUCCESS;
    }

    // Elevación: el icono de la bandeja necesita integridad media o más para alcanzar el
    // área de notificación, y este entorno arranca los procesos por debajo. Si no estamos
    // elevados, se relanza el mismo ejecutable pidiendo elevación y este sale en paz: el
    // proceso elevado toma el relevo.
    //
    // **El diagnóstico va antes a propósito**: es lo que se ejecuta para averiguar en qué
    // integridad estamos, y elevarlo lo volvería inútil —diría siempre «alta»—.
    if let Some(codigo) = elevar_si_hace_falta(&args) {
        return codigo;
    }

    // El servicio vive en la bandeja: una ventana de consola abierta detrás no aporta nada y
    // estorba. Se oculta **después** de elevar, porque el proceso elevado es el que acaba
    // sirviendo y es su ventana la que queda a la vista.
    if !args.iter().any(|a| a == "--consola") {
        ocultar_consola();
    }

    println!("ultra-ai-daemon: configuración en {ruta}");
    let Ok(texto) = std::fs::read_to_string(&ruta) else {
        // Sin configuración no hay ninguna capacidad que cubrir, y eso sí es un error de
        // arranque.
        eprintln!("no se pudo leer la configuración: {ruta}");
        return ExitCode::FAILURE;
    };
    let config = match SuiteConfig::from_toml(&texto) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = config.validate() {
        // Esto sí: una cadena mal puesta serviría peticiones a un proveedor que no puede
        // atenderlas, y el usuario vería fallos sin causa.
        eprintln!("la configuración no se sostiene: {error}");
        return ExitCode::FAILURE;
    }
    println!(
        "configuración válida: {} proveedor(es), {} cadena(s), {} aplicación(es)",
        config.providers.len(),
        config.chains.len(),
        config.apps.len()
    );
    match preparar_proveedores(&config) {
        Ok(listos) => println!("proveedores preparados: {listos}"),
        Err(error) => {
            eprintln!("aviso: {error}");
            eprintln!("aviso: el servicio arranca sin ese proveedor");
        }
    }
    // El transporte por defecto es el nativo del sistema (named pipes en Windows,
    // sockets de dominio Unix en Linux).
    let mut servidores = Vec::new();
    for canal in channel_plan(&config) {
        match Server::bind(&canal) {
            Ok(servidor) => {
                println!("canal abierto: {}", servidor.name());
                servidores.push(servidor);
            }
            Err(error) => eprintln!("aviso: {error}"),
        }
    }
    println!("canales abiertos: {}", servidores.len());
    // El repartidor de verdad: manda cada escalón a quien le toca —HTTP al remoto, un
    // proceso al motor local— y el daemon no necesita saber cuál es cuál.
    let repartidor = ultra_ai_providers::repartidor::Repartidor::con_sistema(&config);
    if repartidor.motor_local_disponible() {
        println!("motor local: encontrado");
    } else {
        // Se dice al arrancar y no se falla: un servicio sin motor local sigue pudiendo
        // atender con los remotos, y avisar aquí ahorra una llamada que falle después.
        println!("motor local: no encontrado (solo se atenderá con proveedores remotos)");
    }
    let ajustes = Arc::new(abrir_ajustes);
    // La ruta va al estado porque `/v1/reload` la necesita para releer el fichero: sin ella
    // la recarga no sabría qué volver a leer.
    let state = Arc::new(ServiceState::new(
        config,
        ajustes,
        Arc::new(repartidor),
        std::path::PathBuf::from(&ruta),
    ));
    println!("revisión de la configuración: {}", state.revision());
    let menu = TrayMenu {
        settings_label: "Configuración".to_string(),
        quit_label: "Salir".to_string(),
        tooltip: "Ultra IA".to_string(),
    };
    // La bandeja se monta con su manejador de eventos, en **su propio hilo** y con `run`
    // en vez de `spawn`. La diferencia no es de estilo: `spawn` descarta el error del
    // bucle (`let _ = event_loop(...)` dentro de la biblioteca), así que si el icono no
    // se puede añadir a la bandeja nadie se entera. Con `run` en un hilo propio, el fallo
    // se cuenta y deja de ser invisible.
    //
    // Tampoco es adorno consumir los eventos: sin eso el icono aparece y no hace nada al
    // pulsarlo, que es peor que no tener bandeja.
    let bandeja = match attach(&menu) {
        Ok(bandeja) => {
            let hilo = thread::spawn(move || {
                let resultado = bandeja.run(
                    |evento| match evento {
                        ultra_ai_tray::Event::Menu(id) => atender_bandeja(id.0),
                        // Pulsar el icono abre la configuración, que es lo que espera
                        // cualquiera.
                        ultra_ai_tray::Event::LeftClick | ultra_ai_tray::Event::DoubleClick => {
                            atender_bandeja(ultra_ai_tray::opciones::AJUSTES);
                        }
                        _ => {}
                    },
                    // Solo se dice «montada» cuando el icono está de verdad en la bandeja.
                    |al_montar| match al_montar {
                        Ok(()) => println!("bandeja montada"),
                        Err(motivo) => eprintln!("sin bandeja: {motivo}"),
                    },
                );
                if let Err(error) = resultado {
                    eprintln!("la bandeja se cerró: {error}");
                }
            });
            Some(hilo)
        }
        Err(TrayUnavailable::NoDesktop { detalle }) => {
            // Es el caso del servidor: se apunta y se sigue.
            println!("sin bandeja: {detalle}");
            None
        }
    };
    // El mango se guarda para que la bandeja siga viva mientras el servicio sirve: al
    // soltarlo, se retira el icono.
    let _bandeja = bandeja;
    if una_vez {
        println!("montaje terminado (--una-vez: no se queda sirviendo)");
        return ExitCode::SUCCESS;
    }
    if servidores.is_empty() {
        eprintln!("no hay ningún canal que atender: revisa el catálogo de aplicaciones");
        return ExitCode::FAILURE;
    }
    // Un hilo por canal, y el principal espera: así una aplicación que habla mucho no
    // deja sin servicio a las demás.
    let mut hilos = Vec::new();
    for servidor in servidores {
        let state = Arc::clone(&state);
        let nombre = servidor.name().to_string();
        hilos.push(thread::spawn(move || {
            if let Err(error) = servir(servidor, state) {
                eprintln!("el canal {nombre} se cerró: {error}");
            }
        }));
    }
    println!("sirviendo; pulsa Ctrl+C para parar");
    for hilo in hilos {
        let _ = hilo.join();
    }
    ExitCode::SUCCESS
}

/// Esconde la ventana de consola de este proceso.
///
/// # Por qué una bandera y no siempre
///
/// `GetConsoleWindow` devuelve la consola **que este proceso tiene**, y si el servicio se
/// lanzó desde una terminal, esa consola es la del usuario: ocultarla le escondería su propia
/// ventana, que no es lo que pidió nadie. El caso normal —el servicio arrancado por una
/// aplicación, y luego relanzado elevado— tiene consola propia, y esconderla es justo lo que
/// hace falta. Quien quiera ver la salida pasa `--consola`.
#[cfg(windows)]
fn ocultar_consola() {
    #[allow(unsafe_code)]
    unsafe {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetConsoleWindow() -> *mut core::ffi::c_void;
        }
        #[link(name = "user32")]
        unsafe extern "system" {
            fn ShowWindow(ventana: *mut core::ffi::c_void, orden: i32) -> i32;
        }

        let ventana = GetConsoleWindow();
        if !ventana.is_null() {
            // 0 es SW_HIDE.
            ShowWindow(ventana, 0);
        }
    }
}

/// En el resto de plataformas no hay ventana que esconder.
#[cfg(not(windows))]
fn ocultar_consola() {}

/// Se eleva si hace falta, y devuelve el código con el que debe salir este proceso.
///
/// `None` significa «sigue tú»: ya estamos elevados.
///
/// En Windows se pide con el verbo `runas` (la biblioteca lo hace por dentro con
/// `ShellExecuteExW`), que muestra el aviso de UAC **una sola vez**. Si el usuario dice que
/// no, se cuenta y se sale: reintentar en bucle sería peor que quedarse sin icono.
#[cfg(windows)]
fn elevar_si_hace_falta(args: &[String]) -> Option<ExitCode> {
    // Si ya venimos del relanzamiento, se sigue adelante aunque no estemos elevados. Es la
    // guarda que impide el bucle: si el sistema acepta la petición pero el hijo tampoco
    // queda elevado, sin esta marca cada copia relanzaría otra y ninguna llegaría a
    // arrancar. Se vio de verdad: el padre salía con 0 y no quedaba ningún servicio.
    if args.iter().any(|a| a == "--elevado") {
        return None;
    }

    // Frontera con la API del sistema, acotada a esta función.
    #[allow(unsafe_code)]
    unsafe {
        if esta_elevado() {
            return None;
        }

        let exe = std::env::current_exe().ok()?.display().to_string();
        match relanzar_elevado(&exe, &parametros_para_relanzar(args)) {
            // El proceso elevado ya está en marcha: este se retira sin ruido.
            Ok(()) => Some(ExitCode::SUCCESS),
            Err(motivo) => {
                eprintln!("{motivo}");
                Some(ExitCode::FAILURE)
            }
        }
    }
}

/// Si este proceso corre con permisos de administrador.
///
/// Se pregunta por el **token del proceso** (`TokenElevation`) y no por la pertenencia a un
/// grupo: un administrador con el aviso de UAC sin aceptar sigue siendo administrador y aun
/// así no puede tocar el área de notificación. La pregunta útil es si el token está elevado
/// *ahora*.
#[cfg(windows)]
#[allow(unsafe_code)]
unsafe fn esta_elevado() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut testigo: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut testigo) == 0 {
            return false;
        }

        let mut elevacion: TOKEN_ELEVATION = std::mem::zeroed();
        let mut devuelto = 0u32;
        let tamano = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
        let ok = GetTokenInformation(
            testigo,
            TokenElevation,
            (&raw mut elevacion).cast(),
            tamano,
            &mut devuelto,
        );
        CloseHandle(testigo);
        ok != 0 && elevacion.TokenIsElevated != 0
    }
}

/// Los argumentos con los que hay que relanzar, ya en una sola línea de órdenes.
///
/// Llevan **todo lo que traía este proceso** más el marcador de que ya se intentó. No solo el
/// marcador: al principio se relanzaba con `--elevado` y nada más, y eso hacía desaparecer
/// `--config`. El proceso elevado se quedaba con la configuración de por defecto y el usuario
/// veía un servicio con otras cadenas distintas de las que había pedido, sin ningún aviso. Con
/// `--una-vez` pasaba lo mismo, y el servicio se quedaba corriendo para siempre.
#[cfg(windows)]
#[must_use]
fn parametros_para_relanzar(args: &[String]) -> String {
    let mut piezas: Vec<String> = args.iter().map(|arg| citar_argumento(arg)).collect();
    // El marcador va al final: es lo que impide el bucle de relanzamientos.
    piezas.push("--elevado".to_string());
    piezas.join(" ")
}

/// Cita un argumento para que `CommandLineToArgvW` lo devuelva igual.
///
/// No basta con rodear de comillas: una ruta como `C:\carpeta\` acabaría con la comilla de
/// cierre escapada por la barra final, y el argumento se comería el siguiente. La regla de
/// Windows es que las barras **antes de una comilla** se doblan, y las de antes del cierre
/// también.
#[cfg(windows)]
fn citar_argumento(arg: &str) -> String {
    // Lo que no tiene espacios ni comillas va tal cual: entrecomillarlo de más también
    // cambia lo que recibe el programa en algunos casos.
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_string();
    }

    let mut salida = String::with_capacity(arg.len() + 2);
    salida.push('"');
    let mut barras = 0usize;
    for caracter in arg.chars() {
        match caracter {
            '\\' => barras += 1,
            '"' => {
                // 2n barras más una comilla literal: n barras y la comilla de escape.
                for _ in 0..barras * 2 + 1 {
                    salida.push('\\');
                }
                salida.push('"');
                barras = 0;
            }
            otro => {
                for _ in 0..barras {
                    salida.push('\\');
                }
                barras = 0;
                salida.push(otro);
            }
        }
    }
    // Las barras del final se doblan, o la comilla que cierra se escaparía.
    for _ in 0..barras * 2 {
        salida.push('\\');
    }
    salida.push('"');
    salida
}

/// Relanza este ejecutable pidiendo elevación.
///
/// `runas` es el verbo que muestra el aviso de UAC. `SEE_MASK_NOCLOSEPROCESS` hace que se
/// devuelva el proceso creado, que se cierra aquí mismo: no se espera a que el servicio
/// termine, y soltar el asa evita dejar una referencia viva mientras corre.
#[cfg(windows)]
#[allow(unsafe_code)]
unsafe fn relanzar_elevado(exe: &str, argumentos: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    // Las cadenas de la API son UTF-16 terminadas en cero.
    let verbo: Vec<u16> = "runas\0".encode_utf16().collect();
    let fichero: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
    let parametros: Vec<u16> = argumentos
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verbo.as_ptr();
    info.lpFile = fichero.as_ptr();
    info.lpParameters = parametros.as_ptr();
    info.nShow = SW_SHOWNORMAL;

    if unsafe { ShellExecuteExW(&raw mut info) } == 0 {
        let codigo = std::io::Error::last_os_error();
        // El 5 es «el usuario dijo que no» en este contexto, y merece su propia frase.
        return Err(if codigo.raw_os_error() == Some(5) {
            "sin elevación: se canceló el aviso de Windows; el servicio no arranca".to_string()
        } else {
            format!("no se pudo pedir elevación: {codigo}")
        });
    }

    if !info.hProcess.is_null() {
        unsafe { CloseHandle(info.hProcess) };
    }
    Ok(())
}

/// En el resto de plataformas no se eleva.
///
/// En Linux la bandeja del usuario no necesita root —la pone el propio escritorio—, y pedirlo
/// sería empeorar la seguridad para nada. Si algún día hace falta un privilegio concreto, el
/// camino es polkit, que pide solo ese permiso y no la cuenta entera.
#[cfg(not(windows))]
fn elevar_si_hace_falta(_args: &[String]) -> Option<ExitCode> {
    None
}

/// Atiende una opción del menú de la bandeja.
///
/// Qué hacer con cada identificador lo decide `ultra-ai-tray` (`TrayAction::from_id`),
/// que es donde está probado: un identificador que no conocemos no hace nada, en vez de
/// que el servicio adivine.
fn atender_bandeja(id: u32) {
    match ultra_ai_tray::TrayAction::from_id(id) {
        Some(ultra_ai_tray::TrayAction::OpenSettings) => match abrir_ajustes() {
            Ok(donde) => println!("configuración abierta: {donde}"),
            Err(motivo) => eprintln!("no se pudo abrir la configuración: {motivo}"),
        },
        Some(ultra_ai_tray::TrayAction::Quit) => {
            println!("cerrando por petición de la bandeja");
            std::process::exit(0);
        }
        None => {}
    }
}

/// Abre la interfaz de ajustes en un proceso aparte.
///
/// El servicio **no** lleva interfaz: la interfaz es otro programa, y por eso esto se
/// limita a lanzarlo. Que no esté instalado no es un fallo del servicio, y se dice tal
/// cual.
fn abrir_ajustes() -> Result<String, String> {
    let exe = if cfg!(windows) {
        "ultra-ai-settings.exe"
    } else {
        "ultra-ai-settings"
    };
    // Se busca junto al propio daemon antes que en el PATH: en una instalación portátil
    // no hay PATH que valga.
    let candidato = std::env::current_exe()
        .ok()
        .and_then(|ruta| ruta.parent().map(|dir| dir.join(exe)))
        .filter(|ruta| ruta.exists());

    let programa = match candidato {
        Some(ruta) => ruta,
        None => std::path::PathBuf::from(exe),
    };

    std::process::Command::new(&programa)
        .spawn()
        .map(|_| programa.display().to_string())
        .map_err(|error| format!("{}: {error}", programa.display()))
}

#[cfg(all(test, windows))]
mod pruebas {
    use super::*;

    fn args(piezas: &[&str]) -> Vec<String> {
        piezas.iter().map(|pieza| (*pieza).to_string()).collect()
    }

    #[test]
    fn sin_argumentos_solo_viaja_el_marcador() {
        assert_eq!(parametros_para_relanzar(&[]), "--elevado");
    }

    #[test]
    fn la_configuracion_pedida_sobrevive_al_relanzamiento() {
        // El fallo que esto evita, medido: al relanzar se mandaba solo `--elevado`, así que el
        // proceso elevado se quedaba con la configuración de por defecto. El usuario veía un
        // servicio con cadenas distintas de las que había pedido y ningún aviso lo decía.
        let pedidos = args(&["--config", "C:\\otra\\ultra-ai.toml"]);
        assert_eq!(
            parametros_para_relanzar(&pedidos),
            "--config C:\\otra\\ultra-ai.toml --elevado"
        );
    }

    #[test]
    fn una_ruta_con_espacios_va_entre_comillas() {
        let pedidos = args(&["--config", "C:\\Archivos de programa\\a.toml"]);
        assert_eq!(
            parametros_para_relanzar(&pedidos),
            "--config \"C:\\Archivos de programa\\a.toml\" --elevado"
        );
    }

    #[test]
    fn una_ruta_con_espacios_y_barra_final_no_se_come_la_comilla() {
        // Es el caso que rompe la citación ingenua, y hacen falta las dos cosas a la vez: la
        // ruta entrecomillada por los espacios, y la barra final pegada a la comilla de cierre.
        // Sin doblar esa barra, se escapa la comilla, el argumento se traga el siguiente y el
        // servicio arranca con otra orden.
        assert_eq!(
            citar_argumento(r"C:\Archivos de programa\carpeta\"),
            r#""C:\Archivos de programa\carpeta\\""#
        );
    }

    #[test]
    fn una_ruta_sin_espacios_no_se_entrecomilla_aunque_acabe_en_barra() {
        // Sin espacios ni comillas no hace falta citar, y la barra final es literal.
        assert_eq!(citar_argumento(r"C:\carpeta\"), r"C:\carpeta\");
    }

    #[test]
    fn una_comilla_dentro_del_argumento_se_escapa() {
        assert_eq!(citar_argumento("di \"hola\""), "\"di \\\"hola\\\"\"");
    }

    #[test]
    fn lo_que_no_necesita_comillas_va_tal_cual() {
        // Entrecomillar de más también cambia lo que recibe el programa en algunos casos.
        assert_eq!(citar_argumento("--consola"), "--consola");
        assert_eq!(citar_argumento("C:\\simple.toml"), "C:\\simple.toml");
    }

    #[test]
    fn una_bandera_de_una_sola_vez_sobrevive() {
        // Con `--una-vez` el servicio atiende y se va. Si se perdiera al elevar, se quedaría
        // corriendo para siempre, que es justo lo que esa bandera evita.
        let pedidos = args(&["--una-vez", "--consola"]);
        assert_eq!(
            parametros_para_relanzar(&pedidos),
            "--una-vez --consola --elevado"
        );
    }
}
