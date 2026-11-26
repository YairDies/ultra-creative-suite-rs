//! Configuración del servicio central: programa **aparte** del daemon.
//!
//! Se abre desde la bandeja del servicio o desde el botón de configuración de cualquier
//! aplicación de la suite, y su trabajo es editar el fichero de configuración. Vive en su
//! propio proceso por una razón concreta: el servicio tiene que poder correr en un
//! servidor sin escritorio, y no se lleva bien con un binario que arrastre GTK o WinUI.
//!
//! Estado de hoy, sin adornos: el **modelo** de la ventana está hecho y probado (añadir
//! proveedores, ordenar la cadena de respaldo, elegir idioma y guardar), y la **capa de
//! widgets** es el paso siguiente. Mientras llega, `--modelo` enseña lo que la ventana
//! editará, que sirve para comprobar la configuración sin interfaz y sin escritorio.
use std::process::ExitCode;
use ultra_ai_config::SuiteConfig;
use ultra_ai_settings::{Ajustes, idioma_del_sistema, idiomas_disponibles, textos};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let valor_de = |bandera: &str| -> Option<String> {
        args.iter()
            .position(|a| a == bandera)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    // La misma ruta que usa el daemon, para que las dos hablen del mismo fichero.
    let ruta = valor_de("--config")
        .unwrap_or_else(|| ultra_ai_config::ruta_efectiva().display().to_string());
    let solo_modelo = args.iter().any(|a| a == "--modelo");

    // El idioma se elige antes de leer nada, porque los mensajes de error también se
    // enseñan al usuario y tienen que estar en su idioma.
    let mut idioma = idioma_del_sistema();
    if let Some(pedido) = valor_de("--idioma")
        && let Some(elegido) = ultra_i18n::Language::from_locale(&pedido)
    {
        idioma = elegido;
    }
    let textos = textos(idioma);

    // Sin fichero la ventana se abre igual, en blanco: es la primera vez del usuario, no un
    // error. Solo un fichero que existe y no se entiende es un fallo que hay que contar.
    let ajustes = match std::fs::read_to_string(&ruta) {
        Ok(texto) => match SuiteConfig::from_toml(&texto) {
            Ok(config) => Ajustes::nuevo(config, idioma),
            Err(error) => {
                eprintln!("{}: {error}", textos.text("settings-title"));
                return ExitCode::FAILURE;
            }
        },
        Err(_) => Ajustes::en_blanco(idioma),
    };

    println!("{}", textos.text("settings-title"));
    println!("idioma: {} ({})", idioma.native_name(), idioma.tag());

    if solo_modelo {
        ensenar_modelo(&ajustes, &ruta);
        return ExitCode::SUCCESS;
    }

    // La ventana, con una implementación por plataforma. Es la misma división que usa la
    // ventana de subtítulos: cada sistema con sus controles, y el modelo compartido.
    #[cfg(target_os = "linux")]
    {
        let destino = std::path::PathBuf::from(&ruta);
        return match ultra_ai_settings::gtk_ui::arrancar(ajustes, destino) {
            Ok(()) => ExitCode::SUCCESS,
            Err(motivo) => {
                eprintln!("no se pudo abrir la ventana: {motivo}");
                ExitCode::FAILURE
            }
        };
    }

    #[cfg(windows)]
    {
        let destino = std::path::PathBuf::from(&ruta);
        return match ultra_ai_settings::win_ui::arrancar(ajustes, destino) {
            Ok(()) => ExitCode::SUCCESS,
            Err(motivo) => {
                eprintln!("no se pudo abrir la ventana: {motivo}");
                ExitCode::FAILURE
            }
        };
    }

    // Sin una de las dos interfaces compiladas queda el modo de texto, que sigue
    // sirviendo para comprobar la configuración.
    #[allow(unreachable_code)]
    {
        println!("no hay interfaz para esta plataforma; usa --modelo");
        ExitCode::SUCCESS
    }
}
/// Enseña, en texto, lo que la ventana editaría.
///
/// Sirve para lo que hace falta hoy: comprobar que la configuración se lee, que el idioma
/// es el del sistema y que las cadenas se pueden revisar sin abrir nada.
fn ensenar_modelo(ajustes: &Ajustes, ruta: &str) {
    let config = ajustes.config();
    println!("configuración: {ruta}");
    println!("idiomas disponibles: {}", idiomas_disponibles().len());
    println!("proveedores: {}", config.providers.len());
    for (id, proveedor) in &config.providers {
        println!("  - {id}: {}", proveedor.display_name);
    }
    println!("cadenas: {}", config.chains.len());
    for cadena in &config.chains {
        let pasos: Vec<String> = cadena
            .steps
            .iter()
            .map(|paso| paso.provider.to_string())
            .collect();
        println!("  - {}: {}", cadena.capability.slug(), pasos.join(" -> "));
    }
    println!("aplicaciones: {}", config.apps.len());
    match ajustes.validar() {
        Ok(()) => println!("la configuración se sostiene"),
        Err(error) => println!("la configuración NO se sostiene: {error}"),
    }
}
