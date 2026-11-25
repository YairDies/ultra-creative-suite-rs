//! El selector de idioma: qué ofrece y qué pasa al elegir.
//!
//! Vive aquí y no en las interfaces porque es donde un idioma sin traducir haría el peor
//! daño posible: alguien elige su idioma, lo oye, y lo que oye es inglés. Ofrecer solo lo
//! que ya habla es una decisión del modelo, y se prueba sin GTK ni WinUI.

use ultra_i18n::Language;
use ultra_ui_model::Document;

/// Se ofrecen los que tienen traducción, y los tres de siempre están entre ellos.
#[test]
fn el_selector_ofrece_los_idiomas_con_traduccion() {
    let ofrecidos = Document::languages();

    assert!(
        ofrecidos.len() >= 3,
        "deberían ofrecerse al menos los tres de siempre, y hay {}: {ofrecidos:?}",
        ofrecidos.len()
    );
    for esperado in [Language::EN, Language::SR, Language::ES] {
        assert!(
            ofrecidos.contains(&esperado),
            "falta «{}» en el selector",
            esperado.tag()
        );
    }
}

/// Elegir un idioma concreto cambia los textos **y se anuncia**.
///
/// Lo segundo no es adorno: quien no ve la pantalla no tiene otra forma de saber que el
/// cambio ocurrió.
#[test]
fn elegir_un_idioma_cambia_los_textos_y_lo_anuncia() {
    let mut document = Document::new(Language::EN);
    let en_ingles = document.texts();

    document.set_language(Language::ES);

    assert_eq!(document.language(), Language::ES);
    assert_ne!(
        document.texts(),
        en_ingles,
        "los textos deberían cambiar al elegir idioma"
    );
    assert_eq!(document.texts(), Document::new(Language::ES).texts());

    let anuncio = document.take_announcement().map(|(texto, _)| texto);
    assert!(
        anuncio.is_some_and(|texto| !texto.is_empty()),
        "elegir idioma debería anunciarse"
    );
}

/// Y el idioma elegido es el que se queda, sea cual sea de la lista.
#[test]
fn el_idioma_elegido_es_el_que_se_usa() {
    let mut document = Document::new(Language::EN);

    for idioma in Document::languages() {
        document.set_language(idioma);
        assert_eq!(document.language(), idioma);
    }
}
