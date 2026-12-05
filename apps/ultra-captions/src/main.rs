//! Arnés de línea de órdenes de Ultra Captions.
//!
//! Mientras la interfaz todavía no existe (Fases 6a y 6b), este binario sirve
//! para tres cosas:
//!
//! * verificar el comportamiento del núcleo y de la internacionalización;
//! * comparar la salida con la de la aplicación original, fichero en mano;
//! * comprobar que la aplicación arranca y elige idioma en Windows y en Linux.
//!
//! No es la aplicación: es el andamio sobre el que se montará la interfaz.

// El servicio central de IA: la aplicación le pregunta qué proveedor la atiende, en vez
// de tener proveedores y claves propias.
mod servicio;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use ultra_core as core;
use ultra_i18n::{Arg, Language, Translator, resolve_language};

const USAGE: &str = "\
Ultra Captions RS

Uso:
  ultra-captions [--lang <código>] srt roundtrip <entrada.srt> <salida.srt>
  ultra-captions [--lang <código>] probe <archivo de medios>
  ultra-captions [--lang <código>] servicio
  ultra-captions [--lang <código>] ajustes
  ultra-captions [--lang <código>] a11y
  ultra-captions [--lang <código>] lang list
  ultra-captions [--lang <código>] lang show <código>
  ultra-captions [--lang <código>] --open <archivo de medios>   (abre la ventana)

Opciones:
  --lang <código>   Fuerza el idioma: en, sr o es.
  --open <archivo>  Abre la ventana con ese medio ya cargado.
";

fn main() -> ExitCode {
    let (open_path, rest) = match split_open(std::env::args().skip(1).collect()) {
        Ok(parts) => parts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    let (language_code, rest) = match split_language(rest) {
        Ok(parts) => parts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    // Un fichero suelto —`ultra-captions video.mp4`— es lo que llega cuando se abre
    // desde el menú o el gestor de archivos, así que se acepta igual que `--open`.
    // Solo si existe y no es el nombre de una orden: así, una errata sigue siendo
    // una errata y no un fichero que no está.
    let (open_path, rest) = match split_bare_file(rest, open_path) {
        Ok(parts) => parts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    // Se aceptan las dos formas: la etiqueta del registro y el código corto de antes.
    let explicit = match language_code
        .as_deref()
        .map(|code| Language::from_code(code).or_else(|| Language::from_locale(code)))
    {
        Some(Some(language)) => Some(language),
        Some(None) => {
            eprintln!(
                "Idioma desconocido: {language_code:?}. Usa una etiqueta que tenga traducción, como es, sr-Latn o de."
            );
            return ExitCode::from(2);
        }
        None => None,
    };

    let translator = Translator::new(resolve_language(explicit));

    match rest.split_first() {
        Some((command, args)) if command == "srt" => run_srt(&translator, args),
        Some((command, args)) if command == "probe" => run_probe(&translator, args),
        Some((command, _)) if command == "servicio" => run_servicio(),
        Some((command, _)) if command == "ajustes" => run_ajustes(),
        Some((command, _)) if command == "a11y" => run_a11y(),
        Some((command, args)) if command == "lang" => run_lang(args),
        Some((command, _)) if matches!(command.as_str(), "help" | "--help" | "-h") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some((command, _)) => {
            eprintln!("Orden desconocida: {command}\n{USAGE}");
            ExitCode::from(2)
        }
        None => {
            // Sin orden que ejecutar, la aplicación hace lo que se espera de
            // ella: abrir su ventana. Donde todavía no hay interfaz, muestra la
            // ayuda en vez de no hacer nada.
            //
            // Y antes de abrirla se asegura de que el servicio esté: la ventana trabaja con
            // los proveedores que él configura, así que tenerla abierta sin servicio es
            // tenerla a medias, y su botón de proveedores no tendría con quién hablar. Se
            // hace aquí y no dentro de la ventana para que el aviso de Windows salga antes
            // de que aparezca nada, y no delante de una ventana que aún no puede trabajar.
            println!("{}", servicio::asegurar_en_marcha());
            #[cfg(windows)]
            {
                match ultra_ui_win::run(open_path.clone()) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("No se pudo abrir la ventana: {error}");
                        ExitCode::FAILURE
                    }
                }
            }

            #[cfg(target_os = "linux")]
            {
                match ultra_ui_gtk::run(open_path.clone()) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("No se pudo abrir la ventana: {error}");
                        ExitCode::FAILURE
                    }
                }
            }

            #[cfg(not(any(windows, target_os = "linux")))]
            {
                print!("{USAGE}");
                ExitCode::SUCCESS
            }
        }
    }
}

/// Separa un fichero suelto de los argumentos de la orden.
///
/// Es lo que permite `ultra-captions video.mp4`. Se acepta **solo si el fichero
/// existe**: si no, se deja pasar para que salga el aviso de orden desconocida, que
/// es más útil que decir que falta un fichero que el usuario no pretendía nombrar.
fn split_bare_file(
    rest: Vec<String>,
    already: Option<PathBuf>,
) -> Result<(Option<PathBuf>, Vec<String>), String> {
    if already.is_some() || rest.len() != 1 {
        return Ok((already, rest));
    }

    let candidato = &rest[0];
    if candidato.starts_with('-') {
        return Ok((already, rest));
    }

    const ORDENES: [&str; 6] = ["srt", "probe", "servicio", "ajustes", "a11y", "lang"];
    if ORDENES.contains(&candidato.as_str()) {
        return Ok((already, rest));
    }

    let path = PathBuf::from(candidato);
    if path.is_file() {
        Ok((Some(path), Vec::new()))
    } else {
        Ok((already, rest))
    }
}

/// Separa la opción `--open` de los argumentos de la orden.
fn split_open(args: Vec<String>) -> Result<(Option<PathBuf>, Vec<String>), String> {
    let mut path = None;
    let mut rest = Vec::new();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        if arg == "--open" {
            match iter.next() {
                Some(value) => path = Some(PathBuf::from(value)),
                None => return Err("--open necesita la ruta de un fichero".to_string()),
            }
        } else {
            rest.push(arg);
        }
    }

    Ok((path, rest))
}

/// Separa la opción `--lang` de los argumentos de la orden.
fn split_language(args: Vec<String>) -> Result<(Option<String>, Vec<String>), String> {
    let mut code = None;
    let mut rest = Vec::new();
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        if arg == "--lang" {
            match iter.next() {
                Some(value) => code = Some(value),
                None => return Err("--lang necesita un código: en, sr o es".to_string()),
            }
        } else {
            rest.push(arg);
        }
    }

    Ok((code, rest))
}

/// Lee un fichero de subtítulos y lo vuelve a escribir, informando de lo que ha leído.
///
/// El valor de esta orden es que la salida debe ser idéntica a la entrada: es
/// la comprobación de paridad más rápida que hay sobre un fichero real.
///
/// Y por eso mismo sirve para convertir: el formato de salida lo decide la extensión del
/// fichero de destino, así que `srt roundtrip entrada.srt salida.vtt` prueba los dos sentidos
/// del catálogo con datos de verdad, sin abrir una ventana.
fn run_srt(translator: &Translator, args: &[String]) -> ExitCode {
    let [action, input, output] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if action != "roundtrip" {
        eprintln!("Acción desconocida para `srt`: {action}\n{USAGE}");
        return ExitCode::from(2);
    }

    let input = PathBuf::from(input);
    let output = PathBuf::from(output);

    let captions = match core::importar(&input) {
        Ok(captions) => captions,
        Err(error) => {
            eprintln!("No se pudo leer {}: {error}", input.display());
            return ExitCode::FAILURE;
        }
    };

    // El formato de salida sale de la extensión del destino, y si no es de ninguno de los que
    // se saben escribir se dice en vez de escribir SubRip con otro nombre.
    let formato = output
        .extension()
        .and_then(|extension| extension.to_str())
        .and_then(core::Formato::desde_extension);
    let Some(formato) = formato else {
        eprintln!(
            "No se sabe escribir {}: usa .srt, .vtt o .ass",
            output.display()
        );
        return ExitCode::from(2);
    };

    if let Err(error) = core::exportar(&output, formato, &captions) {
        eprintln!("No se pudo escribir {}: {error}", output.display());
        return ExitCode::FAILURE;
    }

    let name = file_name_of(&output);

    println!(
        "{}",
        translator.plural(
            "status-imported",
            captions.len(),
            &[("file", Arg::Text(&name))]
        )
    );
    println!(
        "{}",
        translator.plural(
            "status-exported",
            captions.len(),
            &[("file", Arg::Text(&name))]
        )
    );
    ExitCode::SUCCESS
}

/// El nombre del fichero, para los mensajes de estado.
fn file_name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Lee un medio y muestra lo que la aplicación necesita saber de él.
///
/// Es la comprobación de que la capa de medios funciona de extremo a extremo:
/// duración para situar la línea de tiempo, formato de audio y si hay vídeo.
fn run_probe(translator: &Translator, args: &[String]) -> ExitCode {
    let [path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };

    let path = PathBuf::from(path);
    let info = match ultra_media::probe(&path) {
        Ok(info) => info,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "{}",
        translator.format("media-info", &[("file", Arg::Text(&file_name_of(&path)))])
    );

    match info.duration {
        Some(duration) => println!(
            "{}",
            translator.format(
                "media-duration",
                &[("duration", Arg::Text(&core::format_timestamp(duration)))]
            )
        ),
        None => println!("{}", translator.text("media-no-duration")),
    }

    match info.audio {
        Some(audio) => {
            // Los números los escribe ICU4X, igual que en el resto del programa.
            let channels = translator.format_number(i64::from(audio.channels));
            let rate = translator.format_number(i64::from(audio.sample_rate));
            println!(
                "{}",
                translator.format(
                    "media-audio",
                    &[
                        ("channels", Arg::Text(&channels)),
                        ("rate", Arg::Text(&rate)),
                    ]
                )
            );
        }
        None => println!("{}", translator.text("media-no-audio")),
    }

    println!(
        "{}",
        translator.text(if info.has_video {
            "media-has-video"
        } else {
            "media-no-video"
        })
    );

    ExitCode::SUCCESS
}

/// Muestra los proveedores disponibles y cómo quedan configurados.
///
/// Pregunta al servicio central qué proveedor atiende la transcripción.
///
/// Sustituye al diagnóstico que leía la configuración de proveedores de la propia
/// aplicación: esa configuración ya no existe aquí. Los proveedores, sus direcciones y sus
/// claves son del servicio; la aplicación solo pregunta **qué la atiende**.
///
/// Si el servicio no está, se dice y se sigue: en un escritorio recién encendido es lo
/// normal, y la aplicación tiene que poder abrirse sin él.
fn run_servicio() -> ExitCode {
    println!("{}", servicio::asegurar_en_marcha());
    match servicio::ruta_de_transcripcion() {
        Ok(pasos) if pasos.is_empty() => {
            // Contestó, pero no hay cadena para esta capacidad. Es distinto de «no está»,
            // y quien lo lee necesita saber cuál de las dos cosas pasa.
            println!("el servicio no tiene ninguna cadena para la transcripción");
            println!("ábrele la configuración desde la bandeja del servicio");
            ExitCode::SUCCESS
        }
        Ok(pasos) => {
            println!("transcripción, en orden de preferencia:");
            for (posicion, paso) in pasos.iter().enumerate() {
                println!("  {}. {paso}", posicion + 1);
            }
            ExitCode::SUCCESS
        }
        Err(motivo) => {
            println!("{motivo}");
            println!("la aplicación funciona sin el servicio; su configuración vive ahí");
            ExitCode::SUCCESS
        }
    }
}

/// Pide al servicio que abra **su** ventana de configuración.
///
/// Es lo que hay detrás del botón de configuración de la aplicación: la aplicación no
/// configura proveedores, solo manda abrir la ventana de quien los configura. Así hay una
/// sola configuración para las ocho aplicaciones, y no ocho copias que se desincronizan.
fn run_ajustes() -> ExitCode {
    println!("{}", servicio::asegurar_en_marcha());
    match servicio::abrir_configuracion() {
        Ok(detalle) => {
            println!("configuración del servicio abierta: {detalle}");
            ExitCode::SUCCESS
        }
        Err(motivo) => {
            // Que no se pueda abrir no es un fallo de la aplicación: se cuenta y ya está.
            println!("no se pudo abrir la configuración del servicio: {motivo}");
            ExitCode::SUCCESS
        }
    }
}

/// Muestra lo que el sistema dice sobre accesibilidad.
///
/// Es un diagnóstico: sirve para comprobar de un vistazo si la aplicación
/// detecta el lector de pantalla y el alto contraste, que es lo que decide con
/// qué modo hay que arrancar.
fn run_a11y() -> ExitCode {
    println!(
        "lector de pantalla: {}",
        ultra_a11y::screen_reader_running()
    );
    println!("alto contraste: {}", ultra_a11y::high_contrast());
    println!("tema del sistema: {}", ultra_a11y::preferred_theme().code());
    ExitCode::SUCCESS
}

/// Lista los idiomas disponibles o muestra mensajes de ejemplo de uno.
fn run_lang(args: &[String]) -> ExitCode {
    match args {
        [action] if action == "list" => {
            // Los que la aplicación ofrece de verdad, que son los que ya tienen
            // traducción: la lista crece según se traducen los idiomas.
            for language in Language::available() {
                let translator = Translator::new(language);
                // El número lo formatea ICU4X, así que esta línea también
                // comprueba que la región se aplica de verdad.
                println!(
                    "{}\t{}\t{}",
                    language.tag(),
                    language.native_name(),
                    translator.format_number(1_234_567)
                );
            }
            ExitCode::SUCCESS
        }

        [action, code] if action == "show" => {
            let Some(language) = Language::from_code(code).or_else(|| Language::from_locale(code))
            else {
                eprintln!("Idioma desconocido: {code}. Usa una etiqueta que tenga traducción.");
                return ExitCode::from(2);
            };
            let translator = Translator::new(language);

            println!("status-ready      = {}", translator.text("status-ready"));
            println!(
                "toolbar-open-media = {}",
                translator.text("toolbar-open-media")
            );
            println!(
                "status-loaded     = {}",
                translator.format("status-loaded", &[("file", Arg::Text("entrevista.srt"))])
            );

            // Los mismos recuentos en los tres idiomas: aquí se ve si el
            // plural de cada uno está bien puesto.
            for count in [1_usize, 3, 1234] {
                println!(
                    "status-imported (n={count}) = {}",
                    translator.plural(
                        "status-imported",
                        count,
                        &[("file", Arg::Text("entrevista.srt"))]
                    )
                );
            }

            println!(
                "format_number(1234567) = {}",
                translator.format_number(1_234_567)
            );
            ExitCode::SUCCESS
        }

        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
