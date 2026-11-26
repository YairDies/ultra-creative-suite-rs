//! De una referencia a una credencial, al secreto.
//!
//! La configuración **nunca** lleva la clave; lleva dónde está (ver
//! [`ultra_ai_config::CredentialRef`]). Este crate es el único sitio que la lee, y
//! devuelve un valor que no implementa `Debug` ni `Serialize`: un secreto que se
//! puede imprimir acaba impreso en un registro.
use ultra_ai::SecretStore;
use ultra_ai_config::CredentialRef;
/// Un secreto ya resuelto.
///
/// No deriva `Debug` ni `Clone` a propósito: no hay ninguna razón para copiarlo ni
/// para volcarlo, y ambas cosas se hacen solas cuando el tipo lo permite.
pub struct Secret(String);
impl Secret {
    /// El valor, para quien tenga que usarlo.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Se dice que hay secreto, no cuál es.
        f.write_str("Secret(<oculto>)")
    }
}
/// Lo que puede salir mal al resolver.
#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    /// Se buscó y no está.
    #[error("no se encontró la credencial en {origen}")]
    NotFound {
        /// Dónde se buscó, con el nombre concreto.
        origen: String,
    },
    /// El almacén del sistema falló.
    #[error("el almacén de credenciales falló: {mensaje}")]
    Store {
        /// Detalle del almacén.
        mensaje: String,
    },
    /// La referencia está vacía: no hay dónde buscar.
    #[error("la referencia a la credencial está vacía")]
    Empty,
}
/// Resuelve una referencia leyendo del entorno o del almacén del sistema.
///
/// # Errors
///
/// Devuelve [`SecretError::NotFound`] si la variable o la entrada no existen, y
/// [`SecretError::Store`] si el almacén del sistema responde con un fallo.
pub fn resolve(referencia: &CredentialRef) -> Result<Secret, SecretError> {
    match referencia {
        CredentialRef::None => Ok(Secret(String::new())),
        CredentialRef::EnvVar { name } => {
            let nombre = name.trim();
            if nombre.is_empty() {
                return Err(SecretError::Empty);
            }
            match std::env::var(nombre) {
                Ok(valor) if !valor.is_empty() => Ok(Secret(valor)),
                Ok(_) | Err(_) => Err(SecretError::NotFound {
                    origen: format!("la variable de entorno {nombre}"),
                }),
            }
        }
        CredentialRef::Keyring { entry } => {
            let entrada = entry.trim();
            if entrada.is_empty() {
                return Err(SecretError::Empty);
            }
            let almacen = ultra_ai::SystemStore;
            // Firma real de `ultra_ai::SecretStore`: `Result<Option<String>, AiError>`.
            // `None` es «no hay clave guardada», que no es un fallo del almacén.
            match almacen.get(entrada) {
                Ok(Some(valor)) => Ok(Secret(valor)),
                Ok(None) => Err(SecretError::NotFound {
                    origen: format!("el almacén del sistema ({entrada})"),
                }),
                Err(error) => Err(SecretError::Store {
                    mensaje: error.to_string(),
                }),
            }
        }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn una_referencia_vacia_no_se_puede_resolver() {
        let error = resolve(&CredentialRef::EnvVar {
            name: "  ".to_string(),
        })
        .expect_err("vacío no vale");
        assert!(matches!(error, SecretError::Empty));
    }
    #[test]
    fn una_variable_que_no_existe_dice_donde_busco() {
        let error = resolve(&CredentialRef::EnvVar {
            name: "ULTRA_AI_CLAVE_QUE_NO_EXISTE".to_string(),
        })
        .expect_err("no está");
        assert!(matches!(error, SecretError::NotFound { .. }));
        assert!(error.to_string().contains("ULTRA_AI_CLAVE_QUE_NO_EXISTE"));
    }
    #[test]
    fn sin_credencial_devuelve_un_secreto_vacio() {
        // Los servicios locales no piden clave; no es un fallo.
        let secreto = resolve(&CredentialRef::None).expect("no falla");
        assert!(secreto.expose().is_empty());
    }
    #[test]
    fn el_secreto_no_se_imprime_en_un_registro() {
        // Es la razón de que no derive `Debug`: un `{:?}` descuidado no puede
        // filtrar la clave a un fichero de registro.
        let secreto = Secret("sk-esto-no-debe-salir".to_string());
        let volcado = format!("{secreto:?}");
        assert!(!volcado.contains("sk-esto-no-debe-salir"));
        assert!(volcado.contains("oculto"));
    }
}
