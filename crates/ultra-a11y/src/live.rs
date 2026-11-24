//! La región viva: dónde se publican los cambios para que se anuncien.
//!
//! ## Por qué no se anuncia todo
//!
//! La posición de reproducción cambia cinco veces por segundo. Si cada cambio
//! se anunciara, el lector de pantalla no terminaría una frase antes de que la
//! siguiente la interrumpiera, y la aplicación sería inservible. Lo mismo vale
//! para una barra de progreso o un contador.
//!
//! Por eso las publicaciones **educadas** se quedan solo con la última: al
//! usuario le da igual que hubo cien posiciones intermedias, quiere saber dónde
//! está ahora. Y las **urgentes** se acumulan en orden, porque interrumpir es
//! exactamente lo que se les pide.
//!
//! Además no se repite el mismo mensaje dos veces seguidas: un estado que no
//! cambia no tiene nada que contar.

use crate::announce::{Announcement, Priority};
use std::collections::VecDeque;

/// Un sitio donde publicar cambios para que se anuncien.
#[derive(Debug, Default)]
pub struct LiveRegion {
    /// Lo último publicado con calma. Sustituye a lo anterior.
    polite: Option<String>,
    /// Lo urgente, en orden de llegada.
    assertive: VecDeque<String>,
    /// Lo último que se anunció, para no repetirse.
    last_announced: Option<String>,
}

impl LiveRegion {
    /// Crea una región vacía.
    pub fn new() -> Self {
        Self::default()
    }

    /// Publica un cambio.
    ///
    /// Si es educado y ya había otro esperando, el nuevo lo sustituye. Si es
    /// urgente, se pone detrás de los urgentes que ya hubiera.
    pub fn publish(&mut self, text: impl Into<String>, priority: Priority) {
        let text = text.into();

        match priority {
            Priority::Polite => self.polite = Some(text),
            Priority::Assertive => self.assertive.push_back(text),
        }
    }

    /// Saca el siguiente anuncio, si hay algo que decir.
    ///
    /// Lo urgente va primero. Devuelve `None` cuando no queda nada, o cuando lo
    /// que queda es exactamente lo que se acaba de anunciar.
    pub fn take(&mut self) -> Option<Announcement> {
        if let Some(text) = self.assertive.pop_front() {
            self.last_announced = Some(text.clone());
            return Some(Announcement::assertive(text));
        }

        let text = self.polite.take()?;

        // Un mensaje idéntico al anterior no aporta nada, y repetirlo es ruido.
        if self.last_announced.as_deref() == Some(text.as_str()) {
            return None;
        }

        self.last_announced = Some(text.clone());
        Some(Announcement::polite(text))
    }

    /// Si no hay nada pendiente.
    pub fn is_empty(&self) -> bool {
        self.polite.is_none() && self.assertive.is_empty()
    }

    /// Lo que está pendiente, sin sacarlo.
    pub fn pending(&self) -> usize {
        usize::from(self.polite.is_some()) + self.assertive.len()
    }

    /// Descarta lo pendiente y olvida lo último anunciado.
    ///
    /// Se usa cuando cambia el contexto —se abre otro fichero, se cierra la
    /// ventana— y lo que iba a decirse ya no viene a cuento. Olvidar también lo
    /// último anunciado es deliberado: si no, el primer mensaje del contexto
    /// nuevo se callaría por parecerse al último del anterior, que es
    /// exactamente lo contrario de lo que se quiere.
    pub fn clear(&mut self) {
        self.polite = None;
        self.assertive.clear();
        self.last_announced = None;
    }
}
