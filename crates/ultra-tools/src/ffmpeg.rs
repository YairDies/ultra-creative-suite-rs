//! Descarga e instalación de FFmpeg, sin compilar C y sin permisos de administrador.
//!
//! # Por qué se descarga en vez de pedirlo instalado
//!
//! FFmpeg es necesario para leer audio y vídeo, y es la clase de dependencia que un usuario de
//! escritorio no tiene por qué saber instalar. La aplicación lo baja, lo deja en su carpeta de
//! datos y usa **esa** ruta, sin tocar el `PATH` del sistema: modificar el entorno de la máquina
//! pide permisos de administrador, y una aplicación no debe pedirlos para algo que solo ella
//! usa.
//!
//! # Por qué el descompresor es nuestro
//!
//! La crate `ffmpeg-sidecar` sabe descargar, pero su descarga vive detrás de la feature
//! `download_ffmpeg`, que arrastra `ureq` → `rustls` → `ring`, y `ring` **compila C**. Este
//! proyecto decidió no compilar C en Windows —está escrito en `crates/ultra-ai/Cargo.toml`—, así
//! que se usa `ffmpeg-sidecar` **sin esa feature** y la descarga se hace aquí con el mismo
//! `reqwest` + `native-tls` del resto del proyecto.
//!
//! El ZIP de Windows se abre con `zip` en Rust puro; el `.tar.xz` de Linux, con `lzma-rs`, que
//! también es Rust puro. Por eso no hay `xz2` ni `bzip2` ni `zstd` en el árbol de dependencias.
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// De dónde se descargan los binarios.
///
/// Son las compilaciones de BtbN, que es la referencia para Windows y Linux: se publican en cada
/// versión de FFmpeg y traen `ffmpeg` y `ffprobe` juntos, que es lo que la suite necesita. Se usa
/// la etiqueta `latest`, que apunta siempre a la última publicada.
const BASE: &str = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest";

/// El nombre del paquete que corresponde a esta plataforma.
///
/// Los dos son `gpl` a propósito: la versión `lgpl` no trae algunos códecs —entre ellos los que
/// hacen falta para leer ciertos contenedores— y no compensa la diferencia de licencia para una
/// herramienta que se ejecuta como proceso aparte y no se enlaza con la aplicación.
#[must_use]
pub fn paquete() -> &'static str {
    if cfg!(windows) {
        "ffmpeg-master-latest-win64-gpl.zip"
    } else {
        "ffmpeg-master-latest-linux64-gpl.tar.xz"
    }
}

/// La dirección completa desde la que se descarga el paquete de esta plataforma.
#[must_use]
pub fn url_de_descarga() -> String {
    format!("{BASE}/{}", paquete())
}

/// Lo que va pasando, para poder enseñarlo.
///
/// Se cuenta en bytes y no en porcentaje porque el tamaño total no siempre se sabe de antemano:
/// si el servidor no lo dice, el porcentaje sería inventado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progreso {
    /// Empieza la descarga; el total puede no saberse.
    Descargando { total: Option<u64> },
    /// Van estos bytes de los que se sepan.
    Avance { hechos: u64, total: Option<u64> },
    /// Se está descomprimiendo, que también tarda.
    Descomprimiendo,
    /// Ya está instalado en esta ruta.
    Instalado(PathBuf),
}

/// Lo que puede salir mal.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No se pudo preguntar o escribir en el disco.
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
}

/// El nombre del ejecutable de FFmpeg en esta plataforma.
#[must_use]
pub fn nombre_ffmpeg() -> &'static str {
    if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

/// El nombre del ejecutable de ffprobe en esta plataforma.
#[must_use]
pub fn nombre_ffprobe() -> &'static str {
    if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    }
}

/// La ruta donde quedaría FFmpeg si estuviera instalado por nosotros.
///
/// # Errors
///
/// Devuelve el motivo si el sistema no dice dónde están los datos del usuario.
pub fn ffmpeg_instalado() -> Result<PathBuf, Error> {
    Ok(crate::ubicacion::carpeta_de_binarios()
        .map_err(Error::Ubicacion)?
        .join(nombre_ffmpeg()))
}

/// La ruta donde quedaría ffprobe si estuviera instalado por nosotros.
///
/// # Errors
///
/// Devuelve el motivo si el sistema no dice dónde están los datos del usuario.
pub fn ffprobe_instalado() -> Result<PathBuf, Error> {
    Ok(crate::ubicacion::carpeta_de_binarios()
        .map_err(Error::Ubicacion)?
        .join(nombre_ffprobe()))
}

/// Si las dos herramientas están ya en nuestra carpeta y se pueden ejecutar.
#[must_use]
pub fn esta_instalado() -> bool {
    match (ffmpeg_instalado(), ffprobe_instalado()) {
        (Ok(ffmpeg), Ok(ffprobe)) => ejecutable(&ffmpeg) && ejecutable(&ffprobe),
        _ => false,
    }
}

/// Dónde puede estar FFmpeg, en el orden en que se busca.
///
/// **El PATH primero**, que es lo que el usuario ya tiene instalado y lo que instala un gestor de
/// paquetes; en este equipo, la compilación de gyan.dev en C:\plugins\ffmpeg\bin. Después la
/// carpeta de la aplicación, que es lo que se bajó el botón una vez. El orden importa por lo que se
/// le dice al usuario: si su FFmpeg está en el PATH, lo que quiere oír es **dónde está el suyo**, no
/// que hay una copia nuestra en los datos de la aplicación.
#[must_use]
pub fn candidatos() -> Vec<crate::programas::Hallazgo> {
    let mut lista = Vec::new();
    if let Some(ruta) = crate::programas::buscar_en_el_path("ffmpeg") {
        lista.push(crate::programas::Hallazgo {
            ruta,
            origen: crate::programas::Origen::Path,
        });
    }
    if let (Ok(ffmpeg), Ok(ffprobe)) = (ffmpeg_instalado(), ffprobe_instalado())
        && ejecutable(&ffmpeg)
        && ejecutable(&ffprobe)
    {
        lista.push(crate::programas::Hallazgo {
            ruta: ffmpeg,
            origen: crate::programas::Origen::CarpetaDeLaApp,
        });
    }
    lista
}

/// Dónde está FFmpeg, sin ejecutar nada.
///
/// Es lo que se puede preguntar al pintar la ventana: recorre el disco y el PATH, y no lanza
/// ningún proceso. Para lo que decide si hay que descargar, ver [`donde_esta`].
#[must_use]
pub fn ubicacion() -> Option<crate::programas::Hallazgo> {
    candidatos().into_iter().next()
}

/// Dónde está FFmpeg y, además, **si responde**.
///
/// No basta con que el fichero exista: un ffmpeg de otra arquitectura, a medio escribir o de una
/// versión rota está ahí y no sirve. Se le pregunta la versión, que es la prueba de que arranca.
#[must_use]
pub fn donde_esta() -> Option<crate::programas::Hallazgo> {
    candidatos().into_iter().find(|hallazgo| {
        crate::programas::responde(&hallazgo.ruta, &["-version"], "ffmpeg version")
    })
}

/// La primera línea de lo que contesta `ffmpeg -version`, si contesta.
///
/// Es lo que se enseña cuando ya está: dice la versión y el sitio, que es lo que permite
/// comprobar de un vistazo que es el que se cree.
#[must_use]
pub fn version() -> Option<String> {
    let hallazgo = donde_esta()?;
    let salida = crate::programas::ordenar(&hallazgo.ruta)
        .arg("-version")
        .output()
        .ok()?;
    let linea = crate::programas::primeras_lineas(&salida.stdout, 1);
    (!linea.is_empty()).then_some(linea)
}

/// Si un fichero está y se puede ejecutar.
///
/// No basta con que exista: en Linux un fichero descargado puede llegar sin permiso de
/// ejecución, y entonces el fallo aparece mucho después y en otro sitio.
///
/// Es `pub(crate)` porque la descarga de whisper.cpp hace la misma comprobación sobre su motor:
/// una regla, un sitio.
pub(crate) fn ejecutable(ruta: &Path) -> bool {
    let Ok(datos) = std::fs::metadata(ruta) else {
        return false;
    };
    if !datos.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // El permiso de ejecución se comprueba solo donde existe: en Windows no hay tal bit en
        // los permisos, y el sistema decide por la extensión.
        if datos.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    true
}

/// Descarga FFmpeg, lo descomprime y deja los dos ejecutables en su sitio.
///
/// `avisar` se llama con lo que va pasando, para que la ventana pueda enseñar el avance. Se pasa
/// como función y no como canal para no obligar a quien llama a montar hilos si no los quiere.
///
/// La descarga va a un fichero temporal y **solo al terminar** se descomprime: si se corta la
/// conexión, no queda nada a medias en la carpeta de las herramientas.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si falla la red, el disco, la descompresión o la
/// instalación.
pub fn instalar(avisar: &mut dyn FnMut(Progreso)) -> Result<PathBuf, Error> {
    let binarios = crate::ubicacion::carpeta_de_binarios().map_err(Error::Ubicacion)?;
    std::fs::create_dir_all(&binarios)?;

    let temporal = binarios.join(format!("{}.parcial", paquete()));
    descargar(&url_de_descarga(), &temporal, avisar)?;

    avisar(Progreso::Descomprimiendo);
    let carpeta_temporal = binarios.join("descomprimido");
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
fn descargar(url: &str, destino: &Path, avisar: &mut dyn FnMut(Progreso)) -> Result<(), Error> {
    let cliente = reqwest::blocking::Client::builder()
        .user_agent(concat!("ultra-suite/", env!("CARGO_PKG_VERSION")))
        .build()?;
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
/// El `.tar.xz` se descomprime primero a un fichero temporal y se abre después: `lzma-rs`
/// trabaja sobre lectores y escritores, y encadenarlo con `tar` sin pasar por disco exigiría un
/// hilo extra para no bloquear. El paquete son unos cientos de megas, así que el paso por disco
/// es el precio más barato.
#[cfg(unix)]
fn descomprimir(paquete: &Path, destino: &Path) -> Result<(), Error> {
    let mut entrada = std::io::BufReader::new(File::open(paquete)?);
    let temporal = destino.join("paquete.tar");
    let mut salida = std::io::BufWriter::new(File::create(&temporal)?);
    lzma_rs::xz_decompress(&mut entrada, &mut salida)
        .map_err(|error| Error::Paquete(format!("{error:?}")))?;
    salida.flush()?;
    drop(salida);

    let mut archivo = tar::Archive::new(File::open(&temporal)?);
    archivo
        .unpack(destino)
        .map_err(|error| Error::Paquete(error.to_string()))?;
    let _ = std::fs::remove_file(&temporal);
    Ok(())
}

/// Busca `ffmpeg` y `ffprobe` en lo descomprimido y los deja en la carpeta de binarios.
///
/// No se copia la estructura del paquete entera a propósito: dentro hay documentación y
/// bibliotecas que no se usan, y dejar solo los dos ejecutables hace que la carpeta se pueda
/// mirar sin ruido y que borrarla sea empezar de cero de verdad.
fn colocar(descomprimido: &Path, binarios: &Path) -> Result<PathBuf, Error> {
    let ffmpeg = buscar(descomprimido, nombre_ffmpeg()).ok_or(Error::SinBinario("ffmpeg"))?;
    let ffprobe = buscar(descomprimido, nombre_ffprobe()).ok_or(Error::SinBinario("ffprobe"))?;

    let destino_ffmpeg = binarios.join(nombre_ffmpeg());
    let destino_ffprobe = binarios.join(nombre_ffprobe());
    // Se copia a un nombre temporal y se renombra: así un fallo a medias no deja un ffmpeg a
    // medio escribir que parezca bueno.
    for (origen, destino) in [(&ffmpeg, &destino_ffmpeg), (&ffprobe, &destino_ffprobe)] {
        let parcial = destino.with_extension("parcial");
        std::fs::copy(origen, &parcial)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let permisos = std::fs::Permissions::from_mode(0o755);
            std::fs::set_permissions(&parcial, permisos)?;
        }
        std::fs::rename(&parcial, destino)?;
    }
    Ok(destino_ffmpeg)
}

/// Busca un fichero por nombre a cualquier profundidad.
///
/// Es `pub(crate)` porque whisper.cpp se busca igual: sus paquetes también meten el ejecutable
/// dentro de una carpeta con el nombre de la versión.
pub(crate) fn buscar(carpeta: &Path, nombre: &str) -> Option<PathBuf> {
    let entradas = std::fs::read_dir(carpeta).ok()?;
    let mut subcarpetas = Vec::new();
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        if ruta.is_dir() {
            subcarpetas.push(ruta);
        } else if ruta.file_name().and_then(|n| n.to_str()) == Some(nombre) {
            return Some(ruta);
        }
    }
    subcarpetas.into_iter().find_map(|sub| buscar(&sub, nombre))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_paquete_es_el_de_la_plataforma_y_sin_xz_en_windows() {
        // El paquete decide el descompresor. Si en Windows se pidiera el @@.tar.xz@@, habría que
        // traer un descompresor de xz que no hace falta allí.
        let paquete = paquete();
        if cfg!(windows) {
            assert!(paquete.ends_with(".zip"), "{paquete}");
        } else {
            assert!(paquete.ends_with(".tar.xz"), "{paquete}");
        }
        assert!(
            paquete.contains("win64") || paquete.contains("linux64"),
            "{paquete}"
        );
        assert!(paquete.contains("gpl"), "sin códecs: {paquete}");
    }

    #[test]
    fn la_direccion_cuelga_de_la_base() {
        let url = url_de_descarga();
        assert!(url.starts_with(BASE), "{url}");
        assert!(url.ends_with(paquete()), "{url}");
    }

    #[test]
    fn sin_instalar_no_se_dice_que_lo_este() {
        // Esta prueba no puede exigir «no está instalado»: en un equipo donde el usuario ya
        // pulsó el botón, lo está. Lo que se comprueba es que la respuesta no miente: si dice
        // que está, los dos ejecutables tienen que existir de verdad.
        if esta_instalado() {
            assert!(ejecutable(&ffmpeg_instalado().expect("hay ruta")));
            assert!(ejecutable(&ffprobe_instalado().expect("hay ruta")));
        }
    }

    #[test]
    fn un_fichero_que_no_esta_no_se_da_por_ejecutable() {
        assert!(!ejecutable(Path::new("no-existe-esta-herramienta")));
    }

    #[test]
    fn se_encuentra_un_binario_en_cualquier_profundidad() {
        // Los paquetes meten los ejecutables dentro de una carpeta con el nombre de la versión,
        // así que buscarlos solo en la raíz no los encontraría nunca.
        // La carpeta de pruebas va dentro de @@target@@ y no en la temporal del sistema: en un
        // proceso de integridad baja —como el que ejecuta estas pruebas en algunos entornos—
        // escribir en @@%TEMP%@@ se rechaza con «acceso denegado», porque su etiqueta es media
        // y no se puede escribir hacia arriba. Dentro de @@target@@ siempre se puede, y no se
        // ensucia nada que no sea ya desechable.
        let base =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/pruebas-ultra-tools-buscar");
        let dentro = base.join("paquete-1.2").join("bin");
        std::fs::create_dir_all(&dentro).expect("se puede crear");
        std::fs::write(dentro.join("ffmpeg-de-prueba"), b"x").expect("se puede escribir");
        let hallado = buscar(&base, "ffmpeg-de-prueba");
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(hallado, Some(dentro.join("ffmpeg-de-prueba")));
    }

    /// Descarga FFmpeg de verdad y comprueba que queda instalado y ejecutable.
    ///
    /// Está marcada como ignorada **a propósito**: son unos cientos de megas y la integración
    /// continua no tiene por qué bajarlos en cada cambio. Se ejecuta a mano cuando se toca este
    /// módulo:
    ///
    /// ```text
    /// cargo test -p ultra-tools -- --ignored --nocapture
    /// ```
    ///
    /// Y cuando corre, se comprueba lo que importa: que la descarga termina, que los dos
    /// ejecutables están donde se espera, y que responden a `-version`.
    #[test]
    #[ignore = "descarga cientos de megas; se ejecuta a mano"]
    fn descarga_real_e_instalacion() {
        let mut ultimo = String::new();
        let mut hubo_avance = false;
        let ruta = instalar(&mut |progreso| match progreso {
            Progreso::Descargando { total } => {
                ultimo = format!("descargando, total {total:?}");
            }
            Progreso::Avance { hechos, total } => {
                hubo_avance = true;
                // Un aviso cada 32 MiB: imprimir cada trozo de 64 KiB convertiría la salida en
                // una lista ilegible. Se compara con el múltiplo anterior usando división, y no
                // restando, que en el primer trozo se saldría por abajo.
                let bloque = 32 * 1024 * 1024;
                let anterior = hechos.saturating_sub(1);
                if hechos / bloque != anterior / bloque {
                    match total {
                        Some(total) => println!("  ... {hechos} de {total} bytes"),
                        None => println!("  ... {hechos} bytes"),
                    }
                }
            }
            Progreso::Descomprimiendo => println!("  descomprimiendo"),
            Progreso::Instalado(ruta) => println!("  instalado en {}", ruta.display()),
        })
        .unwrap_or_else(|error| panic!("la instalación falló: {error} (último aviso: {ultimo})"));

        assert!(hubo_avance, "no hubo ningún aviso de avance");
        assert!(ruta.exists(), "no está {}", ruta.display());
        assert!(esta_instalado(), "no se da por instalado");

        // Y que respondan de verdad, que es lo único que demuestra que el binario sirve.
        let salida = std::process::Command::new(&ruta)
            .arg("-version")
            .output()
            .expect("se puede ejecutar");
        let texto = String::from_utf8_lossy(&salida.stdout);
        assert!(salida.status.success(), "salió con error");
        assert!(
            texto.contains("ffmpeg version"),
            "no parece ffmpeg: {texto}"
        );
        println!("  {}", texto.lines().next().unwrap_or(""));
    }
}
