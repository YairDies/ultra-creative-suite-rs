//! Arranque automático del servicio al iniciar sesión.
//!
//! # Por qué la clave del usuario y no una tarea programada
//!
//! La **integridad de un proceso se hereda del que lo lanza**, y el icono de la bandeja necesita
//! integridad media: UIPI no deja que un proceso de integridad baja envíe el mensaje al área de
//! notificación, que es del Explorador. Arrancarlo desde una consola restringida nace bajo, y no
//! hay forma de arreglarlo desde dentro: sería una escalada de privilegios.
//!
//! De ahí que lo lance quien ya va a integridad media y en la **sesión del usuario**:
//!
//! * **Windows**: la clave `Run` de `HKCU`. La ejecuta el Explorador al iniciar sesión, así que
//!   el proceso hereda su integridad media y vive en la misma sesión que las aplicaciones que
//!   van a hablar con él. Y **no necesita administrador**, que es lo que sí pide una tarea con
//!   disparador `ONLOGON` («cuando cualquier usuario inicie sesión»), según la propia
//!   documentación de `schtasks`.
//! * **Linux**: el fichero `.desktop` de `~/.config/autostart`, el mecanismo estándar.
//!
//! La tarea programada se ofrece como opción (`--tarea`) para entornos donde la clave `Run` esté
//! restringida por política. Si el sistema la rechaza, se dice tal cual.
//!
//! # Sin lanzador intermedio
//!
//! Se apunta al propio servicio con `--oculto`, y es él quien esconde su ventana de consola. La
//! primera versión generaba un `.vbs` que lo arrancaba sin ventana; funcionaba sobre el papel,
//! pero la orden se construía concatenando comillas y **no llegaba a ejecutarse**, en silencio.
//! Menos piezas, menos sitios donde fallar.

use std::path::PathBuf;
#[cfg(windows)]
use std::process::Command;

/// El nombre con el que se registra el arranque.
pub const NOMBRE: &str = "UltraAI";

/// La clave del registro del usuario donde vive el arranque automático.
#[cfg(windows)]
pub const CLAVE_RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// El estado del arranque automático, tal como lo ve el sistema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estado {
    /// La ruta del servicio que se arrancaría.
    pub exe: String,
    /// La orden exacta que se registraría.
    pub orden: String,
    /// Si está registrado.
    pub registrado: bool,
    /// Si además hay una tarea programada.
    pub tarea: bool,
}

/// La orden que se registra para arrancar el servicio al iniciar sesión.
///
/// Entre comillas porque la ruta lleva espacios en cuanto se instala en «Archivos de programa», y
/// sin ellas el arranque fallaría en silencio. Y con `--oculto` para que el servicio esconda su
/// ventana: un programa de consola lanzado al iniciar sesión abriría una en mitad del escritorio.
#[must_use]
pub fn orden_de_arranque(exe: &str) -> String {
    let mut orden = String::new();
    orden.push('"');
    orden.push_str(exe);
    orden.push_str("\" --oculto");
    orden
}

/// La ruta del servicio, junto a esta consola.
///
/// Se busca al lado del ejecutable que corre y no en el `PATH`: en una instalación portátil no hay
/// `PATH` que valga, y arrancar «el de al lado» es lo que el usuario espera.
///
/// # Errors
///
/// Devuelve el motivo si no se encuentra el servicio junto a la consola.
pub fn ruta_del_servicio() -> Result<PathBuf, String> {
    let propia = std::env::current_exe().map_err(|error| error.to_string())?;
    let carpeta = propia
        .parent()
        .ok_or_else(|| "la consola no está dentro de ninguna carpeta".to_string())?;
    let nombre = if cfg!(windows) {
        "ultra-ai-daemon.exe"
    } else {
        "ultra-ai-daemon"
    };
    let servicio = carpeta.join(nombre);
    if !servicio.exists() {
        return Err(format!(
            "no está {}: compila el servicio antes",
            servicio.display()
        ));
    }
    Ok(servicio)
}

/// El fichero de escritorio de Linux.
///
/// Recibe la **orden** y no la ruta porque también lleva `--oculto`: en Linux el servicio
/// tampoco debe enseñar nada al iniciar sesión, y así la orden es la misma que en Windows.
#[must_use]
pub fn fichero_de_escritorio(orden: &str) -> String {
    let mut texto = String::new();
    texto.push_str("[Desktop Entry]\r\n");
    texto.push_str("Type=Application\r\n");
    texto.push_str("Name=Ultra IA\r\n");
    texto.push_str("Comment=Servicio central de configuración y enrutado de IA\r\n");
    texto.push_str("Exec=");
    texto.push_str(orden);
    texto.push_str("\r\n");
    // Sin terminal: si lo abriera, el arranque enseñaría una ventana al iniciar sesión.
    texto.push_str("Terminal=false\r\n");
    texto.push_str("X-GNOME-Autostart-enabled=true\r\n");
    texto
}

/// La carpeta de arranque automático de Linux.
#[cfg(not(windows))]
fn carpeta_de_autostart() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart"))
}

#[cfg(not(windows))]
fn fichero_de_autostart() -> Option<PathBuf> {
    carpeta_de_autostart().map(|carpeta| carpeta.join("ultra-ai-daemon.desktop"))
}

#[cfg(windows)]
fn ejecutar(programa: &str, argumentos: &[&str]) -> Result<String, String> {
    let salida = Command::new(programa)
        .args(argumentos)
        .output()
        .map_err(|error| format!("no se pudo ejecutar {programa}: {error}"))?;
    if salida.status.success() {
        Ok(String::from_utf8_lossy(&salida.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&salida.stderr).trim().to_string())
    }
}

/// Si el arranque está registrado, y cómo.
///
/// # Errors
///
/// Devuelve el motivo si no se puede saber.
pub fn estado() -> Result<Estado, String> {
    let servicio = ruta_del_servicio()?;
    let exe = servicio.display().to_string();
    let orden = orden_de_arranque(&exe);

    #[cfg(windows)]
    {
        let registrado = ejecutar("reg", &["query", CLAVE_RUN, "/v", NOMBRE])
            .map(|texto| texto.contains(NOMBRE))
            .unwrap_or(false);
        let tarea = ejecutar("schtasks", &["/query", "/tn", NOMBRE]).is_ok();
        Ok(Estado {
            exe,
            orden,
            registrado,
            tarea,
        })
    }

    #[cfg(not(windows))]
    {
        Ok(Estado {
            exe,
            orden,
            registrado: fichero_de_autostart().is_some_and(|f| f.exists()),
            tarea: false,
        })
    }
}

/// Registra el arranque automático al iniciar sesión.
///
/// `con_tarea` pide además una tarea programada; solo se intenta, y si el sistema la rechaza se
/// cuenta **sin deshacer** lo que sí funcionó.
///
/// # Errors
///
/// Devuelve el motivo si no se puede dejar registrado.
pub fn activar(con_tarea: bool) -> Result<String, String> {
    let servicio = ruta_del_servicio()?;
    let exe = servicio.display().to_string();
    let orden = orden_de_arranque(&exe);

    #[cfg(windows)]
    {
        ejecutar(
            "reg",
            &[
                "add", CLAVE_RUN, "/v", NOMBRE, "/t", "REG_SZ", "/d", &orden, "/f",
            ],
        )
        .map_err(|error| {
            // El caso que de verdad ocurre: escribir esta clave desde un proceso de
            // integridad baja lo bloquea el sistema, no el programa.
            format!(
                "no se pudo registrar en {CLAVE_RUN}: {error}\n\
                 Ejecuta esta orden desde una consola normal de tu escritorio, o con doble\n\
                 clic en ultra-ai-ctl.exe: la clave del usuario está protegida para procesos\n\
                 restringidos, igual que el área de notificación."
            )
        })?;

        let mut hecho = String::new();
        hecho.push_str("arranque registrado en la clave del usuario, que ejecuta el Explorador\n");
        hecho.push_str("(integridad media, tu misma sesión):\n");
        hecho.push_str(&format!("  {NOMBRE} = {orden}\n"));

        if con_tarea {
            hecho.push_str("\ntarea programada: ");
            match ejecutar(
                "schtasks",
                &[
                    "/create", "/tn", NOMBRE, "/tr", &orden, "/sc", "onlogon", "/rl", "LIMITED",
                    "/f",
                ],
            ) {
                Ok(_) => hecho.push_str("registrada\n"),
                Err(motivo) => {
                    hecho.push_str(&format!("no se pudo registrar ({motivo})\n"));
                    hecho.push_str(
                        "Suele pasar porque «al iniciar sesión» vale para todos los usuarios\n\
                         y pide administrador. El arranque por la clave del usuario ya quedó\n\
                         puesto, y hace lo mismo en tu sesión, que es la que importa.\n",
                    );
                }
            }
        }

        Ok(hecho)
    }

    #[cfg(not(windows))]
    {
        // La tarea programada es cosa de Windows; aquí el fichero de escritorio ya basta.
        let _ = con_tarea;
        let destino = carpeta_de_autostart().ok_or("no se sabe dónde está ~/.config")?;
        std::fs::create_dir_all(&destino)
            .map_err(|error| format!("no se pudo crear {}: {error}", destino.display()))?;
        let fichero = destino.join("ultra-ai-daemon.desktop");
        std::fs::write(&fichero, fichero_de_escritorio(&orden))
            .map_err(|error| format!("no se pudo escribir {}: {error}", fichero.display()))?;
        Ok(format!(
            "arranque registrado en {}\n  → {exe}",
            fichero.display()
        ))
    }
}

/// Quita el arranque automático.
///
/// # Errors
///
/// Devuelve el motivo si no se puede quitar del todo.
pub fn desactivar() -> Result<String, String> {
    let mut hecho = Vec::new();

    #[cfg(windows)]
    {
        // Que no estuviera puesto no es un fracaso: se dice y se sigue.
        if ejecutar("reg", &["delete", CLAVE_RUN, "/v", NOMBRE, "/f"]).is_ok() {
            hecho.push("clave del usuario quitada".to_string());
        }
        if ejecutar("schtasks", &["/delete", "/tn", NOMBRE, "/f"]).is_ok() {
            hecho.push("tarea programada quitada".to_string());
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(fichero) = fichero_de_autostart()
            && fichero.exists()
        {
            std::fs::remove_file(&fichero)
                .map_err(|error| format!("no se pudo borrar {}: {error}", fichero.display()))?;
            hecho.push("entrada de arranque quitada".to_string());
        }
    }

    if hecho.is_empty() {
        Ok("no había nada registrado".to_string())
    } else {
        Ok(hecho.join("; "))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_orden_cita_la_ruta_y_pide_que_se_oculte() {
        // Las dos cosas que hacen que sirva: sin comillas, una ruta con espacios —«Archivos
        // de programa»— rompería el arranque en silencio; sin --oculto, aparecería una
        // ventana de consola en mitad del escritorio al iniciar sesión.
        let orden = orden_de_arranque("C:/Archivos de programa/Ultra IA/ultra-ai-daemon.exe");
        assert!(orden.starts_with('"'), "sin comilla de apertura: {orden}");
        assert!(
            orden.contains("ultra-ai-daemon.exe\" --oculto"),
            "no cierra la ruta o no pide ocultarse: {orden}"
        );
    }

    #[test]
    fn la_orden_no_duplica_el_indicador() {
        let orden = orden_de_arranque("C:/ruta/servicio.exe");
        assert_eq!(orden.matches("--oculto").count(), 1, "repetido: {orden}");
    }

    #[test]
    fn el_fichero_de_escritorio_es_el_que_espera_el_escritorio() {
        let texto = fichero_de_escritorio("/usr/local/bin/ultra-ai-daemon --oculto");
        assert!(texto.starts_with("[Desktop Entry]"));
        assert!(texto.contains("Type=Application"));
        assert!(texto.contains("Exec=/usr/local/bin/ultra-ai-daemon --oculto"));
        // Sin terminal: si lo abriera, el arranque enseñaría una ventana al iniciar sesión.
        assert!(texto.contains("Terminal=false"));
    }
}
