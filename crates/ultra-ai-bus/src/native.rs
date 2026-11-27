//! Transporte local nativo: named pipes en Windows, sockets de dominio Unix en Linux.
//!
//! # Por qué no se usa slotbus
//!
//! Se midió, no se supuso. Con slotbus 0.2.1:
//!
//! * en un binario normal de este workspace **no** se cae, pero SlotBus::create devuelve
//!   «shared memory error: create … An unexpected OS error occurred, os error 5»
//!   (ACCESS_DENIED), así que no hay canal que usar;
//! * en el binario de pruebas de este crate provoca STATUS_ACCESS_VIOLATION (0xc0000005)
//!   al ejecutar la primera prueba, y esas pruebas no lo llaman;
//! * en un crate mínimo con su única prueba trivial, en cambio, funciona: el fallo depende
//!   del binario, no de la biblioteca en sí.
//!
//! Con eso, insistir es depurar un tercero inmaduro. Aquí hay un transporte que usa lo que
//! cada sistema ya tiene, sin memoria compartida que crear ni permisos que pedir:
//!
//! * **Windows**: named pipes, en el espacio de nombres de objetos del sistema.
//! * **Linux y macOS**: sockets de dominio Unix, en el directorio temporal.
//!
//! Y el contrato no cambia: viaja [`ultra_ai_proto::Envelope`], que tiene forma de
//! petición HTTP. slotbus sigue detrás de su feature para quien lo haga funcionar.
use crate::{BusError, ChannelName};
use interprocess::local_socket::{
    GenericFilePath, GenericNamespaced, Listener, ListenerOptions, Stream, prelude::*,
};
#[cfg(windows)]
use interprocess::os::windows::local_socket::ListenerOptionsExt;
use std::io::{Read, Write};
use ultra_ai_proto::Envelope;
/// Tamaño máximo de un mensaje.
///
/// Una petición de inferencia puede llevar audio o imagen; 64 MiB es holgado para un
/// mensaje y evita que un sobre corrupto pida reservar una cantidad absurda.
const MAX_MENSAJE: usize = 64 * 1024 * 1024;
/// El nombre del canal, tal como lo entiende el sistema.
///
/// En Windows el nombre va en el espacio de nombres de objetos del sistema; en Unix es
/// una ruta en el directorio temporal. Se decide por lo que el sistema soporte, no por
/// `cfg!`, para poder probar la misma lógica en cualquier sitio.
fn endpoint(canal: &ChannelName) -> Result<interprocess::local_socket::Name<'static>, BusError> {
    if GenericNamespaced::is_supported() {
        format!("ultra-ai.{}", canal.as_str())
            .to_ns_name::<GenericNamespaced>()
            .map_err(|error| BusError::Open {
                canal: canal.to_string(),
                origen: error.to_string(),
            })
    } else {
        let ruta = std::env::temp_dir().join(format!("ultra-ai.{}.sock", canal.as_str()));
        ruta.to_fs_name::<GenericFilePath>()
            .map_err(|error| BusError::Open {
                canal: canal.to_string(),
                origen: error.to_string(),
            })
    }
}
/// Escribe un sobre: longitud en big-endian y luego el JSON.
fn enviar(stream: &mut Stream, sobre: &Envelope) -> Result<(), BusError> {
    let cuerpo = serde_json::to_vec(sobre).map_err(|error| BusError::Protocol {
        detalle: format!("no se pudo serializar el sobre: {error}"),
    })?;

    if cuerpo.len() > MAX_MENSAJE {
        return Err(BusError::Protocol {
            detalle: format!(
                "el sobre mide {} bytes y el máximo es {MAX_MENSAJE}",
                cuerpo.len()
            ),
        });
    }

    let largo = u32::try_from(cuerpo.len()).map_err(|_| BusError::Protocol {
        detalle: "el sobre no cabe en un mensaje".to_string(),
    })?;

    stream
        .write_all(&largo.to_be_bytes())
        .and_then(|()| stream.write_all(&cuerpo))
        .and_then(|()| stream.flush())
        .map_err(|error| BusError::Protocol {
            detalle: format!("no se pudo escribir en el canal: {error}"),
        })
}
/// Lee un sobre.
fn recibir(stream: &mut Stream) -> Result<Envelope, BusError> {
    let mut cabecera = [0u8; 4];
    stream
        .read_exact(&mut cabecera)
        .map_err(|error| BusError::Protocol {
            detalle: format!("no se pudo leer la cabecera: {error}"),
        })?;

    let largo = u32::from_be_bytes(cabecera) as usize;
    if largo > MAX_MENSAJE {
        return Err(BusError::Protocol {
            detalle: format!("el sobre dice medir {largo} bytes y el máximo es {MAX_MENSAJE}"),
        });
    }

    let mut cuerpo = vec![0u8; largo];
    stream
        .read_exact(&mut cuerpo)
        .map_err(|error| BusError::Protocol {
            detalle: format!("no se pudo leer el cuerpo: {error}"),
        })?;

    serde_json::from_slice(&cuerpo).map_err(|error| BusError::Protocol {
        detalle: format!("el sobre no se entiende: {error}"),
    })
}
/// Si este proceso corre con permisos de administrador.
///
/// Se pregunta por el token (`TokenElevation`) y no por la pertenencia a un grupo: importa
/// si el token está elevado **ahora**, que es lo que decide si se puede escribir una SACL.
#[cfg(windows)]
#[allow(unsafe_code)]
fn proceso_elevado() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut testigo: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut testigo) == 0 {
            return false;
        }
        let mut elevacion: TOKEN_ELEVATION = std::mem::zeroed();
        let mut devuelto = 0u32;
        let ok = GetTokenInformation(
            testigo,
            TokenElevation,
            (&raw mut elevacion).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut devuelto,
        );
        CloseHandle(testigo);
        ok != 0 && elevacion.TokenIsElevated != 0
    }
}

/// El descriptor de seguridad con el que se crea el canal.
///
/// # Por qué hace falta uno explícito
///
/// Si el servicio corre **elevado**, el canal hereda la etiqueta de integridad del proceso:
/// Alta. Un objeto con etiqueta Alta y política de no escribir hacia arriba deja fuera a las
/// aplicaciones que lo consumen, que van a integridad Media —las lanza el usuario, no un
/// administrador—, y la aplicación se quedaría sin poder hablar con su propio servicio justo
/// en el caso en que el servicio funciona mejor.
///
/// Por eso el canal se crea con la etiqueta en **Media** y política de no escribir hacia
/// arriba (`S:(ML;;NW;;;ME)`): quien va a Media o más puede hablar, quien va por debajo no.
/// La misma descripción sirve cuando el servicio no está elevado, porque entonces la etiqueta
/// ya sería Media: declararla no cambia nada y evita que el comportamiento dependa de cómo se
/// arrancó el proceso.
///
/// El control de acceso (`D:(A;;GA;;;WD)`) es deliberadamente amplio: el canal es local y de
/// un solo usuario, y cerrarlo más con el identificador del usuario exigiría resolverlo en
/// tiempo de ejecución para ganar poco. Quien pueda abrir el canal sigue necesitando saber qué
/// pedir. Se deja dicho para que nadie lo copie en un canal que cruce máquinas.
#[cfg(windows)]
fn descriptor_del_canal()
-> Result<interprocess::os::windows::security_descriptor::SecurityDescriptor, BusError> {
    let sddl =
        widestring::U16CString::from_str("D:(A;;GA;;;WD)S:(ML;;NW;;;ME)").map_err(|error| {
            BusError::Open {
                canal: "(descriptor de seguridad)".to_string(),
                origen: error.to_string(),
            }
        })?;
    interprocess::os::windows::security_descriptor::SecurityDescriptor::deserialize(&sddl).map_err(
        |error| BusError::Open {
            canal: "(descriptor de seguridad)".to_string(),
            origen: error.to_string(),
        },
    )
}

/// El lado que escucha.
pub struct Server {
    canal: ChannelName,
    listener: Listener,
}
impl Server {
    /// Abre el canal y se queda escuchando.
    ///
    /// # Errors
    ///
    /// [`BusError::Open`] si el nombre no vale o el canal ya está tomado.
    pub fn bind(canal: &ChannelName) -> Result<Self, BusError> {
        let nombre = endpoint(canal)?;
        // Las opciones se arman en el sitio y no se van mutando: en Linux no hay nada que
        // cambiar después, y una variable declarada como mutable para no mutarla es un aviso
        // que la comprobación estática rechaza con razón.
        #[cfg(windows)]
        let opciones = {
            // Solo se declara la etiqueta cuando el proceso va elevado. Escribir una SACL
            // exige `SeSecurityPrivilege`, que un proceso sin elevar no tiene: pedirla
            // entonces falla con «el cliente no dispone de un privilegio requerido» (1314) y
            // el canal no se crea. Y no hace falta: sin elevar, la etiqueta del canal ya es
            // la Media que queremos.
            let base = ListenerOptions::new().name(nombre);
            if proceso_elevado() {
                base.security_descriptor(descriptor_del_canal()?)
            } else {
                base
            }
        };

        #[cfg(not(windows))]
        let opciones = ListenerOptions::new().name(nombre);

        let listener = opciones.create_sync().map_err(|error| BusError::Open {
            canal: canal.to_string(),
            origen: error.to_string(),
        })?;
        Ok(Self {
            canal: canal.clone(),
            listener,
        })
    }

    /// El canal que escucha.
    #[must_use]
    pub fn name(&self) -> &ChannelName {
        &self.canal
    }

    /// Espera a la siguiente conexión.
    ///
    /// # Errors
    ///
    /// [`BusError::Open`] si el sistema rechaza la conexión.
    pub fn accept(&self) -> Result<Connection, BusError> {
        let stream = self.listener.accept().map_err(|error| BusError::Open {
            canal: self.canal.to_string(),
            origen: error.to_string(),
        })?;
        Ok(Connection { stream })
    }
}
/// Una conexión ya establecida, del lado del servidor.
pub struct Connection {
    stream: Stream,
}
impl Connection {
    /// Lee la petición.
    ///
    /// # Errors
    ///
    /// [`BusError::Protocol`] si el otro lado corta o manda algo que no se entiende.
    pub fn receive(&mut self) -> Result<Envelope, BusError> {
        recibir(&mut self.stream)
    }

    /// Contesta.
    ///
    /// # Errors
    ///
    /// [`BusError::Protocol`] si no se puede escribir.
    pub fn respond(&mut self, sobre: &Envelope) -> Result<(), BusError> {
        enviar(&mut self.stream, sobre)
    }
}
/// El lado que pregunta.
pub struct Client {
    stream: Stream,
}
impl Client {
    /// Se conecta a un canal.
    ///
    /// # Errors
    ///
    /// [`BusError::NotYetAvailable`] si nadie escucha todavía: es el caso normal cuando
    /// el daemon aún no ha arrancado, y **no** debe tratarse como un fallo grave.
    pub fn connect(canal: &ChannelName) -> Result<Self, BusError> {
        let nombre = endpoint(canal)?;
        match Stream::connect(nombre) {
            Ok(stream) => Ok(Self { stream }),
            Err(error) => Err(BusError::NotYetAvailable {
                canal: format!("{} ({error})", canal.as_str()),
            }),
        }
    }

    /// Manda una petición y espera la respuesta.
    ///
    /// # Errors
    ///
    /// [`BusError::Protocol`] si el canal se corta a mitad.
    pub fn request(&mut self, peticion: &Envelope) -> Result<Envelope, BusError> {
        enviar(&mut self.stream, peticion)?;
        recibir(&mut self.stream)
    }
}
