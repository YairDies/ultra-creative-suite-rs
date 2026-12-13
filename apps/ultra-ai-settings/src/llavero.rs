//! Las claves de API: dónde están, y cómo no acaban impresas.
//!
//! # Por qué el almacén y no un fichero
//!
//! Una clave en un fichero de configuración viaja con la carpeta: una copia de seguridad, una
//! sincronización o un `git commit` se la llevan. El almacén de credenciales del sistema lo
//! guarda cifrado con la cuenta del usuario —DPAPI en Windows, el servicio de secretos en
//! Linux—, así que copiar la configuración **no** copia las claves.
//!
//! # La regla que no se rompe
//!
//! El valor **no se imprime nunca**: ni en un registro, ni en un mensaje de error, ni en el
//! `Debug` de una estructura. No basta con acordarse de no hacerlo; por eso el valor se guarda
//! en un tipo que no implementa `Display` y cuyo `Debug` dice `Clave(<oculta>)`.
//!
//! # Los dos orígenes, y por qué el nombre manda
//!
//! Una clave puede estar en una **variable de entorno** del usuario o en una **entrada del
//! almacén del sistema**, y la diferencia importa: la variable la puso quien administra el
//! equipo —o el propio usuario, con la ventana— y se lee sin cifrado; la entrada del almacén la
//! escribe la ventana y va cifrada.
//!
//! Lo que aquí está arreglado es una confusión que costaba cara: antes se **guardaba** con el
//! identificador del proveedor y se **leía** con la cuenta que dijera la configuración, así que
//! una clave escrita desde la ventana quedaba donde el servicio no la buscaba, y el síntoma era
//! «no se encontró la credencial» con la clave guardada. Ahora hay un solo nombre: el que está
//! escrito en la configuración es el mismo con el que se guarda, se lee, se prueba y se borra.
use std::fmt;

use ultra_ai_config::CredentialRef;

/// El nombre del servicio en el almacén del sistema.
///
/// Es el mismo que usa el resto del programa: si cambiara aquí, la ventana guardaría las claves
/// donde el servicio no las busca, y el fallo sería «no hay clave» con la clave guardada.
const SERVICIO: &str = "UltraCaptions";

/// Una clave de API.
///
/// No implementa `Display` ni `Clone` a propósito, y su `Debug` la redacta. Es la única forma de
/// que no acabe en un registro por descuido: quien quiera el valor tiene que pedirlo con
/// `exponer`, y eso se ve al leer el código.
pub struct Clave(String);

impl Clave {
    /// Envuelve un valor leído del almacén o del entorno.
    #[must_use]
    pub fn nueva(valor: impl Into<String>) -> Self {
        Self(valor.into())
    }

    /// El valor, para quien tenga que usarlo.
    #[must_use]
    pub fn exponer(&self) -> &str {
        &self.0
    }

    /// Si está vacía, que es lo mismo que no tener clave.
    #[must_use]
    pub fn esta_vacia(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl fmt::Debug for Clave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Se dice que hay clave, no cuál. Ni la longitud: una longitud también informa.
        f.write_str("Clave(<oculta>)")
    }
}

/// De dónde sale —o dónde se pone— una clave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    /// Una variable de entorno del usuario.
    Entorno,
    /// Una entrada del almacén de credenciales del sistema.
    Almacen,
}

/// La referencia de configuración que corresponde a un origen y un nombre.
///
/// Es la conversión que hace que el nombre sea **uno solo**: lo que se ve en el campo es lo que
/// se escribe en la configuración, y con eso el servicio busca donde la ventana guardó.
#[must_use]
pub fn a_referencia(origen: Origen, nombre: &str) -> CredentialRef {
    let nombre = nombre.trim().to_string();
    match origen {
        Origen::Entorno => CredentialRef::EnvVar { name: nombre },
        Origen::Almacen => CredentialRef::Keyring { entry: nombre },
    }
}

/// El origen y el nombre que dice una referencia de la configuración.
///
/// Devuelve `None` para una referencia vacía: un proveedor local no tiene credencial, y eso no
/// es un error que haya que contar.
#[must_use]
pub fn de_referencia(referencia: &CredentialRef) -> Option<(Origen, String)> {
    match referencia {
        CredentialRef::None => None,
        CredentialRef::EnvVar { name } => Some((Origen::Entorno, name.trim().to_string())),
        CredentialRef::Keyring { entry } => Some((Origen::Almacen, entry.trim().to_string())),
    }
}

/// El nombre con el que se propone crear la variable de un proveedor.
///
/// Se deriva del identificador en mayúsculas: `groq` → `GROQ_API_KEY`. Es la convención que ya
/// usan los documentos y los ejemplos, y adivinarla distinto obligaría a documentar dos. Es solo
/// una **propuesta**: el campo se puede cambiar, y lo que se guarde será lo que se escriba.
#[must_use]
pub fn nombre_convencional(proveedor: &str) -> String {
    let mut nombre = String::with_capacity(proveedor.len() + 8);
    for caracter in proveedor.chars() {
        if caracter.is_ascii_alphanumeric() {
            nombre.push(caracter.to_ascii_uppercase());
        } else {
            nombre.push('_');
        }
    }
    nombre.push_str("_API_KEY");
    nombre
}

/// La entrada del almacén del sistema para una cuenta.
///
/// La cuenta es el nombre que el usuario escribió, no el identificador del proveedor: es lo que
/// hace que la configuración y el almacén hablen del mismo sitio.
fn entrada(cuenta: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICIO, cuenta).map_err(|error| {
        // El mensaje del almacén no lleva la clave, pero se recorta por si acaso.
        format!("el almacén del sistema no está disponible: {error}")
    })
}

/// Lee la clave de donde se le diga, si la hay.
///
/// Para una variable de entorno se mira primero lo que el sistema tiene **guardado** —el registro
/// en Windows, el fichero de systemd en Linux— y después el entorno de este proceso: lo primero
/// es lo que verá el servicio, y lo segundo cubre la variable que alguien exportó en su shell sin
/// dejarla puesta para siempre.
///
/// # Errors
///
/// Devuelve el motivo si el almacén del sistema falla al leer. **Que no haya clave no es un
/// error**: es el estado inicial de cualquiera.
pub fn leer(origen: Origen, nombre: &str) -> Result<Option<Clave>, String> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Ok(None);
    }
    match origen {
        Origen::Entorno => Ok(crate::entorno::valor_guardado(nombre)
            .or_else(|| {
                std::env::var(nombre)
                    .ok()
                    .filter(|valor| !valor.trim().is_empty())
            })
            .map(Clave::nueva)),
        Origen::Almacen => match entrada(nombre)?.get_password() {
            Ok(valor) => Ok(Some(Clave::nueva(valor))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(format!("no se pudo leer del almacén: {error}")),
        },
    }
}

/// Guarda —o reemplaza— la clave donde se le diga.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no hay nombre, si la clave está vacía o si el destino
/// rechaza la escritura. **Nunca** incluye el valor en el mensaje.
pub fn guardar(origen: Origen, nombre: &str, clave: &Clave) -> Result<(), String> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err("una credencial necesita nombre".to_string());
    }
    if clave.esta_vacia() {
        return Err("la clave está vacía".to_string());
    }
    match origen {
        Origen::Entorno => crate::entorno::definir(nombre, clave.exponer()),
        Origen::Almacen => entrada(nombre)?
            .set_password(clave.exponer())
            .map_err(|error| format!("no se pudo guardar en el almacén: {error}")),
    }
}

/// Borra la clave de donde se le diga.
///
/// Borrar lo que no existe **no es un error**: el resultado que se busca —que no haya clave— ya
/// se tiene.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el destino rechaza el borrado.
pub fn borrar(origen: Origen, nombre: &str) -> Result<(), String> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Ok(());
    }
    match origen {
        Origen::Entorno => crate::entorno::quitar(nombre),
        Origen::Almacen => match entrada(nombre)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!("no se pudo borrar del almacén: {error}")),
        },
    }
}

/// Si hay una clave con ese nombre en ese origen.
///
/// No poder preguntar —el almacén caído— cuenta como que no hay: es lo que la ventana necesita
/// saber para decidir si ofrece crearla o gestionarla.
#[must_use]
pub fn existe(origen: Origen, nombre: &str) -> bool {
    matches!(leer(origen, nombre), Ok(Some(clave)) if !clave.esta_vacia())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_debug_de_una_clave_no_la_ensena() {
        // Es la prueba que protege la regla: si alguien deriva Debug, esto falla.
        let clave = Clave::nueva("sk-esto-no-debe-salir-nunca");
        let texto = format!("{clave:?}");
        assert!(
            !texto.contains("sk-"),
            "la clave salió en el Debug: {texto}"
        );
        assert!(texto.contains("oculta"));
    }

    #[test]
    fn la_variable_de_entorno_se_propone_desde_el_identificador() {
        assert_eq!(nombre_convencional("groq"), "GROQ_API_KEY");
        assert_eq!(nombre_convencional("mistral"), "MISTRAL_API_KEY");
        assert_eq!(nombre_convencional("mi-proveedor"), "MI_PROVEEDOR_API_KEY");
    }

    #[test]
    fn la_referencia_y_el_origen_van_y_vuelven() {
        // Es lo que garantiza que el nombre que se ve sea el que se guarda y el que se busca.
        for (origen, nombre) in [(Origen::Entorno, "GROQ_API_KEY"), (Origen::Almacen, "groq")] {
            let referencia = a_referencia(origen, nombre);
            let (vuelto, texto) = de_referencia(&referencia).expect("tiene origen");
            assert_eq!(vuelto, origen);
            assert_eq!(texto, nombre);
        }
    }

    #[test]
    fn una_referencia_vacia_no_tiene_origen() {
        assert!(de_referencia(&CredentialRef::None).is_none());
    }

    #[test]
    fn sin_nombre_no_se_guarda_nada() {
        let clave = Clave::nueva("algo");
        assert!(guardar(Origen::Almacen, "  ", &clave).is_err());
        assert!(guardar(Origen::Entorno, "  ", &clave).is_err());
    }

    #[test]
    fn una_clave_vacia_no_se_guarda() {
        // Guardar el vacío sería crear una entrada que nadie puede usar y que además tapa la
        // pregunta de si había clave.
        let error =
            guardar(Origen::Entorno, "NOMBRE", &Clave::nueva("   ")).expect_err("vacía no vale");
        assert!(error.contains("vacía"), "{error}");
    }

    #[test]
    fn una_clave_en_blanco_cuenta_como_que_no_hay() {
        assert!(Clave::nueva("   ").esta_vacia());
        assert!(!Clave::nueva("algo").esta_vacia());
    }

    #[test]
    fn borrar_lo_que_no_existe_no_es_un_error() {
        assert!(borrar(Origen::Almacen, "nombre-que-no-existe-seguro").is_ok());
        assert!(borrar(Origen::Entorno, "").is_ok());
    }

    /// Guardar, leer y borrar en el almacén del sistema de verdad.
    ///
    /// Se marca `#[ignore]` porque **toca el almacén de quien lo ejecute**: en la integración
    /// continua no hay servicio de secretos, y en un equipo ajeno escribiría en el almacén de su
    /// dueño. Se ejecuta a mano.
    #[test]
    #[ignore = "escribe en el almacén del sistema; se ejecuta a mano"]
    fn guardar_leer_y_borrar_en_el_almacen() {
        let nombre = "prueba-almacen-ultra";
        let _ = borrar(Origen::Almacen, nombre);
        assert!(
            !existe(Origen::Almacen, nombre),
            "al empezar no debe haber nada"
        );

        guardar(
            Origen::Almacen,
            nombre,
            &Clave::nueva("valor-de-prueba-no-real"),
        )
        .expect("se puede guardar");
        assert!(existe(Origen::Almacen, nombre));

        let leida = leer(Origen::Almacen, nombre)
            .expect("se puede leer")
            .expect("hay algo guardado");
        assert_eq!(leida.exponer(), "valor-de-prueba-no-real");

        borrar(Origen::Almacen, nombre).expect("se puede borrar");
        assert!(
            !existe(Origen::Almacen, nombre),
            "después de borrar, no hay"
        );
    }
}
