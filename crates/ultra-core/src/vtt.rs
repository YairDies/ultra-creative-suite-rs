//! Lectura y escritura del formato WebVTT (`.vtt`).
//!
//! # Lo que comparte con SubRip, y lo que no
//!
//! Cuenta lo mismo —una línea con un principio, un final y un texto— y cambia en tres cosas:
//! el fichero empieza por `WEBVTT`, los milisegundos se separan con punto en vez de con coma, y
//! un bloque puede llevar un identificador antes del tiempo, bloques `NOTE` de comentario y
//! bloques `STYLE`/`REGION` de presentación.
//!
//! # Los tres detalles que se hacen mal al convertir desde SubRip
//!
//! * La cabecera `WEBVTT` no es opcional, y sin ella el navegador no carga el fichero.
//! * Una línea de texto **no puede** estar vacía ni contener `-->`: las dos cosas rompen la
//!   lectura del bloque siguiente. Aquí una línea vacía se escribe, porque es lo que hay en el
//!   documento, pero se le añade un espacio para que el bloque no acabe en blanco.
//! * La separación entre bloques es una línea en blanco, y no dos: con dos, el segundo bloque
//!   empieza con una línea vacía que el analizador lee como parte del texto.

use std::fmt::Write as _;
use std::time::Duration;

use crate::CaptionEntry;

/// La cabecera obligatoria del formato.
const CABECERA: &str = "WEBVTT";

/// Analiza el contenido de un fichero `.vtt`.
pub fn parse(entrada: &str) -> Vec<CaptionEntry> {
    // La marca de orden de bytes es opcional en el formato y se descarta si está.
    let entrada = entrada.strip_prefix('\u{feff}').unwrap_or(entrada);

    let mut result = Vec::new();
    let mut actual: Option<CaptionEntry> = None;
    let mut buffer = String::new();
    // Un bloque `NOTE`, `STYLE` o `REGION` dura hasta la línea en blanco que lo cierra, y su
    // contenido no es texto de subtítulo aunque se parezca.
    let mut en_bloque_de_apoyo = false;

    for cruda in entrada.lines() {
        let linea = cruda.trim_end();

        if linea.is_empty() {
            if actual.is_some() {
                cerrar(&mut actual, &mut buffer, &mut result);
            }
            en_bloque_de_apoyo = false;
            continue;
        }

        if linea == CABECERA || linea.starts_with("WEBVTT ") || linea.starts_with("WEBVTT\t") {
            continue;
        }

        if en_bloque_de_apoyo {
            continue;
        }

        // Los bloques de apoyo empiezan con su palabra y no llevan tiempo detrás.
        let primera_palabra = linea.split_whitespace().next().unwrap_or_default();
        if matches!(primera_palabra, "NOTE" | "STYLE" | "REGION") && !linea.contains("-->") {
            en_bloque_de_apoyo = true;
            continue;
        }

        if let Some((inicio, fin)) = linea_de_tiempos(linea) {
            cerrar(&mut actual, &mut buffer, &mut result);
            actual = Some(CaptionEntry {
                start: inicio,
                end: fin,
                text: String::new(),
                // Un `.vtt` no lleva marcas por palabra.
                words: Vec::new(),
            });
            continue;
        }

        // Antes del primer tiempo, lo que hay es el identificador del bloque: se descarta, que
        // es lo que hace un reproductor con él.
        let Some(_) = actual else { continue };

        if !buffer.is_empty() {
            buffer.push(' ');
        }
        buffer.push_str(linea);
    }

    cerrar(&mut actual, &mut buffer, &mut result);
    result
}

/// Guarda la entrada en curso, si la hay, y vacía el acumulador de texto.
fn cerrar(actual: &mut Option<CaptionEntry>, buffer: &mut String, salida: &mut Vec<CaptionEntry>) {
    if let Some(mut entrada) = actual.take() {
        entrada.text = buffer.trim().to_string();
        salida.push(entrada);
    }
    buffer.clear();
}

/// Extrae el intervalo de una línea de tiempos, si lo es.
///
/// El formato permite omitir las horas —`00:01.000`—, y un fichero hecho a mano lo hace a
/// menudo, así que se acepta. Los ajustes de posición que van detrás de la flecha derecha
/// (`align:start position:10%`) se descartan aquí: no cambian cuándo se dice la línea.
fn linea_de_tiempos(linea: &str) -> Option<(Duration, Duration)> {
    let (izquierda, derecha) = linea.split_once("-->")?;
    let fin = derecha.split_whitespace().next()?;
    Some((
        analizar_sello(izquierda.trim())?,
        analizar_sello(fin.trim())?,
    ))
}

/// Analiza un sello `HH:MM:SS.mmm` o `MM:SS.mmm`.
///
/// El separador puede ser punto o coma: la coma es un `.srt` mal renombrado, y aceptarla cuesta
/// una línea y ahorra un fichero que no se abre. Lo que **no** se acepta es un sello al que le
/// falten los milisegundos, porque entonces no se sabe si es un tiempo o una hora suelta.
fn analizar_sello(texto: &str) -> Option<Duration> {
    let (hms, fraccion) = texto.split_once(['.', ','])?;
    let partes: Vec<&str> = hms.split(':').collect();

    let (horas, minutos, segundos) = match partes.as_slice() {
        [h, m, s] => (
            h.parse::<u64>().ok()?,
            m.parse::<u64>().ok()?,
            s.parse::<u64>().ok()?,
        ),
        [m, s] => (0, m.parse::<u64>().ok()?, s.parse::<u64>().ok()?),
        _ => return None,
    };

    if minutos > 59 || segundos > 59 || fraccion.is_empty() {
        return None;
    }

    // Los milisegundos se leen como fracción decimal: `.5` es medio segundo, `.050` cincuenta
    // milésimas. Rellenar a la derecha y recortar a tres es lo que hace el formato.
    let mut milesimas = fraccion.to_string();
    if milesimas.len() > 3 {
        milesimas.truncate(3);
    }
    while milesimas.len() < 3 {
        milesimas.push('0');
    }
    let milesimas: u64 = milesimas.parse().ok()?;

    Some(Duration::from_millis(
        horas * 3_600_000 + minutos * 60_000 + segundos * 1_000 + milesimas,
    ))
}

/// Formatea una duración como sello WebVTT `HH:MM:SS.mmm`.
///
/// Las horas se escriben siempre, aunque sean cero: las dos formas son válidas, y una sola forma
/// en la salida hace que dos ejecuciones den el mismo fichero byte a byte.
pub fn format_timestamp(t: Duration) -> String {
    let total = u64::try_from(t.as_millis()).unwrap_or(u64::MAX);
    let horas = total / 3_600_000;
    let minutos = (total / 60_000) % 60;
    let segundos = (total / 1_000) % 60;
    let milesimas = total % 1_000;
    format!("{horas:02}:{minutos:02}:{segundos:02}.{milesimas:03}")
}

/// Compone el contenido de un fichero `.vtt`.
pub fn write(captions: &[CaptionEntry]) -> String {
    let mut salida = String::from(CABECERA);
    salida.push_str("\n\n");

    for caption in captions {
        let texto = texto_de_la_linea(&caption.text);
        let _ = writeln!(
            salida,
            "{} --> {}\n{texto}\n",
            format_timestamp(caption.start),
            format_timestamp(caption.end)
        );
    }

    salida
}

/// Prepara el texto de una línea para que no rompa el bloque.
///
/// Dos cosas: una línea vacía se escribe como un espacio, porque un bloque acabado en blanco se
/// lee como bloque cerrado; y `-->` se sustituye por una flecha de verdad, porque dentro del
/// bloque la secuencia se confunde con un tiempo. Las dos son pérdidas de información que el
/// formato impone, y es mejor una flecha distinta que un fichero que no carga.
fn texto_de_la_linea(texto: &str) -> String {
    let texto = texto.trim();
    if texto.is_empty() {
        return " ".to_string();
    }
    texto.replace("-->", "→")
}
