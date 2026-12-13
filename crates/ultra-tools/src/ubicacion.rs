//! Dónde viven las herramientas que la suite se descarga.
//!
//! Las dos plataformas tienen su sitio para los datos de una aplicación, y se respetan:
//!
//! * **Windows**: `%LOCALAPPDATA%\ultra-suite\bin`, que es donde el sistema espera los datos
//!   de una aplicación de usuario. Se usa `LOCALAPPDATA` y no `APPDATA` —la misma
//!   distinción que hace el fichero de idioma—: una herramienta descargada no es una
//!   preferencia que haya que sincronizar entre equipos.
//! * **Linux**: `$XDG_DATA_HOME/ultra-suite/bin`, con `~/.local/share` por defecto. Es el
//!   directorio que el estándar de escritorio reserva para los datos de la aplicación.
//!
//! No se instala nada en el sistema ni se tocan variables de entorno: hace falta permiso de
//! administrador para eso, y una aplicación de escritorio no debe pedirlo para bajar una
//! herramienta que solo ella usa.
use std::path::{Path, PathBuf};

/// El nombre de la carpeta de la suite dentro de los datos del usuario.
pub const CARPETA: &str = "ultra-suite";

/// La variable que puede fijar la carpeta de datos a mano.
///
/// Sirve para dos cosas: una instalación **portátil**, que se lleva sus herramientas en su propia
/// carpeta sin tocar los datos del usuario, y poder **probar la descarga de verdad** en un
/// entorno donde la carpeta habitual no es escribible —un proceso con integridad baja no puede
/// escribir en @@%LOCALAPPDATA%@@, porque su etiqueta es media—.
pub const VARIABLE: &str = "ULTRA_SUITE_DATOS";

/// La carpeta de datos de la suite, si el sistema dice dónde está.
///
/// # Errors
///
/// Devuelve el motivo si no se puede saber: sin ella no se puede descargar nada, y callarlo
/// dejaría al usuario con un botón que no hace nada.
pub fn carpeta_de_datos() -> Result<PathBuf, String> {
    // Lo que diga la variable manda: es una decisión explícita de quien lanza la aplicación.
    if let Some(fijada) = std::env::var_os(VARIABLE).filter(|valor| !valor.is_empty()) {
        return Ok(PathBuf::from(fijada));
    }

    #[cfg(windows)]
    {
        let base = std::env::var_os("LOCALAPPDATA")
            .ok_or("no sé dónde están tus datos: falta LOCALAPPDATA")?;
        Ok(PathBuf::from(base).join(CARPETA))
    }

    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .filter(|valor| !valor.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|casa| PathBuf::from(casa).join(".local").join("share"))
            })
            .ok_or("no sé dónde están tus datos: faltan XDG_DATA_HOME y HOME")?;
        Ok(base.join(CARPETA))
    }
}

/// La carpeta donde se instalan los ejecutables de las herramientas.
///
/// # Errors
///
/// Devuelve el motivo si no se puede saber cuál es.
pub fn carpeta_de_binarios() -> Result<PathBuf, String> {
    Ok(carpeta_de_datos()?.join("bin"))
}

/// La carpeta de modelos que le toca a un motor, si se sabe cuál es.
///
/// **Junto al motor**, en su subcarpeta `models`, y esto no es una preferencia: es la convención
/// de whisper.cpp. Su `--model` por defecto es `models/ggml-base.en.bin`, **relativo a la carpeta
/// desde la que se ejecuta**, así que el motor espera sus pesos ahí; además así los modelos viajan
/// con quien los usa. Medido el 13 de diciembre de 2026: los 2,9 GB del Large v3 estaban en el
/// disco del sistema mientras el motor vivía en otro.
///
/// Sin motor —todavía no se ha elegido ninguno— cae en la carpeta de datos de la aplicación, que
/// es donde estaban antes y sigue siendo un sitio válido. Se prefiere eso a no dejar descargar
/// nada hasta tener motor.
///
/// # Errors
///
/// Devuelve el motivo si no hay ni motor ni carpeta de datos, que es el único caso en que no se
/// puede saber dónde escribir.
pub fn carpeta_de_modelos(motor: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(carpeta) = motor
        .and_then(Path::parent)
        .filter(|carpeta| !carpeta.as_os_str().is_empty())
    {
        return Ok(carpeta.join(ultra_ai_config::CARPETA_DE_MODELOS));
    }

    Ok(carpeta_de_datos()?.join(CARPETA_DE_MODELOS_POR_DEFECTO))
}

/// Cómo se llama la carpeta de modelos cuando no hay motor.
///
/// En minúscula y en el idioma del proyecto, a diferencia de `models` del motor: aquella es una
/// convención de fuera y esta la pusimos nosotros.
const CARPETA_DE_MODELOS_POR_DEFECTO: &str = "modelos";

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_carpeta_cuelga_de_los_datos_del_usuario() {
        // Lo importante es que sea una carpeta de datos y no una del sistema: si acabara en
        // `Program Files` o en `/usr`, escribir ahí pediría permisos que no se quieren.
        let carpeta = carpeta_de_datos().expect("el entorno de prueba lo define");
        assert!(carpeta.ends_with(CARPETA), "{}", carpeta.display());
        assert!(
            carpeta.components().count() >= 2,
            "demasiado arriba: {}",
            carpeta.display()
        );
    }

    #[test]
    fn los_binarios_y_los_modelos_no_se_mezclan() {
        let bin = carpeta_de_binarios().expect("hay carpeta");
        let modelos = carpeta_de_modelos(None).expect("hay carpeta");
        assert_ne!(bin, modelos);
        assert!(bin.ends_with("bin"));
        // Los dos cuelgan del mismo sitio: una sola carpeta que borrar si hay que empezar de
        // cero.
        assert_eq!(bin.parent(), modelos.parent());
    }

    #[test]
    fn con_motor_los_modelos_van_junto_al_motor() {
        // Es la decisión que se tomó midiendo, y el caso real que la motivó: el motor en G: y
        // los modelos en el disco del sistema.
        let con_motor =
            carpeta_de_modelos(Some(Path::new("G:/motor/whisper-cli.exe"))).expect("se sabe dónde");
        assert_eq!(
            con_motor,
            PathBuf::from("G:/motor").join(ultra_ai_config::CARPETA_DE_MODELOS)
        );

        // Un nombre suelto —el motor buscado en el PATH— no dice dónde poner nada: se cae al
        // respaldo en vez de inventarse una carpeta relativa.
        let sin_carpeta = carpeta_de_modelos(Some(Path::new("whisper-cli"))).expect("hay respaldo");
        assert_eq!(sin_carpeta, carpeta_de_modelos(None).expect("hay respaldo"));
    }
}
