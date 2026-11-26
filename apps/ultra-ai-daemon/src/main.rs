//! El servicio central: lee la configuración, abre los canales y monta la bandeja.
//!
//! Este esqueleto hace el **montaje completo y real** y cuenta lo que consiguió. Lo que
//! falta es el bucle que atiende peticiones: es el siguiente paso, y se deja fuera a
//! propósito para no escribir un servidor antes de haber comprobado que las piezas se
//! montan.
//!
//! Dos reglas que sí están tomadas y no se negocian:
//!
//! * **Un fallo de bandeja no impide arrancar.** En un servidor no hay escritorio, y el
//!   servicio tiene que funcionar igual.
//! * **Un fallo de proveedor tampoco.** Una clave que falta se cuenta y se sigue: un
//!   daemon que se niega a arrancar por una credencial deja a las ocho aplicaciones sin
//!   servicio por un problema de una.
use std::process::ExitCode;
use ultra_ai_bus::native::Server;
use ultra_ai_bus::{BusError, channel_plan};
use ultra_ai_config::SuiteConfig;
use ultra_ai_providers::prepare;
use ultra_ai_tray::{TrayMenu, TrayUnavailable, attach};
/// Dónde se busca la configuración si no se dice otra cosa.
const CONFIG_POR_DEFECTO: &str = "ultra-ai.toml";
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ruta = args
        .iter()
        .position(|a| a == "--config")
        .and_then(|i| args.get(i + 1))
        .map_or_else(|| CONFIG_POR_DEFECTO.to_string(), Clone::clone);
    println!("ultra-ai-daemon: configuración en {ruta}");
    let texto = match std::fs::read_to_string(&ruta) {
        Ok(texto) => texto,
        Err(error) => {
            // Un daemon sin configuración no tiene nada que servir, y eso sí es un error
            // de arranque: sin cadenas no hay ninguna capacidad que cubrir.
            eprintln!("no se pudo leer la configuración: {error}");
            return ExitCode::FAILURE;
        }
    };
    let config = match SuiteConfig::from_toml(&texto) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = config.validate() {
        // Esto sí es un error de arranque: una cadena mal puesta serviría peticiones a
        // un proveedor que no puede atenderlas, y el usuario vería fallos sin causa.
        eprintln!("la configuración no se sostiene: {error}");
        return ExitCode::FAILURE;
    }
    println!(
        "configuración válida: {} proveedor(es), {} cadena(s), {} aplicación(es)",
        config.providers.len(),
        config.chains.len(),
        config.apps.len()
    );
    match prepare(&config) {
        Ok(listos) => println!("proveedores preparados: {}", listos.len()),
        Err(error) => {
            // Se cuenta y se sigue: ver la regla de arriba.
            eprintln!("aviso: {error}");
            eprintln!("aviso: el servicio arranca sin ese proveedor");
        }
    }
    let mut abiertos = 0usize;
    // El transporte por defecto es el nativo del sistema (named pipes en Windows,
    // sockets de dominio Unix en Linux), no la memoria compartida: ver el aviso de
    // `ultra-ai-bus`.
    let mut servidores = Vec::new();
    for canal in channel_plan(&config) {
        match Server::bind(&canal) {
            Ok(servidor) => {
                println!("canal abierto: {}", servidor.name());
                servidores.push(servidor);
                abiertos += 1;
            }
            Err(BusError::NotYetAvailable { canal }) => {
                println!("canal pendiente: {canal} (la aplicación aún no ha arrancado)");
            }
            Err(error) => {
                eprintln!("aviso: {error}");
            }
        }
    }
    println!("canales abiertos: {abiertos}");
    let menu = TrayMenu {
        settings_label: "Configuración".to_string(),
        quit_label: "Salir".to_string(),
        tooltip: "Ultra IA".to_string(),
    };
    match attach(&menu) {
        Ok(_tray) => println!("bandeja montada"),
        Err(TrayUnavailable::NoDesktop { detalle }) => {
            // Es el caso del servidor: se apunta y se sigue.
            println!("sin bandeja: {detalle}");
        }
    }
    // `TODO(servicio)` El bucle que atiende peticiones por los canales abiertos:
    // resolver la capacidad, recorrer la cadena con `ultra_ai_router::route` y devolver
    // la respuesta. Hasta que exista, el servicio monta, comprueba y sale.
    println!("montaje terminado; el bucle de peticiones es el paso siguiente");
    ExitCode::SUCCESS
}
