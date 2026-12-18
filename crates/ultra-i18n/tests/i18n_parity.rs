//! Pruebas de la internacionalización.
//!
//! Lo que se comprueba aquí es lo que puede romperse en silencio: que a una
//! traducción no le falte ningún mensaje, que los plurales se resuelvan de
//! verdad y que el formato de números siga la región.

use std::collections::BTreeMap;

use fluent_syntax::ast;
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
    assert_eq!(Language::from_system_locale("es-MX"), Language::ES);
    assert_eq!(Language::from_system_locale("es"), Language::ES);
    assert_eq!(Language::from_system_locale("es-ES"), Language::ES);
    assert_eq!(Language::from_system_locale("sr-Latn-RS"), Language::SR);
    assert_eq!(Language::from_system_locale("SR"), Language::SR);
}

#[test]
fn reconoce_las_etiquetas_que_da_linux() {
    // En Linux la variable suele traer la codificación pegada.
    assert_eq!(Language::from_system_locale("es_CO.UTF-8"), Language::ES);
    assert_eq!(
        Language::from_system_locale("sr_RS.UTF-8@latin"),
        Language::SR
    );
    assert_eq!(Language::from_system_locale("en_US.UTF-8"), Language::EN);
}

#[test]
fn un_idioma_que_no_esta_en_el_catalogo_cae_en_ingles() {
    // Es lo que pidió el usuario: si el sistema está en un idioma que no tenemos, se
    // presenta en inglés en vez de quedarse en blanco o en un idioma a medias.
    //
    // Los ejemplos son lenguas que NO están en la lista de las 76: el hebreo, el árabe y
    // el persa se quedaron fuera a propósito por escribir de derecha a izquierda. Antes
    // esta prueba usaba el francés, el alemán y el japonés, y dejó de valer el día que
    // esos tres se tradujeron: por eso ahora comprueba lo contrario unas líneas más
    // abajo.
    assert_eq!(Language::from_system_locale("he-IL"), Language::EN);
    assert_eq!(Language::from_system_locale("ar"), Language::EN);
    assert_eq!(Language::from_system_locale("fa-IR"), Language::EN);
    assert_eq!(Language::from_system_locale(""), Language::EN);
}

#[test]
fn un_idioma_traducido_del_sistema_se_reconoce() {
    // El otro lado de la moneda, y el motivo de que `try_from_system_locale` consulte el
    // registro: mientras solo miraba `en`/`sr`/`es`, un Windows en alemán arrancaba en
    // inglés aunque `de.ftl` estuviera ahí desde hace tiempo.
    let aleman = Language::from_locale("de").expect("el alemán tiene fichero");
    let frances = Language::from_locale("fr").expect("el francés tiene fichero");
    let japones = Language::from_locale("ja").expect("el japonés tiene fichero");
    assert_eq!(Language::from_system_locale("de"), aleman);
    assert_eq!(Language::from_system_locale("de-DE"), aleman);
    assert_eq!(Language::from_system_locale("fr-FR"), frances);
    assert_eq!(Language::from_system_locale("ja-JP"), japones);
    // Y las que se resuelven por el idioma principal, aunque la región no coincida:
    // el portugués solo tiene «pt-BR» y el chino solo «zh-CN».
    assert_eq!(Language::from_system_locale("pt_PT").tag(), "pt-BR");
    assert_eq!(Language::from_system_locale("zh-TW").tag(), "zh-CN");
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
        Some(Language::EN),
        "el inglés está en el catálogo"
    );
    assert_eq!(
        Language::try_from_system_locale("fr-FR"),
        Language::from_locale("fr"),
        "el francés está traducido, así que se reconoce"
    );
    assert_eq!(
        Language::try_from_system_locale("he-IL"),
        None,
        "el hebreo no está, y eso no es lo mismo que ser inglés"
    );
}

#[test]
fn se_usa_la_primera_lengua_del_sistema_que_exista() {
    // El caso que importa, y el que motivó este cambio: el usuario prefiere un idioma
    // que no está traducido, pero detrás tiene otro que sí. Mirar solo la primera
    // acababa en inglés teniendo traducción disponible.
    let preferencias = ["he-IL", "es-ES", "en-US"];
    let elegido = preferencias
        .iter()
        .find_map(|tag| Language::try_from_system_locale(tag));
    assert_eq!(elegido, Some(Language::ES));

    // Y si la primera sí está traducida, se queda con ella sin mirar más.
    let primera_valida = ["de-DE", "es-ES", "en-US"];
    assert_eq!(
        primera_valida
            .iter()
            .find_map(|tag| Language::try_from_system_locale(tag)),
        Language::from_locale("de")
    );

    // Y si ninguna está, no hay elección: inglés.
    let ninguna = ["he-IL", "ar-SA", "fa-IR"];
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
    // La fila de la lista: el tiempo y el texto van dentro, y la posición también desde que la
    // fila enseña «3 de 5»: los mismos datos en dos formas, y las dos se piden con valores.
    "caption-row-visible",
    "caption-row-visible-numbered",
    // El botón de guardar del diálogo de formato lleva dentro el formato elegido.
    "dialog-save-as",
    // Las palabras de una línea: el recuento del botón, la palabra con sus tiempos, y el
    // anuncio al desplegar, que lleva el número de línea y las palabras ya compuestas.
    "words-count",
    "words-line",
    "words-announce",
    // El control del fotograma: su nombre lleva el estado dentro, la posición lleva el número
    // y el tiempo, y el estado de pausa lleva el tiempo.
    "frame-label-state",
    "frame-position",
    "frame-paused",
    // El nombre accesible del fotograma: lleva dentro el número y el tiempo, y detrás lo que se
    // puede hacer con él —las flechas y la tecla de describir—.
    "frame-hint",
    // La sección de traducción: los cuatro textos que llevan un dato dentro —el idioma de
    // destino, el tono— y los recuentos del final.
    "translation-language",
    "translation-tone",
    "translation-button",
    "translation-progress-text",
    "status-translation-done",
    "status-translation-failed",
    "list-row-translation-failed",
    // El timeline: la posición con su duración, la posición sola cuando no hay duración, y el
    // nombre accesible del control.
    "timeline-position",
    "timeline-position-only",
    // La descripción del fotograma lleva el tiempo y el texto dentro.
    "frame-description",
    // El recorte lleva el texto dentro: el aviso de que hay más va detrás del texto, no
    // suelto, para que una fila corta y una larga digan cosas distintas sin ambigüedad.
    "list-line-shortened",
    "error-open-media",
    "error-settings",
    "status-line-count",
    "language-announce",
    "language-switch",
    // El submenú del idioma de la interfaz lleva el idioma actual dentro.
    "menu-interface-language",
    "media-audio",
    "media-duration",
    "media-info",
    "status-exported",
    // La exportacion que pierde las palabras lleva el formato dentro: se pide **despues** del
    // mensaje de exito y se combina con el, para que el aviso no sea un segundo anuncio que la
    // region viva descartaria.
    "status-exported-without-words",
    "status-imported",
    "status-loaded",
    "status-mark-end",
    "status-mark-start",
    // La ventana de configuración del servicio de IA: lleva el motivo del fallo.
    "status-transcription-done",
    "status-transcription-failed",
    "settings-unavailable",
    // La ruta donde quedó instalada una herramienta: se anuncia, así que lleva el valor
    // dentro y no se puede pedir sin argumento.
    "settings-ffmpeg-installed",
    "settings-ffmpeg-progress",
    // El corte ajustado a la palabra: se anuncia con el tiempo dentro.
    "status-mark-snapped",
    // El corte ajustado dice ahora también si es el principio o el final, y que el tiempo
    // es un borde de palabra.
    "status-mark-snapped-start",
    "status-mark-snapped-end",
    // El nombre de la variable de entorno dentro del mensaje.
    "settings-api-key-from-env",
    // El destino de la clave: el nombre de la variable o el de la entrada del almacén.
    "settings-api-key-target-env",
    "settings-api-key-target-store",
    // Y si hay clave o no, con ese mismo destino dentro.
    "settings-api-key-present",
    "settings-api-key-absent",
    // La confirmación de borrado lleva el nombre del proveedor dentro.
    "settings-remove-confirm",
    // El salto de sección anuncia el título de la sección, que lleva el número.
    "settings-section-announce",
    // La fila enfocada anuncia su nombre y su posición: tres valores.
    "settings-row-position",
    // El estado de un modelo lleva su nombre dentro, y el de descarga también el porcentaje.
    "settings-model-pending",
    "settings-model-downloading-name",
    "settings-model-ready",
    "settings-model-delete",
    "settings-model-deleted",
    "settings-model-delete-failed",
    // El resultado de probar la conexión: el número de modelos o el motivo del fallo.
    "settings-connection-ok",
    "settings-connection-error",
    // El recuento del descubrimiento: cuántos modelos y cuántos confirmaron algo.
    "settings-discovery-done",
    // Y el motivo, cuando no se pudo completar.
    "settings-discovery-failed",
    // La cadena por habilidad: la habilidad, el modelo, el proveedor y la prioridad, segun
    // el mensaje. Los que no llevan nada dentro no estan aqui.
    "settings-chain-add",
    "settings-chain-empty",
    "settings-chain-row",
    "settings-chain-up",
    "settings-chain-down",
    "settings-chain-remove",
    "settings-chain-capability-changed",
    "settings-chain-model-added",
    "settings-chain-model-removed",
    // El alta de un proveedor, con su identificador dentro.
    "settings-provider-added-cleared",
    // El nombre de la lista de la cadena y el de cada fila: los dos llevan datos dentro.
    "settings-chain-list-name",
    "settings-chain-row-accessible",
    // Lo que pasó al guardar. Los dos que llevan datos dentro; el tercero, el que dice que
    // el servicio no está en marcha, no lleva ninguno y no va en esta lista.
    "settings-saved-reloaded",
    "settings-saved-not-applied",
    // El árbol de secciones: el anuncio lleva dentro el elemento visible.
    "settings-tree-announce",
    // El método de instalación que falló: lleva el método, el motivo y el comando que se intentó.
    "settings-method-failed",
    // El PATH del usuario: la carpeta, y el recuento de entradas antes y después.
    "settings-path-added",
    "settings-path-already",
    "settings-path-failed",
];

#[test]
fn los_mensajes_con_valores_estan_declarados_como_tales() {
    let english = Translator::new(Language::EN);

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

// ── Los huecos de los mensajes ─────────────────────────────────────────────
//
// La prueba de arriba solo mira el inglés: dice qué mensajes llevan valores, no si las
// traducciones conservan el hueco. Y un hueco traducido —«{ $nombre }» donde el inglés
// dice «{ $name }»— no rompe nada visible: Fluent no encuentra el valor, lo deja a la
// vista y el mensaje sale con las llaves dentro. Por eso esta prueba.

/// Los nombres de los valores que pide cada mensaje, por identificador.
///
/// `codigo` solo sirve para que, si un fichero está roto, el error diga cuál.
fn huecos_por_mensaje(codigo: &str, source: &str) -> BTreeMap<String, Vec<String>> {
    let recurso = fluent_syntax::parser::parse(source)
        .unwrap_or_else(|errores| panic!("{codigo}: no es Fluent válido: {errores:?}"));

    let mut por_mensaje = BTreeMap::new();
    for entrada in recurso.body {
        match entrada {
            ast::Entry::Message(mensaje) => {
                let mut huecos = Vec::new();
                if let Some(valor) = mensaje.value {
                    recoger_del_patron(&valor, &mut huecos);
                }
                for atributo in mensaje.attributes {
                    recoger_del_patron(&atributo.value, &mut huecos);
                }
                huecos.sort();
                huecos.dedup();
                por_mensaje.insert(mensaje.id.name.to_string(), huecos);
            }
            // Una entrada que no es Fluent válido no se carga: el mensaje desaparecería de
            // la ventana sin decir nada, así que se trata como un fallo y no como un hueco.
            ast::Entry::Junk { content } => {
                panic!("{codigo}: hay una entrada que no es Fluent válido: {content:?}")
            }
            _ => {}
        }
    }
    por_mensaje
}

fn recoger_del_patron(patron: &ast::Pattern<&str>, huecos: &mut Vec<String>) {
    for elemento in &patron.elements {
        if let ast::PatternElement::Placeable { expression } = elemento {
            recoger_de_la_expresion(expression, huecos);
        }
    }
}

fn recoger_de_la_expresion(expresion: &ast::Expression<&str>, huecos: &mut Vec<String>) {
    match expresion {
        ast::Expression::Select { selector, variants } => {
            recoger_del_inline(selector, huecos);
            for variante in variants {
                recoger_del_patron(&variante.value, huecos);
            }
        }
        ast::Expression::Inline(inline) => recoger_del_inline(inline, huecos),
    }
}

fn recoger_del_inline(inline: &ast::InlineExpression<&str>, huecos: &mut Vec<String>) {
    match inline {
        ast::InlineExpression::VariableReference { id } => huecos.push(id.name.to_string()),
        ast::InlineExpression::Placeable { expression } => {
            recoger_de_la_expresion(expression, huecos);
        }
        // Una función o un término llevan valores dentro de sus argumentos; el nombre de la
        // función no es un hueco. En esta versión del árbol los primeros son obligatorios y
        // los segundos opcionales, y por eso no comparten brazo.
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            recoger_de_los_argumentos(arguments, huecos);
        }
        ast::InlineExpression::TermReference {
            arguments: Some(argumentos),
            ..
        } => recoger_de_los_argumentos(argumentos, huecos),
        _ => {}
    }
}

fn recoger_de_los_argumentos(argumentos: &ast::CallArguments<&str>, huecos: &mut Vec<String>) {
    for posicional in &argumentos.positional {
        recoger_del_inline(posicional, huecos);
    }
    for nombrado in &argumentos.named {
        recoger_del_inline(&nombrado.value, huecos);
    }
}

/// El nombre del valor con la forma con que se escribe en el catálogo.
fn como_hueco(nombre: &str) -> String {
    format!("{{ ${nombre} }}")
}

fn describir_huecos(huecos: &[String]) -> String {
    if huecos.is_empty() {
        return "ninguno".to_string();
    }
    let formas: Vec<String> = huecos.iter().map(|nombre| como_hueco(nombre)).collect();
    formas.join(", ")
}

/// Todos los idiomas llevan los **mismos** huecos que el inglés, ni uno más ni uno menos.
///
/// No basta con que el mensaje exista: si el hueco cambia de nombre, el valor no se
/// sustituye y el mensaje se lee con las llaves dentro. Y como el hueco está dentro de un
/// texto traducido que nadie relee, puede estar así durante meses.
#[test]
fn todos_los_idiomas_llevan_los_mismos_huecos() {
    let referencia = huecos_por_mensaje("en-US", &ingles());
    let mut discrepancias: Vec<String> = Vec::new();

    // Que la referencia no esté vacía: la lista de los que llevan valores se mantiene a mano
    // en esta misma prueba, así que si el lector del árbol dejara de ver los huecos, esto
    // fallaría en vez de dejar pasar la prueba sin comparar nada.
    for id in NECESITAN_ARGUMENTOS {
        let huecos = referencia.get(*id).unwrap_or_else(|| {
            panic!("«{id}» está en la lista de los que llevan valores y el árbol no lo encuentra")
        });
        assert!(
            !huecos.is_empty(),
            "«{id}» está en la lista de los que llevan valores y el árbol no le ve ninguno"
        );
    }

    for (codigo, texto) in ficheros() {
        if codigo == "en-US" {
            continue;
        }
        let traduccion = huecos_por_mensaje(&codigo, &texto);

        for (id, esperados) in &referencia {
            // Si al mensaje le falta del todo, eso lo dice la prueba de los identificadores.
            // Aquí se comparan los huecos de los mensajes que están en los dos sitios.
            let Some(obtenidos) = traduccion.get(id) else {
                continue;
            };
            if obtenidos != esperados {
                discrepancias.push(format!(
                    "{codigo} / {id}: el inglés pide {} y este fichero pide {}",
                    describir_huecos(esperados),
                    describir_huecos(obtenidos),
                ));
            }
        }

        // Al revés también: un mensaje que solo existe en la traducción y lleva valores
        // dentro no tiene con qué compararse, y es una plantilla que nadie decidió.
        for (id, huecos) in &traduccion {
            if referencia.contains_key(id) || huecos.is_empty() {
                continue;
            }
            discrepancias.push(format!(
                "{codigo} / {id}: no está en el inglés y lleva valores dentro ({})",
                describir_huecos(huecos),
            ));
        }
    }

    assert!(
        discrepancias.is_empty(),
        "hay {} mensaje(s) con los huecos cambiados:\n{}",
        discrepancias.len(),
        discrepancias.join("\n"),
    );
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
fn todos_los_idiomas_compilan_sin_errores_de_sintaxis() {
    // `Translator::new` compila los mensajes; un `.ftl` mal escrito hace fallar
    // esta prueba en vez de aparecer como un hueco en la interfaz.
    //
    // Antes recorría `Language::ALL`, que eran tres: cubría tres de los setenta y cuatro.
    for language in Language::available() {
        let translator = Translator::new(language);
        assert_eq!(translator.language(), language, "{}", language.tag());
    }
}

#[test]
fn traduce_un_mensaje_simple_en_los_tres_idiomas() {
    assert_eq!(Translator::new(Language::EN).text("status-ready"), "Ready.");
    assert_eq!(
        Translator::new(Language::SR).text("status-ready"),
        "Spremno."
    );
    assert_eq!(Translator::new(Language::ES).text("status-ready"), "Listo.");
}

#[test]
fn no_deja_marcas_de_aislamiento_en_el_texto() {
    // Sin `set_use_isolating(false)` Fluent envolvería el texto en U+2068/U+2069,
    // que el original no tenía.
    let text = Translator::new(Language::ES).text("status-ready");
    assert!(!text.contains('\u{2068}'));
    assert!(!text.contains('\u{2069}'));
}

#[test]
fn interpola_valores() {
    let translator = Translator::new(Language::ES);
    let message = translator.format("status-loaded", &[("file", Arg::Text("charla.srt"))]);
    assert_eq!(message, "Cargado: charla.srt");
}

#[test]
fn resuelve_los_plurales_de_cada_idioma() {
    // Inglés: una forma para uno y otra para el resto.
    let english = Translator::new(Language::EN);
    assert_eq!(
        english.plural("status-imported", 1, &[("file", Arg::Text("a.srt"))]),
        "Imported 1 line from a.srt."
    );
    assert_eq!(
        english.plural("status-imported", 3, &[("file", Arg::Text("a.srt"))]),
        "Imported 3 lines from a.srt."
    );

    // Español: igual, pero con la concordancia propia.
    let spanish = Translator::new(Language::ES);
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
    let serbian = Translator::new(Language::SR);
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

/// Busca un idioma del registro por su etiqueta, para las pruebas que van por tabla.
fn idioma(tag: &str) -> Language {
    Language::available()
        .into_iter()
        .find(|language| language.tag() == tag)
        .unwrap_or_else(|| panic!("el registro no ofrece el idioma {tag}"))
}

/// Las formas de plural que **no** se pueden comprobar con 1, 3 y 1234.
///
/// La comprobación de la aplicación solo pasa esos tres valores, y hay lenguas cuyas formas
/// difíciles viven en otros números: el **dual** del irlandés, el gaélico y el esloveno está en
/// el 2; el **«many»** irlandés, en el 7 (de 7 a 10); el **«zero»** letón, en el 0 y en el
/// 11-19. Sin esta prueba esas ramas quedaban escritas «con criterio» y nadie las había visto
/// funcionar. Con ella, cada una queda fijada a un resultado concreto.
#[test]
fn resuelve_las_formas_que_no_ven_1_3_y_1234() {
    let file = [("file", Arg::Text("a.srt"))];

    // (etiqueta, recuento, línea importada esperada, recuento de líneas esperado)
    let casos: &[(&str, usize, &str, &str)] = &[
        // El dual irlandés y el «many» del 7-10: los dos vuelven al singular.
        ("ga", 2, "2 líne iompórtáilte ó a.srt.", "2 líne fotheideil"),
        ("ga", 7, "7 líne iompórtáilte ó a.srt.", "7 líne fotheideil"),
        // El gaélico escocés tiene dual en el 2 y plural de 3 a 10.
        (
            "gd",
            2,
            "Chaidh 2 loidhne a thoirt a-steach à a.srt.",
            "2 loidhne fo-thiotal",
        ),
        (
            "gd",
            7,
            "Chaidh 7 loidhnichean a thoirt a-steach à a.srt.",
            "7 loidhnichean fo-thiotal",
        ),
        // El dual esloveno, que es la categoría que el inglés no puede expresar de ninguna
        // manera: de 5 en adelante el sustantivo va en genitivo plural.
        (
            "sl",
            2,
            "Uvoženi 2 vrstici iz a.srt.",
            "2 vrstici podnapisov",
        ),
        (
            "sl",
            7,
            "Uvoženih 7 vrstic iz a.srt.",
            "7 vrstic podnapisov",
        ),
        // El «zero» letón: el 0 y el 11-19 piden genitivo plural.
        ("lv", 0, "a.srt importētas 0 rindu.", "0 subtitru rindu"),
        // Las eslavas, con su forma de 2 a 4.
        (
            "ru",
            2,
            "Импортированы 2 строки из a.srt.",
            "2 строки субтитров",
        ),
        (
            "pl",
            2,
            "Zaimportowano 2 wiersze z a.srt.",
            "2 wiersze napisów",
        ),
        (
            "uk",
            2,
            "Імпортовано 2 рядки із a.srt.",
            "2 рядки субтитрів",
        ),
        // El checo y el eslovaco tienen «few» para 2, 3 y 4 exactos: aquí acierta, y en 21 no
        // entra (por eso su 1234 va a la rama por defecto y está bien así).
        (
            "cs",
            2,
            "Importovány 2 řádky ze souboru a.srt.",
            "2 řádky titulků",
        ),
        (
            "sk",
            2,
            "Importované 2 riadky zo súboru a.srt.",
            "2 riadky titulkov",
        ),
        (
            "be",
            2,
            "Імпартаваныя 2 радкі з a.srt.",
            "2 радкі субтытраў",
        ),
        ("hr", 2, "Uvezena 2 retka iz a.srt.", "2 retka titlova"),
        ("bs", 2, "Uvezena 2 reda iz a.srt.", "2 reda titlova"),
        (
            "lt",
            2,
            "Importuotos 2 eilutės iš a.srt.",
            "2 subtitrų eilutės",
        ),
        // El rumano pide «de» de 20 en adelante, y no con 1 ni con 2-19. Las dos pruebas
        // están puestas a los dos lados del umbral.
        (
            "ro",
            2,
            "2 rânduri importate din a.srt.",
            "2 rânduri de subtitrare",
        ),
        (
            "ro",
            20,
            "20 de rânduri importate din a.srt.",
            "20 de rânduri de subtitrare",
        ),
        (
            "ro",
            101,
            "101 de rânduri importate din a.srt.",
            "101 de rânduri de subtitrare",
        ),
        // El maltés tiene cuatro formas y es lengua semítica: [few] cubre el 0 y el 2-10 (ahí va
        // el plural «linji»), y el 11 y el 20 vuelven al singular «linja». Las tres pruebas están
        // puestas a propósito en categorías distintas.
        (
            "mt",
            0,
            "0 linji impurtati minn a.srt.",
            "0 linji ta' sottotitlu",
        ),
        (
            "mt",
            2,
            "2 linji impurtati minn a.srt.",
            "2 linji ta' sottotitlu",
        ),
        (
            "mt",
            11,
            "11 linja impurtata minn a.srt.",
            "11 linja ta' sottotitlu",
        ),
        // Filipino, gallego y georgiano, que no flexionan tras un numeral: se fijan para que la
        // tabla cubra también a los últimos idiomas que entraron.
        (
            "fil",
            2,
            "2 linya ang na-import mula sa a.srt.",
            "2 linya ng subtitle",
        ),
        (
            "gl",
            2,
            "2 liñas importadas de a.srt.",
            "2 liñas de subtítulo",
        ),
        (
            "ka",
            2,
            "2 სტრიქონი იმპორტირდა a.srt-დან.",
            "2 სუბტიტრის სტრიქონი",
        ),
        // El serbio, en las dos escrituras, que es el idioma de origen de este proyecto.
        ("sr-Latn", 2, "Uvezene 2 linije iz a.srt.", "2 linije titla"),
        ("sr-Latn", 7, "Uvezeno 7 linija iz a.srt.", "7 linija titla"),
        ("sr-Cyrl", 2, "Увезене 2 линије из a.srt.", "2 линије титла"),
    ];

    for (tag, count, esperado_importado, esperado_recuento) in casos {
        let translator = Translator::new(idioma(tag));
        assert_eq!(
            translator.plural("status-imported", *count, &file),
            *esperado_importado,
            "el plural de {tag} con {count} líneas importadas no es el esperado"
        );
        assert_eq!(
            translator.plural("status-line-count", *count, &[]),
            *esperado_recuento,
            "el recuento de {tag} con {count} líneas no es el esperado"
        );
    }
}

/// Lo mismo para los otros dos mensajes con plural, que la primera tabla no miraba.
///
/// Este hueco se descubrió rompiendo a propósito el `few` del gaélico escocés en
/// `status-transcription-done`: **la prueba siguió en verde**, porque solo afirmaba los otros
/// dos mensajes y el repaso estructural no mira la gramática. Un mensaje con plural son
/// **cuatro** mensajes, no dos, y aquí están los cuatro.
#[test]
fn la_transcripcion_y_la_exportacion_tambien_resuelven_sus_formas() {
    let file = [("file", Arg::Text("a.srt"))];

    // (etiqueta, recuento, transcripción esperada, exportación esperada)
    let casos: &[(&str, usize, &str, &str)] = &[
        (
            "ga",
            2,
            "Trascríobh críochnaithe: 2 líne. Seiceáil na hamanna agus coigeartaigh más gá.",
            "2 líne easpórtáilte chuig a.srt.",
        ),
        (
            "ga",
            7,
            "Trascríobh críochnaithe: 7 líne. Seiceáil na hamanna agus coigeartaigh más gá.",
            "7 líne easpórtáilte chuig a.srt.",
        ),
        (
            "gd",
            7,
            "Tha an tar-sgrìobhadh deiseil: 7 loidhnichean. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.",
            "Chaidh 7 loidhnichean a thoirt a-mach gu a.srt.",
        ),
        (
            "sl",
            2,
            "Prepisovanje je končano: 2 vrstici. Preveri čase in jih po potrebi popravi.",
            "Izvoženi 2 vrstici v a.srt.",
        ),
        (
            "lv",
            0,
            "Transkribēšana pabeigta: 0 rindu. Pārbaudi laikus un vajadzības gadījumā izlabo.",
            "a.srt eksportētas 0 rindu.",
        ),
        (
            "ru",
            2,
            "Транскрибирование завершено: 2 строки. Проверьте и при необходимости поправьте тайминг.",
            "Экспортированы 2 строки в a.srt.",
        ),
        (
            "cs",
            2,
            "Přepis hotov: 2 řádky. Zkontrolujte časování a v případě potřeby ho upravte.",
            "Exportovány 2 řádky do souboru a.srt.",
        ),
        (
            "be",
            2,
            "Транскрыпцыя завершана: 2 радкі. Праверце і пры неабходнасці папраўце час.",
            "Экспартаваныя 2 радкі ў a.srt.",
        ),
        (
            "lt",
            2,
            "Perrašymas baigtas: 2 eilutės. Patikrinkite laikus ir prireikus pataisykite.",
            "Eksportuotos 2 eilutės į a.srt.",
        ),
        (
            "sr-Cyrl",
            2,
            "Транскрипција је готова: 2 реда. Прегледај их и по потреби дотерај време.",
            "Извезене 2 линије у a.srt.",
        ),
    ];

    for (tag, count, esperado_transcripcion, esperado_exportacion) in casos {
        let translator = Translator::new(idioma(tag));
        assert_eq!(
            translator.plural("status-transcription-done", *count, &[]),
            *esperado_transcripcion,
            "la transcripción de {tag} con {count} líneas no es la esperada"
        );
        assert_eq!(
            translator.plural("status-exported", *count, &file),
            *esperado_exportacion,
            "la exportación de {tag} con {count} líneas no es la esperada"
        );
    }
}

/// Un repaso de los plurales de **todos** los idiomas que ya tienen fichero, con 0, 2 y 7.
///
/// Es la prueba que faltaba para que la lista pueda crecer sin sustos. Comprueba cuatro cosas
/// por cada mensaje, y ninguna de ellas necesita saber gramática:
///
/// 1. que el mensaje salga, y no el identificador (que es lo que se devuelve cuando falta);
/// 2. que no quede ningún `{` sin sustituir;
/// 3. que el número salga escrito como lo escribe su región (que es lo que une Fluent con ICU4X);
/// 4. que el texto **no sea el inglés**, que es lo que delataría una traducción sin hacer.
///
/// El punto 4 se salta para el inglés, que es su propio original.
#[test]
fn ningun_plural_queda_sin_traducir_con_0_2_y_7() {
    let file = [("file", Arg::Text("a.srt"))];
    let ids = [
        "status-transcription-done",
        "status-imported",
        "status-exported",
        "status-line-count",
    ];
    let english = Translator::new(Language::EN);

    for language in Language::available() {
        let translator = Translator::new(language);
        for count in [0usize, 2, 7] {
            let escrito = translator.format_number(i64::try_from(count).unwrap());
            for id in ids {
                let args: &[(&str, Arg<'_>)] = if id == "status-line-count" {
                    &[]
                } else {
                    &file
                };
                let texto = translator.plural(id, count, args);
                let donde = format!("{id} en {} con {count}", language.tag());

                assert!(!texto.is_empty(), "{donde}: salió vacío");
                assert_ne!(texto, id, "{donde}: salió el identificador, no el mensaje");
                assert!(
                    !texto.contains('{'),
                    "{donde}: quedó un marcador sin sustituir en «{texto}»"
                );
                assert!(
                    texto.contains(&escrito),
                    "{donde}: falta el número «{escrito}» en «{texto}»"
                );

                if language != Language::EN {
                    assert_ne!(
                        texto,
                        english.plural(id, count, args),
                        "{donde}: el texto sigue en inglés, «{texto}»"
                    );
                }
            }
        }
    }
}

/// El bielorruso y el lituano, con el número que los delata.
///
/// **Esto fija un comportamiento observado, no una verdad gramatical.** Con 1234 los dos eligen
/// la rama por defecto, mientras que la regla que les atribuyo en CLDR los llevaría a «few». O
/// bien la biblioteca de plurales que usa el proyecto aplica a estas dos lenguas una tabla más
/// simple —la de 2 a 4 exactos, como el checo—, o bien mi lectura de CLDR es incorrecta. No se
/// pudo comprobar contra el gráfico de CLDR, que no se deja extraer en este entorno.
///
/// La prueba se escribe igual porque deja el estado a la vista: si algún día falla, es que la
/// biblioteca cambió, y entonces hay que quitar la nota de las cabeceras de `be.ftl` y
/// `lt.ftl`, no cambiar la prueba a la ligera.
#[test]
fn el_bielorruso_y_el_lituano_encajan_1234_en_la_rama_por_defecto() {
    let file = [("file", Arg::Text("a.srt"))];
    let bielorruso = Translator::new(idioma("be"));
    let lituano = Translator::new(idioma("lt"));

    assert_eq!(
        bielorruso.plural("status-imported", 1234, &file),
        "Імпартавана 1234 радкоў з a.srt."
    );
    assert_eq!(
        lituano.plural("status-imported", 1234, &file),
        // Ojo: el separador de millares del lituano es un ESPACIO DURO (U+00A0), no el
        // espacio de la barra espaciadora. En una terminal se ven iguales, y escribirlo con
        // un espacio normal hacía fallar esta prueba —que es exactamente lo que se buscaba
        // al añadirla—. Va escapado para que se lea que es a propósito.
        "Importuota 1 234 eilučių iš a.srt."
    );
}

#[test]
fn el_numero_interpolado_sale_en_la_region_correcta() {
    // Esto no lo hace Fluent por su cuenta: su formateador de números no lleva
    // datos de región y escribiría siempre el número sin separadores. El número
    // lo formatea ICU4X y entra en el mensaje ya escrito, mientras el valor
    // numérico se usa para elegir la forma del plural. Aquí se comprueba que
    // ocurren las dos cosas.
    let english = Translator::new(Language::EN);
    let spanish = Translator::new(Language::ES);
    let serbian = Translator::new(Language::SR);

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
    let english = Translator::new(Language::EN);
    let spanish = Translator::new(Language::ES);
    let serbian = Translator::new(Language::SR);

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
    let spanish = Translator::new(Language::ES);
    // Un identificador que no existe en ningún idioma devuelve el propio
    // identificador, nunca una cadena vacía.
    assert_eq!(
        spanish.text("no-existe-este-mensaje"),
        "no-existe-este-mensaje"
    );
}

#[test]
fn reconoce_los_codigos_guardados() {
    assert_eq!(Language::from_code("en"), Some(Language::EN));
    assert_eq!(Language::from_code("sr"), Some(Language::SR));
    assert_eq!(Language::from_code("ES"), Some(Language::ES));
    assert_eq!(Language::from_code(" es "), Some(Language::ES));
    assert_eq!(Language::from_code("de"), None);
}

#[test]
fn negocia_con_la_configuracion_regional_del_sistema() {
    // Los tres de siempre, que devuelven sus constantes.
    assert_eq!(Language::from_system_locale("sr_RS"), Language::SR);
    assert_eq!(Language::from_system_locale("sr-Latn-RS"), Language::SR);
    assert_eq!(Language::from_system_locale("es_CO.UTF-8"), Language::ES);
    // Y los que llegaron después, que se resuelven por el idioma principal. Antes estas
    // dos líneas afirmaban `Language::EN`: la negociación no miraba el registro.
    assert_eq!(
        Language::from_system_locale("de_DE"),
        Language::from_locale("de").expect("el alemán tiene fichero")
    );
    assert_eq!(Language::from_system_locale("fr_FR.UTF-8").tag(), "fr");
    assert_eq!(Language::from_system_locale(""), Language::EN);
}

/// El ciclo del botón de idioma recorre **el registro entero**, y vuelve al principio.
///
/// Es la prueba que impide que esto vuelva a ser un ciclo de tres: mientras lo fue, en
/// alemán el control decía que cambiaría a «Srpski», porque el alemán no estaba en la
/// lista y caía en su primera posición.
#[test]
fn el_boton_de_idioma_recorre_todos_los_idiomas_y_vuelve_al_principio() {
    let todos = Language::available();
    assert!(
        todos.len() > 3,
        "si esto falla es que el ciclo volvió a mirar una lista corta: hay {} idiomas",
        todos.len()
    );

    // Desde cada uno, el siguiente es el que va detrás en el registro.
    for (posicion, language) in todos.iter().enumerate() {
        let siguiente = todos[(posicion + 1) % todos.len()];
        assert_eq!(
            language.next(),
            siguiente,
            "desde {} el ciclo no va a {}",
            language.tag(),
            siguiente.tag()
        );
    }

    // Y dar la vuelta completa devuelve al punto de partida.
    let primera = todos[0];
    let mut actual = primera;
    for _ in 0..todos.len() {
        actual = actual.next();
    }
    assert_eq!(actual, primera, "el ciclo no cierra");
}

#[test]
fn cada_idioma_tiene_su_etiqueta_y_su_nombre_nativo() {
    assert_eq!(Language::EN.tag(), "en-US");
    assert_eq!(Language::SR.tag(), "sr-Latn");
    assert_eq!(Language::ES.tag(), "es");
    assert_eq!(Language::ES.native_name(), "Español");
    assert_eq!(Language::SR.native_name(), "Srpski");
}
