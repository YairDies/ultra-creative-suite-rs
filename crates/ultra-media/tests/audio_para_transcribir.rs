//! Pruebas de la extracción de audio para transcribir.
//!
//! Necesitan FFmpeg, así que **se saltan solas** si no está —salvo que se pida lo contrario con
//! `ULTRA_REQUIRE_FFMPEG=1`, que convierte la omisión en un fallo—. El medio de prueba se genera
//! aquí mismo, para que la prueba valga por sí sola y no dependa de ficheros del repositorio.

use std::path::PathBuf;

use ultra_media::{audio_para_transcribir, is_available, probe};

/// Si hay que tratar la falta de FFmpeg como un fallo.
fn ffmpeg_obligatorio() -> bool {
    std::env::var("ULTRA_REQUIRE_FFMPEG").is_ok()
}

/// Genera un medio de prueba con ruido, que es lo que **no** se comprime solo.
///
/// Con un tono puro el mp3 saldría ridículamente pequeño y la comparación de tamaños no diría
/// nada; el ruido blanco se parece más a voz de verdad en cuanto a lo que ocupa.
fn medio() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let path = dir.join("audio-para-transcribir.wav");
    if path.is_file() {
        return Some(path);
    }
    if !is_available() {
        return None;
    }

    // Estéreo a 44,1 kHz: no es lo que se manda (se remuestrea a 16 kHz mono), y justo por eso
    // sirve: comprueba que el remuestreo ocurre de verdad.
    let estado = std::process::Command::new(ultra_media::ffmpeg_path())
        .args(["-hide_banner", "-v", "error", "-f", "lavfi"])
        .args(["-i", "anoisesrc=duration=20:color=white:sample_rate=44100"])
        .args(["-ac", "2"])
        .arg(&path)
        .arg("-y")
        .status()
        .ok()?;

    estado.success().then_some(path)
}

#[test]
fn el_audio_sale_comprimido_a_la_frecuencia_que_quieren_los_motores() {
    let Some(medio) = medio() else {
        assert!(
            !ffmpeg_obligatorio(),
            "FFmpeg no está disponible y ULTRA_REQUIRE_FFMPEG está puesto"
        );
        eprintln!("sin FFmpeg: se salta");
        return;
    };

    let audio = audio_para_transcribir(&medio).expect("el audio tiene que salir");

    // El nombre lleva extensión porque el motor local y los servicios deducen el formato de
    // ella; sin extensión, el motor escribiría «audio.bin» y no sabría qué hacer con él.
    assert!(
        audio.nombre.ends_with(".mp3") || audio.nombre.ends_with(".wav"),
        "el nombre tiene que decir el formato: {:?}",
        audio.nombre
    );
    assert!(!audio.bytes.is_empty(), "no puede salir vacío");

    // Y lo que sale tiene que estar de verdad a 16 kHz mono, que es la mitad del asunto: si solo
    // cambiara el tamaño, se estaría mandando audio a una frecuencia que el motor va a tirar.
    let prueba =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("salida-{}", audio.nombre));
    std::fs::write(&prueba, &audio.bytes).expect("se puede escribir la prueba");
    let info = probe(&prueba).expect("ffprobe lee lo que hemos generado");
    let formato = info.audio.expect("tiene que haber audio");
    assert_eq!(formato.sample_rate, 16_000, "se pidió 16 kHz");
    assert_eq!(formato.channels, 1, "se pidió mono");
    let _ = std::fs::remove_file(&prueba);
}

#[test]
fn el_audio_comprimido_ocupa_mucho_menos_que_el_medio() {
    // Es la razón de existir de esta función: 20 s de ruido estéreo a 44,1 kHz ocupan unos
    // 3,5 MB en el fichero original. Si el audio que se manda no baja de ahí con holgura, el
    // sobre no cabrá en el transporte y los servicios lo rechazarán por tamaño.
    let Some(medio) = medio() else {
        assert!(
            !ffmpeg_obligatorio(),
            "FFmpeg no está disponible y ULTRA_REQUIRE_FFMPEG está puesto"
        );
        eprintln!("sin FFmpeg: se salta");
        return;
    };

    let original = std::fs::metadata(&medio).expect("el medio existe").len();
    let audio = audio_para_transcribir(&medio).expect("el audio tiene que salir");

    assert!(
        (audio.bytes.len() as u64) < original / 4,
        "el audio ({}) no baja de la cuarta parte del medio ({original})",
        audio.bytes.len()
    );
}

#[test]
fn un_fichero_sin_audio_lo_dice_en_vez_de_devolver_nada() {
    if medio().is_none() {
        assert!(
            !ffmpeg_obligatorio(),
            "FFmpeg no está disponible y ULTRA_REQUIRE_FFMPEG está puesto"
        );
        eprintln!("sin FFmpeg: se salta");
        return;
    }

    // Un fichero de texto no tiene audio, y el motivo tiene que decirlo.
    let falso = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-es-un-medio.mp4");
    std::fs::write(&falso, b"esto no es un video").expect("se puede escribir");
    let motivo = audio_para_transcribir(&falso).expect_err("no hay audio que sacar");
    assert!(
        !motivo.to_string().is_empty(),
        "un fallo sin motivo no se puede arreglar"
    );
    let _ = std::fs::remove_file(&falso);
}
