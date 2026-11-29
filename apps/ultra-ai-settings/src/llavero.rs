//! Las claves de API: dónde están, y cómo no acaban impresas.
//!
//! # Por qué el llavero y no un fichero
//!
//! Una clave en un fichero de configuración viaja con la carpeta: una copia de seguridad, una
//! sincronización o un `git commit` se la llevan. El llavero del sistema lo guarda cifrado con
//! la cuenta del usuario —DPAPI en Windows, el servicio de secretos en Linux—, así que copiar la
//! configuración **no** copia las claves.
//!
//! # La regla que no se rompe
//!
//! El valor **no se imprime nunca**: ni en un registro, ni en un mensaje de error, ni en el
//! `Debug` de una estructura. No basta con acordarse de no hacerlo; por eso el valor se guarda
//! en un tipo que no implementa `Display` y cuyo `Debug` dice `Clave(<oculta>)`.
//!
//! # Las dos formas de tener una clave, y por qué se distinguen
//!
//! * **variable de entorno**: la pone quien administra el equipo, y la interfaz **no debe
//!   pisarla** —sobrescribirla sin querer dejaría el servicio usando una clave que nadie
//!   espera—; se muestra como «usando variable de entorno» y no se deja editar;
//! * **llavero**: la escribe el usuario desde la ventana, y se puede cambiar y borrar.
use std::fmt;

/// El nombre del servicio en el llavero.
///
/// Es el mismo que usa el resto del programa: si cambiara aquí, la ventana guardaría las claves
/// donde el servicio no las busca, y el fallo sería «no hay clave» con la clave guardada.
const SERVICIO: &str = "UltraCaptions";

/// Una clave de API.
///
/// No implementa `Display` ni `Clone` a propósito, y su `Debug` la redacta. Es la única
/// forma de que no acabe en un registro por descuido: quien quiera el valor tiene que pedirlo con
/// `exponer`, y eso se ve al leer el código.
pub struct Clave(String);

impl Clave {
    /// Envuelve un valor leído del llavero o del entorno.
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

/// De dónde sale la clave de un proveedor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    /// La pone el entorno; la interfaz no la toca.
    Entorno,
    /// Está en el llavero, puesta desde la ventana.
    Llavero,
    /// No hay ninguna.
    Ninguna,
}

/// Cómo está la clave de una cuenta, sin decir cuál es.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estado {
    /// De dónde sale.
    pub origen: Origen,
    /// Nombre de la variable de entorno, si es de ahí. Sirve para poder enseñarlo.
    pub variable: Option<String>,
}

impl Estado {
    /// Si la interfaz debe dejar editarla.
    ///
    /// Con una variable de entorno delante, **no**: sobrescribirla desde la ventana dejaría al
    /// servicio usando una clave que quien administra el equipo no puso.
    #[must_use]
    pub fn se_puede_editar(&self) -> bool {
        self.origen != Origen::Entorno
    }
}

/// La variable de entorno que se mira para un proveedor.
///
/// Se deriva del identificador en mayúsculas: `groq` → `GROQ_API_KEY`. Es la convención que
/// ya usan los documentos y los ejemplos, y adivinarla distinto obligaría a documentar dos.
#[must_use]
pub fn variable_de(proveedor: &str) -> String {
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
/// La entrada del llavero para un proveedor.
fn entrada(proveedor: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICIO, proveedor).map_err(|error| {
        // El mensaje del llavero no lleva la clave, pero se recorta por si acaso.
        format!("el llavero no está disponible: {error}")
    })
}

/// Guarda la clave de un proveedor en el llavero.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el llavero no está o rechaza la escritura. Nunca
/// incluye el valor en el mensaje.
pub fn guardar(proveedor: &str, clave: &Clave) -> Result<(), String> {
    entrada(proveedor)?
        .set_password(clave.exponer())
        .map_err(|error| format!("no se pudo guardar en el llavero: {error}"))
}

/// Lee la clave de un proveedor del llavero, si la hay.
///
/// # Errors
///
/// Devuelve el motivo si el llavero falla al leer. **Que no haya clave no es un error**: es el
/// estado inicial de cualquiera.
pub fn leer(proveedor: &str) -> Result<Option<Clave>, String> {
    match entrada(proveedor)?.get_password() {
        Ok(valor) => Ok(Some(Clave::nueva(valor))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(format!("no se pudo leer del llavero: {error}")),
    }
}

/// Borra la clave de un proveedor del llavero.
///
/// Borrar lo que no existe **no es un error**: el resultado que se busca —que no haya clave— ya
/// se tiene.
///
/// # Errors
///
/// Devuelve el motivo si el llavero falla.
pub fn borrar(proveedor: &str) -> Result<(), String> {
    match entrada(proveedor)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!("no se pudo borrar del llavero: {error}")),
    }
}

/// Cómo está la clave de un proveedor: de dónde sale y si se puede editar.
///
/// Se mira **primero el entorno**: si está, manda, y el llavero ni se consulta. Así una variable
/// de entorno puesta a propósito para una prueba no se ve tapada por lo que hubiera guardado.
#[must_use]
pub fn estado(proveedor: &str) -> Estado {
    let variable = variable_de(proveedor);
    if std::env::var_os(&variable).is_some_and(|valor| !valor.is_empty()) {
        return Estado {
            origen: Origen::Entorno,
            variable: Some(variable),
        };
    }
    // Si el llavero no responde, se informa de que no hay clave en vez de fallar: no poder
    // preguntar no es lo mismo que haber encontrado algo.
    let en_llavero = matches!(leer(proveedor), Ok(Some(clave)) if !clave.esta_vacia());
    Estado {
        origen: if en_llavero {
            Origen::Llavero
        } else {
            Origen::Ninguna
        },
        variable: None,
    }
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
    fn la_variable_de_entorno_se_deriva_del_identificador() {
        assert_eq!(variable_de("groq"), "GROQ_API_KEY");
        assert_eq!(variable_de("mistral"), "MISTRAL_API_KEY");
        assert_eq!(variable_de("mi-proveedor"), "MI_PROVEEDOR_API_KEY");
    }

    #[test]
    fn con_variable_de_entorno_no_se_deja_editar() {
        // Sobrescribirla desde la ventana dejaría al servicio con una clave que nadie puso.
        let estado = Estado {
            origen: Origen::Entorno,
            variable: Some("GROQ_API_KEY".to_string()),
        };
        assert!(!estado.se_puede_editar());
    }

    #[test]
    fn sin_variable_y_sin_llavero_si_se_deja_editar() {
        let estado = Estado {
            origen: Origen::Ninguna,
            variable: None,
        };
        assert!(estado.se_puede_editar());
    }

    #[test]
    fn una_clave_en_blanco_cuenta_como_que_no_hay() {
        assert!(Clave::nueva("   ").esta_vacia());
        assert!(!Clave::nueva("algo").esta_vacia());
    }

    /// Guardar, leer, borrar: el viaje completo por el llavero de verdad.
    ///
    /// Se marca `#[ignore]` porque **toca el llavero del sistema**: en la integración continua no
    /// hay servicio de secretos, y en un equipo ajeno escribiría en el almacén de quien ejecute.
    /// Se ejecuta a mano, que es lo que pide el paso 3.2 como prueba.
    #[test]
    #[ignore = "escribe en el llavero del sistema; se ejecuta a mano"]
    fn guardar_leer_y_borrar_en_el_llavero() {
        let proveedor = "prueba-llavero-ultra";
        // Se empieza limpio: si quedó algo de una ejecución anterior, no debe contaminar.
        borrar(proveedor).expect("se puede borrar");
        assert!(
            leer(proveedor).expect("se puede leer").is_none(),
            "al empezar no debe haber nada guardado"
        );

        let clave = Clave::nueva("valor-de-prueba-no-real");
        guardar(proveedor, &clave).expect("se puede guardar");

        // Se lee y **se recupera el mismo valor**: es lo que demuestra que el viaje completo
        // funciona, y no solo que la escritura no falló.
        let leida = leer(proveedor)
            .expect("se puede leer")
            .expect("hay algo guardado");
        assert_eq!(leida.exponer(), "valor-de-prueba-no-real");

        borrar(proveedor).expect("se puede borrar");
        // Se compara con is_none y no con == porque el tipo no implementa igualdad a
        // propósito: comparar secretos no es algo que haga falta, y permitirlo invita a hacerlo.
        assert!(
            leer(proveedor).expect("se puede leer").is_none(),
            "después de borrar, el campo queda vacío"
        );
    }
}
