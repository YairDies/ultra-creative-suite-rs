//! Dónde vive la configuración cuando nadie dice otra cosa.
//!
//! Parece un detalle y no lo es: el daemon y la ventana tienen que mirar **el mismo**
//! fichero, y la ruta no puede depender del directorio desde el que se lanzaron. Un
//! `ultra-ai.toml` relativo al directorio actual funciona al probar desde una consola y
//! falla en cuanto algo se abre desde la bandeja del sistema o desde el Explorador, donde
//! ese directorio es cualquiera.
//!
//! Por eso hay una ruta de usuario de verdad:
//!
//! * **Windows**: `%APPDATA%\ultra-ai\ultra-ai.toml`
//! * **Linux y macOS**: `$XDG_CONFIG_HOME/ultra-ai/ultra-ai.toml`, o
//!   `~/.config/ultra-ai/ultra-ai.toml` si no está definida.
use std::path::PathBuf;
/// El nombre del fichero.
pub const NOMBRE: &str = "ultra-ai.toml";
/// La carpeta donde vive la configuración de este usuario.
///
/// Devuelve `None` solo si el sistema no dice dónde está su carpeta de configuración, que
/// es un caso raro; quien llama decide entonces qué hacer en vez de recibir una ruta
/// inventada.
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    // Windows: APPDATA. Es la carpeta por usuario y por máquina que el sistema ya usa para
    // esto, así que sale de las copias de seguridad y de las políticas de perfil solas.
    #[cfg(windows)]
    {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("ultra-ai"))
    }

    // Linux y macOS: XDG_CONFIG_HOME, y si no está, ~/.config, que es lo que dice la
    // especificación de directorios base.
    #[cfg(not(windows))]
    {
        if let Some(base) = std::env::var_os("XDG_CONFIG_HOME")
            && !base.is_empty()
        {
            return Some(PathBuf::from(base).join("ultra-ai"));
        }
        let hogar = std::env::var_os("HOME")?;
        Some(PathBuf::from(hogar).join(".config").join("ultra-ai"))
    }
}
/// La ruta del fichero de configuración por defecto.
#[must_use]
pub fn ruta_por_defecto() -> Option<PathBuf> {
    carpeta().map(|carpeta| carpeta.join(NOMBRE))
}
/// La ruta que hay que usar, con el respaldo del directorio actual.
///
/// Si el sistema no dice dónde está su carpeta de configuración se usa `ultra-ai.toml` en
/// el directorio actual: no es lo ideal, pero es mejor que no arrancar, y el daemon lo dice
/// en voz alta al empezar.
#[must_use]
pub fn ruta_efectiva() -> PathBuf {
    ruta_por_defecto().unwrap_or_else(|| PathBuf::from(NOMBRE))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_ruta_acaba_en_el_nombre_del_fichero() {
        // Lo que importa del camino es que las dos partes (daemon y ventana) lleguen al
        // MISMO fichero: si una usara otra carpeta, se guardaría donde nadie lee.
        if let Some(ruta) = ruta_por_defecto() {
            assert_eq!(ruta.file_name().and_then(|n| n.to_str()), Some(NOMBRE));
            assert_eq!(
                ruta.parent().and_then(|p| p.file_name()),
                Some("ultra-ai".as_ref())
            );
        }
    }

    #[test]
    fn la_ruta_efectiva_nunca_es_vacia() {
        assert!(!ruta_efectiva().as_os_str().is_empty());
    }
}
