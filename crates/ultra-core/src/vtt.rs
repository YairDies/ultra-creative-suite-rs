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
//!
//! # Las marcas por palabra son sellos dentro del texto
//!
//! El formato las pone así: `<00:00:01.000>Hola <00:00:01.500>mundo`. El sello va **delante** de
//! la palabra que abre y no se enseña —es una etiqueta, no texto—, así que al leerlo sale el mismo
//! texto y las mismas palabras. El espacio de separación se queda donde lo pone la convención del
//! modelo, al final de la palabra anterior, y solo se escribe uno cuando no está ya.

use std::fmt::Write as _;
use std::time::Duration;

use crate::subtitulos::{juntar_palabras, separador_necesario};
use crate::{CaptionEntry, CaptionWord};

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
///
/// Es donde se separan los sellos de palabra del texto: el `text` de la línea queda sin ellos
/// —son sintaxis, no contenido— y las palabras salen con sus intervalos.
fn cerrar(actual: &mut Option<CaptionEntry>, buffer: &mut String, salida: &mut Vec<CaptionEntry>) {
    if let Some(mut entrada) = actual.take() {
        let texto = buffer.trim().to_string();
        let (limpio, palabras) = separar_sellos(&texto, entrada.start, entrada.end);
        entrada.text = limpio;
        entrada.words = palabras;
        salida.push(entrada);
    }
    buffer.clear();
}

/// Separa los sellos de palabra del texto de un bloque.
///
/// Devuelve el texto sin los sellos y las palabras con sus intervalos. Un bloque sin ningún sello
/// vuelve tal cual y sin palabras, que es el caso normal de un `.vtt` corriente.
///
/// Un sello **abre** la palabra que viene detrás y cierra la anterior: la primera empieza en su
/// sello, cada una acaba donde empieza la siguiente, y la última acaba donde acaba el bloque. El
/// texto que aparezca antes del primer sello se queda como una palabra que empieza con el bloque,
/// que es lo único que se puede decir de él: el fichero no le dio un instante propio.
///
/// Lo que **no** se toca son las demás etiquetas del formato —`<v Ana>`, `<i>`, `<c.clase>`—,
/// que no son instantes: se quedan en el texto, como se quedaban antes de entender los sellos.
fn separar_sellos(texto: &str, inicio: Duration, fin: Duration) -> (String, Vec<CaptionWord>) {
    let mut tramos: Vec<(Duration, String)> = Vec::new();
    let mut abierto: Option<(Duration, String)> = None;
    let mut hay_sello = false;
    let mut resto = texto;

    loop {
        let Some(apertura) = resto.find('<') else {
            anotar(&mut abierto, resto, inicio);
            break;
        };

        let (antes, desde) = resto.split_at(apertura);
        anotar(&mut abierto, antes, inicio);

        let Some(cierre) = desde.find('>') else {
            // Un `<` sin cerrar es texto, como cualquier otro carácter.
            anotar(&mut abierto, desde, inicio);
            break;
        };

        let contenido = desde[1..cierre].trim();
        if let Some(sello) = analizar_sello(contenido) {
            hay_sello = true;
            cerrar_tramo(&mut abierto, &mut tramos);
            abierto = Some((sello, String::new()));
        } else {
            anotar(&mut abierto, &desde[..=cierre], inicio);
        }

        resto = &desde[cierre + 1..];
    }

    cerrar_tramo(&mut abierto, &mut tramos);

    // Sin sellos no hay palabras: el texto vuelve entero y no se inventa ninguna.
    if !hay_sello {
        let unico = tramos.into_iter().next().map(|(_, texto)| texto);
        return (unico.unwrap_or_default(), Vec::new());
    }

    let palabras: Vec<CaptionWord> = tramos
        .iter()
        .enumerate()
        .map(|(indice, (principio, texto))| {
            let final_ = tramos.get(indice + 1).map_or(fin, |siguiente| siguiente.0);
            CaptionWord::new(*principio, final_, texto.clone())
        })
        .collect();

    // El texto de la línea se vuelve a juntar con la convención del modelo: así un fichero
    // escrito sin el espacio —`Hola<00:00:01.000>mundo`— se lee con él, y el texto de cada
    // palabra sigue volviendo igual por su lado.
    let limpio = juntar_palabras(palabras.iter().map(|palabra| palabra.text.as_str()))
        .trim()
        .to_string();

    (limpio, palabras)
}

/// Añade un trozo de texto a la palabra en curso, abriéndola si no lo está.
fn anotar(abierto: &mut Option<(Duration, String)>, trozo: &str, inicio: Duration) {
    if trozo.is_empty() {
        return;
    }

    match abierto {
        Some((_, texto)) => texto.push_str(trozo),
        None => *abierto = Some((inicio, trozo.to_string())),
    }
}

/// Cierra la palabra en curso, si la hay.
fn cerrar_tramo(abierto: &mut Option<(Duration, String)>, tramos: &mut Vec<(Duration, String)>) {
    if let Some(tramo) = abierto.take() {
        tramos.push(tramo);
    }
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
        let texto = texto_del_bloque(caption);
        let _ = writeln!(
            salida,
            "{} --> {}\n{texto}\n",
            format_timestamp(caption.start),
            format_timestamp(caption.end)
        );
    }

    salida
}

/// El texto del bloque: el de la línea o, si trae palabras, el de las palabras con su sello.
///
/// Cuando la línea trae palabras son **ellas** las que se escriben, porque son lo que el formato
/// guarda y lo que hace que la ida y vuelta devuelva las mismas palabras y el mismo texto. El
/// `text` de la línea, entonces, se reconstruye al leerlas.
fn texto_del_bloque(caption: &CaptionEntry) -> String {
    let texto = if caption.has_words() {
        texto_con_sellos(caption)
    } else {
        caption.text.trim().to_string()
    };

    // Dos reglas del formato, no del texto: un bloque vacío se lee como bloque cerrado y la
    // línea desaparecería, y `-->` dentro del bloque se confunde con una línea de tiempos.
    if texto.is_empty() {
        return " ".to_string();
    }
    texto.replace("-->", "→")
}

/// El texto con un sello por palabra: `<00:00:01.000>Hola <00:00:01.500>mundo`.
///
/// El sello va **delante** de la palabra que abre, y el espacio de separación se queda donde la
/// convención del modelo lo pone: al final de la palabra anterior, antes del sello siguiente. Si
/// ya está ahí no se añade otro, para que el texto de la palabra vuelva igual al leerlo.
fn texto_con_sellos(caption: &CaptionEntry) -> String {
    let mut salida = String::new();

    for palabra in &caption.words {
        if separador_necesario(&salida, &palabra.text) {
            salida.push(' ');
        }
        let _ = write!(
            salida,
            "<{}>{}",
            format_timestamp(palabra.start),
            palabra.text
        );
    }

    salida
}
