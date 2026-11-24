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

/// Los idiomas que ofrece la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// Inglés. Es el idioma de origen: todo mensaje nace aquí.
    En,
    /// Serbio en escritura latina.
    Sr,
    /// Español.
    Es,
}

impl Language {
    /// Todos los idiomas, en el orden en que los recorre el botón de cambio.
    pub const ALL: [Language; 3] = [Language::En, Language::Sr, Language::Es];

    /// Etiqueta BCP-47 completa, que es la que entienden Fluent e ICU4X.
    pub fn tag(self) -> &'static str {
        match self {
            Language::En => "en-US",
            Language::Sr => "sr-Latn",
            Language::Es => "es",
        }
    }

    /// Código corto: el que se guarda en `language.txt` y el que se escribe en
    /// la línea de órdenes.
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Sr => "sr",
            Language::Es => "es",
        }
    }

    /// Nombre del idioma **escrito en ese idioma**, para el botón de cambio.
    /// No se traduce nunca: un serbio debe leer «Srpski».
    pub fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Sr => "Srpski",
            Language::Es => "Español",
        }
    }

    /// El idioma siguiente en el ciclo, para el botón que va rotando.
    pub fn next(self) -> Language {
        let all = Language::ALL;
        let position = all.iter().position(|l| *l == self).unwrap_or(0);
        all[(position + 1) % all.len()]
    }

    /// Reconoce un código guardado o escrito a mano.
    pub fn from_code(code: &str) -> Option<Language> {
        match code.trim().to_ascii_lowercase().as_str() {
            "en" => Some(Language::En),
            "sr" => Some(Language::Sr),
            "es" => Some(Language::Es),
            _ => None,
        }
    }

    /// Elige idioma a partir de la configuración regional del sistema.
    ///
    /// Solo se mira el idioma principal: `sr-RS`, `sr-Latn-RS` y `sr` son todos
    /// serbio. Cualquier otra cosa cae en inglés, como en la obra original.
    pub fn from_system_locale(tag: &str) -> Language {
        let primary = tag
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "sr" => Language::Sr,
            "es" => Language::Es,
            _ => Language::En,
        }
    }

    /// El texto de los mensajes de este idioma, incrustado en el binario.
    fn resource(self) -> &'static str {
        match self {
            Language::En => include_str!("../i18n/en-US.ftl"),
            Language::Sr => include_str!("../i18n/sr-Latn.ftl"),
            Language::Es => include_str!("../i18n/es.ftl"),
        }
    }

    /// Compila la colección de mensajes de este idioma.
    fn bundle(self) -> FluentBundle<FluentResource> {
        let language_id: LanguageIdentifier = self
            .tag()
            .parse()
            .expect("las etiquetas BCP-47 del proyecto son válidas");

        let mut bundle = FluentBundle::new(vec![language_id]);

        // Sin las marcas Unicode de aislamiento: la aplicación no mezcla
        // direcciones de escritura y así el lector de pantalla recibe el texto
        // limpio, igual que con el `string.Format` del original.
        bundle.set_use_isolating(false);

        let resource = FluentResource::try_new(self.resource().to_string())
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
            fallback: (language != Language::En).then(|| Language::En.bundle()),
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
pub fn load_saved_language() -> Option<Language> {
    let path = language_file_path()?;
    let contents = fs::read_to_string(path).ok()?;
    Language::from_code(&contents)
}

/// Guarda el idioma elegido.
pub fn save_language(language: Language) -> io::Result<()> {
    let Some(path) = language_file_path() else {
        return Err(io::Error::other(
            "no se pudo determinar la carpeta de configuración del usuario",
        ));
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, language.code())
}

/// La configuración regional del sistema, si se puede averiguar.
///
/// Se pregunta a la plataforma por su API, y **no** se miran variables de entorno:
/// `LANG` y compañía existen en Linux y en macOS, pero Windows no las define, así que
/// mirarlas dejaba la aplicación en inglés en un sistema en español. Esa era la
/// errata: el código pedía la configuración regional de una forma que solo funciona
/// en dos de las tres plataformas y, cuando no la encontraba, caía en inglés sin
/// decir nada.
///
/// En Linux se siguen mirando las variables porque ahí **son** la respuesta: no hay
/// una llamada mejor para preguntarlo, y son las que el escritorio usa para todo lo
/// demás.
pub fn system_locale_tag() -> Option<String> {
    #[cfg(windows)]
    {
        if let Some(tag) = windows_locale_tag() {
            return Some(tag);
        }
    }

    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
}

/// El idioma del usuario según Windows.
///
/// `GetUserDefaultLocaleName` devuelve una etiqueta BCP-47 como `es-MX`, que es
/// justo lo que espera [`Language::from_system_locale`].
///
/// El `unsafe` es obligatorio: es una llamada al sistema. Es seguro porque se le pasa
/// un búfer propio del tamaño que la propia Windows documenta como máximo, y se usan
/// los caracteres que dice haber escrito, nunca más.
#[cfg(windows)]
#[allow(unsafe_code)]
fn windows_locale_tag() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;

    // El nombre de una configuración regional no llega a 85 caracteres; el propio
    // Windows documenta `LOCALE_NAME_MAX_LENGTH`. Se reserva de sobra para no tener
    // que preguntar dos veces.
    let mut buffer = [0u16; 85];
    let escritos = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };

    if escritos <= 0 {
        return None;
    }

    // `escritos` incluye el terminador, así que el texto real son los anteriores.
    let texto = String::from_utf16_lossy(&buffer[..(escritos as usize - 1)]);
    if texto.is_empty() { None } else { Some(texto) }
}

/// Decide el idioma de la aplicación.
///
/// El orden es: lo que pida quien llama, luego lo que el usuario eligió antes,
/// luego el idioma del sistema, y si no hay nada, inglés.
pub fn resolve_language(explicit: Option<Language>) -> Language {
    explicit
        .or_else(load_saved_language)
        .or_else(|| system_locale_tag().map(|tag| Language::from_system_locale(&tag)))
        .unwrap_or(Language::En)
}
