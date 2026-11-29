//! Agrupar palabras sueltas en líneas de subtítulo.
//!
//! # De dónde sale esto
//!
//! El motor local, para dar tiempos por palabra, se invoca con `--max-len 1`, y entonces
//! escribe **un subtítulo por palabra**: cada entrada del `.srt` es una palabra con su
//! principio y su final. Eso es exactamente el dato que hace falta, pero no es un subtítulo
//! legible: nadie quiere una línea por palabra en pantalla.
//!
//! Aquí se vuelven a juntar: se acumulan palabras hasta que conviene cortar, y la línea se
//! queda con sus palabras dentro. El texto se compone uniendo las palabras, y los tiempos de
//! la línea salen de la primera y la última, no de un cálculo aparte.
use std::time::Duration;

use crate::{CaptionEntry, CaptionWord};

/// Cuánto silencio hace falta para cortar entre dos palabras.
///
/// Es un hueco audible: por debajo, dos palabras son la misma frase aunque el motor dude; por
/// encima, casi siempre es un punto y aparte de quien habla.
const HUECO_PARA_CORTAR: Duration = Duration::from_millis(700);

/// Cuántas palabras caben como mucho en una línea.
///
/// Un tope de seguridad para el caso de alguien hablando sin pausas: sin él, una parrafada se
/// convertiría en una línea que no cabe en pantalla.
const PALABRAS_POR_LINEA: usize = 12;

/// Junta una lista de palabras sueltas en líneas.
///
/// Acepta tanto entradas de una palabra —lo que escribe el motor con `--max-len 1`— como
/// entradas que ya traen varias en `words`, que es lo que devuelve un proveedor remoto. En el
/// segundo caso devuelve lo mismo que recibió: ya está agrupado por quien mejor lo sabe.
#[must_use]
pub fn en_lineas(entradas: Vec<CaptionEntry>) -> Vec<CaptionEntry> {
    // Si ya vienen con sus palabras dentro, no hay nada que agrupar.
    if entradas.iter().any(|entrada| entrada.has_words()) {
        return entradas;
    }

    let mut lineas: Vec<CaptionEntry> = Vec::new();
    let mut actual: Vec<CaptionWord> = Vec::new();

    for entrada in entradas {
        let texto = entrada.text.trim();
        if texto.is_empty() {
            continue;
        }
        let palabra = CaptionWord::new(entrada.start, entrada.end, texto);

        if let Some(ultima) = actual.last() {
            let hueco = palabra.start.saturating_sub(ultima.end);
            let termina_frase = ultima.text.ends_with(['.', '?', '!', '…'])
                || ultima.text.ends_with("»")
                || ultima.text.ends_with('"');
            if hueco >= HUECO_PARA_CORTAR || termina_frase || actual.len() >= PALABRAS_POR_LINEA {
                lineas.push(cerrar(&actual));
                actual.clear();
            }
        }
        actual.push(palabra);
    }

    if !actual.is_empty() {
        lineas.push(cerrar(&actual));
    }
    lineas
}

/// Cierra una línea con las palabras que acumuló.
fn cerrar(palabras: &[CaptionWord]) -> CaptionEntry {
    // Los tiempos salen de la primera y la última palabra, que es de donde salen de verdad.
    let primera = palabras.first().map_or(Duration::ZERO, |p| p.start);
    let ultima = palabras.last().map_or(Duration::ZERO, |p| p.end);
    let texto = palabras
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        // Se unen con un espacio y se recortan los que las palabras ya trajeran: el motor a
        // veces los incluye, y sin esto saldrían dobles.
        .join(" ")
        .trim()
        .to_string();
    CaptionEntry::new(primera, ultima, texto).con_palabras(palabras.to_vec())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn palabra(inicio: u64, fin: u64, texto: &str) -> CaptionEntry {
        CaptionEntry::new(
            Duration::from_millis(inicio),
            Duration::from_millis(fin),
            texto,
        )
    }

    #[test]
    fn un_hueco_largo_corta_la_linea() {
        let lineas = en_lineas(vec![
            palabra(0, 400, "hola"),
            palabra(500, 900, "qué"),
            // Dos segundos de silencio: aquí se corta.
            palabra(3000, 3400, "tal"),
        ]);
        assert_eq!(lineas.len(), 2);
        assert_eq!(lineas[0].text, "hola qué");
        assert_eq!(lineas[1].text, "tal");
    }

    #[test]
    fn el_punto_final_tambien_corta() {
        // Aunque no haya silencio: el motor no siempre deja hueco, y la frase ya terminó.
        let lineas = en_lineas(vec![palabra(0, 400, "hola."), palabra(450, 900, "qué")]);
        assert_eq!(lineas.len(), 2);
        assert_eq!(lineas[0].text, "hola.");
    }

    #[test]
    fn los_tiempos_de_la_linea_salen_de_sus_palabras() {
        let lineas = en_lineas(vec![palabra(100, 400, "hola"), palabra(450, 900, "qué")]);
        assert_eq!(lineas[0].start, Duration::from_millis(100));
        assert_eq!(lineas[0].end, Duration::from_millis(900));
    }

    #[test]
    fn la_linea_se_queda_con_sus_palabras_dentro() {
        // Es el punto del cambio: las marcas no se pierden al agrupar.
        let lineas = en_lineas(vec![palabra(0, 400, "hola"), palabra(450, 900, "qué")]);
        assert!(lineas[0].has_words());
        assert_eq!(lineas[0].words.len(), 2);
        assert_eq!(lineas[0].words[1].text, "qué");
    }

    #[test]
    fn una_parrafada_sin_pausas_no_se_vuelve_una_linea_infinita() {
        let muchas: Vec<CaptionEntry> = (0..30)
            .map(|i| palabra(i * 200, i * 200 + 150, "palabra"))
            .collect();
        let lineas = en_lineas(muchas);
        assert!(lineas.len() > 1, "treinta palabras no caben en una línea");
        for linea in &lineas {
            assert!(linea.words.len() <= PALABRAS_POR_LINEA);
        }
    }

    #[test]
    fn lo_que_ya_viene_agrupado_no_se_toca() {
        // Un proveedor remoto manda segmentos con sus palabras: reagruparlos sería destruir
        // la decisión de quien mejor la sabe.
        let ya = CaptionEntry::new(Duration::ZERO, Duration::from_secs(2), "hola qué tal")
            .con_palabras(vec![
                CaptionWord::new(Duration::ZERO, Duration::from_millis(400), "hola"),
                CaptionWord::new(
                    Duration::from_millis(500),
                    Duration::from_millis(900),
                    "qué",
                ),
                CaptionWord::new(
                    Duration::from_millis(1000),
                    Duration::from_millis(1400),
                    "tal",
                ),
            ]);
        let lineas = en_lineas(vec![ya.clone()]);
        assert_eq!(lineas, vec![ya]);
    }

    #[test]
    fn una_lista_vacia_no_da_nada() {
        assert!(en_lineas(Vec::new()).is_empty());
    }
}
