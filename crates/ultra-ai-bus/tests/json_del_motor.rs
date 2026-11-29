//! Verificar el camino local con el JSON **real** del motor.
//!
//! # Por qué con el fichero de verdad
//!
//! Las demás pruebas usan cuerpos escritos a mano, y eso ya nos engañó una vez: dimos por buena
//! una forma del JSON que el motor no escribe. Esta prueba lee un JSON **producido por
//! `whisper-cli`**, que se genera con el comando de `docs/motor-whisper.md`, y comprueba que
//! el cliente lo entiende y produce líneas con palabras.
//!
//! Se salta sola si el fichero no está: en la integración continua no hay motor ni modelo, y una
//! prueba que falla por no tenerlos no dice nada del código.
use std::path::PathBuf;

/// El JSON que dejó el motor en la verificación manual.
fn json_del_motor() -> Option<PathBuf> {
    let ruta = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("whisper-test")
        .join("salida")
        .join("charla.json");
    ruta.is_file().then_some(ruta)
}

#[test]
fn el_json_real_del_motor_produce_lineas_con_palabras() {
    let Some(ruta) = json_del_motor() else {
        println!("sin JSON del motor: no se verifica (es lo normal en la CI)");
        return;
    };
    let cuerpo = std::fs::read_to_string(&ruta).expect("se lee");

    let lineas = ultra_ai_bus::respuesta::a_entradas(&cuerpo).expect("el cliente lo entiende");
    let con_palabras = lineas.iter().filter(|linea| linea.has_words()).count();
    println!("líneas: {} | con palabras: {con_palabras}", lineas.len());

    assert!(!lineas.is_empty(), "no hay líneas");
    assert!(
        con_palabras > 0,
        "el motor da palabras y el cliente las tiró"
    );

    // Las palabras de cada línea tienen que caer dentro de su intervalo: si no, los tiempos se
    // desplazaron mal al agrupar, que es el fallo clásico del troceo y de la agrupación.
    for linea in &lineas {
        for palabra in &linea.words {
            assert!(
                palabra.start >= linea.start && palabra.end <= linea.end,
                "una palabra se sale de su línea: {palabra:?} fuera de {linea:?}"
            );
        }
    }

    // Y el .srt que la aplicación exportaría tiene tiempos y texto.
    let srt = ultra_core::write(&lineas);
    assert!(srt.contains(" --> "));
    assert!(
        srt.len() > 100,
        "un .srt de {} bytes no es un subtítulo",
        srt.len()
    );
    println!(
        "primeras líneas del .srt:\n{}",
        srt.lines().take(6).collect::<Vec<_>>().join("\n")
    );
}
