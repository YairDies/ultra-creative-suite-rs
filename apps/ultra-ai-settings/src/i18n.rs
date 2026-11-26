//! Los textos de la interfaz, con el idioma del sistema por defecto.
//!
//! Se reutiliza tal cual el mecanismo de `ultra-i18n`, que es el de la aplicación de
//! subtítulos: los mismos ficheros `.ftl`, el mismo catálogo de idiomas y la misma
//! negociación con el idioma del sistema. Hay dos razones, y la segunda es la que
//! importa:
//!
//! * no hay dos catálogos que se puedan desincronizar;
//! * un traductor que arregle una cadena en un idioma la arregla para las dos
//!   aplicaciones de una vez, en vez de descubrir a mitad de camino que la misma frase
//!   estaba mal escrita en dos sitios.
use ultra_i18n::{Language, Translator};
/// El idioma con el que arranca la interfaz.
///
/// El del sistema si hay traducción para él, y si no el de reserva del catálogo. Es lo
/// que espera cualquiera: abrir la configuración y encontrarla en su idioma.
#[must_use]
pub fn idioma_del_sistema() -> Language {
    ultra_i18n::system_locale_tag()
        .and_then(|etiqueta| Language::try_from_system_locale(&etiqueta))
        .unwrap_or_else(|| Language::from_system_locale("en"))
}
/// Los idiomas que se ofrecen en el desplegable.
///
/// Solo los que tienen traducción, igual que la aplicación de subtítulos: un idioma sin
/// `.ftl` aparecería en la lista y hablaría en otro, que es peor que no ofrecerlo.
#[must_use]
pub fn idiomas_disponibles() -> Vec<Language> {
    Language::available()
}
/// Los textos ya resueltos para un idioma.
#[must_use]
pub fn textos(idioma: Language) -> Translator {
    Translator::new(idioma)
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn hay_idiomas_que_ofrecer() {
        // Si esto se quedara vacío, el desplegable estaría en blanco y la interfaz se
        // quedaría sin textos.
        let idiomas = idiomas_disponibles();
        assert!(!idiomas.is_empty());
        assert!(
            idiomas
                .iter()
                .any(|l| l.tag() == "en-US" || l.tag() == "en")
        );
    }
    #[test]
    fn el_idioma_del_sistema_siempre_devuelve_algo_utilizable() {
        // Lo importante no es CUÁL sale, sino que salga uno con traducción: si el
        // sistema está en un idioma que no está traducido, se cae al de reserva y la
        // interfaz sigue teniendo textos.
        let idioma = idioma_del_sistema();
        assert!(idiomas_disponibles().contains(&idioma));
    }
    #[test]
    fn los_textos_de_ajustes_llegan_en_el_idioma_pedido() {
        // Se comprueban las cadenas que usa esta aplicación, para que un cambio en el
        // catálogo no deje la interfaz con marcadores sin sustituir.
        let espanol = textos(Language::from_locale("es").expect("el español está traducido"));
        let titulo = espanol.text("settings-title");
        assert!(!titulo.is_empty());
        assert!(
            !titulo.contains('{'),
            "quedó un marcador sin sustituir: {titulo}"
        );
    }
}
