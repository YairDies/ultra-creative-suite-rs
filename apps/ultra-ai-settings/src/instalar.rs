//! Instalar una herramienta de una vez: el método elegido, la orden, y su carpeta al PATH.
//!
//! # Por qué vive aquí
//!
//! Porque toca dos cosas de la aplicación: la descarga propia, que está en `ultra-tools`, y la
//! escritura del PATH del usuario, que está en `entorno`. Y no vive en la ventana porque habría
//! que escribirlo dos veces —una por toolkit— y las dos copias se separarían a la primera
//! corrección. Aquí no hay ni un widget: entra un método y sale un hecho con datos, sin texto
//! traducido, para que cada ventana componga el mensaje en su idioma.
use std::path::{Path, PathBuf};

use ultra_tools::instaladores::{self, Instalador, Que};
use ultra_tools::ubicacion;

use crate::entorno::{self, ResumenDelPath};

/// Cómo se instala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metodo {
    /// Con una herramienta del sistema que ya está instalada.
    Herramienta(Instalador),
    /// Con la descarga que hace la propia aplicación, sin tocar el sistema.
    Descarga,
}

/// Lo que se ofrece, en orden: primero las herramientas que hay, y al final la descarga.
///
/// La descarga va **siempre**, aunque haya cinco herramientas: es el camino que no depende de
/// nadie y el que ya funcionaba. Y no se ofrece ninguna herramienta que no esté de verdad en el
/// equipo, porque elegirla sería perder el tiempo con un comando que se sabe que falla.
#[must_use]
pub fn opciones(que: Que) -> Vec<Metodo> {
    let mut lista: Vec<Metodo> = instaladores::disponibles(que)
        .into_iter()
        .map(Metodo::Herramienta)
        .collect();
    lista.push(Metodo::Descarga);
    lista
}

/// Lo que quedó de una instalación, ya como datos.
#[derive(Debug, Clone)]
pub struct Hecho {
    /// Si se instaló y, cuando no, el motivo en palabras.
    pub instalado: Result<(), String>,
    /// La orden que se intentó, o la dirección de la que se descargó.
    pub comando: String,
    /// Dónde quedó el ejecutable, si se encontró después.
    pub hallado: Option<PathBuf>,
    /// Lo que pasó con el PATH, si hubo algo que contar.
    pub path: Option<Result<ResumenDelPath, String>>,
}

/// Deja la carpeta del ejecutable en el PATH del usuario, si no está ya en el efectivo.
///
/// **Si ya resuelve, no se toca nada.** En este equipo FFmpeg está en el PATH de máquina: su
/// carpeta no está en el del usuario, pero tampoco hace falta que esté, y añadirla sería una
/// entrada duplicada en el PATH efectivo que nadie ha pedido.
#[must_use]
pub fn dejar_en_el_path(ejecutable: &Path) -> Option<Result<ResumenDelPath, String>> {
    let carpeta = ejecutable.parent()?;
    if carpeta.as_os_str().is_empty() {
        // Un nombre suelto —lo que devuelve una búsqueda en el PATH— no dice dónde poner nada.
        return None;
    }
    if entorno::carpeta_en_el_path(carpeta) {
        return Some(Ok(ResumenDelPath::ya_estaba(carpeta)));
    }
    Some(entorno::anadir_carpeta_al_path(carpeta))
}

/// Hace todo: instala con ese método, busca el ejecutable y deja su carpeta en el PATH.
///
/// `avisar` recibe el avance de la descarga propia; las herramientas del sistema no lo dan, y por
/// eso no se llama nunca en ese camino.
#[must_use]
pub fn con(
    que: Que,
    metodo: Metodo,
    avisar: &mut dyn FnMut(ultra_tools::ffmpeg::Progreso),
) -> Hecho {
    // El resultado y el comando se calculan **juntos**: el comando es lo que se enseña cuando
    // falla, y separarlos dejaría un camino sin rellenar.
    let (instalado, comando): (Result<(), String>, String) = match metodo {
        Metodo::Herramienta(instalador) => match instaladores::ejecutar(instalador, que) {
            Ok(orden) => (Ok(()), orden.como_texto()),
            Err(instaladores::Fallo::NoDisponible(nombre)) => (
                Err(format!("no está instalado en este equipo: {nombre}")),
                nombre.to_string(),
            ),
            Err(instaladores::Fallo::Fallo {
                comando: orden,
                motivo,
            }) => (Err(motivo), orden),
        },
        Metodo::Descarga => {
            let direccion = match que {
                Que::Ffmpeg => ultra_tools::ffmpeg::url_de_descarga(),
                Que::WhisperCpp => ultra_tools::whisper_cpp::PAGINA.to_string(),
            };
            let resultado = match que {
                Que::Ffmpeg => ultra_tools::ffmpeg::instalar(avisar)
                    .map(|_| ())
                    .map_err(|error| error.to_string()),
                Que::WhisperCpp => ultra_tools::whisper_cpp::instalar(avisar)
                    .map(|_| ())
                    .map_err(|error| error.to_string()),
            };
            (resultado, direccion)
        }
    };

    // Se busca **después**, y no se da por hecho que esté donde se pidió: scoop instala en su
    // carpeta, winget en la suya y chocolatey en la suya, y ninguna de las tres la elige el
    // usuario. Lo único que dice la verdad es volver a buscar.
    let hallado = match que {
        Que::Ffmpeg => ultra_tools::ffmpeg::ubicacion().map(|hallazgo| hallazgo.ruta),
        Que::WhisperCpp => ultra_tools::whisper_cpp::ubicacion(None).map(|hallazgo| hallazgo.ruta),
    };
    let path = hallado.as_deref().and_then(dejar_en_el_path);

    Hecho {
        instalado,
        comando,
        hallado,
        path,
    }
}

/// La carpeta de datos de la aplicación, para poder decir dónde se guarda la copia del PATH.
#[must_use]
pub fn carpeta_de_datos() -> Option<PathBuf> {
    ubicacion::carpeta_de_datos().ok()
}
