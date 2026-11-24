//! Guardado de las claves de API.
//!
//! La clave **nunca** se escribe en un fichero de configuración: va al almacén
//! de credenciales del sistema, que en Windows es el Administrador de
//! credenciales (protegido por DPAPI) y en Linux el servicio de secretos del
//! escritorio. Así, aunque alguien copie la carpeta de configuración, no se
//! lleva las claves.

use crate::config::SERVICE;
use crate::error::AiError;
use std::collections::HashMap;
use std::sync::Mutex;

/// Dónde se guardan y de dónde se leen las claves.
pub trait SecretStore: Send + Sync {
    /// Guarda o reemplaza la clave de una cuenta.
    fn set(&self, account: &str, secret: &str) -> Result<(), AiError>;
    /// Lee la clave de una cuenta, si la hay.
    fn get(&self, account: &str) -> Result<Option<String>, AiError>;
    /// Borra la clave de una cuenta. Borrar lo que no existe no es un error.
    fn delete(&self, account: &str) -> Result<(), AiError>;
}

/// El almacén del sistema.
///
/// Se apoya en la crate `keyring`, que elige el almacén propio de cada
/// plataforma. En Linux su backend (servicio de secretos por D-Bus) es Rust
/// puro, así que no arrastra cabeceras de C al flujo de integración continua.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemStore;

impl SystemStore {
    fn entry(account: &str) -> Result<keyring::Entry, AiError> {
        keyring::Entry::new(SERVICE, account).map_err(|error| AiError::Storage(error.to_string()))
    }
}

impl SecretStore for SystemStore {
    fn set(&self, account: &str, secret: &str) -> Result<(), AiError> {
        Self::entry(account)?
            .set_password(secret)
            .map_err(|error| AiError::Storage(error.to_string()))
    }

    fn get(&self, account: &str) -> Result<Option<String>, AiError> {
        match Self::entry(account)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            // Que no haya clave guardada es el estado inicial, no un fallo.
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(AiError::Storage(error.to_string())),
        }
    }

    fn delete(&self, account: &str) -> Result<(), AiError> {
        match Self::entry(account)?.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(AiError::Storage(error.to_string())),
        }
    }
}

/// Almacén en memoria, para las pruebas y para no tocar las claves reales.
#[derive(Debug, Default)]
pub struct MemoryStore {
    secrets: Mutex<HashMap<String, String>>,
}

impl MemoryStore {
    /// Crea un almacén vacío.
    pub fn new() -> Self {
        Self::default()
    }

    /// Cuántas claves guarda.
    pub fn len(&self) -> usize {
        self.secrets.lock().map(|map| map.len()).unwrap_or(0)
    }

    /// Si está vacío.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl SecretStore for MemoryStore {
    fn set(&self, account: &str, secret: &str) -> Result<(), AiError> {
        let mut secrets = self
            .secrets
            .lock()
            .map_err(|_| AiError::Storage("el almacén en memoria quedó bloqueado".to_string()))?;
        secrets.insert(account.to_string(), secret.to_string());
        Ok(())
    }

    fn get(&self, account: &str) -> Result<Option<String>, AiError> {
        let secrets = self
            .secrets
            .lock()
            .map_err(|_| AiError::Storage("el almacén en memoria quedó bloqueado".to_string()))?;
        Ok(secrets.get(account).cloned())
    }

    fn delete(&self, account: &str) -> Result<(), AiError> {
        let mut secrets = self
            .secrets
            .lock()
            .map_err(|_| AiError::Storage("el almacén en memoria quedó bloqueado".to_string()))?;
        secrets.remove(account);
        Ok(())
    }
}
