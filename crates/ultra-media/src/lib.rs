//! # ultra-media
//!
//! Decodificación, reproducción, duración, posición y búsqueda temporal.
//!
//! ## La frontera
//!
//! La aplicación nunca habla con FFmpeg directamente. Todo pasa por el trait
//! [`MediaSource`], y eso da tres cosas:
//!
//! * la interfaz no conoce el proceso externo ni sus argumentos;
//! * se puede cambiar de implementación (FFmpeg en proceso, Symphonia, Media
//!   Foundation) sin tocar ni la interfaz ni el núcleo;
//! * se puede sustituir por una implementación de prueba que no necesita audio
//!   ni ficheros reales, que es lo que permite probar la reproducción sin
//!   tarjeta de sonido.
//!
//! ## Licencia de FFmpeg
//!
//! Se usa la compilación LGPL, que basta para leer audio. Si en el futuro
//! hiciera falta un códec GPL, no habría conflicto: el proyecto es GPL-3.0 de
//! todas formas.

mod error;
mod ffmpeg;
mod info;
mod pcm;
mod playback;

pub use error::MediaError;
pub use ffmpeg::{
    AudioParaTranscribir, Ffmpeg, audio_para_transcribir, decode_pcm, extract_frame, ffmpeg_path,
    ffprobe_path, is_available, probe,
};
pub use info::{AudioFormat, MediaInfo, PcmFormat, parse_ffprobe_json};
pub use pcm::PcmAccumulator;
pub use playback::{PcmBuffer, Player, Sink, SpeakerSink, audio_output_available};

use std::time::Duration;

/// Flujo de muestras de audio ya decodificadas.
///
/// Cada elemento es un bloque de muestras entrelazadas por canal, o el error
/// que terminó la decodificación.
pub type PcmStream = Box<dyn Iterator<Item = Result<Vec<f32>, MediaError>> + Send>;

/// Lo que la aplicación necesita de un medio.
///
/// Es deliberadamente pequeño: lo justo para situar la línea de tiempo y
/// escuchar. Cualquier cosa que no sea esto no debería estar aquí.
pub trait MediaSource: Send {
    /// Duración, pistas y formato, ya leídos.
    fn info(&self) -> &MediaInfo;

    /// Decodifica audio desde una posición, en el formato pedido.
    ///
    /// La posición es una sugerencia de rapidez: se busca antes de decodificar,
    /// así que la primera muestra puede caer unas décimas antes o después. Para
    /// una línea de subtítulo eso es irrelevante; para muestras exactas habría
    /// que decodificar y descartar, y eso no lo necesita esta aplicación.
    fn decode_from(&self, from: Duration, format: PcmFormat) -> Result<PcmStream, MediaError>;
}
