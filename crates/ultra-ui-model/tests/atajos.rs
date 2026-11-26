//! Pruebas de las teclas de la aplicación.
//!
//! Existen porque los atajos **dependen del idioma** y eso es justo lo que se rompe en
//! silencio: una fila nueva con la tecla de otra acción no da error de compilación, y
//! tampoco se ve mirando la pantalla.

use ultra_i18n::Language;
use ultra_ui_model::shortcuts::{Action, Key, chord};

/// Las cuatro acciones que se pueden pedir con el teclado.
const ACCIONES: [Action; 4] = [
    Action::OpenMedia,
    Action::ExportSrt,
    Action::FocusList,
    Action::FocusText,
];

/// En español manda la inicial española: «Abrir» es `Ctrl+A` y «Guardar» `Ctrl+G`.
#[test]
fn en_espanol_los_atajos_son_los_espanoles() {
    let abrir = chord(Language::ES, Action::OpenMedia);
    assert_eq!(abrir.key, Key::Letter('a'));
    assert!(abrir.control && !abrir.alt);

    let exportar = chord(Language::ES, Action::ExportSrt);
    assert_eq!(exportar.key, Key::Letter('g'));
    assert!(exportar.control && !exportar.alt);
}

/// En inglés, las de siempre: `Ctrl+O` abrir y `Ctrl+S` guardar.
///
/// Y en serbio las mismas, porque «Otvori» y «Sačuvaj» empiezan por O y por S: comprobarlo
/// aquí evita que alguien añada mañana una fila serbia equivocada por suposición.
#[test]
fn en_ingles_y_en_serbio_abrir_es_ctrl_o() {
    for language in [Language::EN, Language::SR] {
        let abrir = chord(language, Action::OpenMedia);
        assert_eq!(abrir.key, Key::Letter('o'), "{language:?}");

        let exportar = chord(language, Action::ExportSrt);
        assert_eq!(exportar.key, Key::Letter('s'), "{language:?}");
    }
}

/// Lo que no depende de la palabra es igual en los tres idiomas.
#[test]
fn ir_a_la_lista_y_al_texto_no_depende_del_idioma() {
    for language in Language::available() {
        let lista = chord(language, Action::FocusList);
        assert_eq!(lista.key, Key::Letter('l'), "{language:?}");
        assert!(lista.control && lista.alt, "{language:?}");

        let texto = chord(language, Action::FocusText);
        assert_eq!(texto.key, Key::Function(2), "{language:?}");
        assert!(!texto.control && !texto.alt, "{language:?}");
    }
}

/// **El fallo que este reparto puede tener**: dos acciones del mismo idioma con la misma
/// tecla. La aplicación haría una de las dos cosas y nadie sabría por qué.
#[test]
fn ningun_atajo_choca_con_otro_en_el_mismo_idioma() {
    for language in Language::available() {
        let mut vistas = Vec::new();

        for action in ACCIONES {
            let tecla = chord(language, action);
            assert!(
                !vistas.contains(&(tecla, action)),
                "{language:?}: dos acciones comparten {tecla:?}"
            );
            vistas.push((tecla, action));
        }

        // Y la comparación de verdad: la misma tecla para dos acciones distintas.
        for (i, (una, accion_una)) in vistas.iter().enumerate() {
            for (otra, accion_otra) in vistas.iter().skip(i + 1) {
                assert_ne!(
                    una, otra,
                    "{language:?}: {accion_una:?} y {accion_otra:?} comparten tecla"
                );
            }
        }
    }
}

/// En español y en inglés, abrir **no** puede ser la misma tecla: es el sentido de todo esto.
#[test]
fn abrir_es_distinto_en_espanol_y_en_ingles() {
    assert_ne!(
        chord(Language::ES, Action::OpenMedia),
        chord(Language::EN, Action::OpenMedia),
        "el atajo de abrir no puede ser el mismo en los dos idiomas"
    );
}
