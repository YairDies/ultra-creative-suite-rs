//! Detección y lanzamiento del servicio central.
//!
//! # Por qué lo lanza la aplicación y no el sistema
//!
//! El servicio solo se usa mientras se trabaja con una de las aplicaciones de la suite, así
//! que su dueño natural es la aplicación que lo necesita: si no está, lo arranca; si está, se
//! conecta y no hace nada más. Eso evita tener un proceso permanentemente en marcha y evita
//! que el usuario tenga que acordarse de arrancarlo.
//!
//! # Y por qué **sin** elevar
//!
//! La integridad de un proceso se hereda del que lo lanza. Lanzado desde una aplicación de
//! escritorio normal, el servicio nace con integridad media, que es la misma que la del
//! Explorador y por tanto la que necesita el área de notificación: UIPI no bloquea lo que está
//! al mismo nivel. Elevarlo no hace falta para el icono, y además tiene un precio: un servicio
//! elevado (integridad alta) y una aplicación sin elevar (media) quedan separados por UIPI en
//! sentido contrario, y el canal entre ellos puede dejar de funcionar. Todo lo que se pueda
//! resolver sin elevar, se resuelve sin elevar.
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sysinfo::{ProcessesToUpdate, System};
use ultra_ai_proto::{Envelope, rutas};

/// El nombre del ejecutable del servicio, tal como lo ve el sistema.
///
/// En Windows lleva extensión porque así lo devuelve el sistema al listar procesos; en el
/// resto de plataformas no la lleva. Compararlo con la extensión puesta en Linux no
/// encontraría nunca nada.
#[must_use]
pub fn nombre_del_servicio() -> &'static str {
    if cfg!(windows) {
        "ultra-ai-daemon.exe"
    } else {
        "ultra-ai-daemon"
    }
}

/// Si el servicio está corriendo ahora mismo.
///
/// Se pregunta al sistema por el nombre del ejecutable, no por el canal: un servicio que
/// acaba de arrancar tarda un momento en abrir el canal, y confundir «no ha abierto el canal»
/// con «no está» llevaría a lanzar una segunda copia.
#[must_use]
pub fn esta_corriendo() -> bool {
    // En sysinfo 0.40 el sistema se construye con un resultado: si el sistema no se deja
    // consultar, se responde que no está. Se prefiere eso a entrar en pánico, porque quien
    // llama tiene que poder seguir sin servicio.
    let Ok(mut sistema) = System::new() else {
        return false;
    };
    sistema.refresh_processes(ProcessesToUpdate::All, true);
    let nombre = std::ffi::OsStr::new(nombre_del_servicio());
    sistema.processes_by_exact_name(nombre).next().is_some()
}

/// La ruta del servicio, buscándolo junto a la aplicación que lo pide.
///
/// Al lado del ejecutable que corre y no en el `PATH`: en una instalación portátil no hay
/// `PATH` que valga, y es el servicio que viene con la aplicación el que debe arrancar.
///
/// # Errors
///
/// Devuelve el motivo si no se puede saber dónde está la aplicación.
pub fn ruta_del_servicio() -> Result<PathBuf, String> {
    let propia =
        std::env::current_exe().map_err(|error| format!("no sé qué ejecutable soy: {error}"))?;
    let carpeta = propia
        .parent()
        .ok_or_else(|| "el ejecutable no está en ninguna carpeta".to_string())?;
    Ok(carpeta.join(nombre_del_servicio()))
}

/// Lo que pasó al asegurar el servicio, para poder contarlo sin adornos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arranque {
    /// Ya estaba corriendo: no se tocó nada.
    YaEstaba,
    /// Se lanzó y contestó.
    Lanzado,
}

/// Se asegura de que el servicio esté corriendo, lanzándolo si hace falta.
///
/// Se espera a que el proceso exista de verdad antes de devolver: quien llama va a intentar
/// conectarse justo después, y devolver «lanzado» cuando el proceso aún no ha nacido le haría
/// fallar la primera conexión por una carrera.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se pudo lanzar. Nunca entra en pánico: la
/// aplicación que llama tiene que poder seguir sin servicio, que es el caso normal en un
/// escritorio recién encendido.
pub fn asegurar() -> Result<Arranque, String> {
    if esta_corriendo() {
        return Ok(Arranque::YaEstaba);
    }

    let ruta = ruta_del_servicio()?;
    if !ruta.exists() {
        return Err(format!(
            "no está {}: la aplicación no puede arrancar el servicio por su cuenta",
            ruta.display()
        ));
    }

    // Sin heredar la entrada y la salida: el servicio vive en segundo plano y su salida no
    // debe acabar mezclada con la de la aplicación que lo lanzó.
    Command::new(&ruta)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("no se pudo lanzar {}: {error}", ruta.display()))?;

    // Se espera a que exista. Se le da un margen corto: si no aparece, algo va mal y es
    // mejor decirlo que colgar la aplicación esperando.
    let limite = Instant::now() + Duration::from_secs(5);
    while Instant::now() < limite {
        if esta_corriendo() {
            return Ok(Arranque::Lanzado);
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    Err(format!(
        "se lanzó {} pero no apareció en cinco segundos",
        ruta.display()
    ))
}

/// Releva el servicio que está corriendo por el que va con esta aplicación.
///
/// Se usa cuando el que corre habla **otra versión del contrato**. Un servicio así no puede
/// atender a esta aplicación —la versión 2 cambió la forma de los bytes— y dejarlo donde está
/// obligaría al usuario a buscar y matar un proceso cuyo nombre no conoce, que es justo lo que
/// no se puede pedir. La aplicación ya es dueña de su ciclo de vida: lo arranca si no está, así
/// que también puede cambiarlo.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se pudo terminar el viejo o si el nuevo no apareció.
pub fn relevar() -> Result<Arranque, String> {
    // **Antes de matar nada** se comprueba que el reemplazo esté donde tiene que estar. Sin esta
    // guarda, un proceso que no pueda arrancar el servicio —el binario de pruebas de un crate no
    // tiene el servicio al lado— mataría el que está sirviendo y dejaría al usuario peor que
    // antes: sin servicio y sin poder tenerlo. Se midió: pasó al ejecutar la suite.
    let ruta = ruta_del_servicio()?;
    if !ruta.exists() {
        return Err(format!(
            "no está {}: no se puede reemplazar el servicio que corre",
            ruta.display()
        ));
    }

    if esta_corriendo() {
        matar()?;
    }
    asegurar()
}

/// Lo que un servicio dice de si mismo en su salud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaludRemota {
    /// La version del contrato que habla.
    pub version: u32,
    /// Cuando se compilo su ejecutable, en segundos desde 1970. Cero es «no lo dice».
    pub compilado: u64,
}

/// Cuando se compilo un ejecutable, por la fecha de su fichero.
///
/// # Por que la fecha del fichero y no una constante de compilacion
///
/// Una constante exigiria un guion de construccion y quedaria dentro del binario: dos
/// compilaciones del mismo codigo darian la misma seña, y lo que hay que detectar es justo eso,
/// que **este** binario es mas nuevo que el que corre. La fecha del fichero cambia en cada
/// compilacion, no necesita nada mas y funciona igual en las dos plataformas.
///
/// Cero es «no se pudo saber», y quien lo mire tiene que tratarlo como que no se sabe: matar un
/// servicio por no haber podido leer una fecha seria peor que dejarlo trabajar.
#[must_use]
pub fn compilado_el(ruta: &std::path::Path) -> u64 {
    std::fs::metadata(ruta)
        .and_then(|datos| datos.modified())
        .ok()
        .and_then(|cuando| cuando.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |transcurrido| transcurrido.as_secs())
}

/// Cuando se compilo **este** ejecutable, que es el que quiere mandar.
#[must_use]
pub fn marca_de_compilacion() -> u64 {
    std::env::current_exe().map_or(0, |propia| compilado_el(&propia))
}

/// Lo que dice el servicio que atiende: su contrato y su fecha de compilacion.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no contesta, si contesta con error, o si la salud no se
/// entiende.
pub fn salud_del_servicio(cliente: &mut crate::native::Client) -> Result<SaludRemota, String> {
    let respuesta = cliente
        .request(&Envelope::get(rutas::SALUD))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(format!(
            "el servicio contestó {} a la consulta de salud",
            respuesta.method
        ));
    }

    let salud: serde_json::Value = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("la salud del servicio no se entiende: {error}"))?;

    let version = salud
        .get("version_del_contrato")
        .and_then(serde_json::Value::as_u64)
        .and_then(|valor| u32::try_from(valor).ok())
        .ok_or_else(|| "el servicio no dice qué versión del contrato habla".to_string())?;

    Ok(SaludRemota {
        version,
        compilado: salud
            .get("compilado")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0),
    })
}

/// La versión del contrato que dice hablar el servicio que atiende a este cliente.
///
/// El servicio la publica en `/v1/health` y **hay que preguntarla antes de mandar nada**: un
/// servicio de otra versión no entiende la petición y contestaría «el sobre no se entiende», un
/// mensaje que no dice ni qué pasa ni qué hacer.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no contesta, si contesta con error, o si no lo dice.
pub fn version_del_contrato(cliente: &mut crate::native::Client) -> Result<u32, String> {
    let respuesta = cliente
        .request(&Envelope::get(rutas::SALUD))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(format!(
            "el servicio contestó {} a la consulta de salud",
            respuesta.method
        ));
    }

    let salud: serde_json::Value = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("la salud del servicio no se entiende: {error}"))?;

    salud
        .get("version_del_contrato")
        .and_then(serde_json::Value::as_u64)
        .and_then(|valor| u32::try_from(valor).ok())
        .ok_or_else(|| "el servicio no dice qué versión del contrato habla".to_string())
}

/// Termina el servicio que corre, y **espera a que se vaya de verdad**.
///
/// La espera no es un adorno: `asegurar` pregunta si está corriendo antes de lanzar nada, así que
/// volver antes de que muera dejaría al usuario sin servicio y con la impresión de que el
/// reinicio no hizo nada.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se pudo terminar o si sigue en marcha después.
fn matar() -> Result<(), String> {
    let nombre = nombre_del_servicio();
    let Ok(mut sistema) = System::new() else {
        return Err("no se pudo consultar la lista de procesos".to_string());
    };
    sistema.refresh_processes(ProcessesToUpdate::All, true);

    let mut terminados = 0;
    for proceso in sistema.processes_by_exact_name(std::ffi::OsStr::new(nombre)) {
        if proceso.kill() {
            terminados += 1;
        }
    }
    if terminados == 0 {
        return Err(format!("no se pudo terminar {nombre}"));
    }

    let limite = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limite {
        if !esta_corriendo() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    Err(format!("{nombre} sigue en marcha diez segundos después"))
}

/// Abre la ventana de configuración del servicio, lanzándola desde aquí.
///
/// # Por qué la abre la aplicación y no el servicio
///
/// Porque el servicio va **elevado** y la integridad se hereda: si la abriera él, la interfaz
/// de configuración saldría con permisos de administrador sin necesitarlos. Una interfaz no
/// debe tener más permisos que el usuario que la usa.
///
/// El camino al revés —quitarle la elevación a un proceso ya elevado— es difícil y a menudo
/// equivocado, porque el proceso elevado puede estar corriendo como otro usuario. Lo simple y
/// correcto es que abra la ventana el lado que no está elevado, que es este.
///
/// La configuración sigue siendo una sola —la ventana es la misma y el fichero el mismo—; lo
/// único que cambia es quién la abre.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no se encuentra el ejecutable de la ventana.
pub fn abrir_ventana_de_ajustes() -> Result<String, String> {
    let propia =
        std::env::current_exe().map_err(|error| format!("no sé qué ejecutable soy: {error}"))?;
    let carpeta = propia
        .parent()
        .ok_or_else(|| "el ejecutable no está en ninguna carpeta".to_string())?;
    let nombre = if cfg!(windows) {
        "ultra-ai-settings.exe"
    } else {
        "ultra-ai-settings"
    };
    let ventana = carpeta.join(nombre);
    if !ventana.exists() {
        return Err(format!("no está {}", ventana.display()));
    }

    // Sin esperar ni heredar la entrada y la salida: la ventana vive por su cuenta y esta
    // aplicación no se queda colgada detrás de ella.
    Command::new(&ventana)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("no se pudo abrir {}: {error}", ventana.display()))?;

    Ok(ventana.display().to_string())
}

/// Espera a que el canal de una aplicación esté abierto, y devuelve el cliente ya conectado.
///
/// Hace falta porque **que el proceso exista no significa que el canal esté abierto**: el
/// servicio tarda un momento en arrancar y en crear sus canales, y conectarse justo después
/// de lanzarlo falla con «el archivo especificado no existe» (os error 2). Pasó de verdad en
/// la primera prueba de aceptación: el proceso estaba vivo y la conexión falló.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el canal no aparece dentro del plazo.
pub fn esperar_cliente(
    canal: &crate::ChannelName,
    plazo: Duration,
) -> Result<crate::native::Client, String> {
    let limite = Instant::now() + plazo;
    loop {
        // El motivo del último intento se guarda solo para el mensaje final: si el canal
        // aparece, no hace falta.
        let ultimo = match crate::native::Client::connect(canal) {
            Ok(cliente) => return Ok(cliente),
            Err(error) => error.to_string(),
        };
        if Instant::now() >= limite {
            return Err(format!(
                "el canal {} no se abrió en {} segundos: {ultimo}",
                canal.as_str(),
                plazo.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_marca_de_compilacion_sale_de_la_fecha_del_fichero() {
        // Se prueba sobre un fichero temporal, no sobre el ejecutable de las pruebas: lo que hay
        // que fijar es la **regla**, no el valor que tenga hoy el binario que corre.
        let carpeta = std::env::temp_dir().join(format!("ultra-marca-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&carpeta);
        let fichero = carpeta.join("ejemplo.bin");
        std::fs::write(&fichero, b"x").expect("se escribe");

        let marca = compilado_el(&fichero);
        assert!(marca > 1_700_000_000, "deberia parecer una fecha: {marca}");

        // Y lo que no se puede leer dice «no lo se», que es cero: quien lo mire no puede matar un
        // servicio por no haber podido leer una fecha.
        assert_eq!(compilado_el(&carpeta.join("no-existe")), 0);

        let _ = std::fs::remove_dir_all(&carpeta);
    }

    #[test]
    fn el_nombre_lleva_extension_solo_donde_la_tiene() {
        // En Windows el sistema lista los procesos con extensión; en Linux no. Comparar con
        // la forma equivocada devuelve siempre «no está» y lanzaría copias de más.
        let nombre = nombre_del_servicio();
        if cfg!(windows) {
            assert!(nombre.ends_with(".exe"), "{nombre}");
        } else {
            assert!(!nombre.ends_with(".exe"), "{nombre}");
        }
        assert!(nombre.starts_with("ultra-ai-daemon"));
    }

    #[test]
    fn la_ruta_apunta_junto_al_ejecutable_que_corre() {
        let ruta = ruta_del_servicio().expect("debería saberse");
        assert_eq!(
            ruta.file_name().and_then(|n| n.to_str()),
            Some(nombre_del_servicio())
        );
        let propia = std::env::current_exe().expect("hay ejecutable");
        assert_eq!(ruta.parent(), propia.parent());
    }
}
