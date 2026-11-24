//! Lo que se necesita saber de un medio, y cómo se lee de ffprobe.

use crate::error::MediaError;
use serde_json::Value;
use std::time::Duration;

/// Formato de una pista de audio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    /// Muestras por segundo.
    pub sample_rate: u32,
    /// Número de canales.
    pub channels: u16,
}

/// Lo que la aplicación necesita saber de un fichero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaInfo {
    /// Duración, si el contenedor la declara. Un flujo en vivo no la tiene.
    pub duration: Option<Duration>,
    /// Si hay pista de vídeo de verdad.
    pub has_video: bool,
    /// Formato de la primera pista de audio, si la hay.
    pub audio: Option<AudioFormat>,
}

impl MediaInfo {
    /// Si el fichero se puede escuchar.
    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }
}

/// Formato de las muestras que se le piden a FFmpeg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmFormat {
    /// Muestras por segundo.
    pub sample_rate: u32,
    /// Canales.
    pub channels: u16,
}

impl Default for PcmFormat {
    /// El formato de trabajo: 48 kHz estéreo, que es lo que reproduce cualquier
    /// tarjeta y lo que espera la salida de audio sin tener que remuestrear.
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            channels: 2,
        }
    }
}

impl PcmFormat {
    /// Una muestra `f32` ocupa cuatro bytes.
    pub const BYTES_PER_SAMPLE: usize = 4;

    /// Bytes de un fotograma completo, es decir, de una muestra por canal.
    pub fn bytes_per_frame(self) -> usize {
        Self::BYTES_PER_SAMPLE * usize::from(self.channels)
    }
}

/// Lee la respuesta JSON de ffprobe.
///
/// Se separa de la ejecución del proceso a propósito: así esta parte, que es la
/// que tiene los casos raros, se prueba sin necesidad de FFmpeg ni de ficheros.
pub fn parse_ffprobe_json(json: &str) -> Result<MediaInfo, MediaError> {
    let root: Value =
        serde_json::from_str(json).map_err(|error| MediaError::ProbeParse(error.to_string()))?;

    // `format.duration` viene como texto decimal, en segundos.
    let duration = root
        .get("format")
        .and_then(|format| format.get("duration"))
        .and_then(Value::as_str)
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map(Duration::from_secs_f64);

    let mut has_video = false;
    let mut audio = None;

    if let Some(streams) = root.get("streams").and_then(Value::as_array) {
        for stream in streams {
            match stream
                .get("codec_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
            {
                "video" => {
                    // Un mp3 con portada lleva una pista de vídeo de un solo
                    // fotograma. Si se contara como vídeo, la aplicación
                    // ofrecería funciones de vídeo sobre un audio.
                    if !is_attached_picture(stream) {
                        has_video = true;
                    }
                }
                "audio" if audio.is_none() => {
                    audio = Some(AudioFormat {
                        sample_rate: number_as_string(stream, "sample_rate"),
                        channels: number_as_u16(stream, "channels"),
                    });
                }
                _ => {}
            }
        }
    }

    Ok(MediaInfo {
        duration,
        has_video,
        audio,
    })
}

/// Si la pista de vídeo es en realidad la portada incrustada de un audio.
fn is_attached_picture(stream: &Value) -> bool {
    stream
        .get("disposition")
        .and_then(|disposition| disposition.get("attached_pic"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        == 1
}

/// ffprobe escribe algunos números como texto, y otros como número.
fn number_as_string(stream: &Value, key: &str) -> u32 {
    stream
        .get(key)
        .and_then(|value| match value {
            Value::String(text) => text.parse().ok(),
            Value::Number(number) => number.as_u64().and_then(|n| u32::try_from(n).ok()),
            _ => None,
        })
        .unwrap_or(0)
}

fn number_as_u16(stream: &Value, key: &str) -> u16 {
    u16::try_from(number_as_string(stream, key)).unwrap_or(0)
}
