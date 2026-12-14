//! Lectura y escritura del formato SubStation Alpha (`.ass`).
//!
//! # Por qué se escribe un `.ass` y no solo se importa
//!
//! Es el único de los tres formatos que **puede llevar el karaoke**: un `{\k}` por trozo, con su
//! duración en centésimas. Como el programa ya sabe cuándo empieza y acaba cada palabra, el
//! `.ass` es la forma de guardar eso de manera que un reproductor lo enseñe.
//!
//! # El karaoke se escribe solo si la línea trae palabras
//!
//! Repartir el texto en trozos iguales cuando no hay marcas daría un karaoke que va a destiempo,
//! que es peor que no llevarlo: el reproductor resaltaría sílabas que nadie está diciendo. Sin
//! palabras, el texto va limpio y la línea se enseña entera durante todo su intervalo, que es lo
//! que hace cualquier `.ass` sin karaoke.
//!
//! # Al importar se lee el karaoke, y se descarta el formato
//!
//! El karaoke sí se lee: `{\k50}` son cincuenta centésimas —medio segundo— de la palabra que
//! viene **detrás**, no un instante absoluto, así que los principios se acumulan desde el del
//! `Dialogue` y la última palabra acaba donde acaba la línea.
//!
//! Lo que se descarta es la presentación: estilos, colores, posiciones, capas y efectos, y las
//! etiquetas de override que no son karaoke —`{\i1}`, `{\pos(10,20)}`—. Un `.ass` importado
//! pierde el formato, y no es un descuido: `CaptionEntry` tiene tiempos, texto y palabras, y
//! **ningún campo** donde guardar cómo se veía. Traerlo a medias sería peor que no traerlo, porque
//! parecería guardado.
//!
//! # El karaoke no puede guardar un hueco entre palabras
//!
//! Una duración encadena una palabra con la siguiente: no hay forma de decir «espera 100 ms y no
//! escribas nada». Una línea con un hueco —`Hola` de 0 a 400 y `mundo` de 500 a 1000— se escribe
//! con las duraciones 40 y 50, y al leerla `mundo` empieza en 400, no en 500. Es una limitación
//! del formato, y la alternativa —inventar un trozo vacío— metería una palabra que nadie dijo.

use std::fmt::Write as _;
use std::time::Duration;

use crate::subtitulos::{juntar_palabras, separador_necesario};
use crate::{CaptionEntry, CaptionWord};

/// El estilo que se define en todos los ficheros que se escriben aquí.
///
/// Se define un estilo en vez de dejar la línea apuntando a uno que no existe: un `.ass` sin la
/// sección de estilos lo abren igual los reproductores, pero algunos lo enseñan con la fuente por
/// defecto del sistema y el texto se sale de la pantalla.
const ESTILO_POR_DEFECTO: &str = "Default";

/// Analiza el contenido de un fichero `.ass` (o `.ssa`).
pub fn parse(entrada: &str) -> Vec<CaptionEntry> {
    let entrada = entrada.strip_prefix('\u{feff}').unwrap_or(entrada);

    let mut result = Vec::new();
    // Los campos de `[Events]` no están en un orden fijo: el fichero lo declara en su línea
    // `Format:`. Guardar ese orden es lo que hace que un `.ass` con otro orden se lea bien.
    let mut eventos = false;
    let mut campos: Vec<String> = Vec::new();

    for cruda in entrada.lines() {
        let linea = cruda.trim();

        if linea.is_empty() || linea.starts_with(';') {
            continue;
        }

        if linea.starts_with('[') && linea.ends_with(']') {
            // La sección comparada sin distinguir mayúsculas: los ficheros viejos escriben
            // `[Events]`, `[events]` y hasta `[EVENTS]`.
            eventos = linea.eq_ignore_ascii_case("[events]");
            continue;
        }

        let Some((clave, resto)) = linea.split_once(':') else {
            continue;
        };
        let clave = clave.trim();
        let resto = resto.trim();

        if !eventos {
            continue;
        }

        if clave.eq_ignore_ascii_case("Format") {
            campos = resto.split(',').map(|c| c.trim().to_lowercase()).collect();
            continue;
        }

        if !clave.eq_ignore_ascii_case("Dialogue") {
            continue;
        }

        if let Some(entrada) = de_dialogo(resto, &campos) {
            result.push(entrada);
        }
    }

    result
}

/// Convierte una línea `Dialogue:` en una entrada, si se entiende.
///
/// El último campo es el texto y puede llevar comas, así que se parten como mucho tantos campos
/// como declara el `Format:` menos uno: cortar por todas las comas se come el texto del
/// subtítulo, que es justo el error que hace que un `.ass` importado salga a medias.
fn de_dialogo(resto: &str, campos: &[String]) -> Option<CaptionEntry> {
    if campos.is_empty() {
        return None;
    }

    let partes = partir(resto, campos.len());
    if partes.len() != campos.len() {
        return None;
    }

    let buscar = |nombre: &str| {
        campos
            .iter()
            .position(|campo| campo == nombre)
            .and_then(|indice| partes.get(indice))
            .map(|valor| valor.trim())
    };

    let inicio = analizar_sello(buscar("start")?)?;
    let fin = analizar_sello(buscar("end")?)?;
    let (texto, words) = texto_y_palabras(buscar("text").unwrap_or_default(), inicio, fin);

    Some(CaptionEntry::new(inicio, fin, texto).con_palabras(words))
}

/// Parte una línea en `total` campos, dejando las comas sobrantes en el último.
fn partir(texto: &str, total: usize) -> Vec<&str> {
    let mut partes = Vec::with_capacity(total);
    let mut resto = texto;

    for _ in 1..total {
        let Some((parte, cola)) = resto.split_once(',') else {
            break;
        };
        partes.push(parte);
        resto = cola;
    }
    partes.push(resto);
    partes
}

/// El texto de la línea y, si el karaoke lo dice, las palabras con sus intervalos.
///
/// Sin ninguna etiqueta de karaoke no hay palabras: el texto es el de siempre, con las etiquetas de
/// presentación fuera y los espacios normalizados. Con karaoke, el texto se vuelve a juntar a partir
/// de las palabras, para que sea exactamente su concatenación.
fn texto_y_palabras(crudo: &str, inicio: Duration, fin: Duration) -> (String, Vec<CaptionWord>) {
    let (tramos, hay_karaoke) = tramos_de_karaoke(crudo, inicio);

    if !hay_karaoke {
        return (sin_etiquetas(crudo), Vec::new());
    }

    let palabras: Vec<CaptionWord> = tramos
        .iter()
        .enumerate()
        .map(|(indice, (principio, texto))| {
            // La última palabra acaba donde acaba la línea: el karaoke dice cuándo **empieza**
            // cada una, y lo que cierra la última es el fin del `Dialogue`.
            let fin_palabra = tramos.get(indice + 1).map_or(fin, |siguiente| siguiente.0);
            CaptionWord::new(*principio, fin_palabra, texto.clone())
        })
        .collect();

    let texto = juntar_palabras(palabras.iter().map(|palabra| palabra.text.as_str()));
    (texto.trim().to_string(), palabras)
}

/// Los trozos de texto del karaoke, con el instante en que empieza cada uno.
///
/// El `{\k}` da una **duración**, no un instante: `{\k50}` son cincuenta centésimas —medio
/// segundo— que empiezan donde terminó lo anterior. Por eso el reloj se acumula desde el principio
/// del `Dialogue`, que es de donde arranca el del formato. Se devuelve además si había karaoke: sin
/// ninguna etiqueta, los trozos no son palabras y no hay nada que devolver.
fn tramos_de_karaoke(crudo: &str, inicio: Duration) -> (Vec<(Duration, String)>, bool) {
    let mut tramos: Vec<(Duration, String)> = Vec::new();
    let mut abierto: Option<(Duration, String)> = None;
    let mut reloj = inicio;
    let mut hay_karaoke = false;
    let mut resto = crudo;

    loop {
        let Some(apertura) = resto.find('{') else {
            escribir(&mut abierto, resto, reloj);
            break;
        };

        let (antes, desde) = resto.split_at(apertura);
        escribir(&mut abierto, antes, reloj);

        let Some(cierre) = desde.find('}') else {
            // Una llave sin cerrar: el formato la lee como texto, y aquí igual.
            escribir(&mut abierto, desde, reloj);
            break;
        };

        if let Some(centesimas) = duracion_karaoke(&desde[1..cierre]) {
            hay_karaoke = true;
            // La etiqueta va delante de la palabra que mide, y el reloj **no** avanza al leerla:
            // avanza al usarla, que es lo que hace el reproductor.
            cerrar_tramo(&mut abierto, &mut tramos);
            abierto = Some((reloj, String::new()));
            reloj = reloj.saturating_add(Duration::from_millis(centesimas.saturating_mul(10)));
        }
        // Cualquier otra etiqueta se descarta, esté donde esté: el modelo no tiene dónde guardar
        // la presentación (ver la cabecera del módulo).

        resto = &desde[cierre + 1..];
    }

    cerrar_tramo(&mut abierto, &mut tramos);
    (tramos, hay_karaoke)
}

/// La duración, en centésimas, de la etiqueta de karaoke de un bloque de `{...}`.
///
/// Valen las cuatro formas que el formato define para el karaoke —`\k`, `\kf`, `\K` y `\ko`—,
/// que significan lo mismo: cuánto dura la palabra de detrás. `\kt` **no** se lee: es un instante
/// absoluto en milésimas, no una duración, y tratarlo como duración daría tiempos que no son los del
/// fichero.
fn duracion_karaoke(etiquetas: &str) -> Option<u64> {
    let mut resto = etiquetas;

    while let Some(barra) = resto.find('\\') {
        resto = &resto[barra + 1..];

        let fin_nombre = resto
            .find(|caracter: char| !caracter.is_ascii_alphabetic())
            .unwrap_or(resto.len());
        let (nombre, cola) = resto.split_at(fin_nombre);

        if matches!(nombre, "k" | "K" | "kf" | "ko")
            && let Some(centesimas) = leer_entero(cola)
        {
            return Some(centesimas);
        }

        resto = cola;
    }

    None
}

/// El primer número entero de un texto, si empieza por él.
///
/// Se admiten espacios delante porque el formato los admite en la etiqueta: `{\k 50}` es lo que
/// escribe más de una herramienta.
fn leer_entero(texto: &str) -> Option<u64> {
    let digitos: String = texto
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digitos.parse().ok()
}

/// Añade un trozo de texto a la palabra en curso, abriéndola si no lo está.
///
/// Los saltos de línea del formato —`\N` y `\n`— se convierten en un espacio, como en el texto
/// sin karaoke: el documento une el texto de una línea con espacios.
fn escribir(abierto: &mut Option<(Duration, String)>, trozo: &str, reloj: Duration) {
    if trozo.is_empty() {
        return;
    }

    let trozo = trozo.replace("\\N", " ").replace("\\n", " ");

    match abierto {
        Some((_, texto)) => texto.push_str(&trozo),
        None => *abierto = Some((reloj, trozo)),
    }
}

/// Cierra la palabra en curso, si la hay.
fn cerrar_tramo(abierto: &mut Option<(Duration, String)>, tramos: &mut Vec<(Duration, String)>) {
    if let Some(tramo) = abierto.take() {
        tramos.push(tramo);
    }
}

/// Quita las etiquetas de presentación de un texto de `.ass`.
///
/// `{\k30}` es karaoke, `{\b1}` es negrita y `{\pos(10,20)}` es una posición: las tres acaban
/// dentro de llaves, y el documento no tiene dónde guardar ninguna. Dejarlas puestas haría que
/// el texto de la línea empezara por `{\k30}`, que no es lo que se dijo.
fn sin_etiquetas(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut dentro = false;

    for caracter in texto.chars() {
        match caracter {
            '{' => dentro = true,
            '}' => dentro = false,
            _ if !dentro => salida.push(caracter),
            _ => {}
        }
    }

    // `\N` y `\n` son los saltos de línea del formato, y el documento une el texto de una línea
    // con espacios, así que se convierten en eso.
    salida
        .replace("\\N", " ")
        .replace("\\n", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Analiza un sello `H:MM:SS.cc`.
///
/// La hora lleva **un** dígito en el formato, y las centésimas dos. Se acepta también `0:00:00.00`
/// con punto, que es lo que escribe media docena de herramientas.
fn analizar_sello(texto: &str) -> Option<Duration> {
    let (hms, centesimas) = texto.split_once(['.', ','])?;
    let mut partes = hms.split(':');

    let horas: u64 = partes.next()?.trim().parse().ok()?;
    let minutos: u64 = partes.next()?.trim().parse().ok()?;
    let segundos: u64 = partes.next()?.trim().parse().ok()?;
    if partes.next().is_some() || minutos > 59 || segundos > 59 {
        return None;
    }

    let mut centesimas = centesimas.trim().to_string();
    if centesimas.len() > 2 {
        centesimas.truncate(2);
    }
    while centesimas.len() < 2 {
        centesimas.push('0');
    }
    let centesimas: u64 = centesimas.parse().ok()?;

    Some(Duration::from_millis(
        horas * 3_600_000 + minutos * 60_000 + segundos * 1_000 + centesimas * 10,
    ))
}

/// Formatea una duración como sello ASS `H:MM:SS.cc`.
///
/// Se truncan las centésimas en vez de redondear: redondear hacia arriba puede dejar el final de
/// una línea por delante del principio de la siguiente, y un reproductor estricto se queja.
pub fn format_timestamp(t: Duration) -> String {
    let total = u64::try_from(t.as_millis()).unwrap_or(u64::MAX);
    let horas = total / 3_600_000;
    let minutos = (total / 60_000) % 60;
    let segundos = (total / 1_000) % 60;
    let centesimas = (total % 1_000) / 10;
    format!("{horas}:{minutos:02}:{segundos:02}.{centesimas:02}")
}

/// Compone el contenido de un fichero `.ass`.
pub fn write(captions: &[CaptionEntry]) -> String {
    let mut salida = String::new();

    salida.push_str("[Script Info]\n");
    salida.push_str("; Escrito por Ultra Captions.\n");
    salida.push_str("ScriptType: v4.00+\n");
    salida.push_str("WrapStyle: 0\n");
    salida.push_str("PlayResX: 1920\n");
    salida.push_str("PlayResY: 1080\n\n");

    salida.push_str("[V4+ Styles]\n");
    salida.push_str(
        "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, \
         BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, \
         BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n",
    );
    let _ = writeln!(
        salida,
        "Style: {ESTILO_POR_DEFECTO},Arial,60,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,\
         0,0,0,0,100,100,0,0,1,3,0,2,40,40,60,1"
    );
    salida.push('\n');

    salida.push_str("[Events]\n");
    salida.push_str(
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );

    for caption in captions {
        let _ = writeln!(
            salida,
            "Dialogue: 0,{},{},{ESTILO_POR_DEFECTO},,0,0,0,,{}",
            format_timestamp(caption.start),
            format_timestamp(caption.end),
            texto_con_karaoke(caption)
        );
    }

    salida
}

/// El texto de la línea, con `{\k}` por palabra si las trae.
///
/// La duración del `{\k}` es en centésimas y corresponde a **esa** palabra: la diferencia entre
/// su fin y su principio. Un tramo de duración cero es válido y el formato lo admite, así que no
/// se filtra: quitar palabras cambiaría el texto de la línea.
///
/// El espacio de separación va al final de la palabra anterior —la convención del modelo—, o sea
/// **antes** de la etiqueta de la que viene detrás. Si la palabra ya lo trae no se añade otro, y si
/// no lo trae ninguna de las dos se escribe uno, para que el reproductor no pegue las palabras.
fn texto_con_karaoke(caption: &CaptionEntry) -> String {
    if !caption.has_words() {
        return escapar(&caption.text);
    }

    let mut salida = String::new();
    for palabra in &caption.words {
        if separador_necesario(&salida, &palabra.text) {
            salida.push(' ');
        }

        // Se satura como la línea: un fin anterior al principio da cero, y un `{\k0}` es
        // válido en el formato.
        let centesimas = palabra.end.saturating_sub(palabra.start).as_millis() / 10;
        let _ = write!(salida, "{{\\k{centesimas}}}{}", escapar(&palabra.text));
    }

    salida
}

/// Escapa lo que el formato no admite tal cual.
///
/// Una llave se leería como el principio de una etiqueta y se comería el texto hasta el cierre;
/// un salto de línea dentro de un `Dialogue:` rompería la línea. Se sustituyen por lo que el
/// formato usa para esas dos cosas.
fn escapar(texto: &str) -> String {
    texto
        .replace('{', "(")
        .replace('}', ")")
        .replace('\n', "\\N")
}
