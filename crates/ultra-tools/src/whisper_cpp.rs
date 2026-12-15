//! Descarga e instalación de whisper.cpp, el motor de transcripción local.
//!
//! # Por qué se descarga en vez de pedirlo instalado
//!
//! Por lo mismo que FFmpeg: es la clase de dependencia que quien usa un editor de subtítulos no
//! tiene por qué saber instalar. Y aquí hay una razón más: **este proyecto no trabaja con el
//! Whisper de Python** (pip install openai-whisper), sino con whisper.cpp, que es un ejecutable
//! nativo que se lanza como proceso y recibe sus pesos en un fichero GGML. La aplicación lo baja,
//! lo deja en su carpeta de datos y usa **esa** ruta, sin tocar el PATH ni pedir permisos de
//! administrador.
//!
//! # El nombre del paquete no se fija a mano
//!
//! Los ficheros adjuntos de whisper.cpp cambian de una publicación a otra —CUDA, BLAS, OpenCL,
//! arm64, Win32— y fijar uno a mano es bajar dentro de un año el de otra arquitectura.
//!
//! Medido el 15 de diciembre de 2026, y es la razón de que aquí se pida la **lista** de
//! publicaciones y no /releases/latest: la publicación estable más reciente (v1.9.6) **no trae
//! ningún fichero adjunto**. Su nota remite a la compilación nocturna b5907, que es la que los
//! trae, así que preguntar por la última y mirar sus assets devuelve una lista vacía. No era
//! paginación, ni la cabecera User-Agent, ni el límite de peticiones: era que ahí no hay nada. El
//! nombre real de hoy es whisper-bin-x64.zip en Windows y whisper-bin-ubuntu-x64.tar.gz en Linux,
//! y los dos se eligen por nombre de entre los que ofrezca cada publicación.
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::ffmpeg::Progreso;

/// La lista de publicaciones, de la más nueva a la más vieja.
///
/// Diez es de sobra —los ficheros adjuntos están en la nocturna inmediatamente anterior a la
/// estable— y no trae medio megabyte de notas de versión.
const API: &str = "https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=10";

/// La página del proyecto, para el mensaje de cuando no hay nada que descargar.
pub const PAGINA: &str = "https://github.com/ggml-org/whisper.cpp";

/// Lo que puede salir mal.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No se pudo escribir en el disco.
    #[error("no se pudo escribir en el disco: {0}")]
    Disco(#[from] std::io::Error),
    /// La red falló.
    #[error("no se pudo descargar: {0}")]
    Red(#[from] reqwest::Error),
    /// El paquete no se pudo abrir.
    #[error("el paquete no se pudo descomprimir: {0}")]
    Paquete(String),
    /// Se descomprimió, pero no estaba lo que se buscaba.
    #[error("el paquete no traía {0}")]
    SinBinario(&'static str),
    /// El sistema no dice dónde dejar las herramientas.
    #[error("{0}")]
    Ubicacion(String),
    /// El API de GitHub no contestó lo que se esperaba.
    #[error("no se pudo preguntar a GitHub qué paquete hay: {0}")]
    Api(String),
    /// Ninguna publicación ofrece un paquete para esta plataforma.
    ///
    /// Es un fallo **con motivo** y no un «descarga lo que sea»: bajar el de CUDA son 700 MB que
    /// no arrancan sin tarjeta, y el de arm64 no arranca en un x64. Antes de bajar nada se dice
    /// qué se buscaba y que no está.
    #[error(
        "ninguna de las {cuantas} publicaciones de whisper.cpp ofrece {esperado}: no se ha \
         descargado nada. Se puede instalar a mano desde {PAGINA}"
    )]
    SinPaquete {
        /// Cuántas publicaciones se miraron.
        cuantas: usize,
        /// Qué se buscaba, en palabras.
        esperado: &'static str,
    },
}

/// El nombre del ejecutable de whisper.cpp en esta plataforma.
#[must_use]
pub fn nombre_binario() -> &'static str {
    if cfg!(windows) {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    }
}

/// Qué paquete se busca en esta plataforma, en palabras y para el mensaje de error.
#[must_use]
fn esperado() -> &'static str {
    if cfg!(windows) {
        "un .zip de x64 para Windows"
    } else {
        "un .tar.gz de ubuntu x64"
    }
}

/// La ruta donde quedaría whisper.cpp si estuviera instalado por nosotros.
///
/// # Errors
///
/// Devuelve el motivo si el sistema no dice dónde están los datos del usuario.
pub fn whisper_instalado() -> Result<PathBuf, Error> {
    Ok(crate::ubicacion::carpeta_de_binarios()
        .map_err(Error::Ubicacion)?
        .join(nombre_binario()))
}

/// Si el motor está ya en nuestra carpeta y se puede ejecutar.
#[must_use]
pub fn esta_instalado() -> bool {
    whisper_instalado().is_ok_and(|ruta| crate::ffmpeg::ejecutable(&ruta))
}

/// Dónde puede estar el motor, en el orden en que se busca.
///
/// El orden es el que se pidió y tiene motivo:
///
/// 1. **el PATH**, que es donde está lo que se instaló con un gestor de paquetes y lo que el
///    usuario puso ahí a mano;
/// 2. **la ruta que ya estuviera configurada**, que es un ajuste del usuario y no se pierde: en
///    este equipo el motor vive en G:\yair\Ultra\whisper-cpp y esa carpeta no estaba en el PATH,
///    así que buscar solo en el PATH habría dejado la transcripción local sin motor;
/// 3. **la carpeta de la aplicación**, que es lo que bajó el botón de descargar.
///
/// El 2 va antes que el 3 a propósito: los modelos viven junto al motor, y una copia suelta en la
/// carpeta de la aplicación —sin modelos— taparía al motor del usuario, que sí los tiene.
#[must_use]
pub fn candidatos(configurado: Option<&Path>) -> Vec<crate::programas::Hallazgo> {
    let mut lista = Vec::new();
    if let Some(ruta) = crate::programas::buscar_en_el_path("whisper-cli") {
        lista.push(crate::programas::Hallazgo {
            ruta,
            origen: crate::programas::Origen::Path,
        });
    }
    // La ruta **configurada** va antes que la copia de la aplicación, y no es un detalle de
    // orden: los modelos viven junto al motor, así que elegir la copia equivocada deja la
    // transcripción sin pesos. Se midió el 15 de diciembre de 2026: la carpeta de la aplicación
    // tenía un `whisper-cli` —que dejó una prueba— **sin modelos**, y tapaba al motor del usuario
    // en `G:` que sí tenía los 2,9 GB. La sección de modelos lo enseñaba como «pendiente de
    // descarga», con un botón para volver a bajar tres gigabytes que ya estaban en el disco.
    // La carpeta de la aplicación es una comodidad —lo que baja su propio botón—; la ruta
    // configurada es una decisión del usuario, y una decisión manda sobre una comodidad.
    if let Some(ruta) = configurado.filter(|ruta| crate::ffmpeg::ejecutable(ruta)) {
        lista.push(crate::programas::Hallazgo {
            ruta: ruta.to_path_buf(),
            origen: crate::programas::Origen::Configurado,
        });
    }
    if let Ok(ruta) = whisper_instalado()
        && crate::ffmpeg::ejecutable(&ruta)
    {
        lista.push(crate::programas::Hallazgo {
            ruta,
            origen: crate::programas::Origen::CarpetaDeLaApp,
        });
    }
    lista
}

/// Dónde está el motor, sin ejecutar nada.
///
/// Lo que se puede preguntar al pintar: recorre el disco y el PATH y no lanza ningún proceso.
#[must_use]
pub fn ubicacion(configurado: Option<&Path>) -> Option<crate::programas::Hallazgo> {
    candidatos(configurado).into_iter().next()
}

/// Dónde está el motor y, además, **si responde**.
///
/// Se le pide la ayuda: un motor al que le falta una biblioteca está en su sitio y no arranca
/// (whisper.cpp no es estático, necesita sus .dll o sus .so al lado). Preguntárselo es la única
/// forma de distinguir «descargado» de «utilizable».
#[must_use]
pub fn donde_esta(configurado: Option<&Path>) -> Option<crate::programas::Hallazgo> {
    candidatos(configurado)
        .into_iter()
        .find(|hallazgo| crate::programas::responde(&hallazgo.ruta, &["--help"], "whisper"))
}

/// El paquete de esta plataforma, de entre los que ofrece una publicación.
///
/// Se elige **por nombre y no por posición**: la lista trae también los de CUDA (700 MB y una
/// tarjeta que aquí no hace falta), los de BLAS, los de arm64 y los de Win32, y coger «el primero
/// que sea un .zip» bajaría cualquiera de ellos.
///
/// El paquete de CPU para x64 en Windows se llama whisper-bin-x64.zip: **no lleva «win» en el
/// nombre**, y buscar esa palabra no lo encontraría. Medido contra la publicación b5907.
#[must_use]
pub fn elegir_paquete(nombres: &[String]) -> Option<String> {
    let sirve = |nombre: &str| {
        let minusculas = nombre.to_ascii_lowercase();
        if cfg!(windows) {
            minusculas.ends_with(".zip")
                && minusculas.contains("x64")
                && ![
                    "arm64",
                    "cuda",
                    "cublas",
                    "blas",
                    "opencl",
                    "xcframework",
                    "win32",
                ]
                .iter()
                .any(|descartado| minusculas.contains(descartado))
        } else {
            minusculas.ends_with(".tar.gz")
                && minusculas.contains("ubuntu")
                && minusculas.contains("x64")
                && !minusculas.contains("arm64")
        }
    };
    nombres.iter().find(|nombre| sirve(nombre)).cloned()
}

/// El cliente de HTTP, con el User-Agent que pide GitHub.
///
/// Sin esa cabecera el API contesta que la petición no está permitida, y el motivo no se parece
/// en nada a la causa. Verificado el 15 de diciembre de 2026.
fn cliente() -> Result<reqwest::blocking::Client, Error> {
    Ok(reqwest::blocking::Client::builder()
        .user_agent(concat!("ultra-suite/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

/// El nombre del paquete y su dirección, preguntando al API de GitHub.
///
/// Se recorre la lista de publicaciones **de la más nueva a la más vieja** y se queda con la
/// primera que ofrezca un paquete para esta plataforma: la estable de hoy no trae ninguno y la
/// nocturna que la sigue sí, así que mirar solo la primera no encuentra nada.
fn paquete_publicado(cliente: &reqwest::blocking::Client) -> Result<(String, String), Error> {
    let respuesta = cliente
        .get(API)
        .header("Accept", "application/vnd.github+json")
        .send()?;
    let estado = respuesta.status();
    let cuerpo = respuesta.text()?;
    if !estado.is_success() {
        // El mensaje del API se recorta: no aporta más allá del principio, y el caso típico es
        // el límite de peticiones por IP, que no arregla nada saberlo entero.
        let recorte: String = cuerpo.chars().take(200).collect();
        return Err(Error::Api(format!("contestó {estado}: {recorte}")));
    }

    let lista: serde_json::Value = serde_json::from_str(&cuerpo).map_err(|error| {
        Error::Api(format!("la lista de publicaciones no se entiende: {error}"))
    })?;
    let Some(publicaciones) = lista.as_array() else {
        return Err(Error::Api(
            "la respuesta no es una lista de publicaciones".to_string(),
        ));
    };

    for publicacion in publicaciones {
        let Some(assets) = publicacion
            .get("assets")
            .and_then(|assets| assets.as_array())
        else {
            continue;
        };
        let nombres: Vec<String> = assets
            .iter()
            .filter_map(|asset| asset.get("name").and_then(|nombre| nombre.as_str()))
            .map(str::to_string)
            .collect();
        let Some(elegido) = elegir_paquete(&nombres) else {
            continue;
        };
        let url = assets
            .iter()
            .find(|asset| asset.get("name").and_then(|nombre| nombre.as_str()) == Some(&elegido))
            .and_then(|asset| asset.get("browser_download_url"))
            .and_then(|url| url.as_str())
            .ok_or_else(|| {
                Error::Api(format!(
                    "el paquete {elegido} no trae dirección de descarga"
                ))
            })?;
        return Ok((elegido, url.to_string()));
    }

    Err(Error::SinPaquete {
        cuantas: publicaciones.len(),
        esperado: esperado(),
    })
}

/// Descarga whisper.cpp, lo descomprime y deja el motor —y sus bibliotecas— en su sitio.
///
/// `avisar` se llama con lo que va pasando, para que la ventana enseñe el avance. Es la misma
/// función que usa la descarga de FFmpeg: quien pinta no tiene dos maneras de enterarse.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si falla la red, el disco, la descompresión, si ninguna
/// publicación ofrece un paquete para esta plataforma o si el paquete no trae el motor.
pub fn instalar(avisar: &mut dyn FnMut(Progreso)) -> Result<PathBuf, Error> {
    if let Ok(ruta) = whisper_instalado()
        && crate::ffmpeg::ejecutable(&ruta)
    {
        avisar(Progreso::Instalado(ruta.clone()));
        return Ok(ruta);
    }

    let binarios = crate::ubicacion::carpeta_de_binarios().map_err(Error::Ubicacion)?;
    std::fs::create_dir_all(&binarios)?;

    let cliente = cliente()?;
    let (nombre, url) = paquete_publicado(&cliente)?;

    // El paquete va a un temporal y solo se descomprime al terminar: si se corta la conexión no
    // queda nada a medias en la carpeta de las herramientas.
    let temporal = binarios.join(format!("{nombre}.parcial"));
    descargar(&cliente, &url, &temporal, avisar)?;

    avisar(Progreso::Descomprimiendo);
    let carpeta_temporal = binarios.join("whisper-descomprimido");
    let _ = std::fs::remove_dir_all(&carpeta_temporal);
    std::fs::create_dir_all(&carpeta_temporal)?;
    let resultado = descomprimir(&temporal, &carpeta_temporal)
        .and_then(|()| colocar(&carpeta_temporal, &binarios));

    // La limpieza se hace pase lo que pase: ni el paquete ni lo descomprimido tienen por qué
    // quedarse ocupando sitio después de instalar.
    let _ = std::fs::remove_file(&temporal);
    let _ = std::fs::remove_dir_all(&carpeta_temporal);

    let ruta = resultado?;
    avisar(Progreso::Instalado(ruta.clone()));
    Ok(ruta)
}

/// Descarga una dirección a un fichero, contando lo que va llegando.
fn descargar(
    cliente: &reqwest::blocking::Client,
    url: &str,
    destino: &Path,
    avisar: &mut dyn FnMut(Progreso),
) -> Result<(), Error> {
    let mut respuesta = cliente.get(url).send()?.error_for_status()?;
    let total = respuesta.content_length();
    avisar(Progreso::Descargando { total });

    let mut fichero = File::create(destino)?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut hechos: u64 = 0;
    loop {
        let leidos = respuesta.read(&mut buffer)?;
        if leidos == 0 {
            break;
        }
        fichero.write_all(&buffer[..leidos])?;
        hechos += leidos as u64;
        avisar(Progreso::Avance { hechos, total });
    }
    fichero.flush()?;
    Ok(())
}

/// Abre el paquete descargado en la carpeta indicada.
#[cfg(windows)]
fn descomprimir(paquete: &Path, destino: &Path) -> Result<(), Error> {
    let fichero = File::open(paquete)?;
    let mut zip =
        zip::ZipArchive::new(fichero).map_err(|error| Error::Paquete(error.to_string()))?;
    zip.extract(destino)
        .map_err(|error| Error::Paquete(error.to_string()))
}

/// Abre el paquete descargado en la carpeta indicada.
///
/// El de Linux es un .tar.gz y no un .tar.xz como el de FFmpeg, así que hace falta un
/// descompresor de gzip: flate2 con su backend de Rust puro, que no trae compilador de C al
/// árbol. Se descomprime sobre la marcha, sin pasar por disco, porque tar acepta cualquier
/// lector.
#[cfg(unix)]
fn descomprimir(paquete: &Path, destino: &Path) -> Result<(), Error> {
    let entrada = std::io::BufReader::new(File::open(paquete)?);
    let gzip = flate2::read::GzDecoder::new(entrada);
    let mut archivo = tar::Archive::new(gzip);
    archivo
        .unpack(destino)
        .map_err(|error| Error::Paquete(error.to_string()))
}

/// Busca el motor en lo descomprimido y lo deja en la carpeta de binarios, con sus bibliotecas.
///
/// No se copia solo el ejecutable: whisper.cpp **no es estático**. whisper-cli.exe necesita
/// whisper.dll, ggml.dll, ggml-base.dll y la variante de CPU que le toque, y en Linux los
/// libwhisper.so y libggml*.so. Copiar nada más que el ejecutable deja un motor que arranca y
/// muere por una biblioteca que falta, con un mensaje del cargador que no dice qué instalar.
fn colocar(descomprimido: &Path, binarios: &Path) -> Result<PathBuf, Error> {
    let binario = crate::ffmpeg::buscar(descomprimido, nombre_binario())
        .ok_or(Error::SinBinario(nombre_binario()))?;
    let origen = binario.parent().unwrap_or(descomprimido);

    for entrada in std::fs::read_dir(origen)? {
        let ruta = entrada?.path();
        if ruta.is_dir() {
            continue;
        }
        let Some(nombre) = ruta.file_name().and_then(|nombre| nombre.to_str()) else {
            continue;
        };
        if nombre != nombre_binario() && !es_biblioteca(nombre) {
            continue;
        }
        copiar_a_su_sitio(&ruta, &binarios.join(nombre))?;
    }

    Ok(binarios.join(nombre_binario()))
}

/// Si un fichero del paquete es una biblioteca que el motor necesita al lado.
fn es_biblioteca(nombre: &str) -> bool {
    let minusculas = nombre.to_ascii_lowercase();
    if cfg!(windows) {
        minusculas.ends_with(".dll")
    } else {
        minusculas.contains(".so")
    }
}

/// Copia un fichero a su sitio pasando por un nombre temporal.
///
/// El renombrado final es lo que hace que un fallo a medias no deje un motor con una biblioteca
/// medio escrita: el fichero con el nombre bueno o está entero, o no está.
fn copiar_a_su_sitio(origen: &Path, destino: &Path) -> Result<(), Error> {
    let parcial = destino.with_extension("parcial");
    std::fs::copy(origen, &parcial)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // El paquete trae el permiso puesto y std::fs::copy no se lo lleva: sin esto el motor
        // queda descargado y sin poder ejecutarse, y el fallo aparece al transcribir, en otro
        // sitio.
        std::fs::set_permissions(&parcial, std::fs::Permissions::from_mode(0o755))?;
    }
    std::fs::rename(&parcial, destino)?;
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Los ficheros adjuntos reales de la publicación b5907, copiados tal cual.
    ///
    /// Es la lista que se midió el 15 de diciembre de 2026 con el API. Se guarda aquí porque el
    /// filtro solo vale si acierta con los nombres de verdad, y esos nombres no se inventan.
    fn adjuntos_de_verdad() -> Vec<String> {
        [
            "whisper-b5907-xcframework.zip",
            "whisper-bin-ubuntu-arm64.tar.gz",
            "whisper-bin-ubuntu-x64.tar.gz",
            "whisper-bin-win-cpu-arm64.zip",
            "whisper-bin-win-cuda-11.8.0-x64.zip",
            "whisper-bin-win-cuda-12.4.0-x64.zip",
            "whisper-bin-win-cuda-13.5-arm64.zip",
            "whisper-bin-win-opencl-adreno-arm64.zip",
            "whisper-bin-Win32.zip",
            "whisper-bin-x64.zip",
            "whisper-blas-bin-Win32.zip",
            "whisper-blas-bin-x64.zip",
        ]
        .iter()
        .map(|nombre| (*nombre).to_string())
        .collect()
    }

    #[test]
    fn el_paquete_elegido_es_el_de_esta_plataforma_y_nunca_uno_de_otra() {
        let elegido = elegir_paquete(&adjuntos_de_verdad()).expect("hay paquete para esta máquina");
        if cfg!(windows) {
            // El de CPU para x64. Se descartan a propósito el de CUDA (700 MB y sin tarjeta no
            // arranca), el de BLAS, el de arm64 y el de Win32.
            assert_eq!(elegido, "whisper-bin-x64.zip");
        } else {
            assert_eq!(elegido, "whisper-bin-ubuntu-x64.tar.gz");
        }
    }

    #[test]
    fn sin_paquete_para_esta_plataforma_no_se_elige_ninguno() {
        // Es el caso que tiene que fallar con motivo: si solo hay paquetes de arm64, bajar
        // cualquiera de ellos daría un motor que no arranca en este equipo.
        let solo_arm = vec![
            "whisper-bin-win-cpu-arm64.zip".to_string(),
            "whisper-b5907-xcframework.zip".to_string(),
        ];
        assert_eq!(elegir_paquete(&solo_arm), None);
        assert_eq!(elegir_paquete(&[]), None);
    }

    #[test]
    fn el_mensaje_de_sin_paquete_dice_donde_ir() {
        // La dirección que se le da al usuario cuando no hay nada que descargar no puede
        // quedarse vieja sin que nadie lo note: es la única salida que le queda.
        assert_eq!(PAGINA, "https://github.com/ggml-org/whisper.cpp");
        assert!(
            Error::SinPaquete {
                cuantas: 1,
                esperado: "x"
            }
            .to_string()
            .contains(PAGINA)
        );
    }

    #[test]
    fn el_nombre_del_ejecutable_es_el_de_la_plataforma() {
        let nombre = nombre_binario();
        if cfg!(windows) {
            assert_eq!(nombre, "whisper-cli.exe");
        } else {
            assert_eq!(nombre, "whisper-cli");
        }
    }

    #[test]
    fn solo_se_llevan_el_ejecutable_y_sus_bibliotecas() {
        // El paquete trae tambien bench.exe, whisper-server, los de prueba y SDL2.dll. Copiar
        // todo dejaria una carpeta que no se puede mirar, y copiar solo el ejecutable dejaria un
        // motor que no arranca.
        assert!(es_biblioteca("ggml-cpu-skylakex.dll") || es_biblioteca("libggml-cpu-x64.so"));
        assert!(!es_biblioteca("bench.exe"));
        assert!(!es_biblioteca("whisper-server"));
        if cfg!(windows) {
            assert!(es_biblioteca("whisper.dll"));
            assert!(!es_biblioteca("libggml.so"));
        } else {
            assert!(es_biblioteca("libwhisper.so.1.9.6"));
            assert!(!es_biblioteca("whisper.dll"));
        }
    }

    /// Descarga whisper.cpp de verdad y comprueba que queda instalado y ejecutable.
    ///
    /// Marcada como ignorada a propósito: son unos 10 MB y la integración continua no tiene por
    /// qué bajarlos en cada cambio. Se ejecuta a mano cuando se toca este módulo:
    ///
    ///     cargo test -p ultra-tools -- --ignored descarga_real
    #[test]
    #[ignore = "descarga unos 10 MB; se ejecuta a mano"]
    fn descarga_real_e_instalacion() {
        let mut ultimo = String::new();
        let ruta = instalar(&mut |progreso| match progreso {
            Progreso::Descargando { total } => ultimo = format!("descargando, total {total:?}"),
            Progreso::Avance { hechos, .. } => {
                let bloque = 4 * 1024 * 1024;
                if hechos / bloque != hechos.saturating_sub(1) / bloque {
                    println!("  ... {hechos} bytes");
                }
            }
            Progreso::Descomprimiendo => println!("  descomprimiendo"),
            Progreso::Instalado(ruta) => println!("  instalado en {}", ruta.display()),
        })
        .unwrap_or_else(|error| panic!("la instalación falló: {error} (último aviso: {ultimo})"));

        assert!(ruta.exists(), "no está {}", ruta.display());
        assert!(esta_instalado(), "no se da por instalado");

        // Y que responda de verdad, que es lo único que demuestra que el binario sirve.
        let salida = std::process::Command::new(&ruta)
            .arg("--help")
            .output()
            .expect("se puede ejecutar");
        assert!(salida.status.success(), "salió con error");
    }
}
