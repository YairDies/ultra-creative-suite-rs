//! # ultra-ui-model
//!
//! El estado de la aplicación y sus operaciones, **sin ninguna interfaz**.
//!
//! ## Por qué existe
//!
//! Mientras la lógica vivía dentro de las interfaces, había que compilar cada una
//! para comprobarla. La de Windows se puede compilar aquí; la de Linux no, porque
//! GTK necesita sus cabeceras, así que cada error costaba un ciclo de integración
//! continua —minutos— en vez de un segundo.
//!
//! Eso dejó de ser un coste aceptable. Lo que había detrás, mirándolo bien, es que
//! **casi toda la lógica no tiene nada que ver con los controles**: qué líneas hay,
//! cuál está elegida, qué extremo se marca, qué se dice al lector. Nada de eso
//! necesita un widget.
//!
//! Así que vive aquí, y las interfaces se quedan con lo suyo: crear controles,
//! ponerles el texto que dice [`Texts`] y entregar el anuncio que devuelve
//! [`Document::take_announcement`].
//!
//! ## El patrón
//!
//! Es el de siempre —modelo, vista como función del modelo, efectos como datos—,
//! que es lo que hace que la parte con ramas y casos límite se pueda probar sin
//! abrir una ventana.

use std::path::{Path, PathBuf};
use std::time::Duration;
use ultra_a11y::{LiveRegion, Priority};
use ultra_core::{CaptionEntry, Formato, Tono};
use ultra_i18n::{Arg, Language, Translator};

/// El formato con el que se escribirá el fichero elegido, y el nombre ya con su extensión.
///
/// El formato **no se pregunta aparte**: el diálogo del sistema trae su propio desplegable de
/// tipos y devuelve un nombre con la extensión de lo que se eligió allí. Preguntarlo dos veces
/// —un desplegable en la ventana y otro en el diálogo— era lo que había, y las dos respuestas
/// podían contradecirse sin que nadie se enterara.
///
/// Si el nombre no trae extensión, o trae una que no es de las nuestras, se escribe en el formato
/// por defecto **y se le pone su extensión**. Y no es un adorno: `rfd` **no** añade la extensión
/// del filtro al nombre, así que sin esto se guardaría un fichero sin extensión que ni el propio
/// diálogo sabría volver a abrir.
///
/// Se añade en vez de sustituir la que haya porque sustituir reescribiría un nombre que la persona
/// escribió: `viaje.txt` pasa a `viaje.txt.srt`, que es feo pero no pierde nada de lo suyo.
#[must_use]
pub fn destino_de_exportacion(ruta: &Path) -> (Formato, PathBuf) {
    let extension = ruta.extension().and_then(|extension| extension.to_str());
    if let Some(formato) = extension.and_then(Formato::desde_extension) {
        return (formato, ruta.to_path_buf());
    }

    let formato = Formato::por_defecto();
    let mut nombre = ruta.as_os_str().to_os_string();
    nombre.push(".");
    nombre.push(formato.extension());
    (formato, PathBuf::from(nombre))
}

/// Qué extremo de una línea se está marcando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// El principio.
    Start,
    /// El final.
    End,
}

/// Cuántos caracteres del texto de una línea caben en la fila.
///
/// Cuarenta es lo que se lee de un vistazo en una fila de lista sin que el tiempo de la
/// izquierda se coma el texto. No es una medida exacta en píxeles: es un tope para que las
/// filas tengan todas el mismo tamaño, y el recorte **solo afecta a lo que se ve**, nunca al
/// nombre accesible, que lleva el texto entero.
pub const ANCHO_DE_LA_FILA: usize = 40;

/// Una fila de la lista, con sus dos caras.
///
/// Va en el modelo y no en cada interfaz porque las dos tienen que enseñar y anunciar lo
/// mismo: un nombre accesible compuesto dos veces se separa a la primera corrección.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Lo que se ve: la posición, el tiempo y el texto, recortado si no cabe.
    ///
    /// Lleva la marca delante cuando es la fila que se está editando, y la posición «3 de 5»
    /// porque el número es lo que sitúa: sin él, dos líneas con el mismo tiempo son
    /// indistinguibles de un vistazo.
    pub visible: String,
    /// Lo que el lector anuncia: posición, tiempo y texto entero.
    pub label: String,
    /// Cuántas palabras trae la línea. Cero es lo normal: el motor local no las da.
    ///
    /// La interfaz solo enseña el botón de desplegar cuando esto es mayor que cero: un botón
    /// que no hace nada es peor que un botón que no está.
    pub words: usize,
    /// Si la línea está desplegada.
    pub expanded: bool,
    /// El nombre accesible del botón que despliega las palabras: «Mostrar palabras (8)».
    ///
    /// Se compone **aquí**, con el traductor, y no en cada interfaz. Lo estaba en las dos, con un
    /// replace sobre el texto ya formateado, y ese replace no encontraba nada: Fluent normaliza
    /// los huecos al formatear —de { $count } sale {$count}— así que el lector anunciaba
    /// «Mostrar palabras ({$count} palabras)», con el nombre de la variable dentro. Es el mismo
    /// fallo que tuvo el porcentaje de las descargas, y la conclusión es la misma: **no se
    /// sustituye a mano lo que sabe sustituir el traductor**.
    ///
    /// Vacío cuando la línea no tiene palabras: entonces no hay botón.
    pub words_button: String,
    /// Las palabras con sus tiempos, si está desplegada y las tiene.
    ///
    /// Vacío cuando está plegada: así la interfaz no puede enseñar por error las palabras de
    /// una fila que el usuario no ha abierto.
    pub word_lines: Vec<String>,
}

/// Formatea un instante como segundos con una décima: `0.3`, `12.5`.
///
/// Es la unidad de las palabras, y no la de las líneas. Una palabra dura décimas de segundo,
/// así que el formato de la línea —`HH:MM:SS`— diría `00:00:00` para casi todas y no
/// distinguiría una de otra. Con una décima se lee de un vistazo y sigue siendo corto.
#[must_use]
pub fn format_segundos(t: Duration) -> String {
    let decimas = t.as_millis() / 100;
    format!("{}.{}", decimas / 10, decimas % 10)
}

/// Recorta un texto a un número de caracteres, por límites de palabra.
///
/// Se corta por palabra y no por carácter porque una fila que acaba a mitad de palabra se lee
/// como un error de la aplicación. Si la primera palabra ya no cabe, se corta por carácter:
/// peor es no enseñar nada.
#[must_use]
pub fn recortar(texto: &str, ancho: usize) -> String {
    let texto = texto.trim();
    if texto.chars().count() <= ancho {
        return texto.to_string();
    }

    let mut salida = String::new();
    for palabra in texto.split_whitespace() {
        let candidato = if salida.is_empty() {
            palabra.chars().count()
        } else {
            salida.chars().count() + 1 + palabra.chars().count()
        };

        if candidato > ancho {
            break;
        }
        if !salida.is_empty() {
            salida.push(' ');
        }
        salida.push_str(palabra);
    }

    if salida.is_empty() {
        texto.chars().take(ancho).collect()
    } else {
        salida
    }
}

/// Los textos que la interfaz pone en sus controles.
///
/// Se devuelven juntos, en una sola estructura, en vez de que cada interfaz pida
/// los suyos: así el texto que falta se ve aquí, y no en una pantalla a la que
/// nadie miró.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    pub app_name: String,
    pub open_media: String,
    pub open_media_help: String,
    pub transcribe: String,
    pub transcribe_help: String,
    /// Título del diálogo que pregunta el idioma del audio antes de transcribir.
    pub transcribe_dialog_title: String,
    /// Rótulo del desplegable de ese diálogo.
    pub transcribe_dialog_language: String,
    /// El botón que confirma, en el diálogo.
    pub transcribe_action: String,
    /// Cancelar, que cierra el diálogo sin transcribir.
    pub cancel: String,
    pub play_pause: String,
    pub play_pause_help: String,
    pub mark_start: String,
    pub mark_start_help: String,
    pub mark_end: String,
    pub mark_end_help: String,
    pub new_line: String,
    pub new_line_help: String,
    pub delete_line: String,
    pub delete_line_help: String,
    /// Importar subtítulos: el nombre ya no ata a un formato.
    ///
    /// El botón decía «Importar .srt», y eso dejó de ser verdad en cuanto el filtro del
    /// diálogo aceptó más de un formato y el programa aprendió a leerlos. Un botón que
    /// nombra un formato concreto obliga a cambiarlo cada vez que se añade otro.
    pub import_subtitles: String,
    pub import_subtitles_help: String,
    pub export_subtitles: String,
    pub export_subtitles_help: String,

    /// El nombre accesible del control de fotograma: «Fotograma de vídeo».
    ///
    /// Es un control enfocable, y sin nombre el lector diría «imagen» y nada más: no se
    /// sabría que se puede usar con las flechas.
    pub frame_label: String,
    /// Lo que se anuncia al moverse de fotograma: el tiempo y el número.
    ///
    /// El número importa porque es lo que da la sensación de avance: «posición 12» dice que
    /// se ha movido, y «0.5 segundos» a secas se lee igual que antes de pulsar.
    pub frame_position: String,
    /// El estado del control, que va en su nombre accesible: «Reproduciendo» o «Pausado».
    pub frame_playing: String,
    pub frame_paused: String,
    /// El nombre accesible del timeline.
    pub timeline_label: String,
    /// Lo que se anuncia al describirlo: el tiempo delante y la descripción detrás.
    pub frame_description: String,
    /// El botón de una fila que enseña sus palabras: «Mostrar palabras».
    pub show_words: String,
    /// El mismo botón cuando están a la vista: «Ocultar palabras».
    ///
    /// Es un texto distinto y no el mismo con otra palabra al lado: el botón dice lo que
    /// hace al pulsarlo, y un botón que siempre dice «Mostrar palabras» cuando ya están
    /// mostradas es una pregunta sin respuesta.
    pub hide_words: String,
    pub language: String,
    /// El idioma **actual**, escrito en su idioma: «Español», «Deutsch». Es lo que enseña
    /// el selector, y no el idioma al que cambiaría.
    pub language_current: String,
    /// El mismo idioma con la palabra delante: «Idioma: Español». Es el **nombre
    /// accesible** del selector, que es lo que se oye al llegar con el tabulador.
    pub language_announce: String,
    /// El nombre accesible del botón, que dice a qué idioma cambia.
    ///
    /// Lo usa la ventana de Windows mientras su botón siga rotando; el selector de GTK
    /// usa los dos campos de arriba. Sobra cuando las dos tengan selector.
    pub language_switch: String,
    /// El rótulo del menú de la barra superior donde viven el idioma y los proveedores.
    pub menu_settings: String,
    /// El nombre accesible de la **barra** de menús: «Menú de configuración».
    ///
    /// La barra de WinUI no tiene nombre propio, y si el foco cae en ella el lector se queda en
    /// silencio. Con esto dice qué es.
    pub menu_bar_name: String,
    /// El rótulo del submenú del idioma, con el actual dentro: «Idioma de la interfaz:
    /// Español».
    ///
    /// Lleva el valor porque en el menú de Windows no hay forma de marcar la opción activa
    /// —el reactor no da elementos de radio en un menú—, y así se oye al entrar en el
    /// submenú sin tener que recorrer setenta y seis nombres para descubrir cuál es.
    pub menu_interface_language: String,
    pub list_captions: String,
    pub playback_position: String,
    pub status_label: String,
    pub detail_label: String,
    pub detail_help: String,
    /// Rótulo y nombre accesible del botón que abre la configuración del servicio.
    ///
    /// No hay textos de proveedores, direcciones ni claves: esa ventana ya no es de esta
    /// aplicación, sino del servicio central (`ultra-ai-settings`), que pide sus textos a
    /// este mismo catálogo.
    pub settings_title: String,
    /// La palabra corta del botón de cerrar de los diálogos. El rótulo visible es corto,
    /// que es lo que se lee de un vistazo.
    pub close: String,
    /// Los cuatro encabezados de sección.
    ///
    /// Encabezan un grupo de controles y **no son enfocables**: no están en el orden de
    /// tabulación, se anuncian al pasar por ellos y sirven para que el lector pueda saltar de
    /// sección en sección en vez de recorrer una lista plana de botones.
    pub section_media: String,
    pub section_frame: String,
    pub section_edit: String,
    pub section_translation: String,
    /// El nombre accesible del fotograma: el número, el tiempo y lo que se puede hacer con él.
    ///
    /// La segunda mitad importa: quien llega con el tabulador a una imagen no tiene forma de
    /// saber que las flechas la mueven ni que hay una tecla para describirla, y una imagen que
    /// no dice lo que hace se oye como una imagen y nada más.
    pub frame_hint: String,

    // ── La sección de traducción ────────────────────────────────────────────
    /// El nombre accesible del selector de idioma de destino, con el idioma dentro:
    /// «Idioma de destino: Español».
    pub translation_language: String,
    /// El nombre accesible del selector de tono, con el tono dentro.
    pub translation_tone: String,
    /// Rótulo y nombre accesible del campo del glosario.
    pub translation_glossary: String,
    /// Rótulo y nombre accesible del campo de requisitos.
    pub translation_requirements: String,
    /// El nombre accesible del botón, con el idioma dentro: «Traducir todas las líneas al español».
    pub translation_button: String,
    /// El nombre accesible de la barra de progreso.
    pub translation_progress: String,
    /// Lo que se ve mientras traduce: «Traduciendo, lote 3 de 12».
    pub translation_progress_text: String,
    /// Los nombres de los cinco tonos, en el orden de [`Tono::TODOS`].
    pub translation_tones: Vec<String>,
    /// Lo que se lee al llegar a la sección cuando no hay nada que traducir.
    pub translation_empty: String,
}

/// Lo que la persona ha elegido en la sección de traducción.
///
/// Vive en el modelo y no en cada ventana porque las dos tienen que traducir igual: si un
/// tono se guardara solo en la ventana de Windows, la misma traducción pedida desde Linux
/// saldría distinta. Y sobrevive a la traducción: cambiar de idea y volver a lanzarla no
/// obliga a reescribirlo todo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoTraduccion {
    /// El código del idioma de destino: `es`, `en`, `sr-Latn`.
    ///
    /// Vacío es «el de la interfaz», que es la mejor suposición y la que menos veces hay que
    /// cambiar: se resuelve al traducir, que es donde se sabe qué idioma es.
    pub idioma_destino: String,
    pub tono: Tono,
    /// El glosario tal como se escribió, una línea por término.
    ///
    /// Se guarda el texto y no el glosario ya analizado: quien lo edita está escribiendo, y
    /// analizarlo en cada tecla para volver a escribirlo sería trabajo perdido. Se analiza al
    /// traducir.
    pub glosario: String,
    pub requisitos: String,
    /// Cuántos lotes van hechos de cuántos.
    pub progreso: (usize, usize),
    /// Si hay una traducción en marcha.
    pub traduciendo: bool,
}

/// El estado de la aplicación.
pub struct Document {
    translator: Translator,
    captions: Vec<CaptionEntry>,
    selected: Option<usize>,
    /// Las líneas que enseñan sus palabras, por índice.
    ///
    /// Es un conjunto y no un «desplegado sí o no» por fila porque lo que el usuario abre lo
    /// tiene que poder dejar abierto: al cambiar de línea, al escribir o al marcar un corte,
    /// una fila desplegada sigue desplegada. Y se guarda por índice porque es lo que la lista
    /// usa para hablar de sus filas; al borrar una línea se reajustan.
    expanded: std::collections::BTreeSet<usize>,
    /// La política de anuncios: decide qué llega de verdad al lector.
    live: LiveRegion,
    /// La sección de traducción: idioma de destino, tono, glosario y requisitos.
    traduccion: EstadoTraduccion,
    /// Las líneas que se quedaron sin traducir, por índice.
    ///
    /// Se guarda aparte de las líneas porque una `CaptionEntry` es la obra —texto, tiempos y
    /// palabras— y un «esto falló» es del trabajo de traducir, no de la línea. Además así se
    /// borra en cuanto se traduce bien, sin tocar el texto.
    fallidas: std::collections::BTreeSet<usize>,
}

impl Document {
    /// Un documento vacío en el idioma indicado.
    pub fn new(language: Language) -> Self {
        Self {
            translator: Translator::new(language),
            captions: Vec::new(),
            selected: None,
            traduccion: EstadoTraduccion::default(),
            fallidas: std::collections::BTreeSet::new(),
            expanded: std::collections::BTreeSet::new(),
            live: LiveRegion::new(),
        }
    }

    /// El traductor, para lo que la interfaz necesite componer.
    pub fn translator(&self) -> &Translator {
        &self.translator
    }

    /// Un mensaje de la interfaz en el idioma actual.
    pub fn text(&self, id: &str) -> String {
        self.translator.text(id)
    }

    /// Las líneas que hay.
    pub fn captions(&self) -> &[CaptionEntry] {
        &self.captions
    }

    /// Cuál está elegida.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Las filas de la lista: lo que se ve y lo que el lector anuncia.
    ///
    /// Las dos caras no son la misma cadena y no pueden serlo. Lo que se ve tiene que caber en
    /// una fila, así que el texto va recortado. Lo que se **oye** no se recorta: un lector de
    /// pantalla no tiene ancho, y oír «En vivo comparando los dos…» cuando la línea sigue es
    /// peor que oírla entera.
    pub fn rows(&self) -> Vec<Row> {
        let total = self.captions.len();
        self.captions
            .iter()
            .enumerate()
            .map(|(indice, caption)| {
                let expanded = self.expanded.contains(&indice) && caption.has_words();
                let words = caption.words.len();
                Row {
                    visible: self.row_visible(indice, total, caption),
                    label: self.row_label(indice, total, caption),
                    words,
                    expanded,
                    words_button: if words > 0 {
                        self.nombre_del_boton_de_palabras(words, expanded)
                    } else {
                        String::new()
                    },
                    word_lines: if expanded {
                        self.word_lines(caption)
                    } else {
                        Vec::new()
                    },
                }
            })
            .collect()
    }

    /// Lo que se ve en la fila, sin recortar: el tiempo y el texto tal cual.
    ///
    /// Es la parte común de las dos caras, y por eso está aparte: la fila y el nombre accesible
    /// dicen el mismo tiempo y el mismo texto, y escribir el formato dos veces es la forma de
    /// que un día digan cosas distintas.
    /// El nombre accesible del botón que enseña o esconde las palabras de una línea.
    ///
    /// El recuento lo sustituye **el traductor**: el mensaje tiene un hueco y rellenarlo a mano
    /// con un replace es exactamente lo que fallaba. Ver Row::words_button.
    fn nombre_del_boton_de_palabras(&self, palabras: usize, ocultando: bool) -> String {
        let accion = self.text(if ocultando {
            "words-hide"
        } else {
            "words-show"
        });
        let cuenta = self.translator.plural("words-count", palabras, &[]);
        format!("{accion} ({cuenta})")
    }

    fn row_visible(&self, indice: usize, total: usize, caption: &CaptionEntry) -> String {
        let texto = if caption.text.trim().is_empty() {
            self.text("list-empty-line")
        } else {
            let recortado = recortar(&caption.text, ANCHO_DE_LA_FILA);
            // El aviso de que hay más va **detrás** del recorte, no dentro: si estuviera dentro,
            // el ancho visible dependería de si la línea se cortó, y una fila larga se vería más
            // corta que una corta.
            if recortado.len() < caption.text.trim().len() {
                self.translator
                    .format("list-line-shortened", &[("text", Arg::Text(&recortado))])
            } else {
                recortado
            }
        };

        let cuerpo = self.translator.format(
            "caption-row-visible-numbered",
            &[
                (
                    "number",
                    Arg::Number(i64::try_from(indice + 1).unwrap_or(i64::MAX)),
                ),
                (
                    "total",
                    Arg::Number(i64::try_from(total).unwrap_or(i64::MAX)),
                ),
                ("start", Arg::Text(&caption.start_display())),
                ("end", Arg::Text(&caption.end_display())),
                ("text", Arg::Text(&texto)),
            ],
        );

        // Sin marcas decorativas: cuál es la fila activa lo dice el control de marcado que lleva
        // cada fila, que es lo que el lector anuncia como «marcada», y aquí se ve por la casilla.
        cuerpo
    }

    /// Las palabras de una línea, una por elemento, con su intervalo.
    ///
    /// Se componen aquí y no en cada interfaz para que las dos digan lo mismo: dos formas de
    /// escribir «En (0.0–0.3)» se separan a la primera corrección, y este texto es el que
    /// oye quien usa un lector.
    fn word_lines(&self, caption: &CaptionEntry) -> Vec<String> {
        caption
            .words
            .iter()
            .map(|palabra| {
                self.translator.format(
                    "words-line",
                    &[
                        ("text", Arg::Text(&palabra.text)),
                        ("start", Arg::Text(&format_segundos(palabra.start))),
                        ("end", Arg::Text(&format_segundos(palabra.end))),
                    ],
                )
            })
            .collect()
    }

    /// El nombre accesible de una fila: posición, tiempo y texto.
    ///
    /// La posición va la primera y con el total dentro —«Línea 5 de 173»— porque es lo que un
    /// lector de pantalla no puede deducir: los elementos de una lista se cuentan, pero el
    /// total solo se sabe si se dice.
    fn row_label(&self, indice: usize, total: usize, caption: &CaptionEntry) -> String {
        let texto = if caption.text.trim().is_empty() {
            self.text("list-empty-line")
        } else {
            caption.text.trim().to_string()
        };

        // Si la línea se quedó sin traducir, se dice **en el nombre** y no con un adorno: el
        // lector anuncia el nombre de la fila, y un icono o un color no lo lee nadie.
        let texto = if self.fallidas.contains(&indice) {
            self.translator.format(
                "list-row-translation-failed",
                &[("text", Arg::Text(&texto))],
            )
        } else {
            texto
        };

        // Un documento con mas lineas que i64::MAX no cabe en memoria, y con mas que
        // i32::MAX tampoco es un subtitulo: la conversion no puede fallar, y si fallara,
        // decir un numero grande es mejor que no decir nada.
        let numero = i64::try_from(indice + 1).unwrap_or(i64::MAX);
        let total = i64::try_from(total).unwrap_or(i64::MAX);

        self.translator.format(
            "caption-row-label",
            &[
                ("number", Arg::Number(numero)),
                ("total", Arg::Number(total)),
                ("start", Arg::Text(&caption.start_display())),
                ("end", Arg::Text(&caption.end_display())),
                ("text", Arg::Text(&texto)),
            ],
        )
    }

    /// El texto de la línea elegida, para la caja de edición.
    pub fn text_of_selected(&self) -> String {
        self.selected
            .and_then(|index| self.captions.get(index))
            .map(|caption| caption.text.clone())
            .unwrap_or_default()
    }

    /// El nombre accesible de la caja de edición.
    ///
    /// Lleva dentro el número de la línea elegida porque es lo único que dice **cuál** se
    /// está editando sin tener que volver a la lista a comprobarlo. Se compone aquí y no en
    /// cada interfaz por la misma razón que la fila: compuesto dos veces, un día dirían cosas
    /// distintas.
    ///
    /// El número va entre paréntesis y sin traducir, y es deuda declarada: lo suyo sería un
    /// mensaje del catálogo con su hueco —`detail-text-help` tomando un `{ $number }`—, y
    /// cambiar los huecos de un mensaje obliga a rehacerlo en los 74 idiomas. Mientras tanto,
    /// lo que se lee sigue estando traducido, y lo único que se añade es la cifra.
    #[must_use]
    pub fn detail_field_label(&self) -> String {
        let rotulo = self.text("detail-text-help");
        match self.selected.filter(|indice| *indice < self.captions.len()) {
            Some(indice) => format!("{rotulo} ({})", indice + 1),
            None => rotulo,
        }
    }

    /// Cuánto se mueve la posición al pedir un fotograma.
    ///
    /// Se usa la cadencia estándar del cine y de la televisión europea, 25 por segundo, porque el
    /// contenedor no dice la de verdad y `ffprobe` no se está consultando aquí. **A 30 fps el paso
    /// se queda corto y a 24 se pasa**, y está dicho: sigue llevando a un fotograma distinto, que
    /// es lo que el botón promete; lo que no promete es el número exacto.
    pub const PASO_DE_FOTOGRAMA: Duration = Duration::from_millis(40);

    /// La posición de un paso de fotograma a partir de la actual.
    ///
    /// Hacia atrás se satura en cero: una posición negativa no existe, y restar de más al
    /// principio daría un tiempo que ninguna operación de vídeo acepta.
    #[must_use]
    pub fn paso_de_fotograma(actual: Duration, adelante: bool) -> Duration {
        if adelante {
            actual.saturating_add(Self::PASO_DE_FOTOGRAMA)
        } else {
            actual.saturating_sub(Self::PASO_DE_FOTOGRAMA)
        }
    }

    /// El índice de la línea que cubre un instante, si hay alguna.
    ///
    /// Se prefiere la que **contiene** el instante. Si el instante cae en un hueco —entre dos
    /// líneas, o antes de la primera— se devuelve la anterior, que es lo que el usuario está
    /// viendo en pantalla: la línea que acaba de pasar.
    #[must_use]
    pub fn linea_en(&self, instante: Duration) -> Option<usize> {
        let dentro = self
            .captions
            .iter()
            .position(|linea| linea.start <= instante && instante <= linea.end);
        dentro.or_else(|| {
            self.captions
                .iter()
                .rposition(|linea| linea.start <= instante)
        })
    }

    /// Elige la línea que corresponde a un instante y la anuncia, si ha cambiado.
    ///
    /// **No anuncia nada si la línea elegida es la misma que ya estaba**: con el timeline
    /// moviéndose, la sincronización se dispara en cada paso y anunciar la misma línea en cada
    /// uno convertiría el lector en un metrónomo. Devuelve si cambió, para que quien llama sepa
    /// si tiene que refrescar la vista.
    pub fn sincronizar_con(&mut self, instante: Duration) -> bool {
        let Some(indice) = self.linea_en(instante) else {
            return false;
        };
        if self.selected == Some(indice) {
            return false;
        }
        self.select(Some(indice));
        true
    }

    /// El texto del timeline: la posición y la duración.
    ///
    /// Es lo que se anuncia al moverlo. Con la duración desconocida se dice solo la posición:
    /// «00:00:05 de --:--:--» no informa de nada y suena a error.
    #[must_use]
    pub fn timeline_text(&self, posicion: Duration, duracion: Option<Duration>) -> String {
        match duracion {
            Some(duracion) => self.translator.format(
                "timeline-position",
                &[
                    ("position", Arg::Text(&ultra_core::format_hhmmss(posicion))),
                    ("duration", Arg::Text(&ultra_core::format_hhmmss(duracion))),
                ],
            ),
            None => self.translator.format(
                "timeline-position-only",
                &[("position", Arg::Text(&ultra_core::format_hhmmss(posicion)))],
            ),
        }
    }

    /// El anuncio al moverse de fotograma: el tiempo y la posición.
    ///
    /// Lleva el número porque es lo que da la sensación de avance: «posición 12» dice que se ha
    /// movido, y un tiempo a secas se lee igual que antes de pulsar.
    pub fn fotograma_a_texto(&self, posicion: Duration) -> String {
        let paso = Self::PASO_DE_FOTOGRAMA.as_millis().max(1);
        let numero = i64::try_from(posicion.as_millis() / paso).unwrap_or(i64::MAX);
        let tiempo = ultra_core::format_hhmmss(posicion);
        self.translator.format(
            "frame-position",
            &[
                ("number", Arg::Number(numero)),
                ("time", Arg::Text(&tiempo)),
            ],
        )
    }

    /// Anuncia la descripción de un fotograma, con el tiempo delante.
    ///
    /// El tiempo va delante porque es lo que sitúa: «Fotograma en 00:00:05: un gato en la
    /// ventana» se entiende sin haber visto la imagen, y la descripción sola, no.
    pub fn announce_frame_description(&mut self, posicion: Duration, descripcion: &str) {
        let tiempo = ultra_core::format_hhmmss(posicion);
        let mensaje = self.translator.format(
            "frame-description",
            &[
                ("time", Arg::Text(&tiempo)),
                ("description", Arg::Text(descripcion)),
            ],
        );
        self.live.publish(mensaje, Priority::Assertive);
    }

    /// El nombre accesible del control de fotograma, con su estado dentro.
    ///
    /// El estado va en el nombre y no solo en la imagen: quien no ve la imagen no tiene otra
    /// forma de saber si el vídeo corre o está parado, y es lo que se anuncia al enfocarlo.
    pub fn frame_control_label(&self, playing: bool, posicion: Duration) -> String {
        // El número de fotograma sale del paso entre fotogramas, que es la unidad con la que se
        // mueve la imagen: contar con él y con el paso de las flechas es lo mismo, y así el
        // anuncio coincide con lo que se acaba de pulsar.
        let paso = Self::PASO_DE_FOTOGRAMA.as_millis().max(1);
        let numero = i64::try_from(posicion.as_millis() / paso).unwrap_or(i64::MAX);
        let tiempo = ultra_core::format_hhmmss(posicion);
        let mut nombre = self.translator.format(
            "frame-position",
            &[
                ("number", Arg::Number(numero)),
                ("time", Arg::Text(&tiempo)),
            ],
        );
        if playing {
            nombre = self.translator.format(
                "frame-label-state",
                &[
                    ("label", Arg::Text(&nombre)),
                    ("state", Arg::Text(&self.text("frame-playing"))),
                ],
            );
        }
        // Y qué se puede hacer con él: sin esto, llegar a la imagen solo dice «fotograma 12» y
        // nadie adivina que las flechas la mueven ni que hay una tecla para describirla.
        self.translator
            .format("frame-hint", &[("frame", Arg::Text(&nombre))])
    }

    /// La posición y la duración, como en la barra del original.
    pub fn position_text(&self, position: Duration, duration: Option<Duration>) -> String {
        let position = ultra_core::format_timestamp(position);
        let duration =
            duration.map_or_else(|| "--:--:--,---".to_string(), ultra_core::format_timestamp);
        format!("{position} / {duration}")
    }

    /// Lo que el lector tiene que decir, si hay algo.
    ///
    /// Devuelve el texto y su urgencia porque la entrega es cosa de la interfaz:
    /// aquí se decide **qué** se dice, no **cómo** se entrega.
    pub fn take_announcement(&mut self) -> Option<(String, Priority)> {
        self.live
            .take()
            .map(|announcement| (announcement.text, announcement.priority))
    }

    /// Anuncia el cambio de idioma.
    pub fn announce_language(&mut self) {
        let language = self.translator.language();
        let message = self.translator.format(
            "language-announce",
            &[("language", Arg::Text(language.native_name()))],
        );
        self.live.publish(message, Priority::Assertive);
    }

    /// Anuncia que se abrió un medio.
    pub fn announce_loaded(&mut self, file_name: &str) {
        let message = self
            .translator
            .format("status-loaded", &[("file", Arg::Text(file_name))]);
        self.live.publish(message, Priority::Polite);
    }

    /// Anuncia un texto que ya viene compuesto.
    ///
    /// Sirve para lo que no es un mensaje del catálogo sino el resultado de componerlo: el botón
    /// de guardar dice «Guardar como VTT», y ese texto se anuncia al cambiar el formato para que
    /// quien no ve el botón sepa qué va a pasar.
    pub fn announce_text(&mut self, texto: &str) {
        self.live.publish(texto.to_string(), Priority::Polite);
    }

    /// Anuncia un estado sin valores, de forma que se oiga.
    pub fn announce_status(&mut self, id: &str) {
        let message = self.text(id);
        self.live.publish(message, Priority::Polite);
    }

    /// Anuncia un estado sin valores que interrumpe.
    pub fn announce_urgent(&mut self, id: &str) {
        let message = self.text(id);
        self.live.publish(message, Priority::Assertive);
    }

    /// Anuncia un fallo, de forma que no se pierda.
    pub fn announce_failure(&mut self, id: &str, detail: &str) {
        let message = self.translator.format(id, &[("error", Arg::Text(detail))]);
        self.live.publish(message, Priority::Assertive);
    }

    /// Anuncia el resultado de una transcripción.
    pub fn adopt_transcription(&mut self, captions: Vec<CaptionEntry>) {
        let count = captions.len();
        self.captions = captions;
        self.selected = None;
        let message = self
            .translator
            .plural("status-transcription-done", count, &[]);
        self.live.publish(message, Priority::Polite);
    }

    /// Anuncia que un `.srt` se leyó.
    pub fn adopt_import(&mut self, captions: Vec<CaptionEntry>, file_name: &str) {
        let count = captions.len();
        self.captions = captions;
        self.selected = None;
        let message =
            self.translator
                .plural("status-imported", count, &[("file", Arg::Text(file_name))]);
        self.live.publish(message, Priority::Polite);
    }

    /// Anuncia que los subtítulos se escribieron, con el aviso cuando el formato pierde algo.
    ///
    /// # Por qué se combina en un solo mensaje
    ///
    /// La región viva solo conserva el **último** mensaje amable, así que dos anuncios seguidos
    /// harían que el primero se descartara y quien escucha oiría solo uno: o el éxito, o el
    /// aviso. Van juntos, en un solo mensaje, y así se oyen los dos.
    ///
    /// # La condición no está aquí
    ///
    /// Si el formato pierde las marcas por palabra lo decide el núcleo, que es quien conoce los
    /// formatos: con dos interfaces, la condición escrita en cada una se separaría. Y el aviso
    /// **no** se da cuando no hay nada que perder —un documento sin palabras o un formato que
    /// las guarda—: un aviso que sale siempre enseña a ignorarlo.
    pub fn announce_export(&mut self, count: usize, file_name: &str, formato: Formato) {
        let exito =
            self.translator
                .plural("status-exported", count, &[("file", Arg::Text(file_name))]);

        let message = if ultra_core::exportacion_pierde_palabras(&self.captions, formato) {
            let aviso = self.translator.format(
                "status-exported-without-words",
                &[("format", Arg::Text(formato.nombre()))],
            );
            format!("{exito} {aviso}")
        } else {
            exito
        };

        self.live.publish(message, Priority::Polite);
    }

    /// Elige una línea y anuncia cuál es.
    ///
    /// Se anuncia la posición y el tiempo, no solo el texto: quien se mueve con las flechas
    /// necesita saber dónde está dentro del documento, y «En vivo» a secas no lo dice.
    pub fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        self.announce_selected_row();
    }

    /// Vuelve a anunciar la línea elegida tal como está ahora.
    ///
    /// Es lo que se llama al **confirmar** una edición —Enter o salir del campo—, y no en cada
    /// tecla. `set_text` no publica nada a propósito: anunciar mientras se escribe haría que
    /// el lector repitiera la fila en cada pulsación, y con eso no se puede trabajar. Al
    /// confirmar, en cambio, lo que se quiere oír es la línea tal como quedó.
    ///
    /// Compone la etiqueta con la misma función que al elegir la línea. Si el texto cambió, el
    /// anuncio lo lleva; y si no cambió, el mensaje sale idéntico al último anunciado y la
    /// región viva no lo repite: confirmar sin haber cambiado nada no vuelve a leer la línea.
    pub fn announce_selected_row(&mut self) {
        let Some(indice) = self.selected.filter(|indice| *indice < self.captions.len()) else {
            return;
        };
        let total = self.captions.len();
        let label = self.row_label(indice, total, &self.captions[indice]);
        self.live.publish(label, Priority::Polite);
    }

    /// Despliega o pliega las palabras de una línea, y lo anuncia.
    ///
    /// Al desplegar se anuncian **las palabras con sus tiempos**, no un «desplegado» a secas:
    /// lo que el usuario acaba de pedir es oírlas, y hacerle navegar después para oír lo que
    /// ya cabía en un anuncio es un paso de más.
    ///
    /// Una línea sin palabras no se despliega y lo dice: el botón no debería existir, pero si
    /// llega la orden de todos modos, decir «no tiene palabras» es mejor que no hacer nada.
    pub fn toggle_words(&mut self, indice: usize) {
        let Some(caption) = self.captions.get(indice) else {
            return;
        };

        if !caption.has_words() {
            let aviso = self.text("words-none");
            self.live.publish(aviso, Priority::Polite);
            return;
        }

        if self.expanded.remove(&indice) {
            let ocultas = self.text("words-hidden");
            self.live.publish(ocultas, Priority::Polite);
            return;
        }

        // Se compone el anuncio ANTES de tocar el estado: las palabras ya estan en la linea,
        // y pedirlas despues obligaria a prestar self dos veces.
        let palabras = self.word_lines(caption).join(", ");
        let numero = i64::try_from(indice + 1).unwrap_or(i64::MAX);
        let mensaje = self.translator.format(
            "words-announce",
            &[
                ("number", Arg::Number(numero)),
                ("words", Arg::Text(&palabras)),
            ],
        );
        self.expanded.insert(indice);
        self.live.publish(mensaje, Priority::Polite);
    }

    /// Si una línea está desplegada.
    pub fn is_expanded(&self, indice: usize) -> bool {
        self.expanded.contains(&indice)
    }

    /// Recoloca las filas desplegadas después de borrar la que estaba en `borrada`.
    ///
    /// La borrada desaparece, y las que estaban por detrás bajan un puesto. Se hace sobre el
    /// conjunto entero y no sobre la que se borra, porque lo que importa no es ella: es que
    /// las demás sigan siendo las mismas líneas.
    fn recolocar_desplegadas_tras_borrar(&mut self, borrada: usize) {
        self.expanded = self
            .expanded
            .iter()
            .filter(|indice| **indice != borrada)
            .map(|indice| {
                if *indice > borrada {
                    indice - 1
                } else {
                    *indice
                }
            })
            .collect();
    }

    /// Añade una línea vacía en la posición indicada y la elige.
    pub fn add_line(&mut self, at: Duration) {
        self.captions.push(CaptionEntry::new(at, at, String::new()));
        self.selected = Some(self.captions.len() - 1);
        let count = self.captions.len();
        let message = self.translator.plural("status-line-count", count, &[]);
        self.live.publish(message, Priority::Polite);
    }

    /// Borra la línea elegida y anuncia cuántas quedan.
    pub fn delete_selected(&mut self) -> bool {
        let Some(index) = self.selected.filter(|index| *index < self.captions.len()) else {
            return false;
        };

        self.captions.remove(index);
        self.selected = if self.captions.is_empty() {
            None
        } else {
            Some(index.min(self.captions.len() - 1))
        };

        // Las filas desplegadas se recolocan: la que era 5 ahora es 4, y la que se ha
        // borrado se olvida. Sin esto, tras borrar una línea se desplegaría la de al lado
        // sin que nadie la haya abierto.
        self.recolocar_desplegadas_tras_borrar(index);

        let count = self.captions.len();
        let message = self.translator.plural("status-line-count", count, &[]);
        self.live.publish(message, Priority::Polite);
        true
    }

    /// Marca un extremo de la línea elegida en la posición indicada.
    ///
    /// Si no hay ninguna línea, se crea: es lo que hace el original, y evita que
    /// marcar un tiempo justo al empezar no haga nada.
    pub fn mark(&mut self, edge: Edge, at: Duration) {
        if self.captions.is_empty() {
            self.captions.push(CaptionEntry::new(at, at, String::new()));
            self.selected = Some(0);
        }

        let Some(index) = self.selected.filter(|index| *index < self.captions.len()) else {
            return;
        };

        // Si la línea trae marcas por palabra, el corte se ajusta al borde de la palabra en
        // vez de quedar a mitad de una sílaba. Es la mejora que justifica pedir la capacidad
        // `+word` al servicio; sin palabras, se deja el tiempo que pidió el usuario.
        let ajustado = self.captions[index]
            .palabra_mas_cercana(at)
            .map(|palabra| match edge {
                Edge::Start => palabra.start,
                Edge::End => palabra.end,
            });
        let efectivo = ajustado.unwrap_or(at);

        match edge {
            Edge::Start => self.captions[index].start = efectivo,
            Edge::End => self.captions[index].end = efectivo,
        }

        // El mensaje cambia según si el corte se movió: decir «inicio marcado» cuando la hora
        // no es la que se pidió sería mentir a quien escucha, y no anunciarlo dejaría al usuario
        // sin saber que su corte se fue a otro sitio.
        //
        // El tiempo se escribe en el formato de **palabra** cuando el corte se ajustó a una,
        // y en el de línea cuando no. No es una incoherencia: cuando el corte cae en el borde
        // de una palabra, el instante es el de esa palabra, y `0.3` es lo mismo que se oyó al
        // desplegarla. Con `00:00:00,300` el usuario tendría que traducir de cabeza entre lo
        // que vio en la lista y lo que se le anuncia.
        let Some(ajustado) = ajustado else {
            let id = match edge {
                Edge::Start => "status-mark-start",
                Edge::End => "status-mark-end",
            };
            let time = ultra_core::format_timestamp(efectivo);
            let message = self.translator.format(id, &[("time", Arg::Text(&time))]);
            self.live.publish(message, Priority::Polite);
            return;
        };
        let time = format_segundos(ajustado);
        let id = match edge {
            Edge::Start => "status-mark-snapped-start",
            Edge::End => "status-mark-snapped-end",
        };
        let message = self.translator.format(id, &[("time", Arg::Text(&time))]);
        self.live.publish(message, Priority::Polite);
    }

    /// Escribe el texto de la línea elegida.
    ///
    /// Devuelve si cambió algo. La interfaz lo usa para no anunciar nada cuando la
    /// caja de texto repite lo que ya había, que es lo que pasa al refrescarla.
    pub fn set_text(&mut self, text: &str) -> bool {
        let Some(index) = self.selected.filter(|index| *index < self.captions.len()) else {
            return false;
        };

        if self.captions[index].text == text {
            return false;
        }

        self.captions[index].text = text.to_string();
        true
    }

    /// El idioma que se está usando.
    pub fn language(&self) -> Language {
        self.translator.language()
    }

    /// Los idiomas que el selector puede ofrecer **hoy**: los que ya tienen traducción.
    ///
    /// La lista sale de aquí y no de cada interfaz para que las dos ofrezcan exactamente
    /// lo mismo, y para poder probarla sin GTK ni WinUI.
    pub fn languages() -> Vec<Language> {
        Language::available()
    }

    /// Cambia a un idioma concreto y lo anuncia.
    ///
    /// Lo que cambia no es solo el traductor: los textos de los controles se vuelven a
    /// pedir, y por eso se anuncia el cambio al lector en vez de dejarlo en silencio.
    pub fn set_language(&mut self, language: Language) {
        self.translator = Translator::new(language);
        self.announce_language();
    }

    /// Cambia al idioma siguiente en el ciclo y lo anuncia.
    ///
    /// Es lo que queda del botón que iba rotando; el selector de la interfaz no lo usa,
    /// pero el ciclo es el del registro entero: pasar de alemán lleva a griego, no al
    /// serbio, que era lo que hacía cuando el ciclo eran tres idiomas fijos.
    pub fn cycle_language(&mut self) {
        let next = self.translator.language().next();
        self.set_language(next);
    }

    /// Escribe las líneas en un fichero, en el formato indicado.
    ///
    /// El formato no se adivina por la extensión: lo elige quien llama, que es quien acaba de
    /// enseñar la lista de formatos al usuario. Adivinarlo aquí haría que un fichero guardado
    /// como `.srt` desde el diálogo de VTT saliera en SubRip sin decirlo.
    ///
    /// # Errors
    ///
    /// Devuelve el error del sistema de ficheros tal cual: la interfaz decide cómo
    /// contarlo.
    pub fn export(&self, path: &Path, formato: Formato) -> std::io::Result<()> {
        ultra_core::exportar(path, formato, &self.captions)
    }

    /// El rótulo del botón de guardar para un formato concreto.
    ///
    /// El botón dice el formato que se va a escribir —«Guardar como VTT»— porque es lo que
    /// se oye al llegar a él y lo que evita guardar en SubRip creyendo que se guarda en
    /// WebVTT. El formato no se traduce: «VTT» se llama así en todas partes.
    pub fn save_as(&self, formato: Formato) -> String {
        self.translator
            .format("dialog-save-as", &[("format", Arg::Text(formato.nombre()))])
    }

    /// Los textos de todos los controles en el idioma actual.
    ///
    /// El control de idioma enseña el idioma **en el que está la aplicación**, escrito en
    /// ese idioma («Español»), y su nombre accesible lo dice con la palabra delante
    /// («Idioma: Español»): qué está puesto es lo que hay que oír al llegar, no a qué se
    /// cambiaría.
    pub fn texts(&self) -> Texts {
        let actual = self.translator.language();
        let next = actual.next();
        let switch = self.translator.format(
            "language-switch",
            &[("language", Arg::Text(next.native_name()))],
        );
        let language_announce = self.translator.format(
            "language-announce",
            &[("language", Arg::Text(actual.native_name()))],
        );

        Texts {
            app_name: self.text("app-name"),
            open_media: self.text("toolbar-open-media"),
            open_media_help: self.text("toolbar-open-media-help"),
            transcribe: self.text("toolbar-transcribe"),
            transcribe_help: self.text("toolbar-transcribe-help"),
            transcribe_dialog_title: self.text("transcribe-dialog-title"),
            transcribe_dialog_language: self.text("transcribe-dialog-language"),
            transcribe_action: self.text("transcribe-action"),
            cancel: self.text("cancel"),
            play_pause: self.text("play-pause"),
            play_pause_help: self.text("play-pause-help"),
            mark_start: self.text("mark-start"),
            mark_start_help: self.text("mark-start-help"),
            mark_end: self.text("mark-end"),
            mark_end_help: self.text("mark-end-help"),
            new_line: self.text("toolbar-new-line"),
            new_line_help: self.text("toolbar-new-line-help"),
            delete_line: self.text("toolbar-delete-line"),
            delete_line_help: self.text("toolbar-delete-line-help"),
            import_subtitles: self.text("toolbar-import-subtitles"),
            import_subtitles_help: self.text("toolbar-import-subtitles-help"),
            export_subtitles: self.text("toolbar-export-subtitles"),
            export_subtitles_help: self.text("toolbar-export-subtitles-help"),

            frame_label: self.text("frame-label"),
            frame_position: self.text("frame-position"),
            frame_playing: self.text("frame-playing"),
            frame_paused: self.text("frame-paused"),
            timeline_label: self.text("timeline-label"),
            frame_description: self.text("frame-description"),
            show_words: self.text("words-show"),
            hide_words: self.text("words-hide"),

            language: next.native_name().to_string(),
            language_current: actual.native_name().to_string(),
            language_announce,
            language_switch: switch,
            menu_settings: self.text("menu-settings"),
            menu_bar_name: self.text("menu-bar-name"),
            menu_interface_language: self.translator.format(
                "menu-interface-language",
                &[("language", Arg::Text(actual.native_name()))],
            ),
            list_captions: self.text("list-captions"),
            playback_position: self.text("playback-position"),
            status_label: self.text("status-label"),
            detail_label: self.text("detail-text-label"),
            detail_help: self.text("detail-text-help"),
            settings_title: self.text("settings-title"),
            close: self.text("close"),
            section_media: self.text("section-media"),
            section_frame: self.text("section-frame"),
            section_edit: self.text("section-edit"),
            section_translation: self.text("section-translation"),
            frame_hint: self.text("frame-hint"),
            translation_language: self.translator.format(
                "translation-language",
                &[("language", Arg::Text(&self.nombre_del_idioma_destino()))],
            ),
            translation_tone: self.translator.format(
                "translation-tone",
                &[(
                    "tone",
                    Arg::Text(&self.nombre_del_tono(self.traduccion.tono)),
                )],
            ),
            translation_glossary: self.text("translation-glossary"),
            translation_requirements: self.text("translation-requirements"),
            translation_button: self.translator.format(
                "translation-button",
                &[("language", Arg::Text(&self.nombre_del_idioma_destino()))],
            ),
            translation_progress: self.text("translation-progress"),
            translation_progress_text: self.translator.format(
                "translation-progress-text",
                &[
                    (
                        "done",
                        Arg::Number(i64::try_from(self.traduccion.progreso.0).unwrap_or(0)),
                    ),
                    (
                        "total",
                        Arg::Number(i64::try_from(self.traduccion.progreso.1).unwrap_or(0)),
                    ),
                ],
            ),
            translation_tones: Tono::TODOS
                .iter()
                .map(|tono| self.nombre_del_tono(*tono))
                .collect(),
            translation_empty: self.text("translation-empty"),
        }
    }

    /// El nombre de un tono en el idioma de la interfaz.
    ///
    /// Va aparte del `slug` a propósito: el slug es lo que viaja por el contrato y no se
    /// traduce, y esto es lo que se oye. Un «literario» en la lista de tonos y un `literario`
    /// en el fichero de configuración son el mismo tono dicho de dos formas.
    #[must_use]
    pub fn nombre_del_tono(&self, tono: Tono) -> String {
        self.text(match tono {
            Tono::Formal => "translation-tone-formal",
            Tono::Informal => "translation-tone-informal",
            Tono::Neutral => "translation-tone-neutral",
            Tono::Tecnico => "translation-tone-tecnico",
            Tono::Literario => "translation-tone-literario",
        })
    }
    // ── La traducción ─────────────────────────────────────────────────────────

    /// Lo que hay elegido en la sección de traducción.
    #[must_use]
    pub fn traduccion(&self) -> &EstadoTraduccion {
        &self.traduccion
    }

    /// Cambia el idioma de destino.
    ///
    /// El código vacío no se acepta: un idioma de destino vacío es una petición que el modelo
    /// no puede atender, y dejarlo pasar retrasa el aviso hasta el momento en que se pulsa.
    pub fn set_idioma_destino(&mut self, codigo: &str) {
        if !codigo.trim().is_empty() {
            self.traduccion.idioma_destino = codigo.trim().to_string();
        }
    }

    pub fn set_tono(&mut self, tono: Tono) {
        self.traduccion.tono = tono;
    }

    pub fn set_glosario(&mut self, texto: &str) {
        self.traduccion.glosario = texto.to_string();
    }

    pub fn set_requisitos(&mut self, texto: &str) {
        self.traduccion.requisitos = texto.to_string();
    }

    /// Marca la traducción como empezada, con su número de lotes.
    pub fn empezar_traduccion(&mut self, lotes: usize) {
        self.traduccion.traduciendo = true;
        self.traduccion.progreso = (0, lotes);
        self.fallidas.clear();
    }

    /// Apunta un lote terminado.
    pub fn avanzar_traduccion(&mut self) {
        if self.traduccion.traduciendo {
            self.traduccion.progreso.0 =
                (self.traduccion.progreso.0 + 1).min(self.traduccion.progreso.1);
        }
    }

    /// Da por terminada la traducción, con su recuento.
    ///
    /// Las fallidas se **suman** a las que ya hubiera: un lote que se cae no borra las que
    /// fallaron antes, y perder esa lista sería perder lo único que hay que revisar.
    pub fn terminar_traduccion(&mut self, resumen: &ultra_core::ResumenDeTraduccion) {
        self.fallidas.extend(resumen.fallidas.iter().copied());
        self.traduccion.traduciendo = false;
        self.traduccion.progreso = (resumen.lotes, resumen.lotes);
        let texto = self.translator.format(
            "status-translation-done",
            &[
                (
                    "translated",
                    Arg::Number(i64::try_from(resumen.traducidas).unwrap_or(0)),
                ),
                (
                    "failed",
                    Arg::Number(i64::try_from(resumen.fallidas.len()).unwrap_or(0)),
                ),
            ],
        );
        self.live.publish(texto, Priority::Assertive);
    }

    /// Da por terminada una traducción que **paró**, con el motivo y lo que se llevaba hecho.
    ///
    /// Se cuentan las dos cosas: cuántas líneas quedaron traducidas y por qué paró. Decir solo
    /// «la traducción falló» deja al usuario sin saber si tiene el documento a medias ni si
    /// merece la pena volver a intentarlo.
    pub fn fallar_traduccion(&mut self, resumen: &ultra_core::ResumenDeTraduccion, motivo: &str) {
        self.fallidas.extend(resumen.fallidas.iter().copied());
        self.traduccion.traduciendo = false;
        let texto = self
            .translator
            .format("status-translation-failed", &[("error", Arg::Text(motivo))]);
        self.live.publish(texto, Priority::Assertive);
    }

    /// Escribe el texto de una línea traducida, **solo el texto**.
    ///
    /// Sirve para aplicar lo que llegó del hilo de traducción: el índice puede haberse quedado
    /// fuera si el documento cambió mientras tanto —una línea borrada—, y entonces se descarta
    /// sin más. Es preferible perder una traducción a escribirla en la línea de al lado.
    pub fn escribir_texto(&mut self, indice: usize, texto: &str) {
        if let Some(linea) = self.captions.get_mut(indice) {
            linea.text = texto.to_string();
        }
    }

    /// Las líneas que se quedaron sin traducir.
    #[must_use]
    pub fn fallidas(&self) -> Vec<usize> {
        self.fallidas.iter().copied().collect()
    }

    /// Si una línea concreta falló, para que la lista lo pueda decir.
    #[must_use]
    pub fn fallo_la_linea(&self, indice: usize) -> bool {
        self.fallidas.contains(&indice)
    }

    /// Vacía la lista de fallidas: al traducir otra vez, lo que falló antes ya no aplica.
    pub fn olvidar_fallidas(&mut self) {
        self.fallidas.clear();
    }

    /// El idioma de destino, resuelto: el elegido o, si no hay, el de la interfaz.
    #[must_use]
    pub fn idioma_destino(&self) -> String {
        if !self.traduccion.idioma_destino.is_empty() {
            return self.traduccion.idioma_destino.clone();
        }
        self.translator.language().tag().to_string()
    }

    /// El nombre del idioma de destino, en su idioma: «Español».
    ///
    /// Es lo que se anuncia al llegar al selector: el código no dice nada a quien escucha.
    #[must_use]
    pub fn nombre_del_idioma_destino(&self) -> String {
        let codigo = self.idioma_destino();
        Self::languages()
            .iter()
            .find(|idioma| idioma.tag() == codigo)
            .map_or(codigo, |idioma| idioma.native_name().to_string())
    }
}

/// Las teclas de la aplicación, que **dependen del idioma**.
///
/// No es una manía: Windows cambia los aceleradores con el idioma del sistema y manda la
/// inicial de la palabra en ese idioma. En español «Abrir» es `Ctrl+A` y «seleccionar todo»
/// es `Ctrl+E`; en inglés es al revés. Una aplicación en español que abriera con `Ctrl+O`
/// sería la rara, y quien usa español lo tiene en los dedos.
///
/// Lo que **no** depende del idioma, y por eso no está aquí: el espacio, `Supr` —que es una
/// tecla física y el lector dice en su idioma—, los corchetes, y `Ctrl+N`, porque «Nueva» y
/// «New» empiezan por N en los dos.
///
/// Vive en el modelo, y no en cada interfaz, para decidirlo una vez y probarlo sin GTK ni
/// WinUI: cada interfaz solo traduce un [`Chord`] a su tipo de tecla.
pub mod shortcuts {
    use ultra_i18n::Language;

    /// Algo que la aplicación sabe hacer y que se puede pedir con el teclado.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Action {
        /// Abrir un archivo de medios.
        OpenMedia,
        /// Exportar el `.srt`.
        ExportSrt,
        /// Llevar el foco a la lista de líneas.
        FocusList,
        /// Llevar el foco al texto de la línea elegida.
        FocusText,
        /// Llevar el foco al primer control de la sección de medio.
        FocusMedia,
        /// Llevar el foco a la imagen del fotograma.
        FocusFrame,
        /// Llevar el foco al primer control de la sección de edición.
        FocusEdit,
        /// Llevar el foco a la sección de traducción.
        FocusTranslation,
    }

    /// Qué tecla es, sin depender del juego de teclas de ninguna biblioteca.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Key {
        /// Una letra, en minúscula.
        Letter(char),
        /// Una tecla de función: `F2` es `Function(2)`.
        Function(u8),
        /// Un dígito de la fila de números, del 1 al 9.
        ///
        /// Va aparte de `Letter` porque un dígito no es una letra ni se escribe igual: en
        /// Windows son códigos de tecla distintos (0x31 y no 0x4E), y confundirlos deja el
        /// atajo sin funcionar sin decir nada.
        Digit(u8),
    }

    /// Una tecla con sus modificadores.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Chord {
        pub key: Key,
        pub control: bool,
        pub alt: bool,
    }

    impl Chord {
        const fn ctrl(letter: char) -> Self {
            Self {
                key: Key::Letter(letter),
                control: true,
                alt: false,
            }
        }

        const fn ctrl_alt(letter: char) -> Self {
            Self {
                key: Key::Letter(letter),
                control: true,
                alt: true,
            }
        }

        const fn ctrl_digit(digit: u8) -> Self {
            Self {
                key: Key::Digit(digit),
                control: true,
                alt: false,
            }
        }

        const fn function(number: u8) -> Self {
            Self {
                key: Key::Function(number),
                control: false,
                alt: false,
            }
        }
    }

    /// La tecla de una acción en un idioma.
    ///
    /// El idioma decide solo donde su palabra empieza por otra letra. Añadir un idioma es
    /// añadir sus filas aquí, y la prueba que hay al lado impide que dos acciones del mismo
    /// idioma acaben compartiendo tecla, que es el fallo que este reparto puede tener.
    pub fn chord(language: Language, action: Action) -> Chord {
        // Se compara por la etiqueta y no por la constante: las constantes asociadas no
        // valen como patrón en Rust (E0158 y `#[structural_match]`).
        match (language.tag(), action) {
            // En español manda la inicial española: Abrir y Guardar.
            ("es", Action::OpenMedia) => Chord::ctrl('a'),
            ("es", Action::ExportSrt) => Chord::ctrl('g'),

            // «Otvori» y «Sačuvaj» empiezan por O y por S, así que el serbio usa las mismas
            // que el inglés y no necesita filas propias.
            (_, Action::OpenMedia) => Chord::ctrl('o'),
            (_, Action::ExportSrt) => Chord::ctrl('s'),

            // Ir a un sitio no depende de la palabra: «Lista» y «List» empiezan por L, y
            // `F2` es una tecla de función.
            (_, Action::FocusList) => Chord::ctrl_alt('l'),
            (_, Action::FocusText) => Chord::function(2),

            // Las secciones van numeradas y en el mismo orden en todos los idiomas: un número
            // no se traduce, y reordenarlas por idioma sería una trampa para quien cambia de
            // lengua a menudo. El orden es el del trabajo: medio, fotograma, edición,
            // traducción.
            (_, Action::FocusMedia) => Chord::ctrl_digit(1),
            (_, Action::FocusFrame) => Chord::ctrl_digit(2),
            (_, Action::FocusEdit) => Chord::ctrl_digit(3),
            (_, Action::FocusTranslation) => Chord::ctrl_digit(4),
        }
    }
}
