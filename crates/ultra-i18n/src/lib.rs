//! # ultra-i18n
//!
//! Internacionalización de Ultra Creative Suite RS.
//!
//! ## Reparto de responsabilidades
//!
//! * **Fluent** gestiona los mensajes. Vive en ficheros `.ftl` con
//!   identificadores estables, y la gramática se queda donde debe: los plurales
//!   del serbio (`one`/`few`/`other`) los resuelve el propio fichero de
//!   traducción, no el código. Es la diferencia principal con la obra original,
//!   que usaba el texto en inglés como clave.
//! * **ICU4X** gestiona los datos locales que no son mensajes: aquí, el formato
//!   de los números según la región.
//!
//! ## Por qué no se muestra nunca un hueco
//!
//! Si a una traducción le falta un mensaje, se recurre al inglés; y si el inglés
//! tampoco lo tuviera, se devuelve el identificador. La aplicación nunca enseña
//! una cadena vacía. Hay una prueba que comprueba que los tres idiomas tienen
//! exactamente los mismos identificadores.

use fluent_bundle::types::FluentNumber;
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_locale::Locale;
use std::fs;
use std::io;
use std::path::PathBuf;
use unic_langid::LanguageIdentifier;

/// Nombre del fichero donde se recuerda la elección de idioma.
///
/// Se conserva el nombre y la carpeta de la obra original a propósito: quien ya
/// usaba la aplicación en Windows mantiene su preferencia al cambiar de versión.
pub const LANGUAGE_FILE: &str = "language.txt";

/// Carpeta de datos de la aplicación dentro del perfil del usuario.
pub const APP_FOLDER: &str = "UltraCaptions";

/// Los idiomas que la aplicación ofrece, en una tabla y con la lista en un solo fichero.
pub mod locales;

/// La tabla de los ficheros de mensajes incrustados, **generada** desde `i18n/idiomas.txt`.
///
/// La escribe `scripts/generar-recursos.ps1`; no se edita a mano. Cubre una fila por idioma
/// de la lista, con `None` mientras ese idioma no tenga traducción.
mod recursos;

/// Las pruebas que atan esa tabla a la lista y al directorio de traducciones.
#[cfg(test)]
mod recursos_pruebas;

/// Las pruebas del idioma guardado y de la lista que ofrece el selector.
#[cfg(test)]
mod guardado_pruebas;

/// Los idiomas que ofrece la aplicación.
///
/// ## Por qué es un valor con constantes y no un enumerado
///
/// Antes era un enumerado de tres variantes, y con los idiomas que vienen —76— eso no se
/// sostiene: cada idioma nuevo sería tocar el enumerado. Ahora es un valor con
/// **constantes asociadas** ([`Language::EN`], [`Language::ES`], [`Language::SR`]), de
/// modo que quien nombra un idioma sigue escribiendo `Language::ES` y el resto del código
/// casi no se entera.
///
/// Lo que **no** se puede hacer con esas constantes es usarlas como patrón de un `match`:
/// Rust no admite constantes asociadas en patrones tal cual (E0158 y
/// [`#[structural_match]`](https://rust-lang.github.io/rfcs/1445-restrict-constants-in-patterns.html)),
/// así que lo que reparte por idioma compara por la etiqueta ([`Language::tag`]): los
/// atajos, en un patrón; y la tabla de mensajes, buscándola.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Language {
    /// Etiqueta BCP-47 completa, la que entienden Fluent e ICU4X. Es también el nombre del
    /// fichero de mensajes y lo que se guarda en `language.txt`: un solo texto que sirve
    /// para todo, en vez de un código corto que había que traducir a etiqueta.
    tag: &'static str,
    /// Nombre escrito **en ese idioma**, el que enseña el selector.
    native_name: &'static str,
}

impl Language {
    /// Inglés. Es el idioma de origen: todo mensaje nace aquí.
    pub const EN: Language = Language {
        tag: "en-US",
        native_name: "English",
    };

    /// Serbio en escritura latina.
    pub const SR: Language = Language {
        tag: "sr-Latn",
        native_name: "Srpski",
    };

    /// Español.
    pub const ES: Language = Language {
        tag: "es",
        native_name: "Español",
    };

    /// Etiqueta BCP-47 completa, que es la que entienden Fluent e ICU4X.
    pub fn tag(self) -> &'static str {
        self.tag
    }

    /// El idioma de un código del registro, **si ya tiene traducción**.
    ///
    /// Es la puerta para los idiomas que llegaron después de las tres constantes: mira la
    /// tabla del registro ([`locales::by_code`]) y exige que haya fichero de mensajes,
    /// porque ofrecer un idioma sin traducir sería ofrecer inglés con otro nombre.
    ///
    /// Los tres de siempre se devuelven como sus constantes y no como un valor nuevo: el
    /// nombre que enseña la aplicación para el serbio es «Srpski», y en la lista del
    /// registro aparece «Srpski (latinica)». Así `from_locale("es")` es exactamente
    /// `Language::ES`, que es lo que comparan las pruebas y lo que espera el traductor.
    pub fn from_locale(code: &str) -> Option<Language> {
        let locale = locales::by_code(code)?;

        match locale.code {
            "en-US" => return Some(Language::EN),
            "sr-Latn" => return Some(Language::SR),
            "es" => return Some(Language::ES),
            _ => {}
        }

        // Un idioma del registro sin fichero todavía no se puede ofrecer.
        recursos::recurso(locale.code)?;

        Some(Language {
            tag: locale.code,
            native_name: locale.native_name,
        })
    }

    /// Los idiomas que la aplicación puede ofrecer **hoy**: los que ya tienen traducción.
    ///
    /// Es la lista del selector, y no los 76 de la lista: un idioma sin `.ftl` aparecería
    /// con su nombre y hablaría en inglés, que es peor que no poder elegirlo. Según se
    /// vayan traduciendo, van entrando solos.
    pub fn available() -> Vec<Language> {
        locales::all()
            .iter()
            .filter_map(|locale| Language::from_locale(locale.code))
            .collect()
    }

    /// Nombre del idioma **escrito en ese idioma**, para el botón de cambio.
    /// No se traduce nunca: un serbio debe leer «Srpski».
    pub fn native_name(self) -> &'static str {
        self.native_name
    }

    /// El idioma siguiente en el ciclo del botón de idioma.
    ///
    /// Recorre **los idiomas que existen hoy** (`Language::available`), no una lista
    /// fija: mientras esto miraba una constante de tres, en alemán el botón decía que
    /// cambiaría a «Srpski», porque el alemán no estaba en esa lista y caía en la
    /// primera posición. Con 74 traducciones, un ciclo de tres no es un ciclo: es un
    /// error que solo se nota en el idioma que no lo dice.
    ///
    /// El orden del ciclo es el del registro, que es el mismo que enseña el selector.
    pub fn next(self) -> Language {
        let all = Language::available();
        if all.is_empty() {
            // No puede pasar —el inglés siempre tiene fichero—, pero un ciclo sin
            // elementos no debe dividir por cero: se queda donde está.
            return self;
        }
        let position = all.iter().position(|l| *l == self).unwrap_or(0);
        all[(position + 1) % all.len()]
    }

    /// Reconoce un **código corto**: el de los `language.txt` de antes y el de la línea
    /// de órdenes.
    ///
    /// **Es legado.** Está para leer los archivos escritos cuando la aplicación tenía tres
    /// idiomas y guardaba `en`, `sr` o `es`. Lo que se escribe hoy es la etiqueta
    /// ([`Language::tag`]) y quien la lee es [`Language::from_locale`]. Su limpieza
    /// pendiente es borrarlo el día que no queden ficheros con la forma vieja; mientras
    /// tanto, quitarlo dejaría sin idioma a quien ya usaba la aplicación.
    pub fn from_code(code: &str) -> Option<Language> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Language::EN),
            "sr" => Some(Language::SR),
            "es" => Some(Language::ES),
            _ => None,
        }
    }

    /// Elige idioma a partir de la configuración regional del sistema.
    ///
    /// Solo se mira el idioma principal: `sr-RS`, `sr-Latn-RS` y `sr` son todos
    /// serbio. Cualquier otra cosa cae en inglés, como en la obra original.
    ///
    /// Para recorrer una **lista** de preferencias hay que usar
    /// [`Language::try_from_system_locale`]: esta función no distingue «es inglés»
    /// de «no lo tengo», y con una lista esa diferencia importa.
    pub fn from_system_locale(tag: &str) -> Language {
        Self::try_from_system_locale(tag).unwrap_or(Language::EN)
    }

    /// Elige idioma a partir de una etiqueta, si está en el catálogo.
    ///
    /// Devuelve `None` cuando el idioma no es ninguno de los que hay traducidos, que
    /// es lo que permite distinguir «el sistema está en inglés» de «el sistema está
    /// en un idioma que no tengo». Con una sola etiqueta daba igual; con una lista de
    /// preferencias, no: hay que poder pasar a la siguiente.
    ///
    /// Mira el **idioma principal** de la etiqueta y lo busca en el registro, exigiendo
    /// fichero de mensajes: así un Windows en alemán arranca en alemán y no en inglés.
    /// Los tres idiomas de siempre se devuelven como sus constantes, para que
    /// `from_system_locale("sr_RS")` siga siendo exactamente `Language::SR`.
    pub fn try_from_system_locale(tag: &str) -> Option<Language> {
        let primary = tag
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if primary.is_empty() {
            return None;
        }
        match primary.as_str() {
            "en" => return Some(Language::EN),
            "sr" => return Some(Language::SR),
            "es" => return Some(Language::ES),
            _ => {}
        }
        // Los idiomas que llegaron después: se busca el principal en el registro.
        // El orden del registro decide cuando hay varios con el mismo principal —
        // portugués solo tiene «pt-BR», y chino solo «zh-CN»—, y `from_locale` exige
        // que el idioma tenga fichero, que es la misma condición de siempre.
        locales::all()
            .iter()
            .filter(|locale| {
                locale
                    .code
                    .split(['-', '_'])
                    .next()
                    .is_some_and(|parte| parte == primary)
            })
            .find_map(|locale| Language::from_locale(locale.code))
    }

    /// El texto de los mensajes de este idioma, incrustado en el binario.
    ///
    /// `None` mientras el idioma no tenga traducción: la tabla cubre los idiomas de la lista,
    /// pero solo trae texto de los que ya tienen fichero.
    fn resource(self) -> Option<&'static str> {
        recursos::recurso(self.tag())
    }

    /// Compila la colección de mensajes de este idioma.
    fn bundle(self) -> FluentBundle<FluentResource> {
        // Un idioma sin fichero se presenta **entero** en inglés, y no a medias: una
        // interfaz mezclada se oye peor que una entera en otro idioma. Es la red que queda
        // debajo de «un idioma solo aparece cuando está completo».
        let Some(texto) = self.resource() else {
            // El inglés es el idioma de origen, así que de él no se puede recurrir a otro:
            // si le falta su fichero se dice, en vez de llamarse a sí misma sin fin.
            assert_ne!(
                self,
                Language::EN,
                "falta el fichero de mensajes del inglés, que es el idioma de origen"
            );
            return Language::EN.bundle();
        };

        let language_id: LanguageIdentifier = self
            .tag()
            .parse()
            .expect("las etiquetas BCP-47 del proyecto son válidas");

        let mut bundle = FluentBundle::new(vec![language_id]);

        // Sin las marcas Unicode de aislamiento: la aplicación no mezcla
        // direcciones de escritura y así el lector de pantalla recibe el texto
        // limpio, igual que con el `string.Format` del original.
        bundle.set_use_isolating(false);

        let resource = FluentResource::try_new(texto.to_string())
            .expect("los ficheros .ftl del proyecto son sintácticamente válidos");
        bundle
            .add_resource(resource)
            .expect("los ficheros .ftl del proyecto no tienen mensajes duplicados");

        bundle
    }
}

/// Un valor que se interpola en un mensaje.
///
/// Se evita exponer los tipos de Fluent a quien usa este crate.
#[derive(Debug, Clone, Copy)]
pub enum Arg<'a> {
    /// Texto literal, como un nombre de fichero.
    Text(&'a str),
    /// Un número. Va a Fluent como número, no como texto, para que los
    /// selectores de plural puedan elegir la forma correcta.
    Number(i64),
}

/// Traduce los mensajes de la aplicación a un idioma.
pub struct Translator {
    language: Language,
    primary: FluentBundle<FluentResource>,
    fallback: Option<FluentBundle<FluentResource>>,
}

impl Translator {
    /// Crea el traductor de un idioma.
    pub fn new(language: Language) -> Self {
        Self {
            language,
            primary: language.bundle(),
            // El inglés se guarda aparte para poder recurrir a él cuando falte
            // una traducción.
            fallback: (language != Language::EN).then(|| Language::EN.bundle()),
        }
    }

    /// El idioma que se está usando.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Un mensaje sin valores interpolados.
    pub fn text(&self, id: &str) -> String {
        self.format(id, &[])
    }

    /// Un mensaje con valores interpolados.
    pub fn format(&self, id: &str, args: &[(&str, Arg<'_>)]) -> String {
        let args = build_args(args);
        let args = Some(&args);

        if let Some(value) = format_in(&self.primary, id, args) {
            return value;
        }
        if let Some(fallback) = &self.fallback
            && let Some(value) = format_in(fallback, id, args)
        {
            return value;
        }
        // Último recurso: el identificador, que al menos dice qué falta.
        id.to_string()
    }

    /// Un mensaje en plural a partir de un recuento.
    ///
    /// Se pasan **dos** valores, y no es un capricho:
    ///
    /// * `$count`, como número, para que Fluent elija la forma del plural;
    /// * `$count_text`, ya formateado por ICU4X, que es el que se escribe.
    ///
    /// Hace falta porque el formateador de números que trae Fluent no lleva
    /// datos de región: escribiría `1234` donde en español se escribe `1.234`.
    /// Se comprobó al escribir las pruebas. El propio proyecto Fluent anuncia
    /// que sacará el formato de números del motor de mensajes, así que este
    /// reparto es además el camino que ellos mismos prevén.
    ///
    /// Las plantillas de los mensajes usan `{ $count }` para elegir la rama y
    /// `{ $count_text }` para escribir el número.
    pub fn plural(&self, id: &str, count: usize, others: &[(&str, Arg<'_>)]) -> String {
        let count = i64::try_from(count).unwrap_or(i64::MAX);
        let count_text = self.format_number(count);

        let mut args = Vec::with_capacity(others.len() + 2);
        args.push(("count", Arg::Number(count)));
        args.push(("count_text", Arg::Text(&count_text)));
        args.extend_from_slice(others);

        self.format(id, &args)
    }

    /// Formatea un número según la región, con ICU4X.
    ///
    /// Los mensajes que llevan un número interpolado ya lo formatean a través
    /// de Fluent; esto es para los números que se muestran sueltos.
    pub fn format_number(&self, value: i64) -> String {
        let Ok(locale) = self.language.tag().parse::<Locale>() else {
            return value.to_string();
        };
        let Ok(formatter) = DecimalFormatter::try_new(locale.into(), Default::default()) else {
            return value.to_string();
        };
        formatter.format(&Decimal::from(value)).to_string()
    }
}

/// Da formato a un mensaje concreto dentro de una colección, si existe.
fn format_in(
    bundle: &FluentBundle<FluentResource>,
    id: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let message = bundle.get_message(id)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    Some(
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned(),
    )
}

/// Convierte los argumentos del proyecto en los de Fluent.
fn build_args<'a>(args: &[(&'a str, Arg<'a>)]) -> FluentArgs<'a> {
    let mut map = FluentArgs::new();
    for (name, value) in args {
        let value = match value {
            Arg::Text(text) => FluentValue::from(*text),
            Arg::Number(number) => FluentValue::Number(FluentNumber::from(*number)),
        };
        map.set(*name, value);
    }
    map
}

/// Ruta del fichero donde se guarda el idioma elegido.
///
/// En Windows es `%LOCALAPPDATA%\UltraCaptions\language.txt`, la misma ruta que
/// usaba la obra original. En Linux se sigue el estándar del escritorio:
/// `$XDG_CONFIG_HOME/UltraCaptions/language.txt`, con `~/.config` por defecto.
pub fn language_file_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);

    #[cfg(not(windows))]
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };

    Some(base.join(APP_FOLDER).join(LANGUAGE_FILE))
}

/// Lee el idioma que el usuario eligió la última vez.
///
/// Acepta las dos formas que hay escritas en el disco: la **etiqueta** del registro
/// (`en-US`, `sr-Latn`, `de`), que es lo que se escribe desde que hay selector, y el
/// **código corto** de antes (`en`, `sr`, `es`), que es lo que tienen los ficheros de
/// quien ya usaba la aplicación. Si no se reconoce ninguna, devuelve `None` y se sigue
/// con el idioma del sistema, que es lo que hacía antes.
pub fn load_saved_language() -> Option<Language> {
    let path = language_file_path()?;
    let contents = fs::read_to_string(path).ok()?;
    language_from_saved(&contents)
}

/// Traduce el contenido de `language.txt` al idioma que representa.
///
/// Está aparte de la lectura del fichero para poder probarlo sin escribir en el disco de
/// nadie.
///
/// Que acepte dos formas es un **puente, no una deuda**: [`Language::from_code`] es legado
/// y su limpieza pendiente es borrarlo cuando no queden `language.txt` con la forma
/// vieja —no quitar esta llamada—; lo que se escribe hoy es siempre la etiqueta.
pub(crate) fn language_from_saved(contents: &str) -> Option<Language> {
    let code = contents.trim();
    Language::from_code(code).or_else(|| Language::from_locale(code))
}

/// Guarda el idioma elegido.
///
/// Se guarda siempre la **etiqueta** del registro (`en-US`, `sr-Latn`, `es`, `de`): el
/// mismo texto es el código BCP-47, el nombre del fichero de mensajes y lo que se escribe
/// aquí, así que no hace falta traducir entre formas ni ramificar. Un archivo viejo con
/// `en` se sigue leyendo; el siguiente guardado ya escribe `en-US`, y da igual, porque
/// leer acepta las dos.
pub fn save_language(language: Language) -> io::Result<()> {
    let Some(path) = language_file_path() else {
        return Err(io::Error::other(
            "no se pudo determinar la carpeta de configuración del usuario",
        ));
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, language.tag())
}

/// Las lenguas que el sistema prefiere para la interfaz, **en orden**.
///
/// Se pregunta a la plataforma por su API, y **no** se miran variables de entorno:
/// `LANG` y compañía existen en Linux y en macOS, pero Windows no las define, así que
/// mirarlas dejaba la aplicación en inglés en un sistema en español. Esa era la
/// errata: el código pedía la configuración regional de una forma que solo funciona
/// en dos de las tres plataformas y, cuando no la encontraba, caía en inglés sin
/// decir nada.
///
/// Devolver una **lista** y no un solo valor importa. En Windows el usuario tiene
/// varias lenguas de interfaz, y la primera puede no estar traducida: si el sistema
/// dice «francés, español» y solo se mira la primera, se acaba en inglés **teniendo
/// español disponible**. Se recorre la lista y se usa la primera que exista.
///
/// En Linux se siguen mirando las variables porque ahí **son** la respuesta: no hay
/// una llamada mejor para preguntarlo, y son las que el escritorio usa para todo lo
/// demás.
pub fn system_locale_tags() -> Vec<String> {
    #[cfg(windows)]
    {
        let tags = windows_locale_tags();
        if !tags.is_empty() {
            return tags;
        }
    }

    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
        .into_iter()
        .collect()
}

/// La primera configuración regional que declare el sistema.
///
/// Se conserva porque es lo que se quiere cuando solo interesa saber *algo* del
/// sistema, como en una traza. Para elegir idioma, usar [`system_locale_tags`].
pub fn system_locale_tag() -> Option<String> {
    system_locale_tags().into_iter().next()
}

/// Las lenguas de interfaz que prefiere el usuario, en orden.
///
/// `GetUserPreferredUILanguages` devuelve una lista como `es-MX`, `es-ES`, `en-US`:
/// en este equipo, el español de México con el de España detrás y el inglés como
/// último recurso. Esa lista ya viene con los respaldos resueltos por Windows, así
/// que recorrerla en orden es exactamente lo que hay que hacer.
///
/// El `unsafe` es obligatorio: son llamadas al sistema. Son seguras porque se usan
/// dos veces —la primera para preguntar el tamaño, la segunda para pedir el
/// contenido— con un búfer propio de ese tamaño, y nunca se lee más allá.
#[cfg(windows)]
#[allow(unsafe_code)]
fn windows_locale_tags() -> Vec<String> {
    use windows_sys::Win32::Globalization::GetUserPreferredUILanguages;

    /// El identificador pide nombres de lengua, no identificadores numéricos.
    const MUI_LANGUAGE_NAME: u32 = 0x8;

    let mut cuenta: u32 = 0;
    let mut tamano: u32 = 0;

    // Primera llamada: solo para saber cuánto ocupa la lista.
    let sondeo = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &raw mut cuenta,
            std::ptr::null_mut(),
            &raw mut tamano,
        )
    };
    if sondeo == 0 || tamano == 0 {
        return Vec::new();
    }

    let mut buffer = vec![0u16; tamano as usize];
    let listo = unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &raw mut cuenta,
            buffer.as_mut_ptr(),
            &raw mut tamano,
        )
    };
    if listo == 0 {
        return Vec::new();
    }

    // La lista viene con un terminador nulo tras cada nombre, y otro al final.
    buffer
        .split(|caracter| *caracter == 0)
        .filter(|nombre| !nombre.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

/// Decide el idioma de la aplicación.
///
/// El orden es: lo que pida quien llama, luego lo que el usuario eligió antes, luego
/// **la primera lengua del sistema que esté en el catálogo**, y si no hay ninguna,
/// inglés.
///
/// Se recorre la lista del sistema en orden en vez de mirar solo la primera: si el
/// usuario prefiere un idioma que no está traducido pero tiene otro detrás que sí, se
/// usa ese. Mirar solo la primera acababa en inglés teniendo traducción disponible.
pub fn resolve_language(explicit: Option<Language>) -> Language {
    explicit
        .or_else(load_saved_language)
        .or_else(|| {
            system_locale_tags()
                .iter()
                .find_map(|tag| Language::try_from_system_locale(tag))
        })
        .unwrap_or(Language::EN)
}
