//! Conversión de los bytes que entrega FFmpeg en muestras de audio.

/// Acumula la salida de FFmpeg y la convierte en muestras `f32`.
///
/// FFmpeg entrega la salida en trozos que no tienen por qué coincidir con una
/// muestra: un trozo puede terminar a mitad de una muestra de cuatro bytes. Sin
/// acumular el resto, esa mitad se perdería y el audio saldría desalineado entre
/// los dos canales, que se oye como un chasquido continuo. Por eso el resto se
/// guarda y se une al trozo siguiente.
#[derive(Debug, Default)]
pub struct PcmAccumulator {
    pending: Vec<u8>,
}

impl PcmAccumulator {
    /// Crea un acumulador vacío.
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade un trozo y devuelve las muestras que ya están completas.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<f32> {
        self.pending.extend_from_slice(chunk);

        let usable = self.pending.len() - (self.pending.len() % 4);
        let samples = self.pending[..usable]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes))
            .collect();

        self.pending.drain(..usable);
        samples
    }

    /// Bytes que quedaron a medias.
    ///
    /// Al terminar un fichero bien formado debería ser cero: si no lo es, el
    /// último trozo venía cortado.
    pub fn pending_bytes(&self) -> usize {
        self.pending.len()
    }
}
