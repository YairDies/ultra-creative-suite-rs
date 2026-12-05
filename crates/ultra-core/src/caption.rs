//! Modelo de una línea de subtítulo.
//!
//! Equivale a `Models/CaptionEntry.cs` de la obra original. Una línea es la
//! misma venga de una transcripción automática o de haberse escrito y medido a
//! mano: el resto de la aplicación no necesita saber de dónde salió.

use std::time::Duration;

/// Una palabra con su intervalo, dentro de una línea.
///
/// Se llama palabra y no token porque es lo que es: el proveedor las devuelve separadas por
/// espacios, y de ahí sale el corte que un editor necesita.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptionWord {
    /// Cuándo empieza a decirse.
    pub start: Duration,
    /// Cuándo termina de decirse.
    pub end: Duration,
    /// El texto de la palabra, sin espacios.
    pub text: String,
}

impl CaptionWord {
    /// Crea una palabra con su intervalo.
    #[must_use]
    pub fn new(start: Duration, end: Duration, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
        }
    }
}

/// Una línea de subtítulo con su intervalo de tiempo.
///
/// # Las marcas por palabra son opcionales, y se nota
///
/// `words` está vacío cuando la fuente no las da: el motor local, que produce un `.srt`, no
/// las tiene, y un proveedor remoto que no las devuelva, tampoco. Todo lo que las use tiene que
/// funcionar sin ellas —con el tiempo que pidió el usuario— y **decir** que no las hay, en vez
/// de mover el corte a un sitio que nadie pidió.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptionEntry {
    /// Instante de inicio.
    pub start: Duration,
    /// Instante de fin.
    pub end: Duration,
    /// Texto de la línea, sin espacios sobrantes en los extremos.
    pub text: String,
    /// Las palabras de la línea con sus tiempos, si la fuente las dio.
    pub words: Vec<CaptionWord>,
}

impl CaptionEntry {
    /// Crea una línea, sin marcas por palabra.
    ///
    /// Se añaden después, con `con_palabras`, solo si la fuente las dio: el que no las tiene no
    /// debe inventarlas, y una línea sin palabras es el caso normal del motor local.
    pub fn new(start: Duration, end: Duration, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
            words: Vec::new(),
        }
    }

    /// La misma línea, con sus palabras.
    #[must_use]
    pub fn con_palabras(mut self, words: Vec<CaptionWord>) -> Self {
        self.words = words;
        self
    }

    /// Si esta línea trae marcas por palabra.
    #[must_use]
    pub fn has_words(&self) -> bool {
        !self.words.is_empty()
    }

    /// La palabra más cercana a un instante, o `None` si la línea no trae ninguna.
    ///
    /// Busca la que **contiene** el instante; si el instante cae en el hueco entre dos, la de
    /// distancia mínima. De ahí sale el principio de la palabra, que es donde un corte cae
    /// bien: en el silencio entre palabras, nunca a mitad de una sílaba.
    ///
    /// Una línea tiene entre cinco y quince palabras, así que el recorrido lineal es más barato
    /// que preparar una búsqueda binaria.
    #[must_use]
    pub fn palabra_mas_cercana(&self, en: Duration) -> Option<&CaptionWord> {
        let dentro = self
            .words
            .iter()
            .find(|palabra| palabra.start <= en && en <= palabra.end);
        dentro.or_else(|| {
            self.words
                .iter()
                .min_by_key(|palabra| palabra.start.abs_diff(en).min(palabra.end.abs_diff(en)))
        })
    }

    /// Representación del inicio para la lista y el panel de detalle.
    ///
    /// Es `HH:MM:SS` —sin centésimas—, que es lo que se pidió para la lista: un subtítulo se
    /// revisa a ojo de segundo, y los dos dígitos de las centésimas ensucian la fila sin decir
    /// nada que se use. El original enseñaba `mm:ss.ff`; el cambio es deliberado y está en
    /// `docs/ultra-captions-ui.md`.
    pub fn start_display(&self) -> String {
        format_hhmmss(self.start)
    }

    /// Representación del fin para la lista y el panel de detalle.
    pub fn end_display(&self) -> String {
        format_hhmmss(self.end)
    }

    /// Duración de la línea, o cero si el fin es anterior al inicio.
    pub fn duration(&self) -> Duration {
        self.end.saturating_sub(self.start)
    }
}

/// Formatea una duración como `HH:MM:SS`, con las horas sin recortar.
///
/// Es el formato de la lista de líneas y del panel de detalle. Un subtítulo de dos horas
/// enseña `01:59:59` y no da la vuelta, que es lo que hacía el formato de minutos del
/// original y lo que haría confundir el minuto 1 con el 61.
pub fn format_hhmmss(t: Duration) -> String {
    let total = t.as_secs();
    let hours = total / 3_600;
    let minutes = (total / 60) % 60;
    let seconds = total % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

/// Formatea una duración como `mm:ss.ff`, igual que el original.
///
/// El original usa `TimeSpan.ToString(@"mm\:ss\.ff")`, donde `mm` es el minuto
/// dentro de la hora (da la vuelta a los 60) y `ff` son centésimas truncadas.
/// Se replica tal cual para que los tiempos mostrados coincidan.
pub fn format_mmss_ff(t: Duration) -> String {
    let total_ms = u64::try_from(t.as_millis()).unwrap_or(u64::MAX);
    let minutes = (total_ms / 60_000) % 60;
    let seconds = (total_ms / 1_000) % 60;
    let hundredths = (total_ms % 1_000) / 10;
    format!("{minutes:02}:{seconds:02}.{hundredths:02}")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ms(valor: u64) -> Duration {
        Duration::from_millis(valor)
    }

    fn con_palabras() -> CaptionEntry {
        CaptionEntry::new(ms(0), ms(2000), "hola qué tal").con_palabras(vec![
            CaptionWord::new(ms(0), ms(400), "hola"),
            CaptionWord::new(ms(500), ms(900), "qué"),
            CaptionWord::new(ms(1000), ms(1800), "tal"),
        ])
    }

    #[test]
    fn una_linea_sin_palabras_lo_dice() {
        // Es el caso del motor local, y de cualquier proveedor que no las dé: no se inventan.
        let linea = CaptionEntry::new(ms(0), ms(1000), "hola");
        assert!(!linea.has_words());
        assert!(linea.palabra_mas_cercana(ms(500)).is_none());
    }

    #[test]
    fn el_corte_cae_dentro_de_la_palabra_que_se_esta_diciendo() {
        let linea = con_palabras();
        // 600 ms cae dentro de «qué», que va de 500 a 900.
        let palabra = linea.palabra_mas_cercana(ms(600)).expect("hay palabras");
        assert_eq!(palabra.text, "qué");
        assert_eq!(palabra.start, ms(500));
    }

    #[test]
    fn un_instante_en_el_hueco_va_a_la_palabra_mas_cercana() {
        let linea = con_palabras();
        // 450 ms está entre «hola» (acaba en 400) y «qué» (empieza en 500): empata, y cualquiera
        // de las dos es defendible, pero tiene que ser una de las dos y no ninguna.
        let palabra = linea.palabra_mas_cercana(ms(450)).expect("hay palabras");
        assert!(
            palabra.text == "hola" || palabra.text == "qué",
            "fue {}",
            palabra.text
        );
    }

    #[test]
    fn antes_de_la_primera_palabra_se_elige_la_primera() {
        let linea = con_palabras();
        let palabra = linea.palabra_mas_cercana(ms(0)).expect("hay palabras");
        assert_eq!(palabra.text, "hola");
    }

    #[test]
    fn despues_de_la_ultima_se_elige_la_ultima() {
        let linea = con_palabras();
        let palabra = linea.palabra_mas_cercana(ms(5000)).expect("hay palabras");
        assert_eq!(palabra.text, "tal");
    }

    #[test]
    fn una_linea_sin_palabras_sigue_siendo_igual_a_otra_igual() {
        // El campo nuevo no puede cambiar la igualdad de lo que ya existía.
        let a = CaptionEntry::new(ms(0), ms(1000), "hola");
        let b = CaptionEntry::new(ms(0), ms(1000), "hola");
        assert_eq!(a, b);
    }
}
