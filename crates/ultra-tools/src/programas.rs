//! Buscar programas en el PATH y preguntarles si responden.
//!
//! # Por qué no basta con que el fichero exista
//!
//! Un ejecutable en el PATH puede estar roto, ser de otra arquitectura o ser un envoltorio que
//! no hace nada. La única prueba de que una herramienta está disponible es **ejecutarla** y
//! mirar si contesta lo que tiene que contestar: eso es lo que hacen «responde» y quien lo usa.
//!
//! # Windows y los guiones
//!
//! En Windows el PATH no lleva solo .exe: scoop es un .cmd y choco puede estar detrás de un
//! envoltorio. Por eso la búsqueda mira PATHEXT —lo que el sistema considera ejecutable— y las
//! órdenes se construyen con «ordenar», que sabe que un .cmd hay que lanzarlo con «cmd /c»
//! (Rust no ejecuta guiones por su cuenta desde la corrección de seguridad de 2024).
use std::path::{Path, PathBuf};
use std::process::Command;

/// De dónde salió un ejecutable que se encontró.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    /// De la carpeta de herramientas de la aplicación.
    CarpetaDeLaApp,
    /// Del PATH del sistema, que es el efectivo: usuario y máquina.
    Path,
    /// De la ruta que el usuario ya tenía configurada (solo whisper.cpp, que la guardaba).
    Configurado,
}

/// Un ejecutable que se encontró, con la procedencia.
///
/// La procedencia importa: no es lo mismo «está instalado por nosotros» que «está en el PATH del
/// sistema». Lo primero se puede borrar desde la aplicación; lo segundo es del usuario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hallazgo {
    /// El ejecutable.
    pub ruta: PathBuf,
    /// De dónde salió.
    pub origen: Origen,
}

/// Las extensiones que Windows considera ejecutables, de la variable del sistema.
#[cfg(windows)]
fn extensiones() -> Vec<String> {
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    pathext
        .split(';')
        .filter(|extension| !extension.trim().is_empty())
        .map(|extension| extension.trim().to_ascii_lowercase())
        .collect()
}

/// Los nombres que puede tener el ejecutable, probando primero el nombre tal cual.
#[cfg(windows)]
fn candidatos(nombre: &str) -> Vec<String> {
    let mut nombres = vec![nombre.to_string()];
    for extension in extensiones() {
        nombres.push(format!("{nombre}{extension}"));
    }
    nombres
}

/// Los nombres que puede tener el ejecutable. En Unix, el nombre tal cual.
#[cfg(not(windows))]
fn candidatos(nombre: &str) -> Vec<String> {
    vec![nombre.to_string()]
}

/// Busca un ejecutable en el PATH de este proceso.
///
/// El PATH del proceso es el **efectivo**: lo que el sistema resolvió al arrancar, es decir el
/// del usuario **y** el de la máquina. Leer solo la clave del usuario del registro dejaría fuera
/// lo que instala el sistema —en este equipo, FFmpeg está en el PATH de máquina— y se concluiría
/// que falta lo que está delante.
#[must_use]
pub fn buscar_en_el_path(nombre: &str) -> Option<PathBuf> {
    let camino = std::env::var_os("PATH")?;
    for carpeta in std::env::split_paths(&camino) {
        if carpeta.as_os_str().is_empty() {
            continue;
        }
        for candidato in candidatos(nombre) {
            let ruta = carpeta.join(candidato);
            if crate::ffmpeg::ejecutable(&ruta) {
                return Some(ruta);
            }
        }
    }
    None
}

/// La orden para lanzar un programa, sabiendo lo que hay que envolver en Windows.
#[must_use]
pub fn ordenar(ruta: &Path) -> Command {
    #[cfg(windows)]
    {
        let extension = ruta
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        if matches!(extension.as_deref(), Some("cmd" | "bat")) {
            let mut orden = Command::new("cmd");
            orden.arg("/c").arg(ruta);
            return orden;
        }
    }
    Command::new(ruta)
}

/// Ejecuta el programa con esos argumentos y dice si contesta lo que se espera.
///
/// Se mira la salida estándar **y** la de error: hay programas que escriben su ayuda en la
/// segunda, y ffmpeg escribe los avisos ahí.
#[must_use]
pub fn responde(ruta: &Path, argumentos: &[&str], esperado: &str) -> bool {
    let Ok(salida) = ordenar(ruta).args(argumentos).output() else {
        return false;
    };
    let texto = format!(
        "{}\n{}",
        String::from_utf8_lossy(&salida.stdout),
        String::from_utf8_lossy(&salida.stderr)
    );
    salida.status.success() && texto.to_lowercase().contains(&esperado.to_lowercase())
}

/// Las primeras líneas de una salida, ya en texto.
#[must_use]
pub fn primeras_lineas(datos: &[u8], cuantas: usize) -> String {
    let texto = String::from_utf8_lossy(datos);
    texto
        .lines()
        .filter(|linea| !linea.trim().is_empty())
        .take(cuantas)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_programa_que_no_esta_no_se_encuentra() {
        // El nombre es imposible a propósito: si esto encontrara algo, la búsqueda estaría
        // devolviendo cualquier cosa.
        assert_eq!(
            buscar_en_el_path("no-existe-este-programa-seguro-12345"),
            None
        );
    }

    #[test]
    fn un_programa_que_no_responde_se_dice_que_no() {
        // Un fichero de texto no contesta lo que se espera, aunque exista y sea ejecutable.
        let base =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/pruebas-ultra-programas");
        std::fs::create_dir_all(&base).expect("se puede crear");
        let falso = base.join("falso-para-la-prueba");
        std::fs::write(&falso, b"no soy un programa").expect("se puede escribir");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&falso, std::fs::Permissions::from_mode(0o755))
                .expect("se puede dar permiso");
        }
        assert!(!responde(&falso, &["--version"], "lo que sea"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
