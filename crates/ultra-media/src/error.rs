//! Errores de la capa de medios.

use std::fmt;
use std::io;

/// Lo que puede salir mal al leer un medio.
#[derive(Debug)]
pub enum MediaError {
    /// No se encontró FFmpeg ni ffprobe.
    FfmpegNotFound,
    /// Falló una operación de entrada o salida.
    Io(io::Error),
    /// ffprobe terminó con error; lleva su mensaje.
    ProbeFailed(String),
    /// ffprobe respondió algo que no se entiende.
    ProbeParse(String),
    /// El fichero no tiene ninguna pista de audio.
    NoAudioStream,
    /// La máquina no tiene ningún dispositivo de salida de audio.
    NoAudioDevice,
    /// El dispositivo de audio rechazó algo.
    AudioOutput(String),
    /// Falló la decodificación; lleva el mensaje de FFmpeg.
    DecodeFailed(String),
}

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FfmpegNotFound => write!(
                f,
                "no se encontró FFmpeg. Instálalo o deja que la aplicación lo descargue"
            ),
            Self::Io(error) => write!(f, "error de entrada/salida: {error}"),
            Self::ProbeFailed(detail) => write!(f, "no se pudo leer el medio: {detail}"),
            Self::ProbeParse(detail) => write!(f, "respuesta inesperada de ffprobe: {detail}"),
            Self::NoAudioStream => write!(f, "el fichero no tiene pista de audio"),
            Self::NoAudioDevice => write!(f, "esta máquina no tiene salida de audio"),
            Self::AudioOutput(detail) => write!(f, "problema con la salida de audio: {detail}"),
            Self::DecodeFailed(detail) => write!(f, "falló la decodificación: {detail}"),
        }
    }
}

impl std::error::Error for MediaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for MediaError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
