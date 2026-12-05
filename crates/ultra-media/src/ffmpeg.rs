//! Implementación de la capa de medios sobre FFmpeg.
//!
//! ## Por qué se conduce el proceso a mano
//!
//! La crate `ffmpeg-sidecar` se usa para localizar los binarios, que es donde
//! aporta algo que merece la pena: sabe encontrar un FFmpeg colocado junto al
//! ejecutable, que es como se distribuirá la aplicación.
//!
//! La ejecución, en cambio, se hace con `std::process::Command`, por dos
//! motivos concretos:
//!
//! * su iterador de eventos toma prestado el proceso hijo, de modo que no se
//!   puede guardar junto a él;
//! * hace falta **poseer** el proceso para poder terminarlo, y terminar el
//!   proceso es exactamente lo que significa detener la reproducción.

use crate::error::MediaError;
use crate::info::{MediaInfo, PcmFormat, parse_ffprobe_json};
use crate::pcm::PcmAccumulator;
use crate::{MediaSource, PcmStream};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Tamaño del bloque con el que se lee la salida de FFmpeg.
const READ_BUFFER: usize = 64 * 1024;

/// Un fichero de medios abierto con FFmpeg.
#[derive(Debug, Clone)]
pub struct Ffmpeg {
    path: PathBuf,
    info: MediaInfo,
}

impl Ffmpeg {
    /// Abre un fichero y lee lo que hace falta saber de él.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MediaError> {
        let path = path.as_ref().to_path_buf();
        let info = probe(&path)?;
        Ok(Self { path, info })
    }

    /// El fichero abierto.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl MediaSource for Ffmpeg {
    fn info(&self) -> &MediaInfo {
        &self.info
    }

    fn decode_from(&self, from: Duration, format: PcmFormat) -> Result<PcmStream, MediaError> {
        if !self.info.has_audio() {
            return Err(MediaError::NoAudioStream);
        }
        decode_pcm(&self.path, from, format)
    }
}

/// Ruta del ejecutable de FFmpeg que se va a usar.
///
/// Se prefiere el binario que acompaña al ejecutable, que es el que descargará
/// o incluirá la propia aplicación, y si no existe se recurre al del sistema.
pub fn ffmpeg_path() -> PathBuf {
    let candidate = ffmpeg_sidecar::paths::ffmpeg_path();
    if candidate.exists() {
        candidate
    } else {
        PathBuf::from("ffmpeg")
    }
}

/// Ruta del ejecutable de ffprobe que se va a usar.
pub fn ffprobe_path() -> PathBuf {
    let candidate = ffmpeg_sidecar::ffprobe::ffprobe_path();
    if candidate.exists() {
        candidate
    } else {
        PathBuf::from("ffprobe")
    }
}

/// Si FFmpeg y ffprobe se pueden ejecutar de verdad.
///
/// Se comprueba ejecutándolos, no mirando si el fichero existe: en Windows un
/// programa puede estar en el PATH sin que la ruta sea evidente.
pub fn is_available() -> bool {
    runs(&ffmpeg_path()) && runs(&ffprobe_path())
}

fn runs(program: &Path) -> bool {
    Command::new(program)
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Lee la duración, las pistas y el formato de un fichero.
pub fn probe(path: impl AsRef<Path>) -> Result<MediaInfo, MediaError> {
    let output = Command::new(ffprobe_path())
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path.as_ref())
        .stdin(Stdio::null())
        .output()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => MediaError::FfmpegNotFound,
            _ => MediaError::Io(error),
        })?;

    if !output.status.success() {
        return Err(MediaError::ProbeFailed(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }

    parse_ffprobe_json(&String::from_utf8_lossy(&output.stdout))
}

/// Decodifica audio a PCM `f32` entrelazado, empezando en una posición.
pub fn decode_pcm(
    path: impl AsRef<Path>,
    from: Duration,
    format: PcmFormat,
) -> Result<PcmStream, MediaError> {
    let mut child = Command::new(ffmpeg_path())
        .arg("-hide_banner")
        .args(["-v", "error"])
        // `-ss` antes de `-i` busca por índice en lugar de decodificar y
        // descartar, así que saltar a mitad de un fichero largo es inmediato.
        .arg("-ss")
        .arg(format!("{:.3}", from.as_secs_f64()))
        .arg("-i")
        .arg(path.as_ref())
        .arg("-vn")
        .args(["-f", "f32le"])
        .arg("-ac")
        .arg(format.channels.to_string())
        .arg("-ar")
        .arg(format.sample_rate.to_string())
        .arg("-")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => MediaError::FfmpegNotFound,
            _ => MediaError::Io(error),
        })?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| MediaError::DecodeFailed("FFmpeg no entregó su salida".to_string()))?;

    // Se prepara antes de ceder el proceso al iterador, que pasa a ser su dueño.
    let diagnostics = drain_stderr(&mut child);

    Ok(Box::new(PcmDecoder {
        child,
        stdout,
        diagnostics,
        accumulator: PcmAccumulator::new(),
        buffer: vec![0_u8; READ_BUFFER],
        finished: false,
    }))
}

/// Extrae un fotograma del vídeo, en una posición, como PNG.
///
/// Es lo que necesita un editor de subtítulos: marcar un corte sobre una imagen quieta, no sobre
/// una que corre. Y es lo único que se puede hacer hoy en las dos plataformas sin meter un motor
/// de vídeo: ni la interfaz de Windows ni la de Linux tienen hoy un control de reproducción, y
/// añadirlo es más grande que esta fase (ver `docs/ultra-captions-ui.md`).
///
/// `-ss` va **antes** de `-i`, como en [`decode_pcm`]: así busca por índice en vez de decodificar y
/// descartar, y saltar a mitad de un fichero largo es inmediato. Se pide **un** fotograma con
/// `-frames:v 1`, y la salida va a la tubería como PNG, que es un formato que las dos interfaces
/// saben cargar desde bytes.
///
/// # Errors
///
/// Devuelve [`MediaError::FfmpegNotFound`] si no hay FFmpeg y
/// [`MediaError::DecodeFailed`] si el fichero no tiene vídeo o la posición está fuera de él.
pub fn extract_frame(path: impl AsRef<Path>, at: Duration) -> Result<Vec<u8>, MediaError> {
    let salida = Command::new(ffmpeg_path())
        .arg("-hide_banner")
        .args(["-v", "error"])
        .arg("-ss")
        .arg(format!("{:.3}", at.as_secs_f64()))
        .arg("-i")
        .arg(path.as_ref())
        .args(["-frames:v", "1"])
        .args(["-f", "image2pipe", "-vcodec", "png"])
        .arg("-")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => MediaError::FfmpegNotFound,
            _ => MediaError::Io(error),
        })?;

    if !salida.status.success() {
        return Err(MediaError::DecodeFailed(
            String::from_utf8_lossy(&salida.stderr).trim().to_string(),
        ));
    }

    // Un fichero de audio no da fotograma y el proceso termina bien: salida vacía. Se trata como
    // lo que es —no hay imagen— en vez de entregar cero bytes y que falle al pintarlo.
    if salida.stdout.is_empty() {
        return Err(MediaError::DecodeFailed(
            "el medio no tiene vídeo en esa posición".to_string(),
        ));
    }

    Ok(salida.stdout)
}

/// Vacía el error estándar de FFmpeg en un hilo aparte.
///
/// Si no se leyera, el proceso se quedaría bloqueado al llenarse la tubería y la
/// decodificación se pararía sin motivo aparente.
fn drain_stderr(child: &mut Child) -> Arc<Mutex<String>> {
    let diagnostics = Arc::new(Mutex::new(String::new()));

    if let Some(mut stderr) = child.stderr.take() {
        let shared = Arc::clone(&diagnostics);
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text);
            if let Ok(mut guard) = shared.lock() {
                *guard = text;
            }
        });
    }

    diagnostics
}

/// Traduce la salida de FFmpeg a bloques de muestras.
///
/// Al soltar este iterador el proceso se termina, así que dejar de leer es
/// exactamente detener la reproducción.
struct PcmDecoder {
    child: Child,
    stdout: ChildStdout,
    diagnostics: Arc<Mutex<String>>,
    accumulator: PcmAccumulator,
    buffer: Vec<u8>,
    finished: bool,
}

impl Iterator for PcmDecoder {
    type Item = Result<Vec<f32>, MediaError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }

        loop {
            match self.stdout.read(&mut self.buffer) {
                Ok(0) => {
                    self.finished = true;
                    return self.report_ending();
                }
                Ok(read) => {
                    let samples = self.accumulator.push(&self.buffer[..read]);
                    if samples.is_empty() {
                        // El bloque terminaba a mitad de una muestra; el resto
                        // queda guardado para el bloque siguiente.
                        continue;
                    }
                    return Some(Ok(samples));
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    self.finished = true;
                    return Some(Err(MediaError::Io(error)));
                }
            }
        }
    }
}

impl PcmDecoder {
    /// Comprueba cómo terminó FFmpeg y, si fue mal, cuenta por qué.
    fn report_ending(&mut self) -> Option<Result<Vec<f32>, MediaError>> {
        let status = self.child.wait().ok()?;
        if status.success() {
            return None;
        }
        let detail = self
            .diagnostics
            .lock()
            .map(|guard| guard.trim().to_string())
            .unwrap_or_default();
        let detail = if detail.is_empty() {
            format!("FFmpeg terminó con {status}")
        } else {
            detail
        };
        Some(Err(MediaError::DecodeFailed(detail)))
    }
}

impl Drop for PcmDecoder {
    fn drop(&mut self) {
        // Detener la reproducción es esto: matar el proceso y no leer más.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
