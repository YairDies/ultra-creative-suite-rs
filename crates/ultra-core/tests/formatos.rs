//! Pruebas de los formatos de subtítulo que no son SubRip.
//!
//! Lo que se comprueba aquí es lo que se rompe en silencio: que un fichero escrito se vuelva a
//! leer igual, que la cabecera esté donde tiene que estar, que un `.ass` con el texto lleno de
//! comas no pierda el final de la línea, y que el karaoke solo aparezca cuando hay palabras.

use std::time::Duration;

use ultra_core::{
    CaptionEntry, CaptionWord, ErrorFormato, Formato, detectar_formato, exportacion_pierde_palabras,
};

fn ms(valor: u64) -> Duration {
    Duration::from_millis(valor)
}

fn linea(inicio: u64, fin: u64, texto: &str) -> CaptionEntry {
    CaptionEntry::new(ms(inicio), ms(fin), texto)
}

// ── WebVTT ──────────────────────────────────────────────────────────────────

#[test]
fn el_vtt_empieza_por_la_cabecera() {
    // Sin ella el navegador no carga el fichero, y es el error clásico al convertir desde SRT.
    let texto = Formato::Vtt.componer(&[linea(0, 1_000, "Hola")]);
    assert!(texto.starts_with("WEBVTT"), "{texto}");
}

#[test]
fn el_vtt_separa_los_milisegundos_con_punto() {
    let texto = Formato::Vtt.componer(&[linea(1_234, 5_678, "Hola")]);
    assert!(texto.contains("00:00:01.234 --> 00:00:05.678"), "{texto}");
    assert!(
        !texto.contains(','),
        "no debe quedar ninguna coma de SRT: {texto}"
    );
}

#[test]
fn ida_y_vuelta_del_vtt() {
    let lineas = vec![
        linea(0, 1_000, "En vivo"),
        linea(1_000, 2_500, "comparando los dos"),
    ];
    let texto = Formato::Vtt.componer(&lineas);
    let leidas = Formato::Vtt.analizar(&texto);
    assert_eq!(leidas.len(), 2);
    assert_eq!(leidas[0].text, "En vivo");
    assert_eq!(leidas[1].start, ms(1_000));
    assert_eq!(leidas[1].end, ms(2_500));
}

#[test]
fn el_vtt_admite_sellos_sin_horas() {
    // Un `.vtt` hecho a mano escribe `00:01.000`, y el formato lo permite.
    let texto = "WEBVTT\n\n00:01.000 --> 00:04.000\nHola\n";
    let leidas = Formato::Vtt.analizar(texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].start, ms(1_000));
    assert_eq!(leidas[0].end, ms(4_000));
}

#[test]
fn el_vtt_se_salta_los_bloques_de_apoyo() {
    // Los `NOTE` son comentarios, y su texto no es un subtítulo aunque lo parezca.
    let texto = "WEBVTT\n\nNOTE Esto es un comentario\nque ocupa dos lineas\n\n00:00:01.000 --> 00:00:02.000\nDe verdad\n";
    let leidas = Formato::Vtt.analizar(texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "De verdad");
}

#[test]
fn el_vtt_se_salta_los_identificadores_de_bloque() {
    let texto = "WEBVTT\n\nc1\n00:00:01.000 --> 00:00:02.000\nHola\n";
    let leidas = Formato::Vtt.analizar(texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola");
}

#[test]
fn el_vtt_acepta_las_centesimas_y_las_rellena() {
    // `.5` es medio segundo y `.05` son cincuenta milésimas, no cinco.
    let texto = "WEBVTT\n\n00:00:00.5 --> 00:00:01.05\nHola\n";
    let leidas = Formato::Vtt.analizar(texto);
    assert_eq!(leidas[0].start, ms(500));
    assert_eq!(leidas[0].end, ms(1_050));
}

#[test]
fn una_linea_vacia_no_rompe_el_vtt() {
    // Un bloque acabado en blanco se lee como bloque cerrado y la línea desaparecería.
    let texto = Formato::Vtt.componer(&[linea(0, 1_000, "")]);
    let leidas = Formato::Vtt.analizar(&texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "");
}

// ── SubStation Alpha ────────────────────────────────────────────────────────

#[test]
fn el_ass_lleva_las_tres_secciones() {
    let texto = Formato::Ass.componer(&[linea(0, 1_000, "Hola")]);
    assert!(texto.contains("[Script Info]"), "{texto}");
    assert!(texto.contains("[V4+ Styles]"), "{texto}");
    assert!(texto.contains("[Events]"), "{texto}");
}

#[test]
fn el_ass_usa_centesimas_y_no_milesimas() {
    // `0:00:01.23` es un segundo y veintitrés centésimas: el formato no tiene milésimas.
    let texto = Formato::Ass.componer(&[linea(1_230, 4_560, "Hola")]);
    assert!(texto.contains("0:00:01.23"), "{texto}");
    assert!(texto.contains("0:00:04.56"), "{texto}");
}

#[test]
fn ida_y_vuelta_del_ass() {
    let lineas = vec![
        linea(0, 1_000, "En vivo"),
        linea(1_000, 2_500, "comparando"),
    ];
    let texto = Formato::Ass.componer(&lineas);
    let leidas = Formato::Ass.analizar(&texto);
    assert_eq!(leidas.len(), 2);
    assert_eq!(leidas[0].text, "En vivo");
    assert_eq!(leidas[1].text, "comparando");
    assert_eq!(leidas[1].start, ms(1_000));
}

#[test]
fn el_ass_conserva_las_comas_del_texto() {
    // El último campo es el texto y puede llevar comas: partir por todas se come el subtítulo.
    let texto = Formato::Ass.componer(&[linea(0, 1_000, "uno, dos, tres")]);
    let leidas = Formato::Ass.analizar(&texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "uno, dos, tres");
}

#[test]
fn sin_palabras_no_hay_karaoke() {
    // Repartir el texto en trozos iguales daría un karaoke que va a destiempo, y eso es peor
    // que no llevarlo.
    let texto = Formato::Ass.componer(&[linea(0, 1_000, "En vivo")]);
    assert!(!texto.contains("\\k"), "{texto}");
}

#[test]
fn con_palabras_el_karaoke_lleva_sus_tiempos() {
    let con_palabras = CaptionEntry::new(ms(0), ms(1_000), "En vivo").con_palabras(vec![
        CaptionWord::new(ms(0), ms(300), "En"),
        CaptionWord::new(ms(300), ms(1_000), "vivo"),
    ]);
    let texto = Formato::Ass.componer(&[con_palabras]);

    // `En` dura 300 ms, que son 30 centésimas; `vivo`, 700 ms, que son 70.
    assert!(texto.contains("{\\k30}En"), "{texto}");
    assert!(texto.contains("{\\k70}vivo"), "{texto}");
}

#[test]
fn el_karaoke_se_borra_al_importar_y_queda_el_texto() {
    // Si no, el texto de la línea empezaría por `{\k30}`, que no es lo que se dijo.
    let con_palabras = CaptionEntry::new(ms(0), ms(1_000), "En vivo").con_palabras(vec![
        CaptionWord::new(ms(0), ms(300), "En"),
        CaptionWord::new(ms(300), ms(1_000), "vivo"),
    ]);
    let texto = Formato::Ass.componer(&[con_palabras]);
    let leidas = Formato::Ass.analizar(&texto);

    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "En vivo");
}

#[test]
fn un_ass_con_los_campos_en_otro_orden_se_lee_bien() {
    // El fichero declara el orden en su `Format:`, y hay herramientas que lo cambian.
    let texto = concat!(
        "[Events]\n",
        "Format: Start, End, Style, Text\n",
        "Dialogue: 0:00:01.00,0:00:02.00,Default,Hola\n"
    );
    let leidas = Formato::Ass.analizar(texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola");
    assert_eq!(leidas[0].start, ms(1_000));
}

#[test]
fn un_texto_con_llaves_no_rompe_el_fichero() {
    // Una llave se leería como el principio de una etiqueta y se comería el resto.
    let texto = Formato::Ass.componer(&[linea(0, 1_000, "un {ejemplo}")]);
    let leidas = Formato::Ass.analizar(&texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "un (ejemplo)");
}

// ── El catálogo ─────────────────────────────────────────────────────────────

#[test]
fn el_formato_por_defecto_es_srt() {
    assert_eq!(Formato::por_defecto(), Formato::Srt);
    assert_eq!(Formato::TODOS[0], Formato::Srt);
}

#[test]
fn cada_formato_tiene_su_extension() {
    assert_eq!(Formato::Srt.extension(), "srt");
    assert_eq!(Formato::Vtt.extension(), "vtt");
    assert_eq!(Formato::Ass.extension(), "ass");
}

#[test]
fn la_extension_se_reconoce_sin_distinguir_mayusculas() {
    assert_eq!(Formato::desde_extension("VTT"), Some(Formato::Vtt));
    assert_eq!(Formato::desde_extension("srt"), Some(Formato::Srt));
    assert_eq!(Formato::desde_extension("txt"), None);
}

#[test]
fn todas_las_extensiones_del_catalogo_se_reconocen() {
    for formato in Formato::TODOS {
        assert_eq!(
            Formato::desde_extension(formato.extension()),
            Some(formato),
            "{} no se reconoce",
            formato.nombre()
        );
    }
}

// ── La ida y vuelta de los cuatro formatos ──────────────────────────────────

/// Las líneas de la ida y vuelta: dos líneas, la primera con palabras.
///
/// Las palabras van **encadenadas** —cada una empieza donde acabó la anterior— y los tiempos son
/// múltiplos de 10 ms. Las dos cosas son lo que el karaoke del `.ass` necesita para poder
/// devolverlas iguales: guarda duraciones, así que un hueco entre palabras o una centésima suelta
/// no tienen dónde escribirse.
fn lineas_con_palabras() -> Vec<CaptionEntry> {
    vec![
        linea(0, 900, "Hola mundo").con_palabras(vec![
            CaptionWord::new(ms(0), ms(400), "Hola "),
            CaptionWord::new(ms(400), ms(900), "mundo"),
        ]),
        linea(1_000, 2_500, "Sin palabras"),
    ]
}

#[test]
fn solo_el_srt_pierde_las_palabras_al_exportar() {
    // La condición vive en el núcleo y se prueba sin ventana: así las dos interfaces no pueden
    // divergir, y el día que se añada otro formato que las pierda se toca un solo sitio.
    let con_palabras = lineas_con_palabras();
    let sin_palabras = vec![
        linea(0, 900, "Hola mundo"),
        linea(1_000, 2_500, "Sin palabras"),
    ];
    let vacio: Vec<CaptionEntry> = Vec::new();

    // SubRip con palabras: es el único caso que pierde algo, y el que merece el aviso.
    assert!(exportacion_pierde_palabras(&con_palabras, Formato::Srt));

    // SubRip sin palabras: no hay nada que perder, así que avisar sería ruido. Es la mitad de
    // la condición, y la que se olvida.
    assert!(!exportacion_pierde_palabras(&sin_palabras, Formato::Srt));

    // Los otros tres formatos sí las guardan, con palabras o sin ellas.
    for formato in [Formato::Vtt, Formato::Ass, Formato::Json] {
        assert!(
            !exportacion_pierde_palabras(&con_palabras, formato),
            "{} guarda las palabras y no debe avisar",
            formato.nombre()
        );
    }

    // Un documento vacío no pierde nada, aunque el formato sea el que pierde.
    assert!(!exportacion_pierde_palabras(&vacio, Formato::Srt));
}

#[test]
fn ida_y_vuelta_del_srt_sin_palabras() {
    // El `.srt` es el único que no tiene dónde guardarlas: el texto y los tiempos vuelven, y las
    // palabras se quedan por el camino. Es una pérdida del formato, no del programa.
    let lineas = lineas_con_palabras();
    let leidas = Formato::Srt.analizar(&Formato::Srt.componer(&lineas));

    assert_eq!(leidas.len(), 2);
    assert_eq!(leidas[0].text, "Hola mundo");
    assert_eq!(leidas[0].start, ms(0));
    assert_eq!(leidas[0].end, ms(900));
    assert!(leidas[0].words.is_empty(), "el `.srt` no guarda palabras");
    assert_eq!(leidas[1], lineas[1]);
}

#[test]
fn ida_y_vuelta_del_vtt_con_palabras() {
    let lineas = lineas_con_palabras();
    let leidas = Formato::Vtt.analizar(&Formato::Vtt.componer(&lineas));

    // Ni el texto ni las palabras ni los tiempos cambian: son los tres lo que el formato guarda.
    assert_eq!(leidas, lineas);
}

#[test]
fn ida_y_vuelta_del_ass_con_palabras() {
    let lineas = lineas_con_palabras();
    let leidas = Formato::Ass.analizar(&Formato::Ass.componer(&lineas));

    assert_eq!(leidas, lineas);
}

#[test]
fn ida_y_vuelta_del_json_con_palabras() {
    let lineas = lineas_con_palabras();
    let leidas = Formato::Json.analizar(&Formato::Json.componer(&lineas));

    assert_eq!(leidas, lineas);
}

#[test]
fn el_espacio_va_al_final_de_la_palabra_anterior() {
    // La convención del modelo: `"En "` y `"vivo"`. El sello del `.vtt` y la etiqueta del `.ass`
    // van **entre** las dos, o sea después del espacio.
    let con_palabras = || {
        CaptionEntry::new(ms(0), ms(1_000), "En vivo").con_palabras(vec![
            CaptionWord::new(ms(0), ms(400), "En "),
            CaptionWord::new(ms(400), ms(1_000), "vivo"),
        ])
    };

    let vtt = Formato::Vtt.componer(&[con_palabras()]);
    assert!(vtt.contains("<00:00:00.000>En <00:00:00.400>vivo"), "{vtt}");

    let ass = Formato::Ass.componer(&[con_palabras()]);
    assert!(ass.contains("{\\k40}En {\\k60}vivo"), "{ass}");
}

#[test]
fn sin_el_espacio_se_escribe_uno_al_final_de_la_palabra_anterior() {
    // Si quien llama no lo puso, se escribe uno —ni dos—, porque pegar las palabras no es lo que
    // quiso nadie. Es la única vez que el exportador añade un espacio.
    let con_palabras = CaptionEntry::new(ms(0), ms(1_000), "En vivo").con_palabras(vec![
        CaptionWord::new(ms(0), ms(400), "En"),
        CaptionWord::new(ms(400), ms(1_000), "vivo"),
    ]);

    let vtt = Formato::Vtt.componer(&[con_palabras]);
    assert!(vtt.contains("<00:00:00.000>En <00:00:00.400>vivo"), "{vtt}");

    // El texto de la línea vuelve igual, y el de la primera palabra con el espacio que se
    // escribió, que es donde la convención lo pone.
    let leidas = Formato::Vtt.analizar(&vtt);
    assert_eq!(leidas[0].text, "En vivo");
    assert_eq!(leidas[0].words[0].text, "En ");
}

// ── SubStation Alpha: el karaoke al importar ────────────────────────────────

#[test]
fn el_ass_lee_el_karaoke_acumulando_los_tiempos() {
    // `{\k50}` no es un instante: son 500 ms desde el principio del `Dialogue`, y la duración
    // mide la palabra que viene detrás. La última acaba donde acaba la línea, porque el karaoke
    // no dice cuánto dura.
    let texto = concat!(
        "[Events]\n",
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        "Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,{\\k50}Hola {\\k30}mundo\n"
    );

    let leidas = Formato::Ass.analizar(texto);
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola mundo", "las etiquetas no son texto");
    assert_eq!(leidas[0].words.len(), 2);
    assert_eq!(leidas[0].words[0].text, "Hola ");
    assert_eq!(leidas[0].words[0].start, ms(1_000));
    assert_eq!(leidas[0].words[0].end, ms(1_500));
    assert_eq!(leidas[0].words[1].text, "mundo");
    assert_eq!(leidas[0].words[1].start, ms(1_500));
    assert_eq!(
        leidas[0].words[1].end,
        ms(3_000),
        "la última acaba con la línea"
    );
}

#[test]
fn el_ass_lee_las_cuatro_formas_de_karaoke_y_lo_demas_lo_ignora() {
    let texto = concat!(
        "[Events]\n",
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        "Dialogue: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,{\\k10}uno {\\kf10}dos\n",
        "Dialogue: 0,0:00:02.00,0:00:03.00,Default,,0,0,0,,{\\K10}tres {\\ko10}cuatro\n",
        "Dialogue: 0,0:00:04.00,0:00:05.00,Default,,0,0,0,,{\\i1\\k10}cinco {\\pos(10,20)\\kf10}seis\n"
    );

    let leidas = Formato::Ass.analizar(texto);
    assert_eq!(leidas.len(), 3);
    for (linea, esperado) in leidas.iter().zip(["uno dos", "tres cuatro", "cinco seis"]) {
        assert_eq!(linea.text, esperado);
        assert_eq!(linea.words.len(), 2, "{esperado}: dos palabras");
    }

    // El reloj de cada `Dialogue` empieza en su propio principio, no en el de la película.
    assert_eq!(leidas[0].words[1].start, ms(100));
    assert_eq!(leidas[1].words[0].start, ms(2_000));
    assert_eq!(leidas[2].words[0].start, ms(4_000));
}

#[test]
fn el_ass_no_lee_kt_porque_es_un_instante_y_no_una_duracion() {
    // `{\kt500}` da un instante absoluto en milésimas, no una duración. Leerlo como duración
    // daría tiempos que no son los del fichero, así que no se lee y la línea se queda sin
    // palabras, con su texto limpio.
    let texto = concat!(
        "[Events]\n",
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        "Dialogue: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,{\\kt500}Hola\n"
    );

    let leidas = Formato::Ass.analizar(texto);
    assert_eq!(leidas[0].text, "Hola");
    assert!(leidas[0].words.is_empty());
}

#[test]
fn el_ass_no_puede_guardar_un_hueco_entre_palabras() {
    // El karaoke encadena duraciones: no hay forma de decir «espera 100 ms y no escribas nada».
    // La segunda palabra vuelve donde acabó la primera, y eso está documentado en el módulo: la
    // alternativa —inventar un trozo vacío— metería una palabra que nadie dijo.
    let con_hueco = CaptionEntry::new(ms(0), ms(1_000), "Hola mundo").con_palabras(vec![
        CaptionWord::new(ms(0), ms(400), "Hola "),
        CaptionWord::new(ms(500), ms(1_000), "mundo"),
    ]);

    let leidas = Formato::Ass.analizar(&Formato::Ass.componer(&[con_hueco]));
    assert_eq!(leidas[0].text, "Hola mundo");
    assert_eq!(
        leidas[0].words[1].start,
        ms(400),
        "el hueco no se puede escribir"
    );
}

#[test]
fn el_ass_cambia_los_saltos_de_linea_por_espacios_tambien_en_el_karaoke() {
    let texto = concat!(
        "[Events]\n",
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        "Dialogue: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,{\\k10}uno\\Ndos\n"
    );

    let leidas = Formato::Ass.analizar(texto);
    assert_eq!(leidas[0].text, "uno dos");
}

// ── WebVTT: los sellos de palabra al importar ───────────────────────────────

#[test]
fn el_vtt_lee_los_sellos_de_palabra() {
    let texto = "WEBVTT\n\n00:00:01.000 --> 00:00:03.000\n<00:00:01.000>En <00:00:01.500>vivo\n";
    let leidas = Formato::Vtt.analizar(texto);

    assert_eq!(leidas[0].text, "En vivo", "los sellos no son texto");
    assert_eq!(leidas[0].words.len(), 2);
    assert_eq!(leidas[0].words[0].text, "En ");
    assert_eq!(leidas[0].words[0].start, ms(1_000));
    assert_eq!(leidas[0].words[0].end, ms(1_500));
    assert_eq!(leidas[0].words[1].text, "vivo");
    assert_eq!(leidas[0].words[1].start, ms(1_500));
    assert_eq!(
        leidas[0].words[1].end,
        ms(3_000),
        "la última acaba con el bloque"
    );
}

#[test]
fn el_vtt_acepta_los_sellos_con_horas_y_sin_ellas() {
    // `MM:SS.mmm` es válido en el formato, y un fichero hecho a mano lo usa.
    let texto = "WEBVTT\n\n00:01.000 --> 00:04.000\n<00:01.000>Hola <00:02.500>mundo\n";
    let leidas = Formato::Vtt.analizar(texto);

    assert_eq!(leidas[0].text, "Hola mundo");
    assert_eq!(leidas[0].words[0].start, ms(1_000));
    assert_eq!(leidas[0].words[1].start, ms(2_500));
    assert_eq!(leidas[0].words[1].end, ms(4_000));
}

#[test]
fn el_vtt_no_inventa_palabras_que_no_traiga() {
    let leidas = Formato::Vtt.analizar("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHola\n");

    assert_eq!(leidas[0].text, "Hola");
    assert!(leidas[0].words.is_empty());
}

#[test]
fn el_vtt_deja_en_el_texto_las_etiquetas_que_no_son_sellos() {
    // `<v Ana>` no es un instante: se queda en el texto, como se quedaba antes de entender los
    // sellos, porque el modelo no tiene dónde guardar quién habla.
    let leidas = Formato::Vtt.analizar("WEBVTT\n\n00:00:01.000 --> 00:00:02.000\n<v Ana>Hola\n");

    assert_eq!(leidas[0].text, "<v Ana>Hola");
    assert!(leidas[0].words.is_empty());
}

// ── El JSON interno ─────────────────────────────────────────────────────────

#[test]
fn el_json_guarda_comillas_acentos_y_emoji_sin_perderlos() {
    // Es lo que justifica que este formato use `serde`: texto arbitrario que hay que escapar
    // bien, y un carácter mal escapado estropea el fichero entero.
    let textos = vec![
        "dijo \"hola\" y se fue",
        "café con leche y ñandú",
        "un emoji 😀 y una barra \\ invertida",
    ];
    let lineas: Vec<CaptionEntry> = textos.iter().map(|texto| linea(0, 1_000, texto)).collect();
    let leidas = Formato::Json.analizar(&Formato::Json.componer(&lineas));

    assert_eq!(leidas.len(), textos.len());
    for (leida, esperado) in leidas.iter().zip(&textos) {
        assert_eq!(&leida.text, esperado);
    }
}

#[test]
fn el_json_mal_formado_falla_con_motivo() {
    let error = Formato::Json
        .analizar_con_error("{\"captions\": [")
        .expect_err("el JSON está a medias y debería fallar");

    assert!(matches!(error, ErrorFormato::JsonInvalido(_)), "{error}");
    assert!(error.to_string().contains("JSON"), "{error}");
}

#[test]
fn el_json_de_una_version_futura_falla_diciendo_cual() {
    let error = Formato::Json
        .analizar_con_error("{\"version\": 2, \"captions\": []}")
        .expect_err("la versión 2 no se entiende");

    assert_eq!(
        error,
        ErrorFormato::VersionNoSoportada {
            declarada: "2".to_string()
        }
    );
    let dicho = error.to_string();
    assert!(dicho.contains('2'), "debería decir la que trae: {dicho}");
    assert!(
        dicho.contains('1'),
        "debería decir la que se entiende: {dicho}"
    );
}

#[test]
fn el_json_de_version_cero_falla() {
    // La versión 0 no existe: el formato empieza en la 1, y decirlo es mejor que leerlo.
    let error = Formato::Json
        .analizar_con_error("{\"version\": 0, \"captions\": []}")
        .expect_err("la versión 0 no existe");

    assert_eq!(
        error,
        ErrorFormato::VersionNoSoportada {
            declarada: "0".to_string()
        }
    );
}

#[test]
fn el_json_de_version_no_entera_falla() {
    for malo in ["1.5", "\"1\"", "null", "true"] {
        let texto = format!("{{\"version\": {malo}, \"captions\": []}}");
        let error = Formato::Json
            .analizar_con_error(&texto)
            .expect_err("la versión tiene que ser un número entero");

        assert!(
            matches!(error, ErrorFormato::VersionNoEntera { .. }),
            "{malo}: {error}"
        );
    }
}

#[test]
fn el_json_sin_version_se_lee_como_la_primera() {
    // Los primeros documentos que se guardaron no la llevaban, y tienen que seguir abriéndose.
    let leidas = Formato::Json
        .analizar("{\"captions\": [{\"start\": 0, \"end\": 1000, \"text\": \"Hola\"}]}");

    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola");
    assert_eq!(leidas[0].end, ms(1_000));
    assert!(leidas[0].words.is_empty(), "sin `words` no hay palabras");
}

#[test]
fn el_json_lee_los_tiempos_enteros_y_reales_siempre_en_milisegundos() {
    let leidas = Formato::Json
        .analizar("{\"captions\": [{\"start\": 1500, \"end\": 2000.5, \"text\": \"Hola\"}]}");

    assert_eq!(leidas[0].start, ms(1_500));
    // `2000.5` son 2 000 ms y medio: la unidad no se adivina, es la del formato.
    assert_eq!(leidas[0].end, Duration::from_micros(2_000_500));
}

#[test]
fn el_json_no_admite_un_tiempo_negativo() {
    let error = Formato::Json
        .analizar_con_error("{\"captions\": [{\"start\": -1, \"end\": 0, \"text\": \"Hola\"}]}")
        .expect_err("un tiempo negativo no existe");

    assert!(matches!(error, ErrorFormato::JsonInvalido(_)), "{error}");
}

// ── La detección del formato ────────────────────────────────────────────────

#[test]
fn el_formato_se_detecta_por_el_contenido() {
    // Los cuatro casos del plan, sin extensión de la que fiarse.
    assert_eq!(
        detectar_formato("WEBVTT\n\n00:00.000 --> 00:02.000\nHola", None),
        Some(Formato::Vtt)
    );
    assert_eq!(
        detectar_formato("[Script Info]\nScriptType: v4.00+\n", None),
        Some(Formato::Ass)
    );
    assert_eq!(
        detectar_formato("1\n00:00:00,000 --> 00:00:02,000\nHola", None),
        Some(Formato::Srt)
    );
    assert_eq!(
        detectar_formato("{\"captions\": []}", None),
        Some(Formato::Json)
    );
}

#[test]
fn la_extension_manda_sobre_el_contenido_y_ssa_es_ass() {
    // Se pide por su nombre y se lee como su nombre dice, aunque dentro haya otra cosa: quien
    // eligió el fichero sabía cómo se llamaba.
    assert_eq!(
        Formato::detectar_formato("WEBVTT\n\n", Some("ass")),
        Some(Formato::Ass)
    );

    // `.ssa` es el nombre viejo del mismo formato.
    assert_eq!(Formato::desde_extension("ssa"), Some(Formato::Ass));
    assert_eq!(Formato::desde_extension("SSA"), Some(Formato::Ass));
    assert_eq!(Formato::desde_extension("json"), Some(Formato::Json));
}

#[test]
fn la_deteccion_tolera_el_bom_y_las_lineas_en_blanco() {
    assert_eq!(
        detectar_formato("\u{feff}WEBVTT\n\n", None),
        Some(Formato::Vtt)
    );
    assert_eq!(
        detectar_formato("\u{feff}\n\n{\"version\": 1}", None),
        Some(Formato::Json)
    );
}

#[test]
fn la_deteccion_no_ve_formato_donde_no_lo_hay() {
    assert_eq!(detectar_formato("", None), None);
    assert_eq!(detectar_formato("hola\nqué tal", None), None);
    assert_eq!(detectar_formato("{ sin ser un subtítulo }", None), None);
}

#[test]
fn el_json_es_el_ultimo_del_catalogo() {
    assert_eq!(
        Formato::TODOS,
        [Formato::Srt, Formato::Vtt, Formato::Ass, Formato::Json]
    );
    assert_eq!(Formato::Json.nombre(), "JSON");
    assert_eq!(Formato::Json.extension(), "json");
    assert_eq!(
        Formato::por_defecto(),
        Formato::Srt,
        "el de siempre sigue primero"
    );
}

// ── El fichero de verdad ────────────────────────────────────────────────────

#[test]
fn importar_mira_el_contenido_cuando_la_extension_no_dice_nada() {
    let path =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("captions-sin-extension.txt");
    std::fs::write(&path, "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHola\n")
        .expect("debería escribirse");

    let leidas = ultra_core::importar(&path).expect("debería leerse");
    assert_eq!(leidas.len(), 1);
    assert_eq!(leidas[0].text, "Hola");
}

#[test]
fn importar_cuenta_el_motivo_cuando_el_json_no_se_lee() {
    let path =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("captions-version-futura.json");
    std::fs::write(&path, "{\"version\": 9, \"captions\": []}").expect("debería escribirse");

    let error = ultra_core::importar(&path).expect_err("la versión 9 no se entiende");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);

    let dicho = error.to_string();
    assert!(dicho.contains('9'), "{dicho}");
    assert!(dicho.contains("versión"), "{dicho}");
}

// ── Los finales de línea ────────────────────────────────────────────────────

/// El mismo texto, con finales de línea de Windows.
fn con_crlf(texto: &str) -> String {
    texto.replace('\n', "\r\n")
}

#[test]
fn cada_formato_escribe_sus_finales_de_linea() {
    // El SubRip va en `CRLF`, que es lo que el formato espera y lo que produce la obra original;
    // los otros tres, en `LF`. La salida no puede depender del sistema donde se compile.
    let lineas = lineas_con_palabras();

    for formato in Formato::TODOS {
        let texto = formato.componer(&lineas);
        assert_eq!(
            texto.contains('\r'),
            formato == Formato::Srt,
            "{}: no es el final de línea que le toca",
            formato.nombre()
        );

        if formato == Formato::Srt {
            assert!(
                !texto.replace("\r\n", "").contains('\n'),
                "no puede quedar ningún `LF` suelto"
            );
        }
    }
}

#[test]
fn los_cuatro_formatos_leen_igual_con_lf_y_con_crlf() {
    // El final de línea no es parte de lo que dice el fichero: un SubRip en `CRLF` y un JSON en
    // `LF` se leen igual, y al revés también.
    let casos = [
        (Formato::Srt, "1\n00:00:01,000 --> 00:00:02,000\nHola\n\n"),
        (
            Formato::Vtt,
            "WEBVTT\n\n00:00:01.000 --> 00:00:03.000\n<00:00:01.000>En <00:00:01.500>vivo\n",
        ),
        (
            Formato::Ass,
            "[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,{\\k50}En {\\k150}vivo\n",
        ),
        (
            Formato::Json,
            "{\n  \"version\": 1,\n  \"captions\": []\n}\n",
        ),
    ];

    for (formato, texto) in casos {
        assert_eq!(
            formato.analizar(texto),
            formato.analizar(&con_crlf(texto)),
            "{}: con `LF` y con `CRLF`",
            formato.nombre()
        );
    }
}
