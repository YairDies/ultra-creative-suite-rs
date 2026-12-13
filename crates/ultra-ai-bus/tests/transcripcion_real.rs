//! Prueba de extremo a extremo de la transcripción, contra el servicio real.
//!
//! # Por qué está aparte y marcada `#[ignore]`
//!
//! Porque **sale a internet, gasta cuota y necesita el servicio en marcha**: es la única forma de
//! comprobar lo que de verdad fallaba —que la respuesta llegue y se convierta en líneas— y no se
//! puede meter en la pasada normal de la suite por eso mismo.
//!
//! Se ejecuta a mano:
//!
//! ```text
//! ULTRA_PRUEBA_AUDIO=C:\ruta\audio.mp3 cargo test --ignored -p ultra-ai-bus \
//!     --test transcripcion_real -- --nocapture
//! ```
//!
//! El audio se pasa por variable y no vive en el repositorio: es un fichero de quien ejecuta la
//! prueba, y meter audio de nadie en el control de versiones sería peor que no tener la prueba.
//!
//! # Qué comprueba que no comprueba ninguna otra
//!
//! El camino entero tal y como lo usa `ultra-captions`: el audio comprimido sale de aquí, cruza
//! el canal, el servicio elige proveedor, y lo que vuelve se convierte en líneas **con sus
//! palabras**. Un fallo de tamaño del sobre, de codificación o de versión del contrato se ve aquí
//! y en ningún otro sitio.

use ultra_ai_bus::inferencia::{capacidad, pasos_de, transcribir};

#[test]
#[ignore = "sale a internet, gasta cuota y necesita el servicio en marcha"]
fn el_servicio_transcribe_un_audio_de_verdad() {
    let ruta = std::env::var("ULTRA_PRUEBA_AUDIO")
        .expect("hay que decir qué audio con ULTRA_PRUEBA_AUDIO");
    let audio = std::fs::read(&ruta).expect("el audio se puede leer");

    // Se pregunta primero quién atiende, como hace la interfaz: así, si no hay nadie, se dice
    // eso y no un fallo de la cadena.
    let pasos = pasos_de("ultra-captions", &capacidad(true)).expect("el servicio contesta");
    println!("atienden la capacidad con marcas por palabra: {pasos:?}");
    assert!(!pasos.is_empty(), "no hay nadie que dé marcas por palabra");

    let entradas = transcribir("ultra-captions", &audio, "audio.mp3", Some("es"), true)
        .expect("la transcripción tiene que salir");

    assert!(!entradas.is_empty(), "no volvió ni una línea");
    println!("líneas: {}", entradas.len());
    println!("primera: {:?}", entradas[0].text);
    assert!(
        entradas.iter().any(|linea| linea.has_words()),
        "las marcas por palabra son la razón de pedir esta capacidad"
    );

    // Y el texto tiene que ser texto, no un residuo de la codificación.
    let todo: String = entradas.iter().map(|linea| linea.text.as_str()).collect();
    assert!(
        todo.chars().filter(|c| c.is_alphabetic()).count() > 20,
        "la transcripción no trae palabras: {todo:?}"
    );
}
