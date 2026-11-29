//! Leer la respuesta de un proveedor de transcripción.
//!
//! # Por qué vive aquí y no en el adaptador
//!
//! La respuesta trae las líneas **y las palabras**, y las dos cosas son `CaptionEntry` y
//! `CaptionWord`. Si el analizador viviera en el cliente de cada interfaz, habría dos copias
//! que se separarían: la de Windows aprendería a leer un campo nuevo y la de Linux no. Aquí hay
//! una, y todos la usan.
//!
//! # Lo que se acepta
//!
//! El dialecto de OpenAI con `response_format=verbose_json`: `segments` con `start` y
//! `end`, y opcionalmente `words` con tiempos **absolutos** al audio. Si no hay segmentos
//! pero sí texto, se devuelve una línea sin tiempos: es peor que con ellos, y mucho mejor que
//! perder la transcripción.
use std::time::Duration;

use serde::Deserialize;

use ultra_core::{CaptionEntry, CaptionWord};

#[derive(Debug, Deserialize)]
struct Respuesta {
    text: Option<String>,
    segments: Option<Vec<Segmento>>,
    #[serde(default)]
    words: Vec<Palabra>,
    /// La forma del motor local, si viniera en la raíz.
    ///
    /// Se acepta aquí y no en el daemon a propósito: el daemon entrega lo que el proveedor dio,
    /// y traducir formas distintas es trabajo de quien las va a usar.
    #[serde(default)]
    transcription: Vec<SegmentoLocal>,
    /// La forma **real** de `whisper.cpp`, que anida la transcripción en `result`.
    ///
    /// Comprobado leyendo su `cli.cpp`: escribe `systeminfo`, `model`, `params` y luego
    /// `result` con `language` y `transcription`. Buscar `transcription` en la raíz
    /// habría fallado con el motor de verdad.
    #[serde(default)]
    result: Option<ResultadoLocal>,
}

/// El objeto `result` del JSON del motor local.
#[derive(Debug, Deserialize)]
struct ResultadoLocal {
    #[serde(default)]
    transcription: Vec<SegmentoLocal>,
}

/// Un segmento del JSON de `whisper.cpp`.
#[derive(Debug, Deserialize)]
struct SegmentoLocal {
    offsets: Desplazamientos,
    text: String,
}

/// Los tiempos de un segmento del motor local, en milisegundos.
#[derive(Debug, Deserialize)]
struct Desplazamientos {
    from: u64,
    to: u64,
}

#[derive(Debug, Deserialize)]
struct Segmento {
    start: f64,
    end: f64,
    text: String,
}

#[derive(Debug, Deserialize)]
struct Palabra {
    word: String,
    start: f64,
    end: f64,
}

/// Convierte la respuesta de un proveedor en líneas de subtítulo.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el cuerpo no es JSON válido o no trae ni segmentos ni
/// texto, que son las dos formas de no tener nada que enseñar.
pub fn a_entradas(cuerpo: &str) -> Result<Vec<CaptionEntry>, String> {
    let parseada: Respuesta =
        serde_json::from_str(cuerpo).map_err(|error| format!("respuesta ilegible: {error}"))?;

    // La forma del motor local, que no trae `segments`: se convierte a las líneas que sí
    // entiende el resto, sin agrupar nada más.
    // Las dos formas del motor local: la anidada en `result`, que es la que escribe de verdad,
    // y la plana, que se acepta por si alguna versión la usó.
    let local = if parseada.transcription.is_empty() {
        parseada
            .result
            .map_or_else(Vec::new, |resultado| resultado.transcription)
    } else {
        parseada.transcription
    };
    if !local.is_empty() {
        let lineas: Vec<CaptionEntry> = local
            .into_iter()
            .map(|segmento| {
                CaptionEntry::new(
                    Duration::from_millis(segmento.offsets.from),
                    Duration::from_millis(segmento.offsets.to),
                    segmento.text.trim(),
                )
            })
            // Con `--max-len 1` cada segmento es una palabra, así que se agrupan igual que las
            // de un proveedor que devuelve solo `words`.
            .collect();
        return Ok(crate::respuesta::en_lineas(lineas));
    }

    if let Some(segmentos) = parseada.segments.filter(|lista| !lista.is_empty()) {
        // Las palabras vienen con tiempos absolutos y ordenadas, así que se reparten en un
        // solo recorrido: no hace falta comparar cada palabra con cada segmento.
        let mut palabras = parseada.words.into_iter().peekable();
        return Ok(segmentos
            .into_iter()
            .map(|segmento| {
                let desde = segundos(segmento.start);
                let hasta = segundos(segmento.end);
                let mut suyas = Vec::new();
                while let Some(palabra) = palabras.peek() {
                    let principio = segundos(palabra.start);
                    if principio < desde {
                        // Una palabra anterior a esta línea ya se quedó sin sitio: se
                        // descarta en vez de acumularse en la primera.
                        let _ = palabras.next();
                        continue;
                    }
                    if principio > hasta {
                        break;
                    }
                    if let Some(palabra) = palabras.next() {
                        let texto = palabra.word.trim();
                        if !texto.is_empty() {
                            suyas.push(CaptionWord::new(
                                segundos(palabra.start),
                                segundos(palabra.end),
                                texto,
                            ));
                        }
                    }
                }
                // La palabra va a la línea donde **empieza** a decirse, que es lo que ve quien
                // lee: una que cruza el corte se queda con la de antes.
                CaptionEntry::new(desde, hasta, segmento.text.trim()).con_palabras(suyas)
            })
            .collect());
    }

    // Sin segmentos pero **con palabras**: es lo que hace Groq, que devuelve `segments` vacío
    // y `words` lleno cuando se le piden granularidades por palabra. Las palabras *son* los
    // tiempos, así que se agrupan en líneas en vez de tirarlas y devolver un bloque de texto
    // sin referencias temporales. Sin esta rama, pedir marcas por palabra y recibirlas acababa
    // en una sola línea sin tiempos: el fallo que la verificación de extremo a extremo cazó.
    if !parseada.words.is_empty() {
        let palabras: Vec<CaptionEntry> = parseada
            .words
            .into_iter()
            .filter(|palabra| !palabra.word.trim().is_empty())
            .map(|palabra| {
                CaptionEntry::new(
                    segundos(palabra.start),
                    segundos(palabra.end),
                    palabra.word.trim(),
                )
            })
            .collect();
        let lineas = crate::respuesta::en_lineas(palabras);
        if !lineas.is_empty() {
            return Ok(lineas);
        }
    }

    match parseada.text.filter(|texto| !texto.trim().is_empty()) {
        // Sin tiempos, pero con texto: una línea sola. Es lo que hay, y callarlo sería peor.
        Some(texto) => Ok(vec![CaptionEntry::new(
            Duration::ZERO,
            Duration::ZERO,
            texto.trim(),
        )]),
        None => Err("la respuesta no traía ni segmentos ni texto".to_string()),
    }
}

/// Agrupa palabras sueltas en líneas, con la regla del núcleo.
///
/// Se envuelve para que el resto del módulo no tenga que saber de dónde viene la regla.
fn en_lineas(palabras: Vec<CaptionEntry>) -> Vec<CaptionEntry> {
    ultra_core::en_lineas(palabras)
}

/// Segundos decimales a duración, sin admitir valores imposibles.
fn segundos(valor: f64) -> Duration {
    if valor.is_finite() && valor > 0.0 {
        Duration::from_secs_f64(valor)
    } else {
        Duration::ZERO
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_palabras_se_reparten_entre_las_lineas() {
        // Dos líneas y tres palabras: la primera se queda dos, la segunda una.
        let cuerpo = r#"{
            "segments": [
                {"start": 0.0, "end": 2.0, "text": "hola qué"},
                {"start": 2.0, "end": 3.0, "text": "tal"}
            ],
            "words": [
                {"word": "hola", "start": 0.0, "end": 0.4},
                {"word": "qué", "start": 0.5, "end": 0.9},
                {"word": "tal", "start": 2.1, "end": 2.8}
            ]
        }"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        assert_eq!(lineas.len(), 2);
        assert_eq!(lineas[0].words.len(), 2);
        assert_eq!(lineas[1].words.len(), 1);
        assert_eq!(lineas[1].words[0].text, "tal");
    }

    #[test]
    fn sin_palabras_las_lineas_valen_igual() {
        // Es el caso de un proveedor que no las da: las líneas salen y has_words dice que no.
        let cuerpo = r#"{"segments": [{"start": 1.0, "end": 2.0, "text": "hola"}]}"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        assert_eq!(lineas.len(), 1);
        assert!(!lineas[0].has_words());
        assert_eq!(lineas[0].start, Duration::from_millis(1000));
    }

    #[test]
    fn sin_segmentos_pero_con_texto_no_se_pierde_nada() {
        let cuerpo = r#"{"text": "hola"}"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        assert_eq!(lineas.len(), 1);
        assert_eq!(lineas[0].text, "hola");
    }

    #[test]
    fn el_json_del_motor_local_se_entiende_y_se_agrupa() {
        // Es la forma de `whisper.cpp` con `--output_format json`: `transcription` con
        // `offsets` en milisegundos, y con `--max-len 1` un segmento por palabra.
        // La forma **real**, copiada de un `charla.json` que escribió el motor de verdad:
        // `transcription` en la **raíz**, y `result` solo con `language`. Se comprobó
        // ejecutándolo, después de haber supuesto mal que iba anidada.
        let cuerpo = r#"{"systeminfo":"AVX = 1","model":{"type":"base","vocab":51864},
            "params":{"model":"ggml-base.bin","language":"es","translate":false},
            "result":{"language":"es"},
            "transcription":[
                {"timestamps":{"from":"00:00:00,000","to":"00:00:00,050"},"offsets":{"from":0,"to":50},"text":""},
                {"timestamps":{"from":"00:00:00,050","to":"00:00:00,430"},"offsets":{"from":50,"to":430},"text":" Hola"},
                {"timestamps":{"from":"00:00:00,430","to":"00:00:01,210"},"offsets":{"from":430,"to":1210},"text":" que"},
                {"timestamps":{"from":"00:00:03,000","to":"00:00:03,400"},"offsets":{"from":3000,"to":3400},"text":" tal"}
            ]}"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        // El primer segmento viene vacío —el motor lo deja así a veces— y no debe producir una
        // línea en blanco ni romper nada.
        assert_eq!(lineas.len(), 2, "el hueco corta: {lineas:?}");
        assert_eq!(lineas[0].text, "Hola que");
        assert_eq!(lineas[0].start, Duration::from_millis(50));
        assert_eq!(lineas[0].end, Duration::from_millis(1210));
    }

    #[test]
    fn sin_segmentos_pero_con_palabras_se_agrupan_y_no_se_pierden() {
        // Es la forma exacta en que responde Groq cuando se le piden granularidades por
        // palabra: `segments` vacío y `words` lleno. Antes esto acababa en una sola línea sin
        // tiempos, con las 1527 palabras tiradas: lo cazó la verificación de extremo a extremo.
        let cuerpo = r#"{"text":"hola que tal","segments":null,"words":[
            {"word":"hola","start":0.0,"end":0.4},
            {"word":"que","start":0.5,"end":0.9},
            {"word":"tal","start":3.0,"end":3.4}
        ]}"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        assert_eq!(
            lineas.len(),
            2,
            "el hueco de dos segundos corta: {lineas:?}"
        );
        assert_eq!(lineas[0].text, "hola que");
        assert!(lineas[0].has_words(), "las palabras no se pueden tirar");
        assert_eq!(lineas[0].words.len(), 2);
        assert_eq!(lineas[1].words[0].text, "tal");
    }

    #[test]
    fn una_respuesta_vacia_lo_dice() {
        let error = a_entradas(r#"{}"#).expect_err("no hay nada");
        assert!(error.contains("ni segmentos ni texto"));
    }

    #[test]
    fn un_cuerpo_que_no_es_json_no_rompe() {
        let error = a_entradas("no soy json").expect_err("no se entiende");
        assert!(error.contains("ilegible"));
    }

    #[test]
    fn una_palabra_anterior_a_su_linea_se_descarta() {
        // No debe acumularse en la primera línea: eso adelantaría el corte sin motivo.
        let cuerpo = r#"{
            "segments": [{"start": 1.0, "end": 2.0, "text": "hola"}],
            "words": [
                {"word": "antes", "start": 0.1, "end": 0.5},
                {"word": "hola", "start": 1.1, "end": 1.8}
            ]
        }"#;
        let lineas = a_entradas(cuerpo).expect("se entiende");
        assert_eq!(lineas[0].words.len(), 1);
        assert_eq!(lineas[0].words[0].text, "hola");
    }
}
