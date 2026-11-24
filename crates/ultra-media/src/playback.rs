//! Reproducción de audio.
//!
//! ## Cómo está partido, y por qué
//!
//! Reproducir son tres cosas: decodificar, guardar lo decodificado a la espera
//! de que el altavoz lo pida, y entregárselo. La primera ya la hace
//! [`crate::Ffmpeg`]; aquí viven las otras dos.
//!
//! La entrega queda detrás del trait [`Sink`], y eso no es gratuitismo: en un
//! contenedor de integración continua no hay tarjeta de sonido, así que sin esa
//! frontera la lógica de reproducción no se podría probar de ninguna manera.
//! Con ella, la cola, la posición y el final de la reproducción se prueban con
//! un sumidero de mentira, y del altavoz de verdad solo se ocupa
//! [`SpeakerSink`], que es la parte que no se puede probar sin hardware.
//!
//! ## La posición
//!
//! La posición es lo que el altavoz **ha consumido**, no lo que se ha
//! decodificado. Esa distinción importa: el decodificador va por delante, y si
//! se informara de su avance, la línea de tiempo se adelantaría a lo que se oye.

use crate::error::MediaError;
use crate::info::PcmFormat;
use crate::{MediaSource, PcmStream};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Cuánto audio se guarda por delante, en fotogramas.
///
/// Un segundo es margen de sobra para que el decodificador no se quede corto sin
/// tener que leer el fichero entero en memoria.
pub const DEFAULT_BUFFER_FRAMES: usize = 48_000;

/// Lo que espera el decodificador cuando la cola está llena, en milisegundos.
const FULL_SLEEP_MS: u64 = 5;

/// Las muestras que esperan a que el altavoz las pida.
#[derive(Debug)]
pub struct PcmBuffer {
    samples: VecDeque<f32>,
    format: PcmFormat,
    capacity_frames: usize,
    played_frames: u64,
    source_finished: bool,
}

impl PcmBuffer {
    /// Crea la cola con la capacidad por defecto.
    pub fn new(format: PcmFormat) -> Self {
        Self::with_capacity_frames(format, DEFAULT_BUFFER_FRAMES)
    }

    /// Crea la cola con una capacidad concreta.
    pub fn with_capacity_frames(format: PcmFormat, capacity_frames: usize) -> Self {
        Self {
            samples: VecDeque::new(),
            format,
            capacity_frames: capacity_frames.max(1),
            played_frames: 0,
            source_finished: false,
        }
    }

    /// El formato de las muestras que guarda.
    pub fn format(&self) -> PcmFormat {
        self.format
    }

    /// Añade muestras y devuelve cuántas ha aceptado.
    ///
    /// Acepta las que quepan: el decodificador mira el resultado y espera si no
    /// entraron todas. Es la forma de que la memoria no dependa del tamaño del
    /// fichero.
    pub fn push(&mut self, samples: &[f32]) -> usize {
        let room = self
            .capacity_frames
            .saturating_mul(usize::from(self.format.channels))
            .saturating_sub(self.samples.len());
        let accepted = room.min(samples.len());
        self.samples.extend(&samples[..accepted]);
        accepted
    }

    /// Rellena la salida del altavoz y devuelve cuántas muestras eran de verdad.
    ///
    /// Lo que no haya se rellena con silencio, porque el altavoz pide siempre lo
    /// mismo y no se le puede dejar el hueco sin escribir. Solo cuentan para la
    /// posición las muestras reales: si contara el silencio, la línea de tiempo
    /// seguiría corriendo durante una pausa.
    pub fn fill(&mut self, out: &mut [f32]) -> usize {
        let real = out.len().min(self.samples.len());
        for (index, slot) in out.iter_mut().enumerate() {
            *slot = if index < real {
                self.samples.pop_front().unwrap_or(0.0)
            } else {
                0.0
            };
        }

        if real > 0 {
            let channels = usize::from(self.format.channels).max(1);
            self.played_frames += (real / channels) as u64;
        }

        real
    }

    /// Lo que se ha reproducido de verdad.
    pub fn position(&self) -> Duration {
        let rate = self.format.sample_rate.max(1);
        Duration::from_secs_f64(self.played_frames as f64 / f64::from(rate))
    }

    /// Fotogramas esperando al altavoz.
    pub fn queued_frames(&self) -> usize {
        self.samples.len() / usize::from(self.format.channels).max(1)
    }

    /// Si no queda nada por sonar.
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Avisa de que el decodificador ya no va a mandar más.
    pub fn mark_finished(&mut self) {
        self.source_finished = true;
    }

    /// Si la fuente se acabó y ya se ha consumido todo.
    pub fn finished(&self) -> bool {
        self.source_finished && self.samples.is_empty()
    }
}

/// Quien entrega las muestras al altavoz.
///
/// Se implementa aquí para el altavoz de verdad y en las pruebas para un
/// sumidero de mentira, que es lo que permite probar la reproducción donde no
/// hay tarjeta de sonido.
pub trait Sink: Send {
    /// Empieza a consumir de la cola, con el formato indicado.
    ///
    /// # Errors
    ///
    /// Devuelve un error si no hay dispositivo o si no admite el formato.
    fn start(&mut self, buffer: Arc<Mutex<PcmBuffer>>, format: PcmFormat)
    -> Result<(), MediaError>;

    /// Deja de consumir sin perder lo que queda en la cola.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el dispositivo no acepta la orden.
    fn pause(&mut self) -> Result<(), MediaError>;

    /// Vuelve a consumir.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el dispositivo no acepta la orden.
    fn resume(&mut self) -> Result<(), MediaError>;
}

/// Una reproducción en curso.
pub struct Player {
    buffer: Arc<Mutex<PcmBuffer>>,
    sink: Box<dyn Sink>,
    stop: Arc<AtomicBool>,
    decoder: Option<JoinHandle<()>>,
    format: PcmFormat,
}

impl Player {
    /// Empieza a reproducir por el altavoz del sistema.
    ///
    /// Es la forma cómoda y la única correcta de hacerlo: pregunta al dispositivo
    /// qué formato quiere y decodifica directamente en ese. Si se decodificara a
    /// otro ritmo, el audio saldría con el tono cambiado, y es un fallo que se
    /// oye pero no se ve.
    ///
    /// # Errors
    ///
    /// Devuelve un error si no hay salida de audio o si el medio no tiene sonido.
    pub fn start_on_speaker(source: &dyn MediaSource, from: Duration) -> Result<Self, MediaError> {
        let format = SpeakerSink::preferred_format()?;
        Self::start(source, from, format, Box::new(SpeakerSink::new()))
    }

    /// Empieza a reproducir un medio desde una posición.
    ///
    /// El decodificador trabaja en su propio hilo: ir rellenando la cola en el
    /// hilo del altavoz haría que el sonido se cortara cada vez que el
    /// decodificador tuviera que esperar.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el medio no tiene audio o si el altavoz no admite el
    /// formato.
    pub fn start(
        source: &dyn MediaSource,
        from: Duration,
        format: PcmFormat,
        mut sink: Box<dyn Sink>,
    ) -> Result<Self, MediaError> {
        let stream = source.decode_from(from, format)?;
        let buffer = Arc::new(Mutex::new(PcmBuffer::new(format)));
        let stop = Arc::new(AtomicBool::new(false));

        sink.start(Arc::clone(&buffer), format)?;

        let decoder = {
            let buffer = Arc::clone(&buffer);
            let stop = Arc::clone(&stop);
            thread::spawn(move || decode_into(stream, buffer, stop))
        };

        Ok(Self {
            buffer,
            sink,
            stop,
            decoder: Some(decoder),
            format,
        })
    }

    /// El formato con el que se está reproduciendo.
    pub fn format(&self) -> PcmFormat {
        self.format
    }

    /// Lo que se lleva oído.
    pub fn position(&self) -> Duration {
        self.buffer
            .lock()
            .map(|buffer| buffer.position())
            .unwrap_or_default()
    }

    /// Si la fuente se acabó y ya se ha consumido todo.
    pub fn is_finished(&self) -> bool {
        self.buffer
            .lock()
            .map(|buffer| buffer.finished())
            .unwrap_or(true)
    }

    /// Deja de sonar sin perder el sitio.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el dispositivo no acepta la orden.
    pub fn pause(&mut self) -> Result<(), MediaError> {
        self.sink.pause()
    }

    /// Vuelve a sonar donde se quedó.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el dispositivo no acepta la orden.
    pub fn resume(&mut self) -> Result<(), MediaError> {
        self.sink.resume()
    }

    /// Cuántos fotogramas esperan al altavoz.
    pub fn queued_frames(&self) -> usize {
        self.buffer
            .lock()
            .map(|buffer| buffer.queued_frames())
            .unwrap_or(0)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // Se pide al decodificador que pare y se espera a que termine: al salir
        // del hilo se suelta el proceso de FFmpeg, que es como se deja de
        // decodificar de verdad.
        self.stop.store(true, Ordering::Relaxed);
        if let Some(decoder) = self.decoder.take() {
            let _ = decoder.join();
        }
    }
}

/// Va llenando la cola desde el decodificador.
fn decode_into(stream: PcmStream, buffer: Arc<Mutex<PcmBuffer>>, stop: Arc<AtomicBool>) {
    for block in stream {
        if stop.load(Ordering::Relaxed) {
            return;
        }

        let Ok(samples) = block else {
            break;
        };

        let mut pending = samples.as_slice();
        while !pending.is_empty() {
            if stop.load(Ordering::Relaxed) {
                return;
            }

            let accepted = match buffer.lock() {
                Ok(mut buffer) => buffer.push(pending),
                Err(_) => return,
            };

            pending = &pending[accepted..];

            if !pending.is_empty() {
                // La cola está llena: el altavoz va a su ritmo, y esperar es
                // justo lo que hay que hacer.
                thread::sleep(Duration::from_millis(FULL_SLEEP_MS));
            }
        }
    }

    if let Ok(mut buffer) = buffer.lock() {
        buffer.mark_finished();
    }
}

/// Si esta máquina tiene salida de audio.
///
/// Sirve para dos cosas: que las pruebas de reproducción se omitan solas donde no
/// hay tarjeta de sonido —un contenedor de integración continua, por ejemplo— y
/// que la interfaz pueda desactivar los controles de reproducción en lugar de
/// ofrecer unos que solo pueden fallar.
pub fn audio_output_available() -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};

    let host = cpal::default_host();
    host.default_output_device()
        .is_some_and(|device| device.default_output_config().is_ok())
}

/// El altavoz del sistema.
///
/// Empieza vacío: el dispositivo no se abre hasta que hay algo que reproducir,
/// para que abrir la aplicación no ocupe la tarjeta de sonido ni falle en una
/// máquina sin ninguna.
#[derive(Default)]
pub struct SpeakerSink {
    stream: Option<cpal::Stream>,
}

impl SpeakerSink {
    /// Prepara el altavoz sin abrir todavía el dispositivo.
    pub fn new() -> Self {
        Self::default()
    }

    /// El formato que prefiere el dispositivo de salida.
    ///
    /// Existe porque decodificar a un ritmo distinto del que reproduce la tarjeta
    /// cambia el tono del audio: es un fallo que se oye y no se ve. Preguntando
    /// antes de decodificar, el problema no llega a existir.
    ///
    /// # Errors
    ///
    /// Devuelve un error si no hay ningún dispositivo de salida.
    pub fn preferred_format() -> Result<PcmFormat, MediaError> {
        use cpal::traits::{DeviceTrait, HostTrait};

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(MediaError::NoAudioDevice)?;
        let supported = device
            .default_output_config()
            .map_err(|error| MediaError::AudioOutput(error.to_string()))?;
        let config: cpal::StreamConfig = supported.into();

        Ok(PcmFormat {
            sample_rate: config.sample_rate,
            channels: config.channels,
        })
    }
}

impl Sink for SpeakerSink {
    fn start(
        &mut self,
        buffer: Arc<Mutex<PcmBuffer>>,
        _format: PcmFormat,
    ) -> Result<(), MediaError> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or(MediaError::NoAudioDevice)?;
        let supported = device
            .default_output_config()
            .map_err(|error| MediaError::AudioOutput(error.to_string()))?;

        let sample_format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();

        let stream = build_stream(&device, &config, sample_format, buffer)?;
        stream
            .play()
            .map_err(|error| MediaError::AudioOutput(error.to_string()))?;

        self.stream = Some(stream);
        Ok(())
    }

    fn pause(&mut self) -> Result<(), MediaError> {
        use cpal::traits::StreamTrait;

        if let Some(stream) = &self.stream {
            stream
                .pause()
                .map_err(|error| MediaError::AudioOutput(error.to_string()))?;
        }
        Ok(())
    }

    fn resume(&mut self) -> Result<(), MediaError> {
        use cpal::traits::StreamTrait;

        if let Some(stream) = &self.stream {
            stream
                .play()
                .map_err(|error| MediaError::AudioOutput(error.to_string()))?;
        }
        Ok(())
    }
}

/// Abre la salida con el formato que pida el dispositivo.
///
/// Se construye para cada tipo de muestra que el sistema pueda pedir, porque no
/// todos los dispositivos hablan en `f32`. Es la forma de que la aplicación
/// funcione en cualquier máquina sin obligar a nadie a configurar nada.
fn build_stream(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    sample_format: cpal::SampleFormat,
    buffer: Arc<Mutex<PcmBuffer>>,
) -> Result<cpal::Stream, MediaError> {
    use cpal::SampleFormat;

    // La configuración es `Copy`, así que cada rama se queda con su copia.
    match sample_format {
        SampleFormat::F32 => stream_for::<f32>(device, *config, buffer),
        SampleFormat::I16 => stream_for::<i16>(device, *config, buffer),
        SampleFormat::U16 => stream_for::<u16>(device, *config, buffer),
        SampleFormat::I32 => stream_for::<i32>(device, *config, buffer),
        other => Err(MediaError::AudioOutput(format!(
            "el dispositivo pide un formato de muestra que no se sabe escribir: {other:?}"
        ))),
    }
}

/// El flujo de salida, para un tipo de muestra concreto.
fn stream_for<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    buffer: Arc<Mutex<PcmBuffer>>,
) -> Result<cpal::Stream, MediaError>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    use cpal::traits::DeviceTrait;

    // El espacio de trabajo del altavoz se reserva una vez, fuera de la llamada
    // de audio: reservar memoria ahí dentro es lo que produce chasquidos.
    let mut scratch: Vec<f32> = vec![0.0; 8192];

    device
        .build_output_stream(
            config,
            move |out: &mut [T], _| {
                if scratch.len() < out.len() {
                    scratch.resize(out.len(), 0.0);
                }
                let work = &mut scratch[..out.len()];

                if let Ok(mut buffer) = buffer.lock() {
                    buffer.fill(work);
                }

                for (slot, sample) in out.iter_mut().zip(work.iter()) {
                    *slot = T::from_sample(*sample);
                }
            },
            |error| eprintln!("error en la salida de audio: {error}"),
            None,
        )
        .map_err(|error| MediaError::AudioOutput(error.to_string()))
}
