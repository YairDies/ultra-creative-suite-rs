//! Pruebas del camino de la visión.
//!
//! No hablan con el servicio: prueban lo que puede fallar en silencio, que es la codificación de
//! la imagen y la lectura de la respuesta. El servicio de verdad se prueba en la verificación con
//! lector, que es donde se ve si el proveedor describe lo que debe.

use ultra_ai_bus::inferencia::a_descripcion;

#[test]
fn una_respuesta_de_openai_da_la_descripcion() {
    // `choices[0].message.content` es lo que devuelve un proveedor compatible con el protocolo.
    let cuerpo = br#"{"choices":[{"message":{"content":"Un gato en una ventana"}}]}"#;
    let dicho = a_descripcion(cuerpo).expect("debería leerse");
    assert_eq!(dicho, "Un gato en una ventana");
}

#[test]
fn un_cuerpo_que_ya_es_el_texto_tambien_vale() {
    // Un proveedor que no envuelve la respuesta no puede dejarnos sin descripción.
    let dicho = a_descripcion(b"Una calle vacia").expect("deberia leerse");
    assert_eq!(dicho, "Una calle vacia");
}

#[test]
fn una_respuesta_vacia_lo_dice_en_vez_de_devolver_texto_vacio() {
    // Devolver cadena vacía haría que la interfaz anunciara «Fotograma 12: » y nada más.
    assert!(a_descripcion(b"").is_err());
    assert!(a_descripcion(br#"{"choices":[]}"#).is_err());
    assert!(a_descripcion(br#"{"choices":[{"message":{"content":"   "}}]}"#).is_err());
}
