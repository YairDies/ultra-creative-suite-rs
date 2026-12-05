//! Pruebas de paridad del formato SubRip.
//!
//! Cada caso corresponde a un comportamiento concreto del original
//! (`Services/SrtService.cs`), para que una diferencia se detecte aquí y no en
//! la aplicación.

use std::time::Duration;
use ultra_core::{CaptionEntry, format_hhmmss, format_mmss_ff, format_timestamp, parse, write};

/// Un fichero `.srt` normal, con finales de línea de Windows.
const TIPICO: &str = "1\r\n00:00:01,000 --> 00:00:03,500\r\nHola, mundo.\r\n\r\n2\r\n00:00:04,000 --> 00:00:06,250\r\nSegunda línea.\r\n\r\n";

#[test]
fn analiza_un_fichero_tipico() {
    let lines = parse(TIPICO);

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].start, Duration::from_millis(1_000));
    assert_eq!(lines[0].end, Duration::from_millis(3_500));
    assert_eq!(lines[0].text, "Hola, mundo.");
    assert_eq!(lines[1].start, Duration::from_millis(4_000));
    assert_eq!(lines[1].end, Duration::from_millis(6_250));
    assert_eq!(lines[1].text, "Segunda línea.");
}

#[test]
fn la_exportacion_es_identica_a_la_entrada() {
    // Ida y vuelta sin pérdida: es la prueba central de paridad.
    assert_eq!(write(&parse(TIPICO)), TIPICO);
}

#[test]
fn usa_siempre_crlf_para_que_la_salida_no_dependa_del_sistema() {
    let out = write(&parse(TIPICO));
    assert!(out.contains("\r\n"));
    assert!(!out.replace("\r\n", "").contains('\n'));
}

#[test]
fn acepta_finales_de_linea_de_unix() {
    let unix = TIPICO.replace("\r\n", "\n");
    assert_eq!(parse(&unix), parse(TIPICO));
}

#[test]
fn descarta_el_bom_inicial() {
    let con_bom = format!("\u{feff}{TIPICO}");
    assert_eq!(parse(&con_bom), parse(TIPICO));
}

#[test]
fn une_las_lineas_de_texto_consecutivas() {
    // El original acumula el texto con `Append(' ')` entre líneas.
    let multilinea = "1\r\n00:00:01,000 --> 00:00:02,000\r\nPrimera parte\r\nsegunda parte\r\n\r\n";
    let lines = parse(multilinea);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "Primera parte segunda parte");
}

#[test]
fn ignora_los_indices_sin_bloque() {
    // Cifras sueltas fuera de un bloque no deben crear entradas.
    let suelto = "7\r\n8\r\n9\r\n";
    assert!(parse(suelto).is_empty());
}

#[test]
fn un_fichero_vacio_no_produce_entradas() {
    assert!(parse("").is_empty());
    assert_eq!(write(&[]), "");
}

#[test]
fn recorta_los_espacios_del_texto() {
    let con_espacios = "1\r\n00:00:01,000 --> 00:00:02,000\r\n   con aire   \r\n\r\n";
    assert_eq!(parse(con_espacios)[0].text, "con aire");
}

#[test]
fn acepta_espacios_alrededor_de_la_flecha() {
    let holgado = "1\r\n00:00:01,000   -->   00:00:02,000\r\nTexto\r\n\r\n";
    let lines = parse(holgado);
    assert_eq!(lines[0].start, Duration::from_millis(1_000));
    assert_eq!(lines[0].end, Duration::from_millis(2_000));
}

#[test]
fn formatea_los_sellos_de_tiempo_como_subrip() {
    assert_eq!(format_timestamp(Duration::from_millis(0)), "00:00:00,000");
    assert_eq!(
        format_timestamp(Duration::from_millis(3_661_007)),
        "01:01:01,007"
    );
    // Las horas no dan la vuelta al pasar de 24.
    assert_eq!(
        format_timestamp(Duration::from_secs(25 * 3_600)),
        "25:00:00,000"
    );
}

#[test]
fn formatea_la_etiqueta_corta_como_el_original() {
    // `mm:ss.ff`: minutos dentro de la hora, centésimas truncadas.
    assert_eq!(format_mmss_ff(Duration::from_millis(1_234)), "00:01.23");
    assert_eq!(format_mmss_ff(Duration::from_millis(125_499)), "02:05.49");
    // Pasada una hora, `mm` vuelve a empezar: es lo que hace `mm` en .NET y se
    // conserva a propósito, porque la lista muestra el mismo tiempo que antes.
    assert_eq!(
        format_mmss_ff(Duration::from_millis(3_600_000 + 125_499)),
        "02:05.49"
    );
}

#[test]
fn una_linea_sin_texto_se_conserva() {
    // El original crea la entrada aunque el texto quede vacío.
    let vacia = "1\r\n00:00:01,000 --> 00:00:02,000\r\n\r\n";
    let lines = parse(vacia);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "");
}

#[test]
fn calcula_la_duracion_sin_desbordar() {
    let linea = CaptionEntry::new(
        Duration::from_millis(5_000),
        Duration::from_millis(1_000),
        "fin antes que inicio",
    );
    assert_eq!(linea.duration(), Duration::ZERO);
}

#[test]
fn la_etiqueta_de_la_lista_es_hhmmss_y_no_da_la_vuelta() {
    // La columna del tiempo de la lista enseña horas de verdad: un subtítulo de dos horas
    // llega a 01:59:59, y el minuto 61 no existe.
    assert_eq!(format_hhmmss(Duration::from_secs(0)), "00:00:00");
    assert_eq!(format_hhmmss(Duration::from_millis(1_234)), "00:00:01");
    assert_eq!(format_hhmmss(Duration::from_secs(125)), "00:02:05");
    assert_eq!(format_hhmmss(Duration::from_secs(3_600 + 125)), "01:02:05");
    assert_eq!(
        format_hhmmss(Duration::from_secs(3_600 + 59 * 60 + 59)),
        "01:59:59"
    );
}

#[test]
fn la_linea_usa_la_etiqueta_larga() {
    let linea = CaptionEntry::new(Duration::from_secs(65), Duration::from_secs(67), "hola");
    assert_eq!(linea.start_display(), "00:01:05");
    assert_eq!(linea.end_display(), "00:01:07");
}
