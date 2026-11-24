//! Pruebas de la reproducción.
//!
//! La reproducción se prueba **sin altavoz**, y esa es la razón de que la entrega
//! esté detrás de un trait: en un contenedor de integración continua no hay
//! tarjeta de sonido, así que si el altavoz fuera una llamada directa, nada de
//! esto se podría comprobar. Con un sumidero de mentira se prueba la cola, la
//! posición, el final y el orden de las muestras.
//!
//! Lo único que necesita hardware es `SpeakerSink`, y su prueba se omite sola
//! cuando no hay dispositivo, diciéndolo.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use ultra_media::{
    MediaInfo, MediaSource, PcmBuffer, PcmFormat, PcmStream, Player, Sink, SpeakerSink,
};

const FORMAT: PcmFormat = PcmFormat {
    sample_rate: 48_000,
    channels: 2,
};

// ── La cola de muestras ─────────────────────────────────────────────────────

#[test]
fn la_cola_guarda_y_entrega_en_orden() {
    let mut buffer = PcmBuffer::new(FORMAT);

    let aceptadas = buffer.push(&[1.0, 2.0, 3.0, 4.0]);
    assert_eq!(aceptadas, 4);

    let mut salida = [0.0_f32; 4];
    let reales = buffer.fill(&mut salida);

    assert_eq!(reales, 4);
    assert_eq!(salida, [1.0, 2.0, 3.0, 4.0]);
    assert!(buffer.is_empty());
}

#[test]
fn la_cola_no_pasa_de_su_capacidad() {
    // Es lo que impide que un fichero largo se lea entero en memoria: el
    // decodificador se entera de que no cabe y espera.
    let mut buffer = PcmBuffer::with_capacity_frames(FORMAT, 2);

    let aceptadas = buffer.push(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);

    // Dos fotogramas de dos canales son cuatro muestras.
    assert_eq!(aceptadas, 4);
    assert_eq!(buffer.queued_frames(), 2);
}

#[test]
fn el_silencio_no_cuenta_como_reproducido() {
    // Si contara, la línea de tiempo seguiría corriendo durante una pausa o
    // cuando el decodificador se queda corto.
    let mut buffer = PcmBuffer::new(FORMAT);
    buffer.push(&[1.0, 2.0]);

    let mut salida = [9.0_f32; 6];
    let reales = buffer.fill(&mut salida);

    assert_eq!(reales, 2);
    assert_eq!(&salida[..2], &[1.0, 2.0]);
    assert_eq!(
        &salida[2..],
        &[0.0, 0.0, 0.0, 0.0],
        "lo que falta es silencio"
    );
    // Dos muestras en estéreo son un fotograma completo, así que la posición
    // avanza exactamente eso y el silencio no suma nada.
    assert_eq!(buffer.position(), Duration::from_secs_f64(1.0 / 48_000.0));
}

#[test]
fn media_muestra_no_llega_a_contar_como_fotograma() {
    let mut buffer = PcmBuffer::new(FORMAT);
    buffer.push(&[1.0]);

    let mut salida = [0.0_f32; 1];
    assert_eq!(buffer.fill(&mut salida), 1);

    assert_eq!(
        buffer.position(),
        Duration::ZERO,
        "media muestra no es un fotograma y no debe mover la posición"
    );
}

#[test]
fn la_posicion_avanza_lo_que_se_ha_oido() {
    let mut buffer = PcmBuffer::new(FORMAT);
    // Un segundo de estéreo a 48 kHz.
    let segundo = vec![0.1_f32; 48_000 * 2];
    buffer.push(&segundo);

    let mut salida = vec![0.0_f32; segundo.len()];
    buffer.fill(&mut salida);

    assert_eq!(buffer.position(), Duration::from_secs(1));
}

#[test]
fn la_reproduccion_termina_cuando_la_fuente_se_acaba_y_la_cola_se_vacia() {
    let mut buffer = PcmBuffer::new(FORMAT);
    buffer.push(&[1.0, 2.0]);

    // Todavía queda algo: no ha terminado.
    assert!(!buffer.finished());

    buffer.mark_finished();
    assert!(!buffer.finished(), "queda audio por sonar");

    let mut salida = [0.0_f32; 2];
    buffer.fill(&mut salida);
    assert!(buffer.finished());
}

// ── El recorrido completo, con un sumidero de mentira ───────────────────────

/// Un medio de mentira que entrega bloques numerados.
struct FuenteDeMentira {
    info: MediaInfo,
    bloques: usize,
    muestras_por_bloque: usize,
}

impl MediaSource for FuenteDeMentira {
    fn info(&self) -> &MediaInfo {
        &self.info
    }

    fn decode_from(
        &self,
        _from: Duration,
        _format: PcmFormat,
    ) -> Result<PcmStream, ultra_media::MediaError> {
        let mut siguiente = 0.0_f32;
        let bloques: Vec<Vec<f32>> = (0..self.bloques)
            .map(|_| {
                (0..self.muestras_por_bloque)
                    .map(|_| {
                        siguiente += 1.0;
                        siguiente
                    })
                    .collect()
            })
            .collect();

        Ok(Box::new(bloques.into_iter().map(Ok)))
    }
}

impl FuenteDeMentira {
    fn new(bloques: usize, muestras_por_bloque: usize) -> Self {
        Self {
            info: MediaInfo {
                duration: Some(Duration::from_secs(1)),
                has_video: false,
                audio: Some(ultra_media::AudioFormat {
                    sample_rate: FORMAT.sample_rate,
                    channels: FORMAT.channels,
                }),
            },
            bloques,
            muestras_por_bloque,
        }
    }
}

/// Un sumidero que consume tan rápido como puede, en vez de al ritmo del reloj.
struct SumideroDeMentira {
    parar: Arc<AtomicBool>,
    recogido: Arc<Mutex<Vec<f32>>>,
    hilo: Option<JoinHandle<()>>,
}

impl SumideroDeMentira {
    fn new() -> Self {
        Self {
            parar: Arc::new(AtomicBool::new(false)),
            recogido: Arc::new(Mutex::new(Vec::new())),
            hilo: None,
        }
    }
}

impl Sink for SumideroDeMentira {
    fn start(
        &mut self,
        buffer: Arc<Mutex<PcmBuffer>>,
        format: PcmFormat,
    ) -> Result<(), ultra_media::MediaError> {
        let parar = Arc::clone(&self.parar);
        let recogido = Arc::clone(&self.recogido);
        let fotogramas = 64;
        let mut trabajo = vec![0.0_f32; fotogramas * usize::from(format.channels)];

        self.hilo = Some(thread::spawn(move || {
            while !parar.load(Ordering::Relaxed) {
                let reales = match buffer.lock() {
                    Ok(mut buffer) => buffer.fill(&mut trabajo),
                    Err(_) => return,
                };

                if reales > 0
                    && let Ok(mut recogido) = recogido.lock()
                {
                    recogido.extend_from_slice(&trabajo[..reales]);
                } else {
                    thread::sleep(Duration::from_millis(1));
                }
            }
        }));

        Ok(())
    }

    fn pause(&mut self) -> Result<(), ultra_media::MediaError> {
        self.parar.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn resume(&mut self) -> Result<(), ultra_media::MediaError> {
        Ok(())
    }
}

impl Drop for SumideroDeMentira {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(hilo) = self.hilo.take() {
            let _ = hilo.join();
        }
    }
}

#[test]
fn el_recorrido_completo_entrega_las_muestras_en_orden() {
    let fuente = FuenteDeMentira::new(4, 20);
    let sumidero = SumideroDeMentira::new();
    let recogido = Arc::clone(&sumidero.recogido);

    let player = Player::start(&fuente, Duration::ZERO, FORMAT, Box::new(sumidero))
        .expect("debería empezar a reproducir");

    // Se espera a que termine, con un tope para no colgar la prueba si algo va
    // mal: una prueba que se cuelga no dice nada.
    let limite = Instant::now() + Duration::from_secs(5);
    while !player.is_finished() && Instant::now() < limite {
        thread::sleep(Duration::from_millis(5));
    }

    assert!(player.is_finished(), "debería haber terminado");

    let muestras = recogido
        .lock()
        .expect("no debería estar envenenado")
        .clone();
    let esperadas: Vec<f32> = (1..=80).map(|valor| valor as f32).collect();

    assert_eq!(
        muestras, esperadas,
        "las muestras tienen que llegar todas y en orden"
    );

    // 80 muestras son 40 fotogramas, que a 48 kHz son algo más de 0,8 ms.
    let posicion = player.position();
    assert!(
        posicion > Duration::ZERO && posicion < Duration::from_millis(10),
        "posición inesperada: {posicion:?}"
    );
}

#[test]
fn pausar_detiene_el_consumo() {
    let fuente = FuenteDeMentira::new(4, 20);
    let sumidero = SumideroDeMentira::new();
    let recogido = Arc::clone(&sumidero.recogido);

    let mut player = Player::start(&fuente, Duration::ZERO, FORMAT, Box::new(sumidero))
        .expect("debería empezar");

    thread::sleep(Duration::from_millis(30));
    player.pause().expect("debería poder pausarse");

    let tras_pausar = recogido.lock().map(|m| m.len()).unwrap_or(0);
    thread::sleep(Duration::from_millis(30));
    let despues = recogido.lock().map(|m| m.len()).unwrap_or(0);

    assert_eq!(
        tras_pausar, despues,
        "en pausa no debería consumirse ni una muestra más"
    );
}

// ── El altavoz de verdad, donde lo haya ─────────────────────────────────────

#[test]
fn el_altavoz_del_sistema_reproduce_si_lo_hay() {
    if !ultra_media::audio_output_available() {
        eprintln!("aviso: esta máquina no tiene salida de audio, se omite esta prueba");
        return;
    }
    if !ultra_media::is_available() {
        eprintln!("aviso: no hay FFmpeg, se omite esta prueba");
        return;
    }

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("reproduccion");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("debería poder crearse la carpeta de prueba");
    let tono = dir.join("tono.wav");

    let estado = std::process::Command::new(ultra_media::ffmpeg_path())
        .args(["-y", "-v", "error", "-f", "lavfi"])
        .arg("-i")
        .arg("sine=frequency=440:duration=2")
        .args(["-ar", "48000", "-ac", "2"])
        .arg(&tono)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("ffmpeg debería poder ejecutarse");
    assert!(estado.success(), "no se pudo generar el tono");

    let medio = ultra_media::Ffmpeg::open(&tono).expect("debería abrirse");

    let player = Player::start(&medio, Duration::ZERO, FORMAT, Box::new(SpeakerSink::new()))
        .expect("debería empezar a sonar");

    // Se le da tiempo a sonar de verdad: lo que se comprueba es que el
    // dispositivo consume, no que suene bien, que eso solo lo sabe quien oye.
    thread::sleep(Duration::from_millis(400));

    let posicion = player.position();
    assert!(
        posicion > Duration::from_millis(100),
        "el altavoz debería haber consumido audio, y la posición es {posicion:?}"
    );
}
