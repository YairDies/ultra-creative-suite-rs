//! Pruebas con ficheros de verdad, en `tests/fixtures/`.
//!
//! Un texto escrito dentro de la propia prueba se adapta a lo que el analizador espera sin que
//! nadie lo note; un fichero, no. Estos son cuatro ficheros corrientes —uno por formato— y lo que
//! se comprueba es que se leen como se leerían en la aplicación, con el formato adivinado por la
//! extensión y, cuando no hay extensión de la que fiarse, por el contenido.
//!
//! El `.srt`, el `.vtt` y el `.json` se comprueban además al revés: lo que sale vuelve a ser el
//! fichero, byte a byte. El `.ass` no, porque sus duraciones de karaoke son las que trae el fichero
//! y no las que saldrían de sus palabras; esa parte se prueba en `formatos.rs`.

use std::path::PathBuf;
use std::time::Duration;

use ultra_core::{CaptionWord, Formato, detectar_formato};

fn ms(valor: u64) -> Duration {
    Duration::from_millis(valor)
}

/// La ruta de un fichero de prueba, dentro del propio crate.
fn ruta(nombre: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(nombre)
}

/// El texto de un fichero de prueba, tal cual está en el disco.
///
/// Se lee **sin** normalizar los finales de línea: el `.srt` está en `CRLF` y eso forma parte de
/// lo que se comprueba.
fn texto(nombre: &str) -> String {
    std::fs::read_to_string(ruta(nombre)).expect("el fichero de prueba debería leerse")
}

#[test]
fn el_srt_de_prueba_se_lee_y_se_vuelve_a_escribir_igual() {
    let leidas = ultra_core::importar(ruta("dos_bloques.srt")).expect("debería leerse");

    assert_eq!(leidas.len(), 2);
    assert_eq!(leidas[0].text, "Hola, mundo.");
    assert_eq!(leidas[0].start, ms(1_000));
    assert_eq!(leidas[0].end, ms(3_500));
    assert_eq!(leidas[1].text, "Segunda línea.");
    assert_eq!(leidas[1].start, ms(4_000));
    assert_eq!(leidas[1].end, ms(6_250));

    // El SubRip de prueba está en `CRLF`, que es lo que el formato espera y lo que escribe el
    // programa: la vuelta tiene que dar el mismo fichero, byte a byte.
    assert_eq!(Formato::Srt.componer(&leidas), texto("dos_bloques.srt"));
}

#[test]
fn el_vtt_de_prueba_lleva_los_sellos_de_palabra() {
    let leidas = ultra_core::importar(ruta("con_sellos.vtt")).expect("debería leerse");

    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "En vivo", "los sellos no son texto");
    assert_eq!(leidas[0].start, ms(1_000));
    assert_eq!(leidas[0].end, ms(3_000));
    assert_eq!(
        leidas[0].words,
        vec![
            CaptionWord::new(ms(1_000), ms(1_500), "En "),
            CaptionWord::new(ms(1_500), ms(3_000), "vivo"),
        ]
    );

    assert_eq!(Formato::Vtt.componer(&leidas), texto("con_sellos.vtt"));
}

#[test]
fn el_ass_de_prueba_se_lee_con_el_karaoke() {
    let leidas = ultra_core::importar(ruta("con_karaoke.ass")).expect("debería leerse");

    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "En vivo");
    assert_eq!(leidas[0].start, ms(1_000));
    assert_eq!(leidas[0].end, ms(3_000));
    assert_eq!(leidas[0].words.len(), 2, "el karaoke de `{{\\k50}}` se lee");
    assert_eq!(leidas[0].words[0].text, "En ");
    assert_eq!(leidas[0].words[0].start, ms(1_000));
    assert_eq!(
        leidas[0].words[0].end,
        ms(1_500),
        "50 centésimas son 500 ms"
    );
    assert_eq!(leidas[0].words[1].text, "vivo");
    assert_eq!(leidas[0].words[1].start, ms(1_500));
    assert_eq!(
        leidas[0].words[1].end,
        ms(3_000),
        "la última acaba con la línea"
    );
}

#[test]
fn el_json_de_prueba_se_lee_con_sus_comillas_y_sus_acentos() {
    let leidas = ultra_core::importar(ruta("dos_lineas.json")).expect("debería leerse");

    assert_eq!(leidas.len(), 2);
    assert_eq!(leidas[0].text, "En vivo");
    assert_eq!(leidas[0].words.len(), 2);
    assert_eq!(leidas[0].words[1].text, "vivo");
    assert_eq!(leidas[1].text, "Dijo \"hola\" junto al ñandú 😀");
    assert!(leidas[1].words.is_empty());

    // Y lo que se escribe vuelve a ser el fichero, con el mismo escapado y el mismo sangrado.
    assert_eq!(Formato::Json.componer(&leidas), texto("dos_lineas.json"));
}

#[test]
fn los_cuatro_ficheros_dicen_su_formato_con_extension_y_sin_ella() {
    let casos = [
        ("dos_bloques.srt", Formato::Srt),
        ("con_sellos.vtt", Formato::Vtt),
        ("con_karaoke.ass", Formato::Ass),
        ("dos_lineas.json", Formato::Json),
    ];

    for (nombre, esperado) in casos {
        let path = ruta(nombre);
        let extension = path.extension().and_then(|extension| extension.to_str());
        assert_eq!(
            Formato::detectar_formato(&texto(nombre), extension),
            Some(esperado),
            "{nombre}: por su extensión"
        );
        // Y sin extensión, por lo que el propio fichero dice de sí mismo: es el caso del fichero
        // que alguien renombra a `.txt`.
        assert_eq!(
            detectar_formato(&texto(nombre), None),
            Some(esperado),
            "{nombre}: por su contenido"
        );
    }
}
