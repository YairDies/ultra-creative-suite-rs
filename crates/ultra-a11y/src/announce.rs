//! El anuncio y quien lo entrega.
//!
//! Anunciar es hablar sin mover el foco. Es la diferencia entre una aplicación
//! que se puede usar con lector de pantalla y una que obliga al usuario a ir
//! buscando lo que ha pasado.

use crate::error::A11yError;
use std::sync::Mutex;

/// Cuánta urgencia tiene un anuncio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// Espera a que el lector termine lo que esté diciendo.
    ///
    /// Es lo que corresponde a casi todo: el estado, el progreso, una línea
    /// guardada.
    Polite,
    /// Interrumpe.
    ///
    /// Solo para lo que no puede esperar: un error que detiene el trabajo, algo
    /// que el usuario tiene que atender ya. Abusar de esto hace la aplicación
    /// inutilizable, porque el lector no llega a terminar ninguna frase.
    Assertive,
}

/// Un anuncio para el lector de pantalla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement {
    /// Lo que se dice.
    pub text: String,
    /// Con cuánta urgencia.
    pub priority: Priority,
}

impl Announcement {
    /// Un anuncio que espera su turno.
    pub fn polite(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            priority: Priority::Polite,
        }
    }

    /// Un anuncio que interrumpe.
    pub fn assertive(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            priority: Priority::Assertive,
        }
    }
}

/// Quien sabe entregar un anuncio al lector de pantalla.
///
/// Lo implementa la interfaz, y no esta crate, por un motivo de fondo: quien
/// posee la ventana posee su árbol de accesibilidad. En Windows el anuncio se
/// hace con una región viva del propio elemento, y en Linux con la de AT-SPI;
/// en los dos casos hace falta el elemento, que solo conoce quien lo creó. Aquí
/// vive el contrato y la política, que es lo que se puede compartir.
pub trait Announcer: Send + Sync {
    /// Entrega un anuncio.
    fn announce(&self, announcement: &Announcement) -> Result<(), A11yError>;
}

/// Un anunciante que guarda lo anunciado en vez de decirlo.
///
/// Sirve para dos cosas: comprobar en las pruebas qué se habría anunciado, y
/// actuar de anunciante mudo cuando no hay ningún lector de pantalla al que
/// hablar.
#[derive(Debug, Default)]
pub struct RecordingAnnouncer {
    announcements: Mutex<Vec<Announcement>>,
}

impl RecordingAnnouncer {
    /// Crea un anunciante vacío.
    pub fn new() -> Self {
        Self::default()
    }

    /// Todo lo anunciado hasta ahora, en orden.
    pub fn announcements(&self) -> Vec<Announcement> {
        self.announcements
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default()
    }

    /// El último anuncio, si hubo alguno.
    pub fn last(&self) -> Option<Announcement> {
        self.announcements().last().cloned()
    }

    /// Cuántos anuncios se han entregado.
    pub fn len(&self) -> usize {
        self.announcements
            .lock()
            .map(|list| list.len())
            .unwrap_or(0)
    }

    /// Si no se ha anunciado nada.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Olvida lo anunciado.
    pub fn clear(&self) {
        if let Ok(mut list) = self.announcements.lock() {
            list.clear();
        }
    }

    /// El texto de todo lo anunciado, para comparar de una vez.
    pub fn texts(&self) -> Vec<String> {
        self.announcements()
            .into_iter()
            .map(|announcement| announcement.text)
            .collect()
    }
}

impl Announcer for RecordingAnnouncer {
    fn announce(&self, announcement: &Announcement) -> Result<(), A11yError> {
        let mut list = self.announcements.lock().map_err(|_| {
            A11yError::Platform("el registro de anuncios quedó bloqueado".to_string())
        })?;
        list.push(announcement.clone());
        Ok(())
    }
}
