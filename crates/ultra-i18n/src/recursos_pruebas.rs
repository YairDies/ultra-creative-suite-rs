//! Ata la tabla de recursos a `idiomas.txt` y al directorio de traducciones.
//!
//! La tabla de `recursos.rs` se genera, así que puede quedarse vieja: se añade un idioma a
//! la lista o una traducción al directorio y nadie vuelve a ejecutar el guion. Ese fallo no
//! se ve en la interfaz —la aplicación simplemente sigue en inglés, y parece que falta
//! traducir cuando lo que pasa es que no se lee lo que hay—, así que se caza aquí y se dice
//! qué hay que hacer.
//!
//! Es la mitad que le faltaba al registro: `locales.rs` comprueba que cada fila de la lista
//! se resuelve como idioma, y esto comprueba que cada fila tiene su recurso, que es lo que
//! la aplicación necesita para hablar.

use super::recursos;

/// La lista de idiomas, incrustada: es la fuente de la que se genera la tabla.
const LISTA: &str = include_str!("../i18n/idiomas.txt");

/// El final de todas las instrucciones: lo que hay que ejecutar cuando algo no coincide.
const REGENERAR: &str = "vuelve a generar con: pwsh -File scripts/generar-recursos.ps1";

/// La carpeta de las traducciones, para mirar qué ficheros hay de verdad.
fn carpeta() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n")
}

/// Los códigos de la lista, en su orden. Es la primera columna de cada fila.
fn codigos_de_la_lista() -> Vec<&'static str> {
    LISTA
        .lines()
        .map(str::trim)
        .filter(|linea| !linea.is_empty() && !linea.starts_with('#'))
        .map(|linea| {
            linea
                .split('|')
                .next()
                .expect("una línea de la lista tiene código")
                .trim()
        })
        .collect()
}

/// **La prueba que ata las dos cosas**: la tabla cubre las mismas filas que la lista, en el
/// mismo orden.
///
/// No basta con que cada código de la lista devuelva algo: la tabla tiene una fila para cada
/// uno, con `None` mientras no haya traducción, así que un idioma añadido a la lista y no
/// regenerado no daría error por ningún lado. Comparar la lista entera lo caza.
#[test]
fn la_tabla_tiene_exactamente_las_filas_de_la_lista() {
    let esperados = codigos_de_la_lista();

    assert_eq!(esperados.len(), 76, "la lista debería tener 76 idiomas");
    assert_eq!(
        recursos::CODIGOS.len(),
        esperados.len(),
        "la tabla tiene {} idiomas y la lista {}; {REGENERAR}",
        recursos::CODIGOS.len(),
        esperados.len()
    );
    assert_eq!(
        recursos::CODIGOS.as_slice(),
        esperados.as_slice(),
        "la tabla y idiomas.txt no coinciden, ni en los códigos ni en su orden; {REGENERAR}"
    );
}

/// Y cada fila tiene su recurso **si y solo si** hay fichero, con el texto del fichero.
///
/// Las dos direcciones importan: si hay fichero y la tabla no lo carga, esa traducción no se
/// lee nunca; y si la tabla cargara algo que ya no está, incrustaría una traducción vieja.
#[test]
fn cada_idioma_tiene_recurso_si_y_solo_si_tiene_fichero() {
    for codigo in recursos::CODIGOS {
        let camino = carpeta().join(format!("{codigo}.ftl"));
        let en_el_disco = std::fs::read_to_string(&camino).ok();
        let en_la_tabla = recursos::recurso(codigo);

        match (en_la_tabla, en_el_disco) {
            (Some(texto), Some(fichero)) => assert_eq!(
                texto, fichero,
                "«{codigo}» está incrustado y no es lo que hay en su fichero; {REGENERAR}"
            ),
            (None, None) => {}
            (Some(_), None) => {
                panic!("«{codigo}» está incrustado y su fichero no existe; {REGENERAR}")
            }
            (None, Some(_)) => panic!(
                "«{codigo}» tiene fichero y la tabla no lo carga, así que no se leería nunca; \
                 {REGENERAR}"
            ),
        }
    }
}

/// El inglés es el idioma de origen, y de él cuelga todo lo demás: sin su fichero la
/// aplicación no tendría ni con qué presentarse.
#[test]
fn el_ingles_siempre_tiene_su_fichero() {
    assert!(
        recursos::recurso("en-US").is_some(),
        "falta el inglés, que es el idioma de origen; {REGENERAR}"
    );
}

/// Y lo que no está en la lista no se inventa: la tabla no es un cajón de sastre.
#[test]
fn un_codigo_que_no_esta_en_la_lista_no_tiene_recurso() {
    assert!(
        recursos::recurso("kl-GL").is_none(),
        "el groenlandés no está"
    );
    assert!(recursos::recurso("").is_none());
}
