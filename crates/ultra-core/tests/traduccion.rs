//! La lógica de traducción, sin interfaz y sin red.
//!
//! Lo que se comprueba aquí es lo que no se ve: que el prompt lleve todas las piezas, que una
//! respuesta envuelta en texto se lea igual, y sobre todo que traducir **no toque** los tiempos
//! ni las palabras de las líneas.

use std::time::Duration;

use ultra_core::{
    CaptionEntry, CaptionWord, Contexto, ErrorDeTraduccion, Glosario, Lote, Tono, agrupar_lotes,
    aplicar_traduccion, construir_prompt, contexto_deslizante, mensaje_del_lote, parsear_respuesta,
};

fn linea(inicio: u64, texto: &str) -> CaptionEntry {
    CaptionEntry::new(
        Duration::from_secs(inicio),
        Duration::from_secs(inicio + 1),
        texto,
    )
}

fn documento(cuantas: usize) -> Vec<CaptionEntry> {
    (0..cuantas)
        .map(|indice| linea(indice as u64, &format!("linea {indice}")))
        .collect()
}

#[test]
fn el_prompt_lleva_idioma_tono_glosario_y_contexto() {
    let lineas = documento(12);
    let lotes = agrupar_lotes(&lineas, 5);
    let contexto = contexto_deslizante(&lineas, &lotes[1], 2);
    let glosario = Glosario::parsear("API: interfaz de programación");

    let prompt = construir_prompt(
        "español",
        Tono::Literario,
        &glosario,
        "usa español de México",
        &lotes[1],
        &contexto,
    );

    assert!(prompt.contains("español"), "el idioma: {prompt}");
    assert!(prompt.contains("literary"), "el tono: {prompt}");
    assert!(
        prompt.contains("API -> interfaz de programación"),
        "{prompt}"
    );
    assert!(
        prompt.contains("usa español de México"),
        "los requisitos: {prompt}"
    );
    // El contexto va marcado como lo que es y con la prohibición de traducirlo.
    assert!(prompt.contains("linea 3"), "el contexto de antes: {prompt}");
    assert!(prompt.contains("do not translate them"), "{prompt}");
    // Y se pide JSON estricto, que es lo que hace que la respuesta se pueda leer.
    assert!(prompt.contains("JSON array"), "{prompt}");
}

#[test]
fn el_prompt_no_inventa_secciones_que_no_hay() {
    // Sin glosario ni requisitos, esas dos partes no aparecen: un prompt lleno de «(vacío)»
    // confunde al modelo y no dice nada.
    let lineas = documento(3);
    let lotes = agrupar_lotes(&lineas, 3);
    let prompt = construir_prompt(
        "inglés",
        Tono::Neutral,
        &Glosario::default(),
        "   ",
        &lotes[0],
        &Contexto::default(),
    );

    assert!(!prompt.contains("Additional requirements"));
    assert!(!prompt.contains("For reference only"));
    assert!(!prompt.contains("Use exactly these translations"));
}

#[test]
fn el_lote_viaja_como_json_con_identificador_y_texto() {
    // El identificador es la posición en el documento, y es lo que permite emparejar la
    // respuesta aunque el modelo se salte una línea.
    let lineas = documento(3);
    let lotes = agrupar_lotes(&lineas, 2);

    assert_eq!(lotes.len(), 2);
    assert_eq!(lotes[0].lineas, vec![0, 1]);
    assert_eq!(lotes[1].lineas, vec![2]);
    assert!(lotes[1].texto.contains("\"id\":2"));
    assert!(lotes[1].texto.contains("linea 2"));
    assert_eq!(mensaje_del_lote(&lotes[1]), lotes[1].texto);
}

#[test]
fn un_documento_de_ciento_veinte_lineas_da_tres_lotes_de_cincuenta() {
    let lineas = documento(120);
    let lotes = agrupar_lotes(&lineas, 50);

    assert_eq!(lotes.len(), 3);
    assert_eq!(lotes[0].lineas.len(), 50);
    assert_eq!(lotes[1].lineas.len(), 50);
    assert_eq!(lotes[2].lineas.len(), 20);
    // Y no se pierde ninguna ni se repite: los índices son los del documento, en orden.
    let todos: Vec<usize> = lotes.iter().flat_map(|lote| lote.lineas.clone()).collect();
    assert_eq!(todos, (0..120).collect::<Vec<usize>>());
}

#[test]
fn el_contexto_trae_las_de_antes_y_las_de_despues() {
    let lineas = documento(12);
    let lotes = agrupar_lotes(&lineas, 3);
    // El segundo lote es 3..6; con ventana de dos, el contexto es 1..3 y 6..8.
    let contexto = contexto_deslizante(&lineas, &lotes[1], 2);

    assert_eq!(contexto.antes, vec!["linea 1", "linea 2"]);
    assert_eq!(contexto.despues, vec!["linea 6", "linea 7"]);
}

#[test]
fn el_contexto_se_corta_en_los_extremos() {
    let lineas = documento(4);
    let lotes = agrupar_lotes(&lineas, 2);

    let primero = contexto_deslizante(&lineas, &lotes[0], 5);
    assert!(primero.antes.is_empty(), "no hay nada antes del primero");
    assert_eq!(primero.despues, vec!["linea 2", "linea 3"]);

    let ultimo = contexto_deslizante(&lineas, &lotes[1], 5);
    assert_eq!(ultimo.antes, vec!["linea 0", "linea 1"]);
    assert!(ultimo.despues.is_empty());
}

#[test]
fn una_respuesta_valida_se_lee() {
    let pares = parsear_respuesta(r#"[{"id": 0, "text": "hola"}, {"id": 1, "text": "adios"}]"#)
        .expect("tiene que leerse");
    assert_eq!(
        pares,
        vec![(0, "hola".to_string()), (1, "adios".to_string())]
    );
}

#[test]
fn una_respuesta_envuelta_en_texto_tambien_se_lee() {
    // Es lo que hace un modelo charlatán: una frase antes, un bloque de código, y el JSON
    // dentro. Perder el lote por eso seria absurdo.
    let envuelta = "Here is the translation:\n\n```json\n[{\"id\": 3, \"text\": \"ciao\"}]\n```";
    let pares = parsear_respuesta(envuelta).expect("se extrae del texto");
    assert_eq!(pares, vec![(3, "ciao".to_string())]);
}

#[test]
fn un_identificador_como_cadena_tambien_vale() {
    let pares = parsear_respuesta(r#"[{"id": "7", "text": "x"}]"#).expect("se lee");
    assert_eq!(pares, vec![(7, "x".to_string())]);
}

#[test]
fn una_respuesta_malformada_es_un_error() {
    assert_eq!(
        parsear_respuesta("no pienso devolver json"),
        Err(ErrorDeTraduccion::RespuestaIllegible(
            "no pienso devolver json".to_string()
        ))
    );
    assert_eq!(
        parsear_respuesta("   "),
        Err(ErrorDeTraduccion::RespuestaVacia)
    );
    // Y un array vacío no es un éxito: es no haber traducido nada.
    assert!(parsear_respuesta("[]").is_err());
}

#[test]
fn traducir_cambia_el_texto_y_nada_mas() {
    let palabra = CaptionWord::new(Duration::ZERO, Duration::from_millis(500), "hola");
    let mut lineas = vec![linea(0, "hola").con_palabras(vec![palabra.clone()])];
    let lotes = agrupar_lotes(&lineas, 10);

    let pares = vec![(0, "hello".to_string())];
    let resultado = aplicar_traduccion(&mut lineas, &pares, &lotes[0]);

    assert_eq!(lineas[0].text, "hello");
    assert_eq!(lineas[0].start, Duration::ZERO, "el inicio no se toca");
    assert_eq!(lineas[0].end, Duration::from_secs(1), "el fin no se toca");
    assert_eq!(lineas[0].words, vec![palabra], "las palabras no se tocan");
    assert_eq!(resultado.traducidas, 1);
    assert!(resultado.fallidas.is_empty());
}

#[test]
fn la_linea_que_el_modelo_omite_conserva_su_texto_y_se_marca() {
    let mut lineas = documento(2);
    let lotes = agrupar_lotes(&lineas, 10);

    // El modelo devuelve solo la primera: la segunda se queda como estaba.
    let pares = vec![(0, "first".to_string())];
    let resultado = aplicar_traduccion(&mut lineas, &pares, &lotes[0]);

    assert_eq!(lineas[0].text, "first");
    assert_eq!(lineas[1].text, "linea 1", "se conserva el original");
    assert_eq!(resultado.traducidas, 1);
    assert_eq!(resultado.fallidas, vec![1]);
}

#[test]
fn una_linea_vacia_no_cuenta_como_fallida() {
    // No había nada que traducir: decirle al usuario que revise algo que está bien es ruido.
    let mut lineas = vec![linea(0, ""), linea(1, "hola")];
    let lotes = agrupar_lotes(&lineas, 10);

    let pares = vec![(1, "hello".to_string())];
    let resultado = aplicar_traduccion(&mut lineas, &pares, &lotes[0]);

    assert_eq!(resultado.traducidas, 1);
    assert!(resultado.fallidas.is_empty(), "{:?}", resultado.fallidas);
}

#[test]
fn un_identificador_de_otro_lote_no_escribe() {
    // Un modelo que devuelve un identificador inventado, o de otra parte del documento, no
    // puede escribir fuera de su trozo: sería corromper líneas que nadie le pidió.
    let mut lineas = documento(4);
    let lotes = agrupar_lotes(&lineas, 2);

    let pares = vec![(3, "fuera".to_string())];
    let resultado = aplicar_traduccion(&mut lineas, &pares, &lotes[0]);

    assert_eq!(lineas[3].text, "linea 3", "la de fuera no se toca");
    assert_eq!(resultado.traducidas, 0);
    assert_eq!(resultado.fallidas, vec![0, 1]);
}

#[test]
fn el_glosario_se_lee_a_mano_y_descarta_lo_que_no_entiende() {
    let glosario = Glosario::parsear(
        "# comentario\n\nAPI: interfaz\nUI = interfaz de usuario\nsin separador\n: vacio\n",
    );

    assert_eq!(
        glosario.terminos,
        vec![
            ("API".to_string(), "interfaz".to_string()),
            ("UI".to_string(), "interfaz de usuario".to_string()),
        ]
    );
}

#[test]
fn el_tono_va_y_vuelve_por_su_nombre() {
    for tono in Tono::TODOS {
        assert_eq!(Tono::desde_slug(tono.slug()), Some(tono));
    }
    assert_eq!(Tono::desde_slug("dramatico"), None);
    assert_eq!(Tono::default(), Tono::Neutral);
}

#[test]
fn un_lote_sin_lineas_no_tiene_contexto() {
    let lineas = documento(3);
    let vacio = Lote {
        lineas: Vec::new(),
        texto: "[]".to_string(),
    };
    let contexto = contexto_deslizante(&lineas, &vacio, 5);
    assert!(contexto.esta_vacio());
}
