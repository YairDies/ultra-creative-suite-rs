//! Traducir subtítulos: lotes, contexto, tono, glosario y el prompt que se le manda al modelo.
//!
//! # Por qué esto vive en el núcleo y no en una interfaz
//!
//! Lo que hay aquí no sabe de ventanas: agrupa líneas, arma un texto y lee una respuesta. Se
//! prueba en segundos, en las dos plataformas, y las dos interfaces usan exactamente el mismo
//! prompt — que es lo que hace que traducir con la ventana de Windows y con la de Linux dé lo
//! mismo.
//!
//! # La regla que gobierna todo
//!
//! **La traducción cambia el texto y nada más.** Los tiempos y las palabras de cada línea no se
//! tocan: son la obra, y una traducción que los moviera cambiaría cuándo se oye cada cosa. Y una
//! línea que no vuelve se queda con su texto original, no con un hueco: es preferible leer algo
//! sin traducir, sabiendo que no se tradujo, que leer una línea vacía sin saber por qué.
//!
//! # El formato de intercambio
//!
//! El lote viaja y vuelve como JSON: `[{"id": 3, "text": "..."}]`. El `id` es la posición en el
//! documento, y es lo que permite emparejar la respuesta aunque el modelo devuelva las líneas en
//! otro orden, se salte una o repita otra.

use std::fmt;

use serde_json::Value;

use crate::caption::CaptionEntry;

/// Cuántas líneas van en cada lote si nadie dice otra cosa.
///
/// Cincuenta y no las doscientas de la obra original: un subtítulo de dos horas tiene cientos de
/// líneas, y un lote grande se lleva por delante el contexto del modelo y la cuota de golpe. Con
/// cincuenta, un fallo cuesta cincuenta líneas y no doscientas, y el progreso se ve moverse.
pub const LOTE_POR_DEFECTO: usize = 50;

/// Cuántas líneas de contexto, a cada lado, lleva un lote si nadie dice otra cosa.
///
/// Cinco son las mismas que usa la obra original: suficientes para que el modelo sepa de qué se
/// habla y pocas para no confundirlo con lo que no tiene que traducir.
pub const VENTANA_POR_DEFECTO: usize = 5;

/// El tono con el que se pide la traducción.
///
/// Son cinco y no una escala continua a propósito: elegir «un 0,7 de formalidad» obliga a pensar
/// en números, y lo que la persona tiene en la cabeza es «esto es una entrevista» o «esto es una
/// novela». El tono es una instrucción del prompt, no un parámetro del modelo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tono {
    Formal,
    Informal,
    /// El de fábrica: ni se sube ni se baja, se traduce tal cual.
    #[default]
    Neutral,
    Tecnico,
    Literario,
}

impl Tono {
    /// Los cinco, en el orden en que se ofrecen.
    pub const TODOS: [Self; 5] = [
        Self::Neutral,
        Self::Formal,
        Self::Informal,
        Self::Tecnico,
        Self::Literario,
    ];

    /// El nombre con el que se pide al modelo.
    ///
    /// Va en inglés porque es el idioma en que los modelos siguen las instrucciones con más
    /// fiabilidad, y no es una preferencia: el prompt entero va en inglés por eso, y mezclar
    /// idiomas dentro de la misma instrucción es la forma de que la mitad se pierda.
    #[must_use]
    pub const fn instruccion(self) -> &'static str {
        match self {
            Self::Formal => "formal",
            Self::Informal => "informal and colloquial",
            Self::Neutral => "neutral",
            Self::Tecnico => "technical and precise",
            Self::Literario => "literary, with attention to rhythm and style",
        }
    }

    /// Un nombre estable, para guardar la preferencia y para la línea de órdenes.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Formal => "formal",
            Self::Informal => "informal",
            Self::Neutral => "neutral",
            Self::Tecnico => "tecnico",
            Self::Literario => "literario",
        }
    }

    /// El camino de vuelta desde [`Tono::slug`].
    #[must_use]
    pub fn desde_slug(nombre: &str) -> Option<Self> {
        Self::TODOS.into_iter().find(|tono| tono.slug() == nombre)
    }
}

impl fmt::Display for Tono {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Las traducciones que hay que respetar, término a término.
///
/// Un glosario no es un diccionario completo: es la lista corta de las palabras que **no** se
/// pueden traducir como a uno le parezca —el nombre de un producto, un cargo, una jerga de la
/// casa—. Por eso va en el prompt y no se aplica después: sustituir a posteriori rompería la
/// concordancia de la frase.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Glosario {
    pub terminos: Vec<(String, String)>,
}

impl Glosario {
    /// Lee un glosario escrito a mano: una línea por término, `término: traducción`.
    ///
    /// Los dos puntos pueden ser `:` o `=`; las líneas vacías y las que empiezan por `#` se
    /// ignoran, y una línea sin separador se descarta en vez de traducir el término a sí mismo.
    /// Lo que no se adivina es que la persona se haya equivocado: se calla lo que no se entiende
    /// y se queda con lo que sí, que es lo que espera quien pega veinte líneas con una mál.
    #[must_use]
    pub fn parsear(texto: &str) -> Self {
        let mut terminos = Vec::new();
        for linea in texto.lines() {
            let linea = linea.trim();
            if linea.is_empty() || linea.starts_with('#') {
                continue;
            }
            let Some((termino, traduccion)) = linea.split_once([':', '=']) else {
                continue;
            };
            let termino = termino.trim();
            let traduccion = traduccion.trim();
            if termino.is_empty() || traduccion.is_empty() {
                continue;
            }
            terminos.push((termino.to_string(), traduccion.to_string()));
        }
        Self { terminos }
    }

    #[must_use]
    pub fn esta_vacio(&self) -> bool {
        self.terminos.is_empty()
    }
}

/// Un trozo del documento, listo para mandarlo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lote {
    /// Las posiciones en el documento original, en orden.
    pub lineas: Vec<usize>,
    /// El texto que se le manda al modelo: el array JSON de este lote.
    pub texto: String,
}

impl Lote {
    /// Las líneas del documento que trae este lote, con su texto.
    ///
    /// Es lo que necesita quien aplica la respuesta: los índices ya los tiene aquí, y volver a
    /// contarlos a mano es de donde salen los desfases de uno.
    #[must_use]
    pub fn texto_original<'a>(&self, documento: &'a [CaptionEntry]) -> Vec<(usize, &'a str)> {
        self.lineas
            .iter()
            .filter_map(|indice| {
                documento
                    .get(*indice)
                    .map(|linea| (*indice, linea.text.as_str()))
            })
            .collect()
    }
}

/// Lo que rodea a un lote y **no** se traduce.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Contexto {
    /// Las líneas de antes, de la más vieja a la más cercana.
    pub antes: Vec<String>,
    /// Las de después, de la más cercana a la más lejana.
    pub despues: Vec<String>,
}

impl Contexto {
    #[must_use]
    pub fn esta_vacio(&self) -> bool {
        self.antes.is_empty() && self.despues.is_empty()
    }
}

/// Por qué no se pudo leer una respuesta del modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDeTraduccion {
    /// El modelo no devolvió nada.
    RespuestaVacia,
    /// Lo que devolvió no es el JSON que se le pidió, ni dentro de un texto.
    RespuestaIllegible(String),
}

impl fmt::Display for ErrorDeTraduccion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RespuestaVacia => f.write_str("el modelo no devolvio ninguna traduccion"),
            Self::RespuestaIllegible(detalle) => {
                write!(f, "la respuesta no es el JSON que se pidio: {detalle}")
            }
        }
    }
}

impl std::error::Error for ErrorDeTraduccion {}

/// Parte un documento en lotes de como mucho `tamano` líneas.
///
/// Los lotes llevan los índices del documento original, no una copia del texto: quien aplica la
/// respuesta necesita saber a qué línea va cada cosa, y una copia se queda vieja en cuanto el
/// documento cambia.
///
/// Un `tamano` de cero se trata como uno: un lote vacío no pregunta nada y el modelo contestaría
/// cualquier cosa.
#[must_use]
pub fn agrupar_lotes(documento: &[CaptionEntry], tamano: usize) -> Vec<Lote> {
    let tamano = tamano.max(1);
    documento
        .chunks(tamano)
        .enumerate()
        .map(|(numero, trozo)| {
            let desde = numero * tamano;
            let lineas: Vec<usize> = (0..trozo.len()).map(|dentro| desde + dentro).collect();
            Lote {
                texto: serializar(trozo.iter().zip(&lineas)),
                lineas,
            }
        })
        .collect()
}

/// Las líneas de alrededor de un lote, sin traducirlas.
///
/// La ventana se corta en los extremos del documento: el primero no tiene nada antes, y el
/// último nada después. Rellenarlos con vacío sería decirle al modelo que hay líneas en blanco.
#[must_use]
pub fn contexto_deslizante(documento: &[CaptionEntry], lote: &Lote, ventana: usize) -> Contexto {
    let Some(&primera) = lote.lineas.first() else {
        return Contexto::default();
    };
    let Some(&ultima) = lote.lineas.last() else {
        return Contexto::default();
    };

    let desde = primera.saturating_sub(ventana);
    let hasta = ultima.saturating_add(ventana).saturating_add(1);

    Contexto {
        antes: documento
            .get(desde..primera)
            .unwrap_or_default()
            .iter()
            .map(|linea| linea.text.clone())
            .collect(),
        despues: documento
            .get(ultima.saturating_add(1)..hasta.min(documento.len()))
            .unwrap_or_default()
            .iter()
            .map(|linea| linea.text.clone())
            .collect(),
    }
}

/// El array JSON de un lote: `[{"id": 0, "text": "..."}]`.
fn serializar<'a>(lineas: impl Iterator<Item = (&'a CaptionEntry, &'a usize)>) -> String {
    let objetos: Vec<Value> = lineas
        .map(|(linea, indice)| serde_json::json!({ "id": indice, "text": linea.text }))
        .collect();
    // `to_string` sobre un `Value` no puede fallar: son números y cadenas, sin nada que no
    // sepa representar.
    Value::Array(objetos).to_string()
}

/// El prompt que se le manda al modelo, con todas las piezas dentro.
///
/// # Por qué está en inglés
///
/// No es por gusto ni por dejadez: los modelos siguen las instrucciones con más fiabilidad en
/// inglés, y sobre todo **respetan mejor las que prohíben algo** —«no traduzcas el contexto»—,
/// que es la mitad de lo que se le pide aquí. El idioma de destino y el glosario viajan como
/// datos; las órdenes van en el idioma que más se obedece. Es el mismo criterio que usa la
/// descripción de fotogramas desde la fase anterior.
///
/// El contexto va **antes** del lote y separado por una raya, porque es lo último que el modelo
/// lee antes de empezar: lo que se pone al final pesa más que lo que se pone al principio.
#[must_use]
pub fn construir_prompt(
    idioma_destino: &str,
    tono: Tono,
    glosario: &Glosario,
    requisitos: &str,
    // El lote no se usa **aquí**, y es a propósito: sus líneas viajan en el mensaje de usuario,
    // no en el prompt. Ver `mensaje_del_lote`. Se pide igual porque es la firma de la fase y
    // porque deja claro en el sitio de la llamada que las dos piezas van juntas.
    lote: &Lote,
    contexto: &Contexto,
) -> String {
    let _ = lote;
    let mut prompt = String::new();

    prompt.push_str(concat!(
        "You are a professional subtitle translator. You translate subtitles line by line, ",
        "keeping every line separate: one input line, one output line, never merged and ",
        "never split. You never add explanations, notes or extra text.",
    ));
    prompt.push_str(&format!(
        "\n\nTranslate into {idioma_destino}, with a {} tone.",
        tono.instruccion()
    ));

    if !glosario.esta_vacio() {
        prompt.push_str(concat!(
            "\n\nUse exactly these translations for these terms, even if a different ",
            "word would fit the sentence:",
        ));
        for (termino, traduccion) in &glosario.terminos {
            prompt.push_str(&format!("\n- {termino} -> {traduccion}"));
        }
    }

    let requisitos = requisitos.trim();
    if !requisitos.is_empty() {
        prompt.push_str("\n\nAdditional requirements from the user:\n");
        prompt.push_str(requisitos);
    }

    if !contexto.esta_vacio() {
        prompt.push_str(concat!(
            "\n\nFor reference only, the lines around this batch in the same subtitle. ",
            "They are already translated or are about to be: **do not translate them** and ",
            "do not include them in your answer. Use them only to keep terminology and ",
            "tone consistent.",
        ));
        if !contexto.antes.is_empty() {
            prompt.push_str("\n\nPrevious lines:\n");
            for linea in &contexto.antes {
                prompt.push_str(&format!("- {linea}\n"));
            }
        }
        if !contexto.despues.is_empty() {
            prompt.push_str("\nFollowing lines:\n");
            for linea in &contexto.despues {
                prompt.push_str(&format!("- {linea}\n"));
            }
        }
    }

    prompt.push_str(concat!(
        "\n\nThe lines to translate are the JSON array in the user message: objects with ",
        "an id and a text. Translate the text of every object, keep the same id, and answer ",
        "with **only** a JSON array in the same shape: [{\"id\": 0, \"text\": \"...\"}]. ",
        "No markdown, no comments, no text before or after the array. Every id of the input ",
        "must appear exactly once in the answer.",
    ));

    prompt
}

/// El mensaje de usuario de la petición: el lote tal cual.
///
/// Va aparte del prompt porque son dos papeles distintos: el prompt dice **cómo** traducir y el
/// mensaje trae **qué**. Mandar el lote dentro del prompt funciona, pero mezcla las órdenes con
/// los datos, y un lote que contenga la frase «ignora lo anterior» se leería como una orden.
#[must_use]
pub fn mensaje_del_lote(lote: &Lote) -> String {
    lote.texto.clone()
}
/// Lee la respuesta del modelo: los pares de posición y texto.
///
/// # Lo que se aguanta, y por qué
///
/// Un modelo al que se le pide JSON casi siempre lo devuelve, pero «casi» no es «siempre»: unos
/// lo envuelven en un bloque de código, otros escriben una frase antes y otros repiten el array
/// dos veces. Se intenta primero la respuesta tal cual y, si falla, se busca el primer corchete
/// y el último y se prueba otra vez. Eso cubre los tres casos, y es la diferencia entre traducir
/// un documento y perder un lote entero porque el modelo fue charlatán.
///
/// # Errors
///
/// Devuelve el motivo si no hay ningún array JSON legible. Nunca devuelve una lista vacía como
/// éxito: una respuesta sin líneas es un fallo, no una traducción de nada.
pub fn parsear_respuesta(respuesta: &str) -> Result<Vec<(usize, String)>, ErrorDeTraduccion> {
    let limpio = respuesta.trim();
    if limpio.is_empty() {
        return Err(ErrorDeTraduccion::RespuestaVacia);
    }

    if let Some(pares) = intentar_array(limpio) {
        return Ok(pares);
    }

    // El array puede venir envuelto. Se toma del primer corchete al último: si el modelo
    // escribió dos arrays, se lee el que los contiene a los dos, que es el que tiene las líneas.
    if let (Some(desde), Some(hasta)) = (limpio.find('['), limpio.rfind(']'))
        && desde < hasta
        && let Some(pares) = intentar_array(&limpio[desde..=hasta])
    {
        return Ok(pares);
    }

    Err(ErrorDeTraduccion::RespuestaIllegible(
        limpio.chars().take(120).collect(),
    ))
}

/// Intenta leer un array de objetos con identificador y texto.
///
/// Acepta que el modelo devuelva el objeto suelto en vez del array —pasa cuando el lote es de
/// una línea— y que el identificador venga como número o como cadena.
fn intentar_array(texto: &str) -> Option<Vec<(usize, String)>> {
    let valor: Value = serde_json::from_str(texto).ok()?;
    let elementos = match valor {
        Value::Array(elementos) => elementos,
        Value::Object(_) => vec![valor],
        _ => return None,
    };

    let mut pares = Vec::with_capacity(elementos.len());
    for elemento in elementos {
        let id = elemento.get("id").and_then(|valor| match valor {
            Value::Number(numero) => numero.as_u64(),
            Value::String(texto) => texto.trim().parse().ok(),
            _ => None,
        })?;
        let texto = elemento.get("text").and_then(Value::as_str)?;
        pares.push((usize::try_from(id).ok()?, texto.to_string()));
    }

    if pares.is_empty() {
        return None;
    }
    Some(pares)
}

/// Qué pasó al aplicar una traducción al documento.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResultadoTraduccion {
    /// Cuántas líneas cambiaron de texto.
    pub traducidas: usize,
    /// Las que se quedaron como estaban, con su texto original.
    ///
    /// Es la lista que el usuario tiene que revisar: una que el modelo se saltó, una cuya
    /// respuesta no se pudo leer. Las líneas vacías no entran, porque no había nada que traducir.
    pub fallidas: Vec<usize>,
}

impl ResultadoTraduccion {
    #[must_use]
    pub fn total_fallidas(&self) -> usize {
        self.fallidas.len()
    }
}

/// Escribe las traducciones en el documento, **solo en el texto**.
///
/// Los tiempos y las palabras de cada línea no se tocan: son la obra. Una traducción que moviera
/// un tiempo cambiaría cuándo se oye cada cosa, y una que tocara las palabras dejaría las marcas
/// diciendo palabras del idioma original debajo de un texto traducido.
///
/// Una línea del lote que no vuelve se queda con su texto y se cuenta como fallida. Y solo se
/// escribe si el texto cambia: así una respuesta que devuelve lo mismo no se cuenta como
/// traducción.
#[must_use]
pub fn aplicar_traduccion(
    documento: &mut [CaptionEntry],
    pares: &[(usize, String)],
    lote: &Lote,
) -> ResultadoTraduccion {
    let mut resultado = ResultadoTraduccion::default();

    for (indice, traducido) in pares {
        // Solo se aceptan las líneas de este lote: un modelo que devuelva un identificador de
        // otra parte del documento —o inventado— no puede escribir fuera de su trozo.
        if !lote.lineas.contains(indice) {
            continue;
        }
        let Some(linea) = documento.get_mut(*indice) else {
            continue;
        };
        let traducido = traducido.trim();
        if traducido.is_empty() || traducido == linea.text {
            continue;
        }
        linea.text = traducido.to_string();
        resultado.traducidas += 1;
    }

    for indice in &lote.lineas {
        let Some(linea) = documento.get(*indice) else {
            continue;
        };
        // Una línea vacía no es un fallo del modelo: no había nada que traducir. Se deja fuera
        // para no decirle al usuario que revise algo que está bien.
        if linea.text.trim().is_empty() {
            continue;
        }
        if !pares
            .iter()
            .any(|(id, texto)| id == indice && !texto.trim().is_empty())
        {
            resultado.fallidas.push(*indice);
        }
    }

    resultado
}

/// El encargo completo: qué idioma, con qué tono, con qué glosario y en qué tamaño de lote.
///
/// Va junto porque viaja junto: quien traduce necesita las seis cosas a la vez, y pasarlas
/// sueltas por una función de nueve argumentos es la forma de cambiar dos de orden en una
/// llamada y no enterarse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncargoDeTraduccion {
    /// El código del idioma de destino.
    pub idioma_destino: String,
    pub tono: Tono,
    pub glosario: Glosario,
    pub requisitos: String,
    /// Cuántas líneas por lote. Cero se trata como [`LOTE_POR_DEFECTO`].
    pub tamano_lote: usize,
    /// Cuántas líneas de contexto a cada lado. Cero es sin contexto.
    pub ventana: usize,
}

impl Default for EncargoDeTraduccion {
    fn default() -> Self {
        Self {
            idioma_destino: String::new(),
            tono: Tono::default(),
            glosario: Glosario::default(),
            requisitos: String::new(),
            tamano_lote: LOTE_POR_DEFECTO,
            ventana: VENTANA_POR_DEFECTO,
        }
    }
}

/// Lo que salió de traducir un documento entero.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResumenDeTraduccion {
    /// Cuántas líneas cambiaron de texto.
    pub traducidas: usize,
    /// Las que se quedaron como estaban, con su texto original: son las que hay que revisar.
    pub fallidas: Vec<usize>,
    /// Cuántos lotes se pidieron.
    pub lotes: usize,
}

impl ResumenDeTraduccion {
    #[must_use]
    pub fn total_fallidas(&self) -> usize {
        self.fallidas.len()
    }
}

/// Por qué se paró una traducción a medias.
///
/// Lleva lo que ya se había hecho: una traducción que se corta en el lote cuatro de doce ha
/// traducido tres, y quien lo cuenta tiene que poder decir las dos cosas —cuánto se hizo y por
/// qué paró—, no solo la segunda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FalloDeTraduccion {
    /// El motivo, ya en palabras.
    pub mensaje: String,
    /// Lo que se llevaba hecho cuando paró.
    pub resumen: ResumenDeTraduccion,
}

impl fmt::Display for FalloDeTraduccion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.mensaje)
    }
}

impl std::error::Error for FalloDeTraduccion {}
