//! Guardado de la configuración de los proveedores.
//!
//! ## Qué se guarda y qué no
//!
//! El fichero lleva solo lo **público**: la dirección, los modelos y la cuenta.
//! La clave de API no aparece nunca aquí, ni siquiera cifrada: vive en el almacén
//! de credenciales del sistema. Así, copiar la carpeta de configuración no se
//! lleva las claves, que es justo lo que se quiere.
//!
//! El fichero es JSON porque se lee y se escribe a mano cuando hay que depurar
//! algo, y porque no necesita nada que no esté ya en el proyecto.

use crate::config::{ProviderConfig, ProviderKind};
use crate::error::AiError;
use std::fs;
use std::path::{Path, PathBuf};

/// Nombre del fichero de configuración.
pub const SETTINGS_FILE: &str = "providers.json";

/// Carpeta de datos de la aplicación dentro del perfil del usuario.
///
/// Es la misma que usa el guardado del idioma, para no repartir la configuración
/// en dos sitios.
const APP_FOLDER: &str = "UltraCaptions";

/// Ruta del fichero de configuración.
///
/// En Windows es `%LOCALAPPDATA%\UltraCaptions\providers.json`; en Linux sigue el
/// estándar del escritorio, con `~/.config` por defecto.
pub fn settings_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);

    #[cfg(not(windows))]
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };

    Some(base.join(APP_FOLDER).join(SETTINGS_FILE))
}

/// Lee la configuración guardada.
///
/// Si el fichero no existe se devuelve la configuración por defecto, que es el
/// estado normal la primera vez. Un fichero ilegible sí es un error: significa
/// que alguien lo tocó, y callarlo dejaría a la aplicación usando unos ajustes
/// que no son los que hay escritos.
pub fn load() -> Result<ProviderConfig, AiError> {
    match settings_path() {
        Some(path) => load_from(&path),
        None => Ok(ProviderConfig::for_kind(ProviderKind::LocalWhisper)),
    }
}

/// Lee la configuración de una ruta concreta.
pub fn load_from(path: &Path) -> Result<ProviderConfig, AiError> {
    if !path.exists() {
        return Ok(ProviderConfig::for_kind(ProviderKind::LocalWhisper));
    }

    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(ProviderConfig::for_kind(ProviderKind::LocalWhisper));
    }

    serde_json::from_str(&text).map_err(|error| AiError::NotConfigured(error.to_string()))
}

/// Guarda la configuración con la ruta habitual.
pub fn save(config: &ProviderConfig) -> Result<(), AiError> {
    let Some(path) = settings_path() else {
        return Err(AiError::NotConfigured(
            "no se pudo determinar la carpeta de configuración del usuario".to_string(),
        ));
    };

    save_to(&path, config)
}

/// Guarda la configuración en una ruta concreta.
pub fn save_to(path: &Path, config: &ProviderConfig) -> Result<(), AiError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let text = serde_json::to_string_pretty(config)
        .map_err(|error| AiError::NotConfigured(error.to_string()))?;

    fs::write(path, text)?;
    Ok(())
}
