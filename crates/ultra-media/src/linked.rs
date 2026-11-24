//! Leer los medios **enlazando** FFmpeg, en vez de ejecutar `ffprobe`.
//!
//! ## Para qué
//!
//! Empaquetar. Dentro de un Flatpak no existen los programas `ffmpeg` ni
//! `ffprobe`, y el runtime no los trae, así que la ruta que ejecuta procesos no
//! puede funcionar ahí. Enlazando, la biblioteca va dentro del paquete.
//!
//! ## Por qué convive con la otra
//!
//! Ejecutar tiene una ventaja que no se tira a la ligera: funciona en cualquier
//! máquina que tenga FFmpeg instalado, **sin necesidad de cabeceras al compilar**.
//! Enlazar obliga a tener las bibliotecas de desarrollo delante, y eso convierte
//! una compilación en algo que puede fallar por el entorno y no por el código.
//!
//! Por eso esto vive detrás de la característica `linked`: se puede probar sin
//! cambiar lo que usan los demás, y el día que esté probado se decide.

use crate::error::MediaError;
use crate::info::{AudioFormat, MediaInfo};
use std::path::Path;
use std::time::Duration;

/// Los microsegundos que FFmpeg usa como unidad de tiempo.
const TIME_BASE: i64 = 1_000_000;

/// Lee la información de un medio enlazando FFmpeg.
///
/// # Errors
///
/// Devuelve un error si el fichero no se puede abrir o no se puede leer su
/// cabecera.
pub fn probe(path: &Path) -> Result<MediaInfo, MediaError> {
    ffmpeg_next::init().map_err(|error| MediaError::AudioOutput(error.to_string()))?;

    let context = ffmpeg_next::format::input(&path)
        .map_err(|error| MediaError::AudioOutput(error.to_string()))?;

    let duration = match context.duration() {
        // Un contenedor puede no declarar la duración, y eso no es un fallo: es
        // que no la sabe, igual que cuando `ffprobe` devuelve vacío.
        value if value > 0 => Some(Duration::from_micros((value / TIME_BASE) as u64)),
        _ => None,
    };

    let mut has_video = false;
    let mut audio = None;

    for stream in context.streams() {
        let parameters = stream.parameters();
        match parameters.medium() {
            ffmpeg_next::media::Type::Video => {
                // Las portadas de los ficheros de audio vienen como una pista de
                // vídeo de un solo fotograma. Contarlas como vídeo haría que un
                // `.mp3` pareciera un vídeo, y la interfaz ofrecería una imagen
                // que no existe.
                if !is_cover_art(&stream) {
                    has_video = true;
                }
            }
            ffmpeg_next::media::Type::Audio => {
                if audio.is_none() {
                    let rate = parameters.sample_rate();
                    let channels = parameters.channels();
                    if rate > 0 && channels > 0 {
                        audio = Some(AudioFormat {
                            sample_rate: rate as u32,
                            channels: channels as u16,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    Ok(MediaInfo {
        duration,
        has_video,
        audio,
    })
}

/// Si la pista es una portada incrustada y no vídeo de verdad.
///
/// Se reconoce por llevar la disposición de «adjunto»: es la misma marca que
/// `ffprobe` pone en `attached_pic`, y la que ya usa la ruta que ejecuta.
fn is_cover_art(stream: &ffmpeg_next::format::stream::Stream) -> bool {
    let disposition = stream.disposition();
    disposition.contains(ffmpeg_next::format::stream::Disposition::ATTACHED_PIC)
}
