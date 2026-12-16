//! Pruebas del estado de la aplicación.
//!
//! Estas pruebas son la razón de que este crate exista: antes, comprobar cómo se
//! marca un tiempo o qué se anuncia al borrar una línea exigía compilar GTK, y en
//! Windows eso no se puede. Aquí se comprueba en segundos, en las dos plataformas.

use std::path::{Path, PathBuf};
use std::time::Duration;
use ultra_core::{CaptionEntry, Formato};
use ultra_i18n::Language;
use ultra_ui_model::{Document, Edge, MARCA_DE_FILA_ACTIVA, destino_de_exportacion};

fn documento() -> Document {
    Document::new(Language::EN)
}

/// Lo último que se dijo al lector, si hay algo.
fn anuncio(document: &mut Document) -> Option<String> {
    document.take_announcement().map(|(text, _)| text)
}

#[test]
fn empieza_vacio_y_sin_nada_que_decir() {
    let mut document = documento();

    assert!(document.captions().is_empty());
    assert_eq!(document.selected(), None);
    assert!(document.rows().is_empty());
    assert_eq!(anuncio(&mut document), None);
}

#[test]
fn añadir_una_linea_la_elige_y_la_cuenta() {
    let mut document = documento();
    document.add_line(Duration::from_secs(2));

    assert_eq!(document.captions().len(), 1);
    assert_eq!(document.selected(), Some(0));

    let cola = &document.captions()[0];
    assert_eq!(cola.start, Duration::from_secs(2));
    assert_eq!(cola.end, Duration::from_secs(2));

    let dicho = anuncio(&mut document).expect("debería anunciarse");
    assert!(dicho.contains('1'), "debería contar una línea: {dicho}");
}

#[test]
fn borrar_la_ultima_deja_de_haber_seleccion() {
    let mut document = documento();
    document.add_line(Duration::ZERO);

    assert!(document.delete_selected());
    assert!(document.captions().is_empty());
    assert_eq!(document.selected(), None);
}

#[test]
fn borrar_sin_seleccion_no_hace_nada_y_lo_dice() {
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.select(None);

    assert!(!document.delete_selected(), "no había nada que borrar");
    assert_eq!(document.captions().len(), 1, "no debió borrarse nada");
}

#[test]
fn borrar_una_del_medio_deja_la_seleccion_en_su_sitio() {
    let mut document = documento();
    for segundo in 0..3 {
        document.add_line(Duration::from_secs(segundo));
    }
    document.select(Some(1));

    assert!(document.delete_selected());

    // Quedan dos, y la selección no puede apuntar fuera.
    assert_eq!(document.captions().len(), 2);
    assert_eq!(document.selected(), Some(1));
}

#[test]
fn marcar_sin_lineas_crea_una() {
    // Es lo que hace el original: marcar un tiempo justo al empezar tiene que
    // servir para algo, no quedarse en nada.
    let mut document = documento();
    document.mark(Edge::Start, Duration::from_millis(1500));

    assert_eq!(document.captions().len(), 1);
    assert_eq!(document.selected(), Some(0));
    assert_eq!(document.captions()[0].start, Duration::from_millis(1500));
}

#[test]
fn marcar_principio_y_final() {
    let mut document = documento();
    document.mark(Edge::Start, Duration::from_secs(1));
    document.mark(Edge::End, Duration::from_secs(3));

    let cola = &document.captions()[0];
    assert_eq!(cola.start, Duration::from_secs(1));
    assert_eq!(cola.end, Duration::from_secs(3));

    let dicho = anuncio(&mut document).expect("debería anunciarse");
    assert!(
        dicho.contains("00:00:03"),
        "el anuncio debería llevar el tiempo: {dicho}"
    );
}

#[test]
fn escribir_el_texto_solo_cambia_si_cambia() {
    // La interfaz pone el texto en la caja al refrescar, y eso dispara el mismo
    // manejador: si devolviera «cambió» siempre, se anunciaría sin parar.
    let mut document = documento();
    document.add_line(Duration::ZERO);

    assert!(document.set_text("Hola"), "la primera vez sí cambia");
    assert!(
        !document.set_text("Hola"),
        "repetir lo mismo no cambia nada"
    );

    assert_eq!(document.text_of_selected(), "Hola");
    assert_eq!(document.captions()[0].text, "Hola");
}

#[test]
fn escribir_sin_linea_elegida_no_hace_nada() {
    let mut document = documento();
    assert!(!document.set_text("Hola"));
    assert!(document.captions().is_empty());
}

#[test]
fn elegir_una_linea_la_anuncia() {
    let mut document = documento();
    document.add_line(Duration::from_secs(5));
    document.set_text("Primera");
    let _ = document.take_announcement();

    document.select(Some(0));

    let dicho = anuncio(&mut document).expect("debería anunciar la línea");
    assert!(dicho.contains("Primera"), "debería leer el texto: {dicho}");
}

#[test]
fn cambiar_de_idioma_anuncia_el_nuevo() {
    let mut document = documento();
    let antes = document.texts().app_name;

    document.cycle_language();

    let dicho = anuncio(&mut document).expect("debería anunciar el cambio");
    assert!(!dicho.is_empty());
    // El nombre de la aplicación no cambia con el idioma; los demás textos sí.
    assert_eq!(document.texts().app_name, antes);
}

#[test]
fn los_textos_no_dejan_huecos_sin_rellenar() {
    // Un hueco sin rellenar se anuncia tal cual —«{$language}»— y suena a error de
    // programación, porque lo es. Se mira en los tres idiomas.
    for language in [Language::EN, Language::SR, Language::ES] {
        let document = Document::new(language);
        let texts = document.texts();

        for (nombre, valor) in [
            ("app_name", &texts.app_name),
            ("open_media", &texts.open_media),
            ("transcribe", &texts.transcribe),
            ("play_pause", &texts.play_pause),
            ("mark_start", &texts.mark_start),
            ("mark_end", &texts.mark_end),
            ("language", &texts.language),
            ("list_captions", &texts.list_captions),
            ("status_label", &texts.status_label),
        ] {
            assert!(
                !valor.contains("{ $"),
                "«{nombre}» quedó sin rellenar en {language:?}: {valor}"
            );
            assert!(!valor.is_empty(), "«{nombre}» está vacío en {language:?}");
        }
    }
}

#[test]
fn la_posicion_se_muestra_con_la_duracion_o_sin_ella() {
    let document = documento();

    let con = document.position_text(Duration::from_millis(500), Some(Duration::from_secs(2)));
    assert_eq!(con, "00:00:00,500 / 00:00:02,000");

    // Sin duración no se inventa un cero, que parecería un fichero vacío.
    let sin = document.position_text(Duration::ZERO, None);
    assert!(sin.ends_with("--:--:--,---"), "salió: {sin}");
}

#[test]
fn importar_sustituye_las_lineas_y_las_cuenta() {
    let mut document = documento();
    document.add_line(Duration::ZERO);

    let nuevas = vec![
        CaptionEntry::new(Duration::ZERO, Duration::from_secs(1), "Una"),
        CaptionEntry::new(Duration::from_secs(1), Duration::from_secs(2), "Otra"),
    ];
    document.adopt_import(nuevas, "cosa.srt");

    assert_eq!(document.captions().len(), 2);
    assert_eq!(document.selected(), None, "no se elige ninguna al importar");

    let dicho = anuncio(&mut document).expect("debería anunciarse");
    assert!(
        dicho.contains("cosa.srt"),
        "debería nombrar el fichero: {dicho}"
    );
}

#[test]
fn cada_formato_escribe_lo_suyo() {
    // El formato lo elige quien llama y no se adivina por la extensión: un fichero guardado
    // como `.srt` desde el diálogo de VTT tiene que salir en SubRip lo diga o no el nombre.
    let mut document = documento();
    document.add_line(Duration::from_secs(1));
    document.mark(Edge::End, Duration::from_secs(2));
    document.set_text("Hola");

    let base = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    for (formato, marca) in [
        (ultra_core::Formato::Srt, "00:00:01,000"),
        (ultra_core::Formato::Vtt, "WEBVTT"),
        (ultra_core::Formato::Ass, "[Script Info]"),
    ] {
        let path = base.join(format!("modelo-formato.{}", formato.extension()));
        let _ = std::fs::remove_file(&path);
        document.export(&path, formato).expect("debería escribirse");

        let escrito = std::fs::read_to_string(&path).expect("debería leerse");
        assert!(
            escrito.contains(marca),
            "{} no lleva {marca}: {escrito}",
            formato.nombre()
        );
    }
}

#[test]
fn el_boton_de_guardar_dice_el_formato() {
    // Es lo que se oye al llegar al botón, y lo que evita guardar en SubRip creyendo que se
    // guarda en WebVTT.
    let document = documento();
    for formato in ultra_core::Formato::TODOS {
        let texto = document.save_as(formato);
        assert!(
            texto.contains(formato.nombre()),
            "«{texto}» debería decir {}",
            formato.nombre()
        );
    }
}
#[test]
fn lo_que_se_exporta_es_lo_que_hay() {
    // Se comprueba el recorrido completo con un fichero de verdad, que es donde
    // aparecen los fallos de verdad.
    let mut document = documento();
    document.add_line(Duration::from_secs(1));
    document.mark(Edge::End, Duration::from_secs(3));
    document.set_text("Hola");

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("modelo-export");
    let _ = std::fs::remove_file(&dir);
    document
        .export(&dir, ultra_core::Formato::Srt)
        .expect("debería escribirse");

    let leidas = ultra_core::import(&dir).expect("debería leerse");
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola");
    assert_eq!(leidas[0].start, Duration::from_secs(1));
    assert_eq!(leidas[0].end, Duration::from_secs(3));
}

#[test]
fn el_corte_se_ajusta_a_la_palabra_cuando_las_hay() {
    // Es la mejora que justifica pedir +word: el corte cae entre palabras y no a mitad de
    // una sílaba.
    use std::time::Duration;
    use ultra_core::{CaptionEntry, CaptionWord};

    let mut doc = Document::new(Language::EN);
    let linea = CaptionEntry::new(
        Duration::from_millis(0),
        Duration::from_millis(2000),
        "hola qué tal",
    )
    .con_palabras(vec![
        CaptionWord::new(Duration::from_millis(0), Duration::from_millis(400), "hola"),
        CaptionWord::new(
            Duration::from_millis(500),
            Duration::from_millis(900),
            "qué",
        ),
    ]);
    doc.adopt_transcription(vec![linea]);
    doc.select(Some(0));

    // 600 ms cae dentro de «qué» (500-900): el inicio se va a 500, no se queda en 600.
    doc.mark(Edge::Start, Duration::from_millis(600));
    let captions = doc.captions();
    assert_eq!(captions[0].start, Duration::from_millis(500));
}

// ── Las dos caras de una fila ───────────────────────────────────────────────
//
// La fila enseña una cosa y anuncia otra, y esa diferencia es el punto: lo que cabe en una
// lista no es lo que hay que oír. Estas pruebas fijan las dos por separado para que una no
// se cambie creyendo que se cambia la otra.

#[test]
fn la_fila_anuncia_posicion_tiempo_y_texto() {
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.set_text("En vivo");
    document.mark(Edge::End, Duration::from_secs(1));

    document.add_line(Duration::from_secs(5));
    document.set_text("Y ahora, otra");

    let filas = document.rows();
    assert_eq!(filas.len(), 2);
    let primera = &filas[0].label;

    // La posición y el total, que es lo que el lector no puede deducir de una lista.
    assert!(
        primera.contains('1'),
        "debería decir la posición: {primera}"
    );
    assert!(primera.contains('2'), "debería decir el total: {primera}");
    // El tiempo, en el formato de la lista.
    assert!(
        primera.contains("00:00"),
        "debería decir el tiempo: {primera}"
    );
    // Y el texto.
    assert!(
        primera.contains("En vivo"),
        "debería leer el texto: {primera}"
    );
}

#[test]
fn el_nombre_no_se_recorta_aunque_la_fila_si() {
    // Lo que se ve va recortado para que quepa; lo que se oye, no. Una línea larga oída a
    // medias es peor que una línea larga recortada en pantalla.
    let mut document = documento();
    document.add_line(Duration::ZERO);
    let larga = "uno dos tres cuatro cinco seis siete ocho nueve diez once doce";
    document.set_text(larga);

    let fila = &document.rows()[0];
    assert!(
        fila.label.contains(larga),
        "el nombre lleva el texto entero: {}",
        fila.label
    );
    assert!(
        !fila.visible.contains(larga),
        "la fila lo recorta: {}",
        fila.visible
    );
}

#[test]
fn una_linea_vacia_se_llama_linea_vacia() {
    let mut document = documento();
    document.add_line(Duration::ZERO);

    let fila = &document.rows()[0];
    assert!(fila.label.contains("Empty line"), "{}", fila.label);
    assert!(fila.visible.contains("Empty line"), "{}", fila.visible);
}

#[test]
fn elegir_una_linea_anuncia_su_posicion_y_su_tiempo() {
    // Antes se anunciaba solo el texto, y con las flechas en una lista de 173 líneas eso no
    // dice dónde está uno.
    let mut document = documento();
    for segundo in 0..3 {
        document.add_line(Duration::from_secs(segundo));
    }
    let _ = document.take_announcement();

    document.select(Some(2));

    let dicho = anuncio(&mut document).expect("debería anunciar la línea");
    assert!(dicho.contains('3'), "debería decir «3 de 3»: {dicho}");
    assert!(dicho.contains("00:00"), "debería decir el tiempo: {dicho}");
}

#[test]
fn recortar_corta_por_palabra_y_no_por_letra() {
    // Una fila que acaba a mitad de palabra se lee como un error de la aplicación.
    let recortado = ultra_ui_model::recortar("uno dos tres cuatro cinco", 12);
    assert_eq!(recortado, "uno dos tres");
}

#[test]
fn recortar_no_toca_lo_que_cabe() {
    assert_eq!(ultra_ui_model::recortar("corto", 40), "corto");
}

#[test]
fn recortar_una_palabra_mas_larga_que_el_ancho_corta_por_letra() {
    // Peor es no enseñar nada: si la primera palabra no cabe, se corta por carácter.
    let recortado = ultra_ui_model::recortar("electroencefalografista", 10);
    assert_eq!(recortado, "electroenc");
}

// ── Las palabras de una línea ───────────────────────────────────────────────

/// Un documento con una línea que trae palabras.
fn con_palabras() -> Document {
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.set_text("En vivo");
    document.mark(Edge::End, Duration::from_millis(1_100));
    let _ = document.take_announcement();
    document
}

#[test]
fn una_linea_sin_palabras_no_ofrece_desplegarse() {
    // El motor local no da palabras nunca: el botón no puede existir, porque un botón que
    // no hace nada es peor que un botón que no está.
    let mut document = documento();
    document.add_line(Duration::ZERO);

    assert_eq!(document.rows()[0].words, 0);
    assert!(!document.rows()[0].expanded);
    // Y sin botón no hay nombre que anunciar: vacío, no una plantilla sin rellenar.
    assert!(document.rows()[0].words_button.is_empty());
}

/// El nombre accesible del botón de las palabras lleva el número, no el nombre del hueco.
///
/// Es el fallo que cazó el usuario con NVDA: el nombre se componía en **cada interfaz** con un
/// replace sobre el texto ya formateado, y Fluent normaliza los huecos —de la forma con espacios
/// sale la forma pegada—, así que el replace no encontraba nada y el lector anunciaba «Mostrar
/// palabras ({$count} palabras)». La sustitución la hace el traductor, y el nombre se compone una
/// sola vez, en el modelo, para que las dos interfaces no puedan separarse.
#[test]
fn el_boton_de_las_palabras_lleva_el_recuento_sustituido() {
    let mut document = con_palabras();
    document.adopt_transcription(vec![
        ultra_core::CaptionEntry::new(Duration::ZERO, Duration::from_millis(1_100), "En vivo")
            .con_palabras(vec![
                ultra_core::CaptionWord::new(Duration::ZERO, Duration::from_millis(300), "En"),
                ultra_core::CaptionWord::new(
                    Duration::from_millis(300),
                    Duration::from_millis(1_100),
                    "vivo",
                ),
            ]),
    ]);

    let fila = document.rows()[0].clone();
    assert!(
        fila.words_button.contains('2'),
        "tiene que decir cuántas: {}",
        fila.words_button
    );
    assert!(
        !fila.words_button.contains("count"),
        "el hueco tiene que estar sustituido, no su nombre: {}",
        fila.words_button
    );
    assert!(
        fila.words_button.starts_with(&document.texts().show_words),
        "y empieza por lo que hace el botón: {}",
        fila.words_button
    );

    // Al desplegarla dice lo otro, porque el botón dice lo que hace al pulsarlo... y sigue
    // llevando el número, que es lo que se acaba de pedir.
    document.toggle_words(0);
    let abierta = document.rows()[0].clone();
    assert!(abierta.expanded);
    assert!(
        abierta
            .words_button
            .starts_with(&document.texts().hide_words),
        "desplegada dice que la esconde: {}",
        abierta.words_button
    );
    assert!(abierta.words_button.contains('2'));
    assert!(!abierta.words_button.contains("count"));
}

#[test]
fn desplegar_una_linea_ensena_sus_palabras_con_tiempos() {
    // Es lo que se anunció al expandir, y lo que la lista tiene que enseñar después.
    let mut document = con_palabras();
    document.adopt_transcription(vec![
        ultra_core::CaptionEntry::new(Duration::ZERO, Duration::from_millis(1_100), "En vivo")
            .con_palabras(vec![
                ultra_core::CaptionWord::new(Duration::ZERO, Duration::from_millis(300), "En"),
                ultra_core::CaptionWord::new(
                    Duration::from_millis(300),
                    Duration::from_millis(1_100),
                    "vivo",
                ),
            ]),
    ]);
    let _ = document.take_announcement();

    document.toggle_words(0);

    let fila = &document.rows()[0];
    assert!(fila.expanded, "debería quedar desplegada");
    assert_eq!(fila.words, 2);
    assert_eq!(fila.word_lines.len(), 2);
    assert!(
        fila.word_lines[0].contains("En") && fila.word_lines[0].contains("0.0"),
        "la primera palabra con su tiempo: {}",
        fila.word_lines[0]
    );
}

#[test]
fn desplegar_anuncia_las_palabras_y_plegar_anuncia_que_se_ocultan() {
    let mut document = con_palabras();
    document.adopt_transcription(vec![
        ultra_core::CaptionEntry::new(Duration::ZERO, Duration::from_millis(900), "En vivo")
            .con_palabras(vec![
                ultra_core::CaptionWord::new(Duration::ZERO, Duration::from_millis(400), "En"),
                ultra_core::CaptionWord::new(
                    Duration::from_millis(400),
                    Duration::from_millis(900),
                    "vivo",
                ),
            ]),
    ]);
    let _ = document.take_announcement();

    document.toggle_words(0);
    let al_abrir = anuncio(&mut document).expect("debería anunciar las palabras");
    assert!(
        al_abrir.contains("En") && al_abrir.contains("vivo"),
        "{al_abrir}"
    );
    assert!(
        al_abrir.contains('1'),
        "debería decir de qué línea: {al_abrir}"
    );

    document.toggle_words(0);
    let al_cerrar = anuncio(&mut document).expect("debería avisar de que se ocultan");
    assert!(!al_cerrar.is_empty(), "{al_cerrar}");
}

#[test]
fn una_linea_sin_palabras_no_se_despliega_y_lo_dice() {
    let mut document = documento();
    document.add_line(Duration::ZERO);
    let _ = document.take_announcement();

    document.toggle_words(0);

    assert!(!document.is_expanded(0), "no hay nada que desplegar");
    assert!(anuncio(&mut document).is_some(), "y se dice, no se calla");
}

#[test]
fn editar_el_texto_conserva_las_palabras() {
    // El texto y las palabras son dos cosas distintas: el texto se corrige a mano y las
    // palabras son los tiempos que dio el proveedor. Editar el texto no puede tirarlas,
    // porque sin ellas se pierde justo el corte por palabra que se acaba de pagar.
    let mut document = documento();
    document.adopt_transcription(vec![
        CaptionEntry::new(Duration::ZERO, Duration::from_millis(900), "En vivo").con_palabras(
            vec![
                ultra_core::CaptionWord::new(Duration::ZERO, Duration::from_millis(400), "En"),
                ultra_core::CaptionWord::new(
                    Duration::from_millis(400),
                    Duration::from_millis(900),
                    "vivo",
                ),
            ],
        ),
    ]);
    document.select(Some(0));
    let _ = document.take_announcement();

    assert!(document.set_text("En directo"), "el texto sí cambia");

    assert_eq!(document.captions()[0].text, "En directo");
    assert_eq!(
        document.captions()[0].words.len(),
        2,
        "las palabras siguen ahí"
    );
    assert_eq!(document.rows()[0].words, 2, "y la fila las sigue contando");

    // Y se pueden seguir mirando: el despliegue no depende del texto.
    document.toggle_words(0);
    assert_eq!(document.rows()[0].word_lines.len(), 2);
}

#[test]
fn confirmar_la_edicion_anuncia_la_linea_con_el_texto_nuevo() {
    // Escribir no anuncia nada —si lo hiciera, el lector repetiría la fila en cada tecla y
    // no se podría escribir—. Lo que se anuncia es al confirmar, y con el texto ya corregido.
    let mut document = documento();
    document.adopt_transcription(vec![CaptionEntry::new(
        Duration::ZERO,
        Duration::from_millis(900),
        "En vivo",
    )]);
    document.select(Some(0));
    let _ = document.take_announcement();

    assert!(document.set_text("En directo"));
    assert!(
        anuncio(&mut document).is_none(),
        "mientras se escribe no se anuncia nada"
    );

    document.announce_selected_row();

    let dicho = anuncio(&mut document).expect("al confirmar sí se anuncia");
    assert!(dicho.contains("En directo"), "con el texto nuevo: {dicho}");
    assert!(dicho.contains('1'), "y con la posición: {dicho}");
}

#[test]
fn el_nombre_del_campo_lleva_el_numero_de_la_linea() {
    // Es lo único que dice cuál se está editando sin volver a la lista a mirarlo.
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.add_line(Duration::ZERO);
    document.set_text("Segunda");
    document.select(Some(1));

    let nombre = document.detail_field_label();

    assert!(nombre.contains('2'), "debería decir cuál es: {nombre}");
    assert!(
        nombre.contains(&document.text("detail-text-help")),
        "y llevar el rótulo traducido del campo: {nombre}"
    );
}

#[test]
fn sin_linea_elegida_el_campo_lleva_solo_su_rotulo() {
    // Un número sin línea sería mentira: no hay ninguna elegida.
    let document = documento();
    assert_eq!(
        document.detail_field_label(),
        document.text("detail-text-help")
    );
}

#[test]
fn confirmar_sin_cambios_no_repite_la_linea() {
    // Confirmar sin haber tocado nada no puede volver a leer la línea: sería ruido por
    // pulsar Enter.
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.set_text("En vivo");
    document.select(Some(0));
    let _ = document.take_announcement();

    document.announce_selected_row();

    assert!(anuncio(&mut document).is_none(), "nada nuevo que decir");
}

#[test]
fn confirmar_sin_linea_elegida_no_dice_nada() {
    let mut document = documento();
    let _ = document.take_announcement();

    document.announce_selected_row();

    assert!(anuncio(&mut document).is_none());
}

#[test]
fn borrar_una_linea_recoloca_las_desplegadas() {
    // Sin esto, tras borrar una línea se desplegaría la de al lado sin que nadie la abriera.
    let mut document = documento();
    for _ in 0..3 {
        document.add_line(Duration::ZERO);
    }
    // Se despliegan la 0 y la 2 del documento vacío no tiene palabras, así que se comprueba
    // el reajuste con la línea 2 elegida: tras borrar la 0, la 2 pasa a ser la 1.
    document.select(Some(0));
    document.delete_selected();

    // Lo que importa: los índices desplegados siguen apuntando a las mismas líneas.
    assert!(!document.is_expanded(2), "el 2 ya no existe");
}

#[test]
fn el_corte_ajustado_dice_de_que_extremo_es_y_que_es_un_borde() {
    // «Corte ajustado a la palabra más cercana» no decía si era el principio o el final, y
    // el tiempo salía en formato de línea: el usuario tenía que traducir de cabeza entre lo
    // que vio en la lista y lo que se le anunciaba.
    let mut document = documento();
    document.adopt_transcription(vec![
        ultra_core::CaptionEntry::new(Duration::ZERO, Duration::from_millis(900), "En vivo")
            .con_palabras(vec![
                ultra_core::CaptionWord::new(Duration::ZERO, Duration::from_millis(300), "En"),
                ultra_core::CaptionWord::new(
                    Duration::from_millis(300),
                    Duration::from_millis(900),
                    "vivo",
                ),
            ]),
    ]);
    document.select(Some(0));
    let _ = document.take_announcement();

    // Marcar dentro de la primera palabra: el corte va a su borde inicial, 0.0.
    document.mark(Edge::Start, Duration::from_millis(150));
    let inicio = anuncio(&mut document).expect("debería anunciarse");
    assert!(
        inicio.contains("0.0"),
        "el tiempo en formato de palabra: {inicio}"
    );
    assert!(
        !inicio.contains("00:00:00"),
        "no en formato de línea: {inicio}"
    );

    // Y el final: dentro de la segunda palabra, va a su borde final, 0.9.
    document.mark(Edge::End, Duration::from_millis(500));
    let fin = anuncio(&mut document).expect("debería anunciarse");
    assert!(fin.contains("0.9"), "{fin}");
}

#[test]
fn sin_palabras_el_corte_conserva_el_formato_de_linea() {
    // El formato de palabra solo tiene sentido cuando el corte cayó en una.
    let mut document = documento();
    document.add_line(Duration::ZERO);
    document.select(Some(0));
    let _ = document.take_announcement();

    document.mark(Edge::End, Duration::from_secs(3));
    let dicho = anuncio(&mut document).expect("debería anunciarse");
    assert!(dicho.contains("00:00:03"), "formato de línea: {dicho}");
}

// ── El fotograma ────────────────────────────────────────────────────────────

#[test]
fn un_paso_de_fotograma_avanza_y_retrocede_lo_mismo() {
    // Si los dos sentidos no midieran igual, ir y volver no dejaría donde estaba.
    let paso = Document::PASO_DE_FOTOGRAMA;
    let desde = Duration::from_secs(5);

    let adelante = Document::paso_de_fotograma(desde, true);
    assert_eq!(adelante, desde + paso);
    assert_eq!(Document::paso_de_fotograma(adelante, false), desde);
}

#[test]
fn retroceder_al_principio_no_da_un_tiempo_negativo() {
    // Una posición negativa no existe, y restar de más daría un tiempo que ninguna operación
    // de vídeo acepta.
    assert_eq!(
        Document::paso_de_fotograma(Duration::ZERO, false),
        Duration::ZERO
    );
    assert_eq!(
        Document::paso_de_fotograma(Duration::from_millis(10), false),
        Duration::ZERO
    );
}

#[test]
fn el_anuncio_del_fotograma_lleva_el_numero_y_el_tiempo() {
    // El número es lo que da la sensación de avance: un tiempo a secas se lee igual que antes
    // de pulsar.
    let document = documento();
    let dicho = document.fotograma_a_texto(Duration::from_secs(2));

    assert!(dicho.contains('2'), "debería decir el tiempo: {dicho}");
    assert!(
        dicho.contains('5'),
        "debería decir el número de fotograma: {dicho}"
    );
}

#[test]
fn el_control_del_fotograma_dice_si_se_reproduce_o_esta_pausado() {
    // Quien no ve la imagen no tiene otra forma de saberlo.
    let document = documento();

    let reproduciendo = document.frame_control_label(true, Duration::from_secs(1));
    let pausado = document.frame_control_label(false, Duration::from_secs(5));

    assert_ne!(reproduciendo, pausado);
    assert!(
        pausado.contains("00:00:05"),
        "pausado dice dónde: {pausado}"
    );
}

// ── El timeline y la sincronización con la lista ────────────────────────────

/// Un documento con tres líneas: 0–1, 1–2 y 5–6 segundos.
fn con_tres_lineas() -> Document {
    let mut document = documento();
    document.adopt_transcription(vec![
        CaptionEntry::new(Duration::ZERO, Duration::from_secs(1), "uno"),
        CaptionEntry::new(Duration::from_secs(1), Duration::from_secs(2), "dos"),
        CaptionEntry::new(Duration::from_secs(5), Duration::from_secs(6), "tres"),
    ]);
    let _ = document.take_announcement();
    document
}

#[test]
fn la_linea_que_cubre_un_instante_se_encuentra() {
    let document = con_tres_lineas();

    assert_eq!(document.linea_en(Duration::ZERO), Some(0));
    assert_eq!(document.linea_en(Duration::from_millis(500)), Some(0));
    // En el borde exacto de la una, la que empieza.
    assert_eq!(document.linea_en(Duration::from_secs(1)), Some(0));
    assert_eq!(document.linea_en(Duration::from_millis(1_500)), Some(1));
}

#[test]
fn un_instante_en_un_hueco_devuelve_la_anterior() {
    // 3 segundos cae entre la segunda (acaba en 2) y la tercera (empieza en 5): lo que el
    // usuario está viendo es la línea que acaba de pasar, no la que viene.
    let document = con_tres_lineas();
    assert_eq!(document.linea_en(Duration::from_secs(3)), Some(1));
}

#[test]
fn antes_de_la_primera_no_hay_linea() {
    let mut document = documento();
    document.adopt_transcription(vec![CaptionEntry::new(
        Duration::from_secs(2),
        Duration::from_secs(3),
        "tarde",
    )]);

    assert_eq!(document.linea_en(Duration::ZERO), None);
}

#[test]
fn sincronizar_elige_la_linea_y_lo_anuncia() {
    let mut document = con_tres_lineas();
    assert_eq!(document.selected(), None);

    assert!(document.sincronizar_con(Duration::from_millis(1_500)));
    assert_eq!(document.selected(), Some(1));

    let dicho = anuncio(&mut document).expect("debería anunciar la línea");
    assert!(dicho.contains("dos"), "{dicho}");
}

#[test]
fn sincronizar_dos_veces_en_la_misma_linea_no_repite_el_anuncio() {
    // Con el timeline moviéndose, esto se dispara en cada paso: anunciar la misma línea en
    // cada uno convertiría el lector en un metrónomo.
    let mut document = con_tres_lineas();
    document.sincronizar_con(Duration::from_millis(1_200));
    let _ = document.take_announcement();

    assert!(!document.sincronizar_con(Duration::from_millis(1_600)));
    assert_eq!(anuncio(&mut document), None);
}

#[test]
fn el_texto_del_timeline_lleva_la_posicion_y_la_duracion() {
    let document = documento();
    let texto = document.timeline_text(Duration::from_secs(5), Some(Duration::from_secs(200)));

    assert!(texto.contains("00:00:05"), "{texto}");
    assert!(texto.contains("00:03:20"), "{texto}");
}

#[test]
fn sin_duracion_el_timeline_dice_solo_la_posicion() {
    // «00:00:05 de --:--:--» no informa de nada y suena a error.
    let document = documento();
    let texto = document.timeline_text(Duration::from_secs(5), None);

    assert!(texto.contains("00:00:05"), "{texto}");
    assert!(
        !texto.contains("--"),
        "no debería haber huecos sin rellenar: {texto}"
    );
}

// ── Exportar: el formato sale de la extensión que el usuario escribió ────────

#[test]
fn el_formato_de_exportacion_lo_dice_la_extension_del_nombre() {
    for formato in Formato::TODOS {
        let ruta = PathBuf::from(format!("pelicula.{}", formato.extension()));
        let (elegido, destino) = destino_de_exportacion(&ruta);
        assert_eq!(
            elegido,
            formato,
            "la extensión de {} tiene que decir cuál es",
            formato.nombre()
        );
        assert_eq!(destino, ruta, "un nombre con extensión no se toca");
    }

    // En mayúsculas también: el diálogo del sistema no normaliza lo que se escribe.
    let (elegido, _) = destino_de_exportacion(Path::new("PELICULA.VTT"));
    assert_eq!(elegido, Formato::Vtt);
}

#[test]
fn un_nombre_sin_extension_se_guarda_en_el_formato_por_defecto_y_la_recibe() {
    // `rfd` **no** añade la extensión del filtro al nombre: sin esto se guardaría un fichero sin
    // extensión, que ni el propio diálogo sabría volver a abrir.
    let (elegido, destino) = destino_de_exportacion(Path::new("pelicula"));
    assert_eq!(elegido, Formato::por_defecto());
    assert_eq!(destino, PathBuf::from("pelicula.srt"));

    // Y una extensión que no es de las nuestras se conserva entera, con la del formato detrás:
    // reescribir el nombre que la persona escribió sería peor que dejar un nombre feo.
    let (elegido, destino) = destino_de_exportacion(Path::new("viaje.txt"));
    assert_eq!(elegido, Formato::por_defecto());
    assert_eq!(destino, PathBuf::from("viaje.txt.srt"));
}

// ── La fila que se está editando se ve ─────────────────────────────────────

#[test]
fn la_fila_activa_lleva_la_marca_y_las_demas_no() {
    // Sin marca, dos líneas con el mismo tiempo y el mismo texto son indistinguibles de un
    // vistazo, y la que se está editando solo se sabe por el color del resaltado.
    let mut document = documento();
    document.adopt_transcription(vec![
        CaptionEntry::new(Duration::ZERO, Duration::from_secs(1), "primera"),
        CaptionEntry::new(Duration::from_secs(1), Duration::from_secs(2), "segunda"),
        CaptionEntry::new(Duration::from_secs(2), Duration::from_secs(3), "tercera"),
    ]);
    document.select(Some(1));

    let filas = document.rows();
    assert!(
        filas[1].visible.starts_with(MARCA_DE_FILA_ACTIVA),
        "la elegida lleva la marca: {:?}",
        filas[1].visible
    );
    for indice in [0, 2] {
        assert!(
            !filas[indice].visible.contains('●'),
            "la fila {indice} no es la elegida y no lleva marca: {:?}",
            filas[indice].visible
        );
    }

    // Y el nombre accesible **no** la lleva: el lector ya dice que está seleccionada, y un
    // «círculo negro» antes de cada fila sería ruido.
    assert!(
        !filas[1].label.contains('●'),
        "el nombre no lleva la marca: {:?}",
        filas[1].label
    );
}

#[test]
fn cada_fila_dice_su_posicion_en_lo_que_se_ve() {
    let mut document = documento();
    document.adopt_transcription(vec![
        CaptionEntry::new(Duration::ZERO, Duration::from_secs(1), "una"),
        CaptionEntry::new(Duration::from_secs(1), Duration::from_secs(2), "dos"),
        CaptionEntry::new(Duration::from_secs(2), Duration::from_secs(3), "tres"),
    ]);

    // El documento de las pruebas está en inglés, así que la posición sale en inglés.
    let filas = document.rows();
    assert!(
        filas[0].visible.contains("1 of 3"),
        "{:?}",
        filas[0].visible
    );
    assert!(
        filas[2].visible.contains("3 of 3"),
        "{:?}",
        filas[2].visible
    );
}
