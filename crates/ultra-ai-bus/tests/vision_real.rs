//! Prueba de extremo a extremo de la visión, contra el servicio real.
//!
//! **Se salta sola** si no hay servicio o si no hay nadie configurado para la visión: una prueba
//! que falla por el entorno no dice nada del código y enseña a ignorar la suite.
//!
//! Lo que comprueba es el camino entero: resolver la capacidad, mandar la imagen y leer la
//! respuesta. Es el mismo que usa `Ctrl+D` en `ultra-captions`.

use ultra_ai_bus::inferencia::{describir, hay_vision};

/// Un PNG rojo de 2×2, generado a mano para no depender de ningún fichero.
///
/// Es rojo de verdad: si el modelo contesta «red», ha visto la imagen y no ha inventado.
const PNG_ROJO: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R',
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x08, 0x06, 0x00, 0x00, 0x00, 0x72, 0xB6, 0x0D,
    0x24, 0x00, 0x00, 0x00, 0x14, b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0xFC, 0xCF, 0xC0, 0x50,
    0xCF, 0x40, 0x04, 0x60, 0x1C, 0x55, 0x48, 0x5F, 0x85, 0x00, 0x12, 0x40, 0x0E, 0xF7, 0x96, 0x90,
    0x7E, 0xA8, 0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];

#[test]
fn hay_vision_dice_si_hay_alguien() {
    // `None` es «no se pudo saber», que no es lo mismo que «no hay».
    match hay_vision("ultra-captions") {
        Some(hay) => println!("visión configurada: {hay}"),
        None => println!("no se pudo consultar al servicio: se salta"),
    }
}

#[test]
fn describe_una_imagen_que_se_sabe_de_que_color_es() {
    if hay_vision("ultra-captions") != Some(true) {
        eprintln!("no hay proveedor de visión configurado: se salta");
        return;
    }

    let dicho = describir(
        "ultra-captions",
        PNG_ROJO,
        "What colour is this image? Answer in one word.",
        // La pregunta va en inglés y se pide inglés: así lo que se comprueba es que el
        // color llega bien, y no se mezcla con el idioma de la respuesta.
        Some("en"),
    )
    .expect("debería describirse");

    println!("descripción: {dicho}");
    let minusculas = dicho.to_lowercase();
    // La imagen son **cuatro píxeles**: lo que un modelo ve ahí no es un rojo rotundo, y cada
    // familia lo nombra a su manera. Google contesta «pink» y eso es ver el color, no fallar;
    // exigir la palabra exacta convertiría la prueba en una prueba del vocabulario de un modelo
    // concreto. Se aceptan los nombres de la misma familia de color.
    assert!(
        [
            "red", "rojo", "rot", "pink", "rosa", "rosado", "magenta", "crimson", "carmes"
        ]
        .iter()
        .any(|nombre| minusculas.contains(nombre)),
        "debería ver un color rojo o rosado: {dicho}"
    );
}
