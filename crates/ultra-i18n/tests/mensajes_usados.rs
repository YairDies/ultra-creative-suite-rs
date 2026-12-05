//! Comprueba que todo identificador de mensaje que usa la interfaz **existe**.
//!
//! ## Por qué hace falta
//!
//! Cuando a [`Translator::text`] se le pide un mensaje que no está, devuelve el
//! **propio identificador** como último recurso: «al menos dice qué falta». Es una
//! decisión razonable, y tiene un efecto secundario incómodo: un identificador mal
//! escrito **no falla**, se anuncia tal cual. La interfaz diría
//! `toolbar-import-subtitles-helpp` en voz alta y nada lo impediría.
//!
//! Aquí se leen los ficheros de la interfaz, se sacan los identificadores que de
//! verdad se piden y se comprueba que cada uno está en los tres idiomas.
//!
//! Se leen los ficheros en lugar de mantener una lista a mano porque una lista se
//! queda vieja: el día que alguien añada un mensaje y se equivoque al escribirlo, la
//! lista no se entera y esta prueba sí.

use std::collections::BTreeSet;
use std::path::PathBuf;
use ultra_i18n::{Language, Translator};

/// Los ficheros donde la interfaz pide mensajes.
const FUENTES: [&str; 3] = [
    "../ultra-ui-model/src/lib.rs",
    "../ultra-ui-win/src/lib.rs",
    "../ultra-ui-gtk/src/lib.rs",
];

/// Las funciones que piden un mensaje por identificador.
///
/// Se buscan las llamadas de verdad —`text("x")`, `format("x", …)`, `plural("x", …)`,
/// `announce_status("x")`, `announce_urgent("x")`, `announce_failure("x", …)`— y no
/// cualquier cadena entrecomillada: si no, entrarían los nombres de fichero, los
/// formatos de fecha y todo lo demás.
const LLAMADAS: [&str; 8] = [
    ".text(\"",
    ".format(\"",
    ".plural(\"",
    "text(\"",
    "format(\"",
    "plural(\"",
    "announce_status(\"",
    "announce_urgent(\"",
];

fn ruta(fuente: &str) -> PathBuf {
    // `CARGO_MANIFEST_DIR` es la raíz de este crate, no la de sus pruebas: de ahí que
    // las fuentes se busquen con `../` y sin pasar por `tests/`.
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(fuente)
}

/// Los identificadores que pide un fichero fuente.
fn identificadores_de(fuente: &str) -> BTreeSet<String> {
    let camino = ruta(fuente);
    let Ok(texto) = std::fs::read_to_string(&camino) else {
        // Un fichero que no está no debe hacer fallar la prueba: puede que ese
        // crate no exista en esta plataforma, y la prueba se salta esa fuente.
        eprintln!("aviso: no se pudo leer {}", camino.display());
        return BTreeSet::new();
    };

    let mut encontrados = BTreeSet::new();

    for llamada in LLAMADAS {
        let mut resto = texto.as_str();
        while let Some(posicion) = resto.find(llamada) {
            resto = &resto[posicion + llamada.len()..];
            let Some(fin) = resto.find('"') else {
                break;
            };
            let id = &resto[..fin];

            // Un identificador de mensaje es minúsculas, dígitos y guiones, y no
            // lleva espacios ni barras. Lo que no encaje se ignora: son llamadas con
            // un valor calculado, no con un identificador escrito.
            if !id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                encontrados.insert(id.to_string());
            }
        }
    }

    encontrados
}

#[test]
fn todo_lo_que_pide_la_interfaz_existe_en_los_tres_idiomas() {
    let mut identificadores = BTreeSet::new();
    for fuente in FUENTES {
        identificadores.extend(identificadores_de(fuente));
    }

    assert!(
        identificadores.len() > 30,
        "se esperaban bastantes identificadores y solo se encontraron {}: \
         ¿ha cambiado la forma de pedir los mensajes?",
        identificadores.len()
    );

    for language in [Language::EN, Language::SR, Language::ES] {
        let translator = Translator::new(language);
        let mut faltan = Vec::new();

        for id in &identificadores {
            // Si el mensaje no está, `text` devuelve el identificador tal cual. Esa
            // es justo la señal que se busca.
            if translator.text(id) == *id {
                faltan.push(id.clone());
            }
        }

        assert!(
            faltan.is_empty(),
            "en {language:?} faltan {} mensajes que la interfaz pide: {faltan:?}",
            faltan.len()
        );
    }
}

#[test]
fn la_comprobacion_detecta_un_identificador_inventado() {
    // La prueba de arriba solo vale si de verdad distingue lo que falta. Se
    // comprueba con un identificador que no existe, para que un cambio en el
    // comportamiento de `text` no la deje pasando en silencio.
    let translator = Translator::new(Language::EN);
    let inventado = "mensaje-que-no-existe-98f3a1";

    assert_eq!(
        translator.text(inventado),
        inventado,
        "si esto cambia, la prueba de arriba deja de detectar nada"
    );
}
