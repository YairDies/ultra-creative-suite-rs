//! Los idiomas que la aplicación ofrece.
//!
//! ## Por qué es una tabla y no un enumerado
//!
//! Antes esto era un enumerado de tres variantes. Con los idiomas que vienen —76— eso no se
//! sostiene: cada idioma nuevo sería tocar el enumerado, y los `match` que hay por medio se
//! multiplicarían.
//!
//! ## Y por qué la lista está en un fichero de texto
//!
//! La lista vive en `i18n/idiomas.txt` y la leen **dos**: el guion que traduce
//! (`scripts/traducir.ps1`) y esta aplicación. Dos listas separadas se separan siempre —una
//! se actualiza y la otra no—, y el fallo se ve como un hueco en la interfaz, en un idioma
//! que nadie habla. Con un solo fichero, no hay nada que sincronizar.
//!
//! Se **incrusta** en el binario (`include_str!`), no se lee del disco al arrancar: el ZIP
//! portátil y el Flatpak esperan un ejecutable que no dependa de ficheros de al lado.

/// Un idioma que la aplicación ofrece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale {
    /// El código BCP-47, que es también el nombre del fichero: `es.ftl`.
    pub code: &'static str,
    /// El código que entiende el traductor. No siempre coincide: Google usa `no` para el
    /// noruego y `sr` para el serbio cirílico.
    pub translator_code: &'static str,
    /// El nombre en inglés, que es como se busca y se ordena.
    pub english_name: &'static str,
    /// El nombre **en su idioma**, que es el que se enseña en el selector: «Español»,
    /// «Deutsch». Es lo que hace Windows, y es lo que entiende quien busca su idioma.
    pub native_name: &'static str,
}

/// La lista entera.
///
/// Se analiza una vez, la primera vez que se pide: son 76 líneas que no cambian.
pub fn all() -> &'static [Locale] {
    static IDIOMAS: std::sync::OnceLock<Vec<Locale>> = std::sync::OnceLock::new();
    IDIOMAS.get_or_init(|| parse(include_str!("../i18n/idiomas.txt")))
}

/// Busca un idioma por su código.
///
/// Acepta la región de más —`es-MX`, `es_CO.UTF-8`— porque el catálogo está por idioma, no
/// por país: quien tiene el sistema en `es-MX` quiere español, no inglés.
pub fn by_code(code: &str) -> Option<&'static Locale> {
    let buscado = normalize(code);
    all()
        .iter()
        .find(|idioma| normalize(idioma.code) == buscado)
}

/// Deja la etiqueta en lo que de verdad importa: el idioma, y la escritura si la lleva.
///
/// `es-MX` → `es`, `es_CO.UTF-8` → `es`, `sr-Latn-RS` → `sr-latn`, `ES` → `es`.
///
/// Queda pendiente el modificador `@latin` de Linux (`sr_RS.UTF-8@latin`), que **precisamente
/// distingue** el serbio latino del cirílico: hoy el idioma de la interfaz solo tiene el
/// latino, así que no hay nada que distinguir, pero el día que exista `sr-Cyrl` habrá que
/// mirarlo aquí y no adivinar por la región.
fn normalize(code: &str) -> String {
    let sin_codificacion = code.split('.').next().unwrap_or(code);
    let partes: Vec<&str> = sin_codificacion.split(['-', '_']).collect();

    let Some(idioma) = partes.first() else {
        return String::new();
    };

    // Una escritura es un subtítulo de cuatro letras: `Latn`, `Cyrl`.
    let escritura = partes
        .get(1)
        .filter(|parte| parte.len() == 4 && parte.chars().all(|c| c.is_ascii_alphabetic()));

    match escritura {
        Some(escritura) => format!("{}-{}", idioma.to_lowercase(), escritura.to_lowercase()),
        None => idioma.to_lowercase(),
    }
}

/// Analiza el fichero de la lista.
///
/// Un fichero mal escrito no se ignora en silencio: se para con el número de línea, porque una
/// lista a medias es peor que ninguna —los idiomas que falten no darían error, simplemente no
/// estarían—.
///
/// Recibe `&'static str` y no `&str` a propósito: los campos de [`Locale`] apuntan **dentro**
/// del texto, así que el texto tiene que vivir tanto como la tabla. El único que llama pasa
/// `include_str!`, que es exactamente eso: texto incrustado en el binario.
fn parse(texto: &'static str) -> Vec<Locale> {
    let mut idiomas = Vec::new();

    for (numero, linea) in texto.lines().enumerate() {
        let linea = linea.trim();
        if linea.is_empty() || linea.starts_with('#') {
            continue;
        }

        let campos: Vec<&str> = linea.split('|').map(str::trim).collect();
        assert!(
            campos.len() == 4,
            "la línea {} de idiomas.txt tiene {} campos y hacen falta 4: {linea}",
            numero + 1,
            campos.len()
        );
        assert!(
            campos.iter().all(|campo| !campo.is_empty()),
            "la línea {} de idiomas.txt tiene un campo vacío: {linea}",
            numero + 1
        );

        idiomas.push(Locale {
            code: campos[0],
            translator_code: campos[1],
            english_name: campos[2],
            native_name: campos[3],
        });
    }

    idiomas
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// **La prueba que dice si el registro sirve**: cada código se resuelve a sí mismo.
    ///
    /// No basta con que `by_code` encuentre *algo*. Si dos códigos se normalizan igual, el
    /// segundo devuelve el idioma del primero y el selector enseña el idioma equivocado
    /// —elegir «Português (Brasil)» y que arranque en otro—. Comparar con el propio código lo
    /// caza, y es el fallo que este registro puede tener.
    #[test]
    fn cada_codigo_del_registro_se_resuelve_a_si_mismo() {
        for idioma in all() {
            assert_eq!(
                by_code(idioma.code).map(|encontrado| encontrado.code),
                Some(idioma.code),
                "«{}» no se resuelve a sí mismo",
                idioma.code
            );
        }
    }

    /// Y **todos** los códigos de la lista se resuelven: es el criterio concreto de que el
    /// registro sirve para los 76 idiomas que vienen.
    #[test]
    fn todos_los_codigos_de_la_lista_se_resuelven() {
        let mut cuantos = 0;

        for linea in include_str!("../i18n/idiomas.txt").lines() {
            let linea = linea.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }

            let codigo = linea
                .split('|')
                .next()
                .expect("una línea de la lista tiene código")
                .trim();
            assert!(
                by_code(codigo).is_some(),
                "el código «{codigo}» está en idiomas.txt y no se resuelve"
            );
            cuantos += 1;
        }

        assert_eq!(
            cuantos,
            all().len(),
            "la lista y el registro no tienen los mismos idiomas"
        );
        assert_eq!(cuantos, 76, "la lista debería tener 76 idiomas");
    }

    /// Los tres idiomas que ya tienen traducción tienen que estar: si la lista se rompiera,
    /// la aplicación arrancaría sin poder presentarse en el idioma del sistema.
    #[test]
    fn estan_los_tres_que_ya_estan() {
        for code in ["en-US", "es", "sr-Latn"] {
            assert!(by_code(code).is_some(), "falta {code} en el registro");
        }
    }

    /// Los nombres se enseñan en el selector: vacíos no sirven, y el nombre en su idioma es
    /// el que de verdad se lee.
    #[test]
    fn cada_idioma_tiene_sus_nombres() {
        for idioma in all() {
            assert!(!idioma.code.is_empty(), "un idioma sin código");
            assert!(
                !idioma.english_name.is_empty() && !idioma.native_name.is_empty(),
                "{} se queda sin nombre",
                idioma.code
            );
            assert!(
                !idioma.translator_code.is_empty(),
                "{} se queda sin código de traductor",
                idioma.code
            );
        }
    }

    /// Dos idiomas con el mismo código serían el mismo fichero dos veces, y el selector
    /// enseñaría dos veces lo mismo.
    #[test]
    fn no_hay_codigos_repetidos() {
        let mut codigos: Vec<&str> = all().iter().map(|idioma| idioma.code).collect();
        let cuantos = codigos.len();
        codigos.sort_unstable();
        codigos.dedup();

        assert_eq!(
            codigos.len(),
            cuantos,
            "hay códigos repetidos en idiomas.txt"
        );
    }

    /// **La prueba que ata las dos listas.** Cada fichero de traducción tiene que estar en el
    /// registro, o sería un fichero que nadie puede elegir; y el registro crece antes que los
    /// ficheros, así que la otra dirección se comprueba cuando estén todos.
    #[test]
    fn cada_fichero_de_traduccion_esta_en_el_registro() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
        let mut ficheros: Vec<String> = std::fs::read_dir(&carpeta)
            .expect("debería poder leerse el directorio de idiomas")
            .filter_map(Result::ok)
            .filter(|entrada| entrada.path().extension().is_some_and(|e| e == "ftl"))
            .map(|entrada| {
                entrada
                    .path()
                    .file_stem()
                    .expect("un fichero tiene nombre")
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        ficheros.sort();

        assert!(!ficheros.is_empty(), "no hay ninguna traducción");

        let sueltos: Vec<&String> = ficheros
            .iter()
            .filter(|codigo| by_code(codigo).is_none())
            .collect();
        assert!(
            sueltos.is_empty(),
            "hay traducciones que no están en el registro, y nadie podría elegirlas: {sueltos:?}"
        );
    }

    /// El sistema da etiquetas con región y con codificación pegada, y todas son el mismo
    /// idioma para esta aplicación.
    #[test]
    fn reconoce_las_etiquetas_que_dan_los_sistemas() {
        assert_eq!(by_code("es-MX").map(|i| i.code), Some("es"));
        assert_eq!(by_code("es_CO.UTF-8").map(|i| i.code), Some("es"));
        assert_eq!(by_code("ES").map(|i| i.code), Some("es"));
        assert_eq!(by_code("sr-Latn-RS").map(|i| i.code), Some("sr-Latn"));
        assert_eq!(by_code("en_US.UTF-8").map(|i| i.code), Some("en-US"));
        assert_eq!(by_code("zh-CN").map(|i| i.code), Some("zh-CN"));
    }

    /// Las que no están no se inventan: devuelven nada, que es distinto de devolver inglés.
    #[test]
    fn un_idioma_que_no_esta_no_se_inventa() {
        assert!(
            by_code("kl-GL").is_none(),
            "el groenlandés no está en la lista"
        );
        assert!(by_code("").is_none());
    }
}
