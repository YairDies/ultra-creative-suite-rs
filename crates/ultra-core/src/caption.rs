//! Modelo de una línea de subtítulo.
//!
//! Equivale a `Models/CaptionEntry.cs` de la obra original. Una línea es la
//! misma venga de una transcripción automática o de haberse escrito y medido a
//! mano: el resto de la aplicación no necesita saber de dónde salió.

use std::time::Duration;

/// Una línea de subtítulo con su intervalo de tiempo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptionEntry {
    /// Instante de inicio.
    pub start: Duration,
    /// Instante de fin.
    pub end: Duration,
    /// Texto de la línea, sin espacios sobrantes en los extremos.
    pub text: String,
}

impl CaptionEntry {
    /// Crea una línea.
    pub fn new(start: Duration, end: Duration, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
        }
    }

    /// Representación del inicio para la lista y el panel de detalle.
    ///
    /// Se corresponde con `StartDisplay` del original (`mm:ss.ff`).
    pub fn start_display(&self) -> String {
        format_mmss_ff(self.start)
    }

    /// Representación del fin para la lista y el panel de detalle.
    pub fn end_display(&self) -> String {
        format_mmss_ff(self.end)
    }

    /// Duración de la línea, o cero si el fin es anterior al inicio.
    pub fn duration(&self) -> Duration {
        self.end.saturating_sub(self.start)
    }
}

/// Formatea una duración como `mm:ss.ff`, igual que el original.
///
/// El original usa `TimeSpan.ToString(@"mm\:ss\.ff")`, donde `mm` es el minuto
/// dentro de la hora (da la vuelta a los 60) y `ff` son centésimas truncadas.
/// Se replica tal cual para que los tiempos mostrados coincidan.
pub fn format_mmss_ff(t: Duration) -> String {
    let total_ms = u64::try_from(t.as_millis()).unwrap_or(u64::MAX);
    let minutes = (total_ms / 60_000) % 60;
    let seconds = (total_ms / 1_000) % 60;
    let hundredths = (total_ms % 1_000) / 10;
    format!("{minutes:02}:{seconds:02}.{hundredths:02}")
}
