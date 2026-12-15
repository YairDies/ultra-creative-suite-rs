//! Los instaladores del sistema: winget, choco, scoop, apt y snap.
//!
//! # Por qué existe esto
//!
//! La única forma que había de traer FFmpeg o whisper.cpp era bajarlos a la carpeta de datos de
//! la aplicación. En un equipo con un gestor de paquetes eso es bajar cientos de megas que el
//! sistema pone mejor: el paquete queda administrado, actualizable y **en el PATH**, que es
//! justo lo que hace que la aplicación lo encuentre sin que nadie le diga dónde.
//!
//! # Solo se ofrece lo que está
//!
//! Cada herramienta se comprueba en el PATH antes de ofrecerla, y en Debian y Ubuntu se comprueba
//! además que el paquete exista de verdad (`apt-cache policy`): ofrecer un comando que se sabe que
//! va a fallar es peor que no ofrecer nada, porque el usuario lo elige y pierde el tiempo.
//!
//! # Sin interacción, y con el comando a la vista si falla
//!
//! Todas las órdenes llevan sus banderas de «sí a todo». Cuando una falla —chocolatey necesita
//! administrador, por ejemplo— el error lleva **el comando que se intentó** y el motivo que dio
//! la herramienta, que es lo único que permite arreglarlo.
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::programas;

/// Qué se quiere instalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Que {
    /// FFmpeg, para leer audio y vídeo.
    Ffmpeg,
    /// whisper.cpp, el motor de transcripción local.
    WhisperCpp,
}

impl Que {
    /// El nombre del ejecutable que se busca en el PATH.
    #[must_use]
    pub fn ejecutable(self) -> &'static str {
        match self {
            Self::Ffmpeg => crate::ffmpeg::nombre_ffmpeg(),
            Self::WhisperCpp => crate::whisper_cpp::nombre_binario(),
        }
    }

    /// El nombre del paquete en Debian y Ubuntu.
    #[must_use]
    pub fn paquete_en_apt(self) -> &'static str {
        match self {
            Self::Ffmpeg => "ffmpeg",
            Self::WhisperCpp => "whisper.cpp",
        }
    }
}

/// Una herramienta del sistema que sabe instalar programas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instalador {
    /// winget, el gestor de paquetes de Windows.
    Winget,
    /// Chocolatey. Necesita administrador para instalar, y se dice cuando falla.
    Choco,
    /// Scoop, que instala en la carpeta del usuario y sin administrador.
    Scoop,
    /// apt, el de Debian y Ubuntu. Se lanza con sudo si no se es administrador.
    Apt,
    /// snap.
    Snap,
}

impl Instalador {
    /// Todos, en el orden en que se ofrecen: primero los que no piden administrador.
    pub const TODOS: [Self; 5] = [
        Self::Scoop,
        Self::Winget,
        Self::Choco,
        Self::Snap,
        Self::Apt,
    ];

    /// Cómo se llama, que es también lo que se lee en el diálogo. No se traduce: es su nombre.
    #[must_use]
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Winget => "winget",
            Self::Choco => "choco",
            Self::Scoop => "scoop",
            Self::Apt => "apt",
            Self::Snap => "snap",
        }
    }

    /// El programa que se busca en el PATH para saber si la herramienta está.
    fn programa(self) -> &'static str {
        match self {
            Self::Winget => "winget",
            Self::Choco => "choco",
            Self::Scoop => "scoop",
            Self::Apt => "apt-get",
            Self::Snap => "snap",
        }
    }

    /// Si esta herramienta sabe instalar lo que se pide, en esta plataforma.
    ///
    /// winget y choco, en sus catálogos, tienen FFmpeg y **no** whisper.cpp; scoop tiene los dos.
    /// En Linux, apt solo si el paquete existe de verdad y snap para los dos.
    #[must_use]
    fn ofrece(self, que: Que) -> bool {
        match self {
            Self::Winget | Self::Choco => cfg!(windows) && que == Que::Ffmpeg,
            Self::Scoop => cfg!(windows),
            Self::Snap => !cfg!(windows),
            Self::Apt => !cfg!(windows) && paquete_en_apt(que),
        }
    }

    /// Los argumentos de la instalación, sin el programa.
    ///
    /// Todos llevan la bandera de «sí a todo» de su herramienta: sin ella la orden se queda
    /// esperando una confirmación que nadie va a teclear, y desde una ventana eso es un cuelgue
    /// silencioso.
    fn argumentos(self, que: Que) -> Vec<String> {
        match (self, que) {
            (Self::Winget, Que::Ffmpeg) => vec![
                "install".to_string(),
                "--exact".to_string(),
                "--id".to_string(),
                "Gyan.FFmpeg".to_string(),
                "--accept-source-agreements".to_string(),
                "--accept-package-agreements".to_string(),
                "--disable-interactivity".to_string(),
            ],
            (Self::Choco, Que::Ffmpeg) => vec![
                "install".to_string(),
                "ffmpeg".to_string(),
                "-y".to_string(),
                "--no-progress".to_string(),
            ],
            (Self::Scoop, Que::Ffmpeg) => vec!["install".to_string(), "ffmpeg".to_string()],
            (Self::Scoop, Que::WhisperCpp) => {
                vec!["install".to_string(), "whisper-cpp".to_string()]
            }
            (Self::Apt, _) => vec![
                "install".to_string(),
                "-y".to_string(),
                que.paquete_en_apt().to_string(),
            ],
            (Self::Snap, Que::Ffmpeg) => vec!["install".to_string(), "ffmpeg".to_string()],
            (Self::Snap, Que::WhisperCpp) => vec!["install".to_string(), "whisper-cpp".to_string()],
            // Las combinaciones que no se ofrecen no llegan aquí: disponibles() las filtra antes.
            (Self::Winget | Self::Choco, Que::WhisperCpp) => Vec::new(),
        }
    }
}

/// Lo que puede salir mal al instalar.
#[derive(Debug, thiserror::Error)]
pub enum Fallo {
    /// La herramienta no está en este equipo.
    #[error("no está instalado en este equipo: {0}")]
    NoDisponible(&'static str),
    /// La herramienta está, pero la instalación falló.
    #[error("{comando} falló: {motivo}")]
    Fallo {
        /// La orden que se intentó, entera.
        comando: String,
        /// Lo que contestó la herramienta.
        motivo: String,
    },
}

/// Una orden preparada: qué se lanza y con qué argumentos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orden {
    programa: PathBuf,
    argumentos: Vec<String>,
}

impl Orden {
    /// La orden en una línea, para poder decirla cuando falla.
    #[must_use]
    pub fn como_texto(&self) -> String {
        let mut texto = self.programa.display().to_string();
        for argumento in &self.argumentos {
            texto.push(' ');
            texto.push_str(argumento);
        }
        texto
    }

    /// La ejecuta y devuelve lo que escribió.
    fn lanzar(&self) -> Result<String, Fallo> {
        let mut orden: Command = programas::ordenar(&self.programa);
        orden.args(&self.argumentos);
        let salida = orden.output().map_err(|error| Fallo::Fallo {
            comando: self.como_texto(),
            motivo: format!("no se pudo ejecutar: {error}"),
        })?;
        let escrito = programas::primeras_lineas(&salida.stderr, 4);
        let estandar = programas::primeras_lineas(&salida.stdout, 4);
        if salida.status.success() {
            return Ok(if escrito.is_empty() {
                estandar
            } else {
                escrito
            });
        }
        let motivo = if escrito.is_empty() {
            estandar
        } else {
            escrito
        };
        Err(Fallo::Fallo {
            comando: self.como_texto(),
            motivo: if motivo.is_empty() {
                format!("salió con {}", salida.status)
            } else {
                motivo
            },
        })
    }
}

/// Si el paquete de esa herramienta está en el catálogo de apt.
///
/// `apt-cache policy` es local —no toca la red— y contesta «Candidate: (none)» cuando el paquete
/// no existe. Se pregunta por el paquete y no por apt: lo que importa no es si apt está, sino si
/// puede instalar esto.
#[must_use]
fn paquete_en_apt(que: Que) -> bool {
    let Ok(salida) = Command::new("apt-cache")
        .args(["policy", que.paquete_en_apt()])
        .output()
    else {
        return false;
    };
    if !salida.status.success() {
        return false;
    }
    let texto = String::from_utf8_lossy(&salida.stdout);
    texto
        .lines()
        .any(|linea| linea.trim_start().starts_with("Candidate:") && !linea.contains("(none)"))
}

/// Si esta herramienta está en este equipo y sabe instalar lo que se pide.
#[must_use]
pub fn disponible(instalador: Instalador, que: Que) -> bool {
    instalador.ofrece(que) && programas::buscar_en_el_path(instalador.programa()).is_some()
}

/// Las herramientas que se pueden ofrecer para instalar esto, en orden.
#[must_use]
pub fn disponibles(que: Que) -> Vec<Instalador> {
    Instalador::TODOS
        .into_iter()
        .filter(|instalador| disponible(*instalador, que))
        .collect()
}

/// Prepara la orden de instalar con esa herramienta.
///
/// apt se lanza con `sudo -n` cuando no se es administrador: `-n` es «no preguntes la
/// contraseña», y es lo que hace que la orden termine con un motivo en vez de quedarse esperando
/// una contraseña que nadie va a escribir desde una ventana.
fn preparar(instalador: Instalador, que: Que) -> Result<Orden, Fallo> {
    let programa = programas::buscar_en_el_path(instalador.programa())
        .ok_or(Fallo::NoDisponible(instalador.nombre()))?;
    let argumentos = instalador.argumentos(que);
    if instalador == Instalador::Apt && !es_administrador() {
        return con_sudo(&programa, argumentos);
    }
    Ok(Orden {
        programa,
        argumentos,
    })
}

/// La orden de apt con `sudo -n` delante, si sudo está.
fn con_sudo(programa: &Path, argumentos: Vec<String>) -> Result<Orden, Fallo> {
    let Some(sudo) = programas::buscar_en_el_path("sudo") else {
        // Sin sudo no hay forma de instalar como usuario: se dice con el comando que se habría
        // intentado, para que se pueda copiar a mano en una consola.
        return Err(Fallo::Fallo {
            comando: format!("{} {}", programa.display(), argumentos.join(" ")),
            motivo: "hace falta ser administrador y no hay sudo".to_string(),
        });
    };
    let mut completa = vec!["-n".to_string(), programa.display().to_string()];
    completa.extend(argumentos);
    Ok(Orden {
        programa: sudo,
        argumentos: completa,
    })
}

/// Si este proceso es de administrador.
#[cfg(unix)]
fn es_administrador() -> bool {
    std::env::var("UID")
        .ok()
        .is_some_and(|uid| uid.trim() == "0")
}

/// Si este proceso es de administrador.
#[cfg(not(unix))]
fn es_administrador() -> bool {
    false
}

/// Instala con esa herramienta y devuelve la orden que se ejecutó.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras, con el comando dentro, si la herramienta no está o si
/// termina mal.
pub fn ejecutar(instalador: Instalador, que: Que) -> Result<Orden, Fallo> {
    let orden = preparar(instalador, que)?;
    orden.lanzar()?;
    Ok(orden)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_ordenes_que_preguntan_llevan_su_si_a_todo() {
        // winget, choco y apt se quedan esperando una confirmación que nadie va a teclear desde
        // una ventana, y eso es un cuelgue silencioso. scoop y snap no preguntan —no tienen
        // bandera de «sí a todo» que poner—, así que la prueba los deja fuera a propósito.
        for instalador in [Instalador::Winget, Instalador::Choco, Instalador::Apt] {
            for que in [Que::Ffmpeg, Que::WhisperCpp] {
                if !instalador.ofrece(que) {
                    continue;
                }
                let argumentos = instalador.argumentos(que).join(" ");
                let callado = argumentos.contains(" -y")
                    || argumentos.contains("--accept-package-agreements")
                    || argumentos.contains("--disable-interactivity");
                assert!(
                    callado,
                    "{} con {que:?} no lleva bandera de no preguntar: {argumentos}",
                    instalador.nombre()
                );
            }
        }
        // Y las otras dos llevan una orden completa, con su paquete dentro.
        assert!(Instalador::Scoop.argumentos(Que::Ffmpeg).len() >= 2);
        assert!(Instalador::Snap.argumentos(Que::Ffmpeg).len() >= 2);
    }

    #[test]
    fn winget_y_choco_no_ofrecen_whisper() {
        // Sus catálogos no tienen whisper.cpp: ofrecerlo sería un botón que falla siempre.
        assert!(!Instalador::Winget.ofrece(Que::WhisperCpp));
        assert!(!Instalador::Choco.ofrece(Que::WhisperCpp));
    }

    #[test]
    fn scoop_nombra_el_paquete_de_whisper_que_existe() {
        // El paquete de scoop se llama whisper-cpp (bucket Main). Un nombre inventado daría un
        // «no se encontró el paquete» que parece un fallo de red.
        let argumentos = Instalador::Scoop.argumentos(Que::WhisperCpp);
        assert!(
            argumentos
                .iter()
                .any(|argumento| argumento == "whisper-cpp")
        );
    }

    #[test]
    fn el_nombre_del_ejecutable_es_el_de_cada_herramienta() {
        assert_eq!(Que::Ffmpeg.ejecutable(), crate::ffmpeg::nombre_ffmpeg());
        assert_eq!(
            Que::WhisperCpp.ejecutable(),
            crate::whisper_cpp::nombre_binario()
        );
    }

    #[test]
    fn una_herramienta_que_no_esta_no_se_ofrece() {
        // En Windows no hay apt ni snap, y en Linux no hay winget ni choco: el filtro tiene que
        // dejarlo claro sin preguntar al sistema.
        if cfg!(windows) {
            let ofrecidas = disponibles(Que::Ffmpeg);
            assert!(
                ofrecidas
                    .iter()
                    .all(|instalador| !matches!(instalador, Instalador::Apt | Instalador::Snap)),
                "en Windows no se ofrece apt ni snap"
            );
        }
    }
}
