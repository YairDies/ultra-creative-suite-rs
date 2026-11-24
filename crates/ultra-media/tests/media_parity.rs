//! Pruebas de la capa de medios.
//!
//! Se divide en dos partes:
//!
//! * la lectura de la respuesta de ffprobe y la conversión de bytes a muestras,
//!   que se prueban sin FFmpeg y sin ficheros, porque ahí están los casos raros;
//! * la decodificación de verdad, que genera su propio audio con FFmpeg y por
//!   tanto solo se ejecuta si FFmpeg está disponible.
//!
//! En integración continua FFmpeg se instala a propósito, y la variable
//! `ULTRA_REQUIRE_FFMPEG=1` convierte la omisión en un fallo: así una prueba que
//! se salta sin querer no puede pasar por buena para siempre.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use ultra_media::{MediaSource, PcmAccumulator, PcmFormat, parse_ffprobe_json, probe};

/// Si FFmpeg falta y el entorno lo exige, la omisión es un fallo.
fn ffmpeg_disponible() -> bool {
    let available = ultra_media::is_available();
    if !available {
        assert!(
            std::env::var("ULTRA_REQUIRE_FFMPEG").is_err(),
            "FFmpeg no está disponible y ULTRA_REQUIRE_FFMPEG está puesto"
        );
        eprintln!("aviso: FFmpeg no está disponible, se omite esta prueba");
    }
    available
}

/// Carpeta temporal propia de la prueba.
///
/// Se usa `CARGO_TARGET_TMPDIR`, que Cargo reserva para las pruebas de
/// integración y que vive dentro de `target/`. La carpeta temporal del sistema
/// queda fuera del espacio de trabajo y hay entornos que no dejan escribir en
/// ella, así que una prueba que dependiera de eso fallaría por un motivo que no
/// tiene nada que ver con el código.
fn carpeta_de_prueba(nombre: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ultra-media-{nombre}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("se debería poder crear la carpeta de prueba");
    dir
}

/// Genera un fichero de audio de prueba con el propio FFmpeg.
fn generar_tono(destino: &Path, segundos: f64, canales: u16) {
    let status = Command::new(ultra_media::ffmpeg_path())
        .args(["-y", "-v", "error", "-f", "lavfi"])
        .arg("-i")
        .arg(format!("sine=frequency=440:duration={segundos}"))
        .args(["-ar", "48000", "-ac", &canales.to_string()])
        .arg(destino)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("ffmpeg debería poder ejecutarse");
    assert!(status.success(), "no se pudo generar el audio de prueba");
}

/// Genera un vídeo de prueba con su pista de audio.
fn generar_video(destino: &Path, segundos: f64) {
    let status = Command::new(ultra_media::ffmpeg_path())
        .args(["-y", "-v", "error", "-f", "lavfi"])
        .arg("-i")
        .arg(format!("testsrc=size=160x120:rate=10:duration={segundos}"))
        .args(["-f", "lavfi"])
        .arg("-i")
        .arg(format!("sine=frequency=440:duration={segundos}"))
        .args(["-ar", "48000", "-ac", "2", "-shortest"])
        .arg(destino)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("ffmpeg debería poder ejecutarse");
    assert!(status.success(), "no se pudo generar el vídeo de prueba");
}

// ── Lectura de la respuesta de ffprobe ───────────────────────────────────────

/// Un fichero de audio corriente.
const SOLO_AUDIO: &str = r#"{
  "streams": [
    { "codec_type": "audio", "sample_rate": "48000", "channels": 2 }
  ],
  "format": { "duration": "12.345000" }
}"#;

/// Un vídeo con audio.
const CON_VIDEO: &str = r#"{
  "streams": [
    { "codec_type": "video", "disposition": { "attached_pic": 0 } },
    { "codec_type": "audio", "sample_rate": "44100", "channels": 1 }
  ],
  "format": { "duration": "3.000000" }
}"#;

/// Un mp3 con portada: la portada llega como pista de vídeo.
const CON_PORTADA: &str = r#"{
  "streams": [
    { "codec_type": "video", "disposition": { "attached_pic": 1 } },
    { "codec_type": "audio", "sample_rate": "44100", "channels": 2 }
  ],
  "format": { "duration": "180.500000" }
}"#;

#[test]
fn lee_una_duracion_y_un_formato_corrientes() {
    let info = parse_ffprobe_json(SOLO_AUDIO).expect("debería leerse");

    assert_eq!(info.duration, Some(Duration::from_millis(12_345)));
    assert!(!info.has_video);
    assert!(info.has_audio());
    let audio = info.audio.expect("hay pista de audio");
    assert_eq!(audio.sample_rate, 48_000);
    assert_eq!(audio.channels, 2);
}

#[test]
fn distingue_un_video_de_verdad() {
    let info = parse_ffprobe_json(CON_VIDEO).expect("debería leerse");

    assert!(info.has_video);
    assert_eq!(info.audio.expect("hay audio").channels, 1);
}

#[test]
fn la_portada_de_un_mp3_no_cuenta_como_video() {
    // Es el caso que hace que una aplicación de subtítulos ofrezca funciones de
    // vídeo sobre un fichero que solo es audio.
    let info = parse_ffprobe_json(CON_PORTADA).expect("debería leerse");

    assert!(
        !info.has_video,
        "la portada incrustada no es una pista de vídeo"
    );
    assert_eq!(info.audio.expect("hay audio").sample_rate, 44_100);
}

#[test]
fn un_flujo_sin_duracion_no_inventa_una() {
    let en_vivo = r#"{ "streams": [ { "codec_type": "audio", "sample_rate": "48000", "channels": 2 } ], "format": {} }"#;
    assert_eq!(
        parse_ffprobe_json(en_vivo)
            .expect("debería leerse")
            .duration,
        None
    );
}

#[test]
fn admite_la_frecuencia_escrita_como_numero() {
    // ffprobe la escribe como texto, pero algunas versiones la dan como número.
    let numerica = r#"{ "streams": [ { "codec_type": "audio", "sample_rate": 22050, "channels": 1 } ], "format": {} }"#;
    let audio = parse_ffprobe_json(numerica)
        .expect("debería leerse")
        .audio
        .expect("hay audio");
    assert_eq!(audio.sample_rate, 22_050);
}

#[test]
fn un_fichero_sin_pistas_no_tiene_audio_ni_video() {
    let vacio = r#"{ "streams": [], "format": { "duration": "0.000000" } }"#;
    let info = parse_ffprobe_json(vacio).expect("debería leerse");

    assert!(!info.has_audio());
    assert!(!info.has_video);
    assert_eq!(info.duration, Some(Duration::ZERO));
}

#[test]
fn una_respuesta_ilegible_da_un_error_claro() {
    let error = parse_ffprobe_json("esto no es JSON").expect_err("debería fallar");
    assert!(
        matches!(error, ultra_media::MediaError::ProbeParse(_)),
        "se esperaba un error de lectura, y salió: {error:?}"
    );
}

// ── Conversión de bytes a muestras ──────────────────────────────────────────

#[test]
fn convierte_bytes_en_muestras() {
    let mut acumulador = PcmAccumulator::new();
    let bytes: Vec<u8> = [0.5_f32, -0.5, 1.0]
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect();

    let muestras = acumulador.push(&bytes);

    assert_eq!(muestras, vec![0.5, -0.5, 1.0]);
    assert_eq!(acumulador.pending_bytes(), 0);
}

#[test]
fn une_un_trozo_cortado_con_el_siguiente() {
    // Este es el caso que rompe el audio si no se acumula: un trozo que termina
    // a mitad de una muestra.
    let mut acumulador = PcmAccumulator::new();
    let completa: Vec<u8> = [0.25_f32, 0.75]
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect();
    let (primera_parte, segunda_parte) = completa.split_at(2);

    let primero = acumulador.push(primera_parte);
    assert!(primero.is_empty(), "todavía no hay una muestra completa");
    assert_eq!(acumulador.pending_bytes(), 2);

    let segundo = acumulador.push(segunda_parte);
    assert_eq!(segundo.len(), 2);
    assert!((segundo[0] - 0.25).abs() < f32::EPSILON);
    assert!((segundo[1] - 0.75).abs() < f32::EPSILON);
    assert_eq!(acumulador.pending_bytes(), 0);
}

#[test]
fn un_trozo_vacio_no_produce_nada() {
    let mut acumulador = PcmAccumulator::new();
    assert!(acumulador.push(&[]).is_empty());
    assert_eq!(acumulador.pending_bytes(), 0);
}

// ── Decodificación real, con FFmpeg ─────────────────────────────────────────

#[test]
fn lee_la_duracion_de_un_tono_generado() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("duracion");
    let tono = dir.join("tono.wav");
    generar_tono(&tono, 2.0, 2);

    let info = probe(&tono).expect("debería poder leerse");

    let duracion = info.duration.expect("un wav declara su duración");
    assert!(
        duracion.abs_diff(Duration::from_secs(2)) < Duration::from_millis(50),
        "se esperaban unos 2 s y salieron {duracion:?}"
    );
    let audio = info.audio.expect("hay pista de audio");
    assert_eq!(audio.sample_rate, 48_000);
    assert_eq!(audio.channels, 2);
    assert!(!info.has_video);
}

#[test]
fn decodifica_el_audio_esperado() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("decodifica");
    let tono = dir.join("tono.wav");
    generar_tono(&tono, 1.0, 2);

    let medio = ultra_media::Ffmpeg::open(&tono).expect("debería abrirse");
    let formato = PcmFormat::default();
    let total: usize = medio
        .decode_from(Duration::ZERO, formato)
        .expect("debería decodificar")
        .map(|bloque| bloque.expect("no debería fallar a mitad").len())
        .sum();

    // Un segundo a 48 kHz y dos canales son 96.000 muestras, con margen para el
    // margen del codificador: lo que se comprueba es que no falta ni sobra un
    // orden de magnitud.
    let esperadas = 48_000 * 2;
    let desviacion = total.abs_diff(esperadas);
    assert!(
        desviacion < esperadas / 20,
        "se esperaban unas {esperadas} muestras y salieron {total}"
    );
}

#[test]
fn la_busqueda_empieza_cerca_de_la_posicion_pedida() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("busqueda");
    let tono = dir.join("tono.wav");
    generar_tono(&tono, 3.0, 2);

    let medio = ultra_media::Ffmpeg::open(&tono).expect("debería abrirse");
    let formato = PcmFormat::default();
    let total: usize = medio
        .decode_from(Duration::from_secs(2), formato)
        .expect("debería decodificar")
        .map(|bloque| bloque.expect("no debería fallar a mitad").len())
        .sum();

    // Queda alrededor de un segundo de audio, no los tres.
    let esperadas = 48_000 * 2;
    assert!(
        total < esperadas * 2,
        "tras buscar en el segundo 2 no debería quedar todo el fichero: {total} muestras"
    );
    assert!(total > 0, "debería quedar algo de audio");
}

#[test]
fn respeta_el_formato_de_salida_pedido() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("formato");
    let tono = dir.join("tono.wav");
    generar_tono(&tono, 1.0, 2);

    let medio = ultra_media::Ffmpeg::open(&tono).expect("debería abrirse");
    let mono = PcmFormat {
        sample_rate: 16_000,
        channels: 1,
    };
    let total: usize = medio
        .decode_from(Duration::ZERO, mono)
        .expect("debería decodificar")
        .map(|bloque| bloque.expect("no debería fallar a mitad").len())
        .sum();

    let esperadas = 16_000;
    let desviacion = total.abs_diff(esperadas);
    assert!(
        desviacion < esperadas / 5,
        "se esperaban unas {esperadas} muestras mono y salieron {total}"
    );
}

#[test]
fn un_video_con_audio_se_reconoce_y_se_escucha() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("video");
    let video = dir.join("video.mp4");
    generar_video(&video, 1.0);

    let medio = ultra_media::Ffmpeg::open(&video).expect("debería abrirse");
    assert!(medio.info().has_video, "el mp4 lleva pista de vídeo");
    assert!(medio.info().has_audio(), "y también de audio");

    let bloques = medio
        .decode_from(Duration::ZERO, PcmFormat::default())
        .expect("debería decodificar");
    let total: usize = bloques
        .map(|bloque| bloque.expect("no debería fallar a mitad").len())
        .sum();
    assert!(total > 0, "el audio del vídeo debería decodificarse");
}

#[test]
fn un_fichero_sin_audio_avisa_en_lugar_de_fallar_en_silencio() {
    if !ffmpeg_disponible() {
        return;
    }
    let dir = carpeta_de_prueba("sin-audio");
    let mudo = dir.join("mudo.mp4");
    let status = Command::new(ultra_media::ffmpeg_path())
        .args(["-y", "-v", "error", "-f", "lavfi"])
        .arg("-i")
        .arg("testsrc=size=160x120:rate=10:duration=1")
        .args(["-an"])
        .arg(&mudo)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("ffmpeg debería poder ejecutarse");
    assert!(status.success(), "no se pudo generar el vídeo mudo");

    let medio = ultra_media::Ffmpeg::open(&mudo).expect("debería abrirse");
    assert!(!medio.info().has_audio());

    // No se usa `expect_err` porque el tipo correcto del resultado es un
    // iterador, y los iteradores no se pueden imprimir en un mensaje de fallo.
    match medio.decode_from(Duration::ZERO, PcmFormat::default()) {
        Ok(_) => panic!("no debería haber audio que decodificar"),
        Err(ultra_media::MediaError::NoAudioStream) => {}
        Err(other) => panic!("se esperaba el aviso de que no hay audio, y salió: {other:?}"),
    }
}
