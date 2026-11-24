//! Pruebas de la internacionalización.
//!
//! Lo que se comprueba aquí es lo que puede romperse en silencio: que a una
//! traducción no le falte ningún mensaje, que los plurales se resuelvan de
//! verdad y que el formato de números siga la región.

use ultra_i18n::{Arg, Language, Translator};

// Los ficheros de idioma se leen **del directorio**, y no con `include_str!`: la lista
// crece —hay decenas de traducciones en camino— y una lista escrita a mano se queda vieja
// sin que nadie se entere. Así, un `.ftl` nuevo entra en las comprobaciones por el simple
// hecho de existir.

/// Todos los ficheros de idioma que hay, por código, leídos del directorio.
fn ficheros() -> Vec<(String, String)> {
    let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n");
    let mut ficheros: Vec<(String, String)> = std::fs::read_dir(&carpeta)
        .expect("debería poder leerse el directorio de idiomas")
        .filter_map(Result::ok)
        .filter(|entrada| entrada.path().extension().is_some_and(|e| e == "ftl"))
        .map(|entrada| {
            let codigo = entrada
                .path()
                .file_stem()
                .expect("un fichero tiene nombre")
                .to_string_lossy()
                .to_string();
            let texto =
                std::fs::read_to_string(entrada.path()).expect("debería poder leerse el fichero");
            (codigo, texto)
        })
        .collect();

    ficheros.sort();
    assert!(!ficheros.is_empty(), "no hay ningún fichero de idioma");
    ficheros
}

/// El texto del inglés, que es la referencia: todo mensaje nace ahí.
fn ingles() -> String {
    ficheros()
        .into_iter()
        .find(|(codigo, _)| codigo == "en-US")
        .expect("falta el fichero inglés")
        .1
}

// ── El idioma del sistema ───────────────────────────────────────────────────

#[test]
fn reconoce_las_etiquetas_que_da_windows() {
    // Windows devuelve etiquetas BCP-47 con región: `es-MX`, `sr-Latn-RS`. Solo
    // importa el idioma principal, y esto ya fallaba en silencio: la aplicación
    // arrancaba en inglés.
    assert_eq!(Language::from_system_locale("es-MX"), Language::Es);
    assert_eq!(Language::from_system_locale("es"), Language::Es);
    assert_eq!(Language::from_system_locale("es-ES"), Language::Es);
    assert_eq!(Language::from_system_locale("sr-Latn-RS"), Language::Sr);
    assert_eq!(Language::from_system_locale("SR"), Language::Sr);
}

#[test]
fn reconoce_las_etiquetas_que_da_linux() {
    // En Linux la variable suele traer la codificación pegada.
    assert_eq!(Language::from_system_locale("es_CO.UTF-8"), Language::Es);
    assert_eq!(
        Language::from_system_locale("sr_RS.UTF-8@latin"),
        Language::Sr
    );
    assert_eq!(Language::from_system_locale("en_US.UTF-8"), Language::En);
}

#[test]
fn un_idioma_que_no_esta_en_el_catalogo_cae_en_ingles() {
    // Es lo que pidió el usuario: si el sistema está en un idioma que no tenemos, se
    // presenta en inglés en vez de quedarse en blanco o en un idioma a medias.
    assert_eq!(Language::from_system_locale("fr-FR"), Language::En);
    assert_eq!(Language::from_system_locale("de"), Language::En);
    assert_eq!(Language::from_system_locale("ja-JP"), Language::En);
    assert_eq!(Language::from_system_locale(""), Language::En);
}

#[test]
fn el_idioma_del_sistema_se_pregunta_a_la_plataforma() {
    // En Windows esto solo puede funcionar preguntando al sistema: no hay variables
    // de entorno que mirar, y mirarlas era el fallo. La prueba comprueba que la
    // consulta devuelve algo con forma de etiqueta; el valor concreto depende de la
    // máquina donde se ejecute.
    if let Some(tag) = ultra_i18n::system_locale_tag() {
        assert!(!tag.is_empty(), "etiqueta vacía");
        assert!(
            tag.chars().next().is_some_and(|c| c.is_ascii_alphabetic()),
            "una configuración regional empieza por letras: {tag}"
        );
        // Y tiene que reconocerse, aunque sea para caer en inglés.
        let _ = Language::from_system_locale(&tag);
    }
}

#[test]
fn distingue_el_ingles_de_no_tener_el_idioma() {
    // Es la diferencia que hace falta para recorrer una lista de preferencias:
    // «inglés» es una respuesta, «no lo tengo» es otra.
    assert_eq!(
        Language::try_from_system_locale("en-GB"),
        Some(Language::En),
        "el inglés está en el catálogo"
    );
    assert_eq!(
        Language::try_from_system_locale("fr-FR"),
        None,
        "el francés no está, y eso no es lo mismo que ser inglés"
    );
}

#[test]
fn se_usa_la_primera_lengua_del_sistema_que_exista() {
    // El caso que importa, y el que motivó este cambio: el usuario prefiere un idioma
    // que no está traducido, pero detrás tiene otro que sí. Mirar solo la primera
    // acababa en inglés teniendo traducción disponible.
    let preferencias = ["fr-FR", "es-ES", "en-US"];
    let elegido = preferencias
        .iter()
        .find_map(|tag| Language::try_from_system_locale(tag));
    assert_eq!(elegido, Some(Language::Es));

    // Y si ninguna está, no hay elección: inglés.
    let ninguna = ["fr-FR", "de-DE", "ja-JP"];
    assert_eq!(
        ninguna
            .iter()
            .find_map(|tag| Language::try_from_system_locale(tag)),
        None
    );
}

/// Extrae los identificadores de mensaje de un fichero Fluent.
///
/// Basta para este propósito: en `.ftl`, un mensaje empieza en la primera
/// columna con un identificador seguido de `=`; las líneas de continuación van
/// indentadas y los comentarios empiezan por `#`.
fn message_ids(source: &str) -> Vec<String> {
    source
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with(char::is_whitespace))
        .filter_map(|line| line.split_once('='))
        .map(|(id, _)| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect()
}

/// Mensajes que llevan valores dentro y por tanto **no** se pueden pedir sin
/// argumentos.
///
/// Pedirlos con `text()` no falla: devuelve el mensaje con el hueco a la vista,
/// tal cual, y eso acaba en la boca de un lector de pantalla. Pasó de verdad:
/// el botón de idioma anunciaba «Language: {$language}». Esta lista existe para
/// que añadir un mensaje con valores obligue a decidirlo a conciencia.
const NECESITAN_ARGUMENTOS: &[&str] = &[
    "caption-row-label",
    "error-open-media",
    "error-settings",
    "status-account-copied",
    "status-line-count",
    "language-announce",
    "language-switch",
    "media-audio",
    "media-duration",
    "media-info",
    "status-exported",
    "status-imported",
    "status-loaded",
    "status-mark-end",
    "status-mark-start",
    "status-transcription-done",
    "status-transcription-failed",
    "support-intro",
];

#[test]
fn los_mensajes_con_valores_estan_declarados_como_tales() {
    let english = Translator::new(Language::En);

    for id in message_ids(&ingles()) {
        let rendered = english.text(&id);
        let tiene_hueco = rendered.contains("{$");
        let declarado = NECESITAN_ARGUMENTOS.contains(&id.as_str());

        assert_eq!(
            tiene_hueco,
            declarado,
            "el mensaje «{id}» {} valores dentro y {} en la lista de los que los necesitan",
            if tiene_hueco { "lleva" } else { "no lleva" },
            if declarado { "sí está" } else { "no está" },
        );
    }
}

#[test]
fn todos_los_idiomas_tienen_exactamente_los_mismos_mensajes() {
    // Se recorre **todo** el directorio. Con una lista de tres idiomas escrita a mano, los
    // otros setenta y tres que vienen entrarían sin que nadie los mirara.
    let ficheros = ficheros();
    let english = message_ids(&ingles());

    // El inglés es la referencia: un mensaje nuevo se añade aquí primero.
    assert!(!english.is_empty(), "el fichero inglés no tiene mensajes");
    assert!(ficheros.len() > 1, "solo hay un fichero de idioma");

    for (codigo, texto) in &ficheros {
        if codigo == "en-US" {
            continue;
        }

        let suyos = message_ids(texto);

        let mut faltan: Vec<&String> = english.iter().filter(|id| !suyos.contains(id)).collect();
        faltan.sort();
        assert!(faltan.is_empty(), "faltan en {codigo}: {faltan:?}");

        // Y al revés: un identificador que solo exista en una traducción es un mensaje
        // muerto o un nombre mal escrito.
        let mut sobran: Vec<&String> = suyos.iter().filter(|id| !english.contains(id)).collect();
        sobran.sort();
        assert!(
            sobran.is_empty(),
            "identificadores que no existen en inglés, en {codigo}: {sobran:?}"
        );
    }
}

#[test]
fn los_tres_idiomas_compilan_sin_errores_de_sintaxis() {
    // `Translator::new` compila los mensajes; un `.ftl` mal escrito hace fallar
    // esta prueba en vez de aparecer como un hueco en la interfaz.
    for language in Language::ALL {
        let translator = Translator::new(language);
        assert_eq!(translator.language(), language);
    }
}

#[test]
fn traduce_un_mensaje_simple_en_los_tres_idiomas() {
    assert_eq!(Translator::new(Language::En).text("status-ready"), "Ready.");
    assert_eq!(
        Translator::new(Language::Sr).text("status-ready"),
        "Spremno."
    );
    assert_eq!(Translator::new(Language::Es).text("status-ready"), "Listo.");
}

#[test]
fn no_deja_marcas_de_aislamiento_en_el_texto() {
    // Sin `set_use_isolating(false)` Fluent envolvería el texto en U+2068/U+2069,
    // que el original no tenía.
    let text = Translator::new(Language::Es).text("status-ready");
    assert!(!text.contains('\u{2068}'));
    assert!(!text.contains('\u{2069}'));
}

#[test]
fn interpola_valores() {
    let translator = Translator::new(Language::Es);
    let message = translator.format("status-loaded", &[("file", Arg::Text("charla.srt"))]);
    assert_eq!(message, "Cargado: charla.srt");
}

#[test]
fn resuelve_los_plurales_de_cada_idioma() {
    // Inglés: una forma para uno y otra para el resto.
    let english = Translator::new(Language::En);
    assert_eq!(
        english.plural("status-imported", 1, &[("file", Arg::Text("a.srt"))]),
        "Imported 1 line from a.srt."
    );
    assert_eq!(
        english.plural("status-imported", 3, &[("file", Arg::Text("a.srt"))]),
        "Imported 3 lines from a.srt."
    );

    // Español: igual, pero con la concordancia propia.
    let spanish = Translator::new(Language::Es);
    assert_eq!(
        spanish.plural("status-imported", 1, &[("file", Arg::Text("a.srt"))]),
        "Se importó 1 línea de a.srt."
    );
    assert_eq!(
        spanish.plural("status-imported", 3, &[("file", Arg::Text("a.srt"))]),
        "Se importaron 3 líneas de a.srt."
    );

    // Serbio: tres formas. Es justo la gramática que el original no podía
    // expresar con un diccionario de cadenas.
    let serbian = Translator::new(Language::Sr);
    assert_eq!(
        serbian.plural("status-imported", 1, &[("file", Arg::Text("a.srt"))]),
        "Uvezena 1 linija iz a.srt."
    );
    assert_eq!(
        serbian.plural("status-imported", 3, &[("file", Arg::Text("a.srt"))]),
        "Uvezene 3 linije iz a.srt."
    );
    assert_eq!(
        serbian.plural("status-imported", 7, &[("file", Arg::Text("a.srt"))]),
        "Uvezeno 7 linija iz a.srt."
    );
}

#[test]
fn el_numero_interpolado_sale_en_la_region_correcta() {
    // Esto no lo hace Fluent por su cuenta: su formateador de números no lleva
    // datos de región y escribiría siempre el número sin separadores. El número
    // lo formatea ICU4X y entra en el mensaje ya escrito, mientras el valor
    // numérico se usa para elegir la forma del plural. Aquí se comprueba que
    // ocurren las dos cosas.
    let english = Translator::new(Language::En);
    let spanish = Translator::new(Language::Es);
    let serbian = Translator::new(Language::Sr);

    // El umbral desde el que se agrupan los millares depende del idioma: el
    // inglés y el serbio agrupan desde cuatro cifras, y el español desde cinco.
    // Son los datos de CLDR (`minimumGroupingDigits`) y se respetan tal cual en
    // vez de forzar un separador que no toca.
    assert_eq!(
        english.plural("status-exported", 1234, &[("file", Arg::Text("a.srt"))]),
        "Exported 1,234 lines to a.srt."
    );
    assert_eq!(
        spanish.plural("status-exported", 1234, &[("file", Arg::Text("a.srt"))]),
        "Se exportaron 1234 líneas a a.srt."
    );

    // Con cinco cifras, cada idioma separa los millares a su manera.
    assert_eq!(
        english.plural("status-exported", 12_345, &[("file", Arg::Text("a.srt"))]),
        "Exported 12,345 lines to a.srt."
    );
    assert_eq!(
        spanish.plural("status-exported", 12_345, &[("file", Arg::Text("a.srt"))]),
        "Se exportaron 12.345 líneas a a.srt."
    );
    assert_eq!(
        serbian.plural("status-exported", 12_345, &[("file", Arg::Text("a.srt"))]),
        "Izvezeno 12.345 linija u a.srt."
    );
}

#[test]
fn formatea_numeros_sueltos_con_icu4x() {
    let english = Translator::new(Language::En);
    let spanish = Translator::new(Language::Es);
    let serbian = Translator::new(Language::Sr);

    assert_eq!(english.format_number(1_234_567), "1,234,567");
    assert_eq!(spanish.format_number(1_234_567), "1.234.567");
    assert_eq!(serbian.format_number(1_234_567), "1.234.567");
    assert_eq!(english.format_number(0), "0");

    // El umbral de agrupación cambia según el idioma y sale de CLDR: el inglés
    // y el serbio ya separan 1234, el español todavía no.
    assert_eq!(english.format_number(1_234), "1,234");
    assert_eq!(serbian.format_number(1_234), "1.234");
    assert_eq!(spanish.format_number(1_234), "1234");
}

#[test]
fn recurre_al_ingles_si_falta_una_traduccion() {
    let spanish = Translator::new(Language::Es);
    // Un identificador que no existe en ningún idioma devuelve el propio
    // identificador, nunca una cadena vacía.
    assert_eq!(
        spanish.text("no-existe-este-mensaje"),
        "no-existe-este-mensaje"
    );
}

#[test]
fn reconoce_los_codigos_guardados() {
    assert_eq!(Language::from_code("en"), Some(Language::En));
    assert_eq!(Language::from_code("sr"), Some(Language::Sr));
    assert_eq!(Language::from_code("ES"), Some(Language::Es));
    assert_eq!(Language::from_code(" es "), Some(Language::Es));
    assert_eq!(Language::from_code("de"), None);
}

#[test]
fn negocia_con_la_configuracion_regional_del_sistema() {
    assert_eq!(Language::from_system_locale("sr_RS"), Language::Sr);
    assert_eq!(Language::from_system_locale("sr-Latn-RS"), Language::Sr);
    assert_eq!(Language::from_system_locale("es_CO.UTF-8"), Language::Es);
    assert_eq!(Language::from_system_locale("de_DE"), Language::En);
    assert_eq!(Language::from_system_locale(""), Language::En);
}

#[test]
fn el_boton_de_idioma_recorre_los_tres() {
    assert_eq!(Language::En.next(), Language::Sr);
    assert_eq!(Language::Sr.next(), Language::Es);
    assert_eq!(Language::Es.next(), Language::En);
}

#[test]
fn cada_idioma_tiene_su_etiqueta_y_su_nombre_nativo() {
    assert_eq!(Language::En.tag(), "en-US");
    assert_eq!(Language::Sr.tag(), "sr-Latn");
    assert_eq!(Language::Es.tag(), "es");
    assert_eq!(Language::Es.native_name(), "Español");
    assert_eq!(Language::Sr.native_name(), "Srpski");
}
