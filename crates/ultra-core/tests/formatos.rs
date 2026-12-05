//! Pruebas de los formatos de subtítulo que no son SubRip.
//!
//! Lo que se comprueba aquí es lo que se rompe en silencio: que un fichero escrito se vuelva a
//! leer igual, que la cabecera esté donde tiene que estar, que un `.ass` con el texto lleno de
//! comas no pierda el final de la línea, y que el karaoke solo aparezca cuando hay palabras.

use std::time::Duration;

use ultra_core::{CaptionEntry, CaptionWord, Formato};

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
