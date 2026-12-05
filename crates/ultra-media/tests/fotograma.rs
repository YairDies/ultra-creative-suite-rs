//! Pruebas de la extracción de un fotograma.
//!
//! Necesitan FFmpeg y un vídeo de verdad, así que **se saltan solas** si no hay ninguno de los
//! dos: una prueba que falla por el entorno no dice nada del código, y enseña a ignorar la suite.

use std::path::PathBuf;
use std::time::Duration;

use ultra_media::{extract_frame, is_available};

/// El vídeo de prueba, si está.
///
/// Lo genera `scripts/` o la propia prueba con FFmpeg; si no está y FFmpeg sí, se genera aquí
/// para que la prueba valga por sí sola.
fn video() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join("fotograma-prueba.mp4");
    if path.is_file() {
        return Some(path);
    }
    if !is_available() {
        return None;
    }

    let estado = std::process::Command::new(ultra_media::ffmpeg_path())
        .args(["-hide_banner", "-v", "error", "-f", "lavfi"])
        .args(["-i", "testsrc=duration=2:size=160x120:rate=25"])
        .args(["-pix_fmt", "yuv420p"])
        .arg(&path)
        .arg("-y")
        .status()
        .ok()?;

    estado.success().then_some(path)
}

#[test]
fn extrae_un_fotograma_del_principio() {
    let Some(video) = video() else {
        eprintln!("sin FFmpeg o sin vídeo de prueba: se salta");
        return;
    };

    let bytes = extract_frame(&video, Duration::ZERO).expect("debería extraerse");

    // Un PNG empieza siempre por su firma: si esto no está, lo que volvió no es una imagen.
    assert!(
        bytes.len() > 100,
        "debería tener contenido: {} bytes",
        bytes.len()
    );
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
        "debería ser un PNG"
    );
}

#[test]
fn dos_posiciones_distintas_dan_imagenes_distintas() {
    // Es lo que hace que «fotograma siguiente» signifique algo: si el vídeo de prueba fuera una
    // imagen fija, esto no lo distinguiría, pero `testsrc` cambia con el tiempo.
    let Some(video) = video() else {
        eprintln!("sin FFmpeg o sin vídeo de prueba: se salta");
        return;
    };

    let primero = extract_frame(&video, Duration::ZERO).expect("el primero");
    let despues = extract_frame(&video, Duration::from_millis(1_000)).expect("el segundo");

    assert_ne!(primero, despues, "deberían ser fotogramas distintos");
}

#[test]
fn un_fichero_sin_video_lo_dice_en_vez_de_devolver_nada() {
    // Un `.srt` no tiene vídeo, y entregar cero bytes haría fallar al pintarlo con un error que
    // no explica nada.
    let Some(_) = video() else {
        eprintln!("sin FFmpeg: se salta");
        return;
    };

    let texto = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fotograma-prueba.srt");
    std::fs::write(&texto, "1\n00:00:00,000 --> 00:00:01,000\nhola\n").expect("se escribe");

    assert!(extract_frame(&texto, Duration::ZERO).is_err());
}
