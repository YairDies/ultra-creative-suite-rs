//! Lectura y escritura del formato SubRip (`.srt`).
//!
//! Replica el comportamiento de `Services/SrtService.cs` de la obra original:
//! el mismo fichero de entrada debe producir la misma lista de líneas y, al
//! exportar, exactamente el mismo texto.
//!
//! Dos detalles del original que aquí se conservan a propósito:
//!
//! * las líneas de texto consecutivas se unen con un espacio, de modo que una
//!   entrada ocupa una sola línea lógica;
//! * la línea del índice numérico se descarta solo mientras el texto de la
//!   entrada todavía está vacío, que es como lo hace el original al comprobar
//!   `textBuffer.Length == 0`.
//!
//! Y una diferencia deliberada, documentada en el README: el original usa una
//! expresión regular sin anclar, así que en un fichero mal formado puede
//! encontrar un sello de tiempo en mitad de una línea. Aquí se exige que cada
//! lado de la flecha sea un sello de tiempo completo. En ficheros bien formados
//! el resultado es el mismo.

use crate::CaptionEntry;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

/// Final de línea que se escribe siempre.
///
/// El original usa `AppendLine`, que en Windows produce `CRLF`, y el formato
/// SubRip espera `CRLF`. Fijarlo hace que la salida sea idéntica byte a byte en
/// Windows y en Linux.
const EOL: &str = "\r\n";

/// Analiza el contenido de un fichero `.srt`.
pub fn parse(input: &str) -> Vec<CaptionEntry> {
    // `File.ReadAllLines` de .NET descarta el BOM; aquí igual.
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);

    let mut result = Vec::new();
    let mut current: Option<CaptionEntry> = None;
    let mut buffer = String::new();

    for raw in input.lines() {
        let line = raw.trim_end();

        if let Some((start, end)) = parse_timing_line(line) {
            flush(&mut current, &mut buffer, &mut result);
            current = Some(CaptionEntry {
                start,
                end,
                text: String::new(),
                // Un .srt no lleva marcas por palabra: son las que el formato no tiene.
                words: Vec::new(),
            });
            continue;
        }

        // Antes de la primera línea de tiempo no hay nada que leer.
        let Some(_) = current else { continue };

        if line.is_empty() {
            flush(&mut current, &mut buffer, &mut result);
            continue;
        }

        // Índice numérico de la entrada, solo si aún no ha empezado el texto.
        if buffer.is_empty() && line.trim().parse::<i64>().is_ok() {
            continue;
        }

        if !buffer.is_empty() {
            buffer.push(' ');
        }
        buffer.push_str(line);
    }

    flush(&mut current, &mut buffer, &mut result);
    result
}

/// Guarda la entrada en curso, si la hay, y vacía el acumulador de texto.
fn flush(current: &mut Option<CaptionEntry>, buffer: &mut String, out: &mut Vec<CaptionEntry>) {
    if let Some(mut entry) = current.take() {
        entry.text = buffer.trim().to_string();
        out.push(entry);
    }
    buffer.clear();
}

/// Extrae el intervalo de una línea de tiempos, si lo es.
fn parse_timing_line(line: &str) -> Option<(Duration, Duration)> {
    let (left, right) = line.split_once("-->")?;
    Some((
        parse_timestamp(left.trim())?,
        parse_timestamp(right.trim())?,
    ))
}

/// Analiza un sello de tiempo `HH:MM:SS,mmm`.
///
/// Los minutos y los segundos exigen dos dígitos y los milisegundos tres, como
/// el original. Las horas admiten dos o más, que es una tolerancia inofensiva.
fn parse_timestamp(s: &str) -> Option<Duration> {
    let (hms, ms) = s.split_once(',')?;
    let mut parts = hms.split(':');

    let hours: u64 = parts.next()?.parse().ok()?;
    let minutes: u64 = parts.next()?.parse().ok()?;
    let seconds: u64 = parts.next()?.parse().ok()?;

    // Un cuarto componente significa que no es un `HH:MM:SS`.
    if parts.next().is_some() {
        return None;
    }
    if hours < 10 && hms.split(':').next().is_some_and(|h| h.len() != 2) {
        return None;
    }
    if ms.len() != 3 || minutes > 59 || seconds > 59 {
        return None;
    }

    let millis: u64 = ms.parse().ok()?;
    Some(Duration::from_millis(
        hours * 3_600_000 + minutes * 60_000 + seconds * 1_000 + millis,
    ))
}

/// Formatea una duración como sello de tiempo SubRip `HH:MM:SS,mmm`.
pub fn format_timestamp(t: Duration) -> String {
    let total_ms = u64::try_from(t.as_millis()).unwrap_or(u64::MAX);
    let hours = total_ms / 3_600_000;
    let minutes = (total_ms / 60_000) % 60;
    let seconds = (total_ms / 1_000) % 60;
    let millis = total_ms % 1_000;
    format!("{hours:02}:{minutes:02}:{seconds:02},{millis:03}")
}

/// Compone el contenido de un fichero `.srt`.
pub fn write(captions: &[CaptionEntry]) -> String {
    let mut out = String::new();
    for (index, caption) in captions.iter().enumerate() {
        let _ = write!(
            out,
            "{}{EOL}{} --> {}{EOL}{}{EOL}{EOL}",
            index + 1,
            format_timestamp(caption.start),
            format_timestamp(caption.end),
            caption.text
        );
    }
    out
}

/// Lee un fichero `.srt`.
pub fn import(path: impl AsRef<Path>) -> io::Result<Vec<CaptionEntry>> {
    Ok(parse(&fs::read_to_string(path)?))
}

/// Escribe un fichero `.srt` en UTF-8 sin BOM, como el original.
pub fn export(path: impl AsRef<Path>, captions: &[CaptionEntry]) -> io::Result<()> {
    fs::write(path, write(captions))
}
