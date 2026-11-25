//! El idioma guardado y la lista de idiomas que se ofrecen.
//!
//! Es la frontera con el disco, y se rompe en silencio: un `language.txt` que deja de
//! leerse arranca la aplicación en otro idioma sin decir nada, y un idioma que no entra en
//! la lista simplemente no se puede elegir. Ninguna de las dos cosas da error, así que se
//! prueban aquí.

use super::{Language, language_from_saved};

/// La carpeta de las traducciones.
fn carpeta() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n")
}

/// Los códigos que tienen fichero de mensajes, leídos del directorio.
fn codigos_con_fichero() -> Vec<String> {
    let mut codigos: Vec<String> = std::fs::read_dir(carpeta())
        .expect("debería poder leerse el directorio de idiomas")
        .filter_map(Result::ok)
        .filter(|entrada| {
            entrada
                .path()
                .extension()
                .is_some_and(|extension| extension == "ftl")
        })
        .map(|entrada| {
            entrada
                .path()
                .file_stem()
                .expect("un fichero tiene nombre")
                .to_string_lossy()
                .to_string()
        })
        .collect();
    codigos.sort();
    codigos
}

/// **Los `language.txt` de antes se siguen leyendo.**
///
/// Quien ya usaba la aplicación tiene escrito `en`, `sr` o `es`. Si esto dejara de
/// funcionar, esa persona abriría el programa y lo oiría en otro idioma, sin haber tocado
/// nada y sin saber por qué.
#[test]
fn el_fichero_de_antes_se_sigue_leyendo() {
    assert_eq!(language_from_saved("en"), Some(Language::EN));
    assert_eq!(language_from_saved("sr"), Some(Language::SR));
    assert_eq!(language_from_saved("es"), Some(Language::ES));
    // Con el salto de línea que dejan algunos editores, y con espacios de más.
    assert_eq!(language_from_saved(" es\n"), Some(Language::ES));
}

/// Lo que se escribe desde que hay selector es la **etiqueta**, y se lee igual.
#[test]
fn el_fichero_de_ahora_lleva_la_etiqueta() {
    assert_eq!(language_from_saved("en-US"), Some(Language::EN));
    assert_eq!(language_from_saved("sr-Latn"), Some(Language::SR));

    let aleman = language_from_saved("de").expect("el alemán ya tiene fichero");
    assert_eq!(aleman.tag(), "de");
    assert_eq!(aleman.native_name(), "Deutsch");
}

/// Los tres de siempre siguen siendo **exactamente** sus constantes.
///
/// Importa porque el nombre que se enseña es el de la constante: en la lista del registro el
/// serbio es «Srpski (latinica)» y la aplicación dice «Srpski» desde el principio.
#[test]
fn los_tres_de_siempre_son_sus_constantes() {
    assert_eq!(Language::from_locale("en-US"), Some(Language::EN));
    assert_eq!(Language::from_locale("sr-Latn"), Some(Language::SR));
    assert_eq!(Language::from_locale("es"), Some(Language::ES));
}

/// Un código que no conocemos no se inventa: se sigue con el idioma del sistema.
#[test]
fn un_codigo_desconocido_no_es_un_idioma() {
    assert_eq!(language_from_saved("kl-GL"), None);
    assert_eq!(language_from_saved(""), None);
    assert_eq!(language_from_saved("   "), None);
}

/// **Cada `.ftl` del directorio tiene que analizarse.**
///
/// Falta hacía, y costó caro: los tres ficheros que escribió el guion de traducción
/// perdieron el cierre del bloque de plural (`}`), y Fluent los rechazaba. Nadie lo notó
/// porque hasta que hubo selector nunca se cargaba un idioma que no fuera los tres de
/// siempre; el día que se ofrecieron, elegir alemán tiraba la aplicación. Un `.ftl` que no
/// se analiza no es una traducción a medias: es una caída.
#[test]
fn cada_fichero_de_idioma_se_analiza() {
    let mut ficheros: Vec<std::path::PathBuf> = std::fs::read_dir(carpeta())
        .expect("debería poder leerse el directorio de idiomas")
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .filter(|camino| {
            camino
                .extension()
                .is_some_and(|extension| extension == "ftl")
        })
        .collect();
    ficheros.sort();
    assert!(!ficheros.is_empty(), "no hay ninguna traducción");

    for camino in ficheros {
        let nombre = camino
            .file_name()
            .expect("un fichero tiene nombre")
            .to_string_lossy()
            .to_string();

        let texto = std::fs::read_to_string(&camino).expect("debería poder leerse el fichero");
        if let Err((_, errores)) = super::FluentResource::try_new(texto) {
            panic!("«{nombre}» no se analiza: {errores:?}");
        }
    }
}

/// **La lista del selector son los idiomas con fichero, ni uno más ni uno menos.**
///
/// Se compara con el directorio y no con la tabla, para que la prueba siga valiendo cuando
/// estén los 76 traducidos: la lista crece sola al traducir, y esto lo comprueba.
#[test]
fn se_ofrecen_los_idiomas_que_tienen_fichero() {
    let con_fichero = codigos_con_fichero();
    assert!(!con_fichero.is_empty(), "no hay ninguna traducción");

    let mut ofrecidos: Vec<String> = Language::available()
        .iter()
        .map(|idioma| idioma.tag().to_string())
        .collect();
    ofrecidos.sort();

    assert_eq!(
        ofrecidos, con_fichero,
        "la lista del selector y los ficheros del directorio no coinciden"
    );
}
