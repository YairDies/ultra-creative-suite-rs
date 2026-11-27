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
use ultra_ai_providers::SinAdaptador;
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
    // `--oculto`: esconde la ventana de consola. Lo usa el arranque automático, porque un
    // programa de consola lanzado al iniciar sesión abriría una ventana en mitad del
    // escritorio. Se esconde antes que nada para que no llegue a verse.
    if args.iter().any(|a| a == "--oculto") {
        ocultar_consola();
    }

    // Diagnóstico de la bandeja: se atiende antes que nada, porque sirve justo cuando el
    // servicio arranca pero el icono no aparece.
    if args.iter().any(|a| a == "--bandeja-diagnostico") {
        println!("{}", ultra_ai_tray::diagnostico());
        return ExitCode::SUCCESS;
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
    // Sin adaptador de proveedor conectado todavía: pedir una inferencia devolverá un
    // error limpio con los intentos que se hicieron, que es la verdad.
    let ajustes = Arc::new(abrir_ajustes);
    let state = Arc::new(ServiceState::new(config, ajustes, Arc::new(SinAdaptador)));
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
/// En Windows un programa de consola lanzado al iniciar sesión abre una ventana, y eso no
/// es lo que espera nadie de un servicio en segundo plano. Ocultarla desde dentro evita el
/// lanzador intermedio, que era otra pieza que podía fallar.
#[cfg(windows)]
fn ocultar_consola() {
    // Frontera con la API del sistema, y acotada a esta función.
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
