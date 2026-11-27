//! La consola del servicio: sirve para **comprobar antes de arrancar**.
//!
//! Nace de una necesidad concreta: la configuración del enrutado es lo que decide qué
//! proveedor atiende cada capacidad, y equivocarse ahí se nota tarde y lejos (en mitad
//! de una transcripción). Aquí se lee, se valida y se enseña el plan sin tocar la red
//! y sin arrancar nada.
use std::process::ExitCode;
use ultra_ai_bus::channel_plan;
use ultra_ai_config::{Capability, SuiteConfig, TimestampNeed};
use ultra_ai_providers::prepare;
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => check(args.get(1)),
        Some("plan") => plan(args.get(1)),
        Some("autostart") => autostart(args.get(1), args.get(2)),
        Some("ayuda") | Some("--help") | Some("-h") | None => {
            ayuda();
            ExitCode::SUCCESS
        }
        Some(otro) => {
            eprintln!("orden desconocida: {otro}");
            ayuda();
            ExitCode::FAILURE
        }
    }
}
fn ayuda() {
    println!("ultra-ai-ctl <orden> [configuración]");
    println!();
    println!("  check [ruta]   lee la configuración y dice si se sostiene");
    println!("  plan  [ruta]   enseña, capacidad por capacidad, qué proveedores se probarían");
    println!("  autostart estado                dice si el servicio arranca al iniciar sesión");
    println!("  autostart activar [--tarea]     lo registra (--tarea, además, como tarea)");
    println!("  autostart desactivar            lo quita");
    println!("  ayuda          esto mismo");
    println!();
    println!("Sin ruta se usa la del usuario: %APPDATA%`ultra-ai`ultra-ai.toml en Windows.");
}
/// Arranque automático al iniciar sesión.
///
/// Vive aquí y no en el daemon porque hay que poder **comprobarlo y quitarlo** sin arrancar
/// nada. Y el detalle que importa: en Windows se registra en la clave `Run` del usuario,
/// que es la que ejecuta el Explorador —integridad media y tu misma sesión—, que es justo
/// lo que necesita el icono de la bandeja. Una tarea con disparador «al iniciar sesión» pide
/// administrador, porque vale para cualquier usuario.
fn autostart(orden: Option<&String>, extra: Option<&String>) -> ExitCode {
    match orden.map(String::as_str) {
        Some("estado") | None => match ultra_ai_ctl::autostart::estado() {
            Ok(estado) => {
                println!("servicio:  {}", estado.exe);
                println!("orden:     {}", estado.orden);
                println!(
                    "registrado al iniciar sesión: {}",
                    if estado.registrado { "sí" } else { "no" }
                );
                if estado.tarea {
                    println!("además, como tarea programada: sí");
                }
                if !estado.registrado {
                    println!();
                    println!("para activarlo: ultra-ai-ctl autostart activar");
                }
                ExitCode::SUCCESS
            }
            Err(motivo) => {
                eprintln!("no se pudo consultar: {motivo}");
                ExitCode::FAILURE
            }
        },
        Some("activar") => {
            let con_tarea = extra.is_some_and(|valor| valor == "--tarea");
            match ultra_ai_ctl::autostart::activar(con_tarea) {
                Ok(hecho) => {
                    println!("{hecho}");
                    println!();
                    println!("el servicio arrancará solo al iniciar sesión, en tu escritorio.");
                    println!("para comprobarlo: ultra-ai-daemon.exe --bandeja-diagnostico");
                    ExitCode::SUCCESS
                }
                Err(motivo) => {
                    eprintln!("no se pudo activar: {motivo}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("desactivar") => match ultra_ai_ctl::autostart::desactivar() {
            Ok(hecho) => {
                println!("{hecho}");
                ExitCode::SUCCESS
            }
            Err(motivo) => {
                eprintln!("no se pudo desactivar: {motivo}");
                ExitCode::FAILURE
            }
        },
        Some(otra) => {
            eprintln!("orden de autostart desconocida: {otra}");
            eprintln!("usa: estado, activar [--tarea] o desactivar");
            ExitCode::FAILURE
        }
    }
}

/// La ruta que se pidió, o la de por defecto.
fn ruta(pedida: Option<&String>) -> String {
    pedida.cloned().unwrap_or_else(|| {
        // La misma ruta que el daemon y la ventana: si la consola mirara otro fichero,
        // comprobaría algo distinto de lo que se está sirviendo.
        ultra_ai_config::ruta_efectiva().display().to_string()
    })
}
/// Lee y valida. Devuelve `None` ya con el código de salida decidido.
fn cargar(pedida: Option<&String>) -> Option<SuiteConfig> {
    let ruta = ruta(pedida);
    let texto = match std::fs::read_to_string(&ruta) {
        Ok(texto) => texto,
        Err(error) => {
            eprintln!("no se pudo leer {ruta}: {error}");
            return None;
        }
    };
    let config = match SuiteConfig::from_toml(&texto) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return None;
        }
    };

    if let Err(error) = config.validate() {
        eprintln!("la configuración no se sostiene: {error}");
        return None;
    }
    Some(config)
}
fn check(pedida: Option<&String>) -> ExitCode {
    let Some(config) = cargar(pedida) else {
        return ExitCode::FAILURE;
    };

    println!("configuración válida");
    println!("  proveedores: {}", config.providers.len());
    println!("  cadenas:     {}", config.chains.len());
    println!("  aplicaciones: {}", config.apps.len());

    // Las credenciales se comprueban aquí y no al arrancar el servicio: comprobar es
    // justo lo que se viene a hacer a la consola.
    match prepare(&config) {
        Ok(listos) => println!(
            "  credenciales: {}/{} resueltas",
            listos.len(),
            config.providers.len()
        ),
        Err(error) => {
            eprintln!("  credenciales: {error}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
fn plan(pedida: Option<&String>) -> ExitCode {
    let Some(config) = cargar(pedida) else {
        return ExitCode::FAILURE;
    };

    // Las capacidades que interesan: las que tienen cadena, y las más habituales de la
    // suite aunque no la tengan, para que se vea lo que FALTA y no solo lo que hay.
    let mut capacidades: Vec<Capability> = config
        .chains
        .iter()
        .map(|cadena| cadena.capability.clone())
        .collect();
    for habitual in [
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        },
        Capability::TextGeneration,
        Capability::TextToSpeech {
            voice_cloning: false,
        },
    ] {
        if !capacidades.contains(&habitual) {
            capacidades.push(habitual);
        }
    }

    for capacidad in capacidades {
        let nombre = capacidad.slug();
        match config.chain_for(&capacidad) {
            None => println!("{nombre}: SIN CADENA"),
            Some(cadena) => {
                let orden: Vec<&str> = cadena
                    .steps
                    .iter()
                    .map(|paso| paso.provider.as_str())
                    .collect();
                println!("{nombre}: {}", orden.join(" -> "));
            }
        }
    }

    let canales = channel_plan(&config);
    if canales.is_empty() {
        println!("canales: ninguno (no hay aplicaciones en el catálogo)");
    } else {
        println!("canales:");
        for canal in canales {
            println!("  {canal}");
        }
    }
    ExitCode::SUCCESS
}
