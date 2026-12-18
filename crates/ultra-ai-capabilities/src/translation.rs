//! Que modelos sirven para **traducir subtitulos**, y que no.
//!
//! ## Por que una funcion aparte y no una sonda mas
//!
//! Traducir subtitulos no es «traducir texto». Hace falta devolver la **estructura** —una linea
//! por entrada, en el mismo orden, con sus tiempos— y hace falta poder bajar la temperatura para
//! que el modelo no se invente. Un modelo que contesta 200 a `hola` puede no ser capaz de
//! devolver un JSON con veinte lineas, y descubrirlo traduciendo ya es tarde.
//!
//! Asi que aqui no se pregunta «puedes traducir» sino cuatro cosas que se pueden **leer** del
//! catalogo del proveedor, que es la regla de este crate: quien confirma una capacidad es quien
//! la sirve.
//!
//! ## El respaldo, y por que es de un tercero
//!
//! Hay proveedores que publican un catalogo pobre —solo `id` y poco mas—, y con eso no se puede
//! aplicar ningun criterio. Para esos se mira el catalogo de **OpenRouter**, que publica los
//! mismos modelos con sus parametros y sus modalidades, y se emparejan por identificador. No es
//! una suposicion sobre el modelo: es el mismo modelo, descrito por alguien que si lo describe.
//!
//! Lo que no este alli se queda en **desconocido**, nunca en «no»: puede ser un modelo propio del
//! proveedor que OpenRouter no conoce.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::catalog::{CatalogModel, parse_catalog};
use crate::types::Tri;

/// El catalogo de OpenRouter, ya filtrado a los modelos que sacan texto.
///
/// El filtro va en la direccion: `output_modalities=text` deja fuera los de imagen y los de
/// audio, que son la mitad de ese catalogo y ninguno sirve aqui.
pub const CATALOGO_DE_OPENROUTER: &str =
    "https://openrouter.ai/api/v1/models?output_modalities=text";

/// Si el modelo cumple los cuatro criterios para traducir subtitulos.
///
/// Los criterios, en el orden en que se comprueban:
///
/// 1. su salida es texto —no imagen, no audio—;
/// 2. no es un especializado: no declara **solo** razonamiento o herramientas;
/// 3. acepta pedirle una respuesta estructurada (`response_format` o `structured_outputs`), que
///    es lo que impide que se coma las lineas o las reordene;
/// 4. acepta `temperature`, que es el control de estilo.
///
/// El orden importa poco para el resultado —los cuatro tienen que cumplirse— pero si para la
/// explicacion: el 2 se comprueba antes que el 3 y el 4 a proposito, porque un modelo de
/// razonamiento puro suele fallar los otros dos y decir «es un especialista» es mas cierto que
/// decir «le falta el formato».
#[must_use]
pub fn es_modelo_de_traduccion(output_modalities: Option<&[String]>, supported: &[String]) -> bool {
    // Criterio 1: la salida tiene que ser texto, y **nada mas**.
    //
    // La regla es estricta a proposito: que un modelo saque imagenes ademas de texto dice que
    // su entrenamiento va por otro lado, y para traducir lineas de subtitulo hay decenas de
    // modelos que solo hacen texto. Con ["image", "text"] se descarta, que es lo que pide el
    // criterio: hay donde elegir, y una eleccion equivocada se paga al traducir veinte lineas.
    if let Some(modalidades) = output_modalities {
        let saca_texto = modalidades.iter().any(|m| m.eq_ignore_ascii_case("text"));
        let saca_otra_cosa = modalidades
            .iter()
            .any(|m| m.eq_ignore_ascii_case("image") || m.eq_ignore_ascii_case("audio"));
        if !saca_texto || saca_otra_cosa {
            return false;
        }
    }

    let tiene = |nombre: &str| supported.iter().any(|p| p.eq_ignore_ascii_case(nombre));

    // Criterio 2: especializado puro. Una lista vacia no es «especializado», es «no dice nada»,
    // y eso lo corta el criterio 3 al no encontrar el formato.
    let solo_especializado = !supported.is_empty()
        && supported
            .iter()
            .all(|p| p.eq_ignore_ascii_case("reasoning") || p.eq_ignore_ascii_case("tools"));
    if solo_especializado {
        return false;
    }

    // Criterio 3: respuesta estructurada.
    let tiene_formato = tiene("response_format") || tiene("structured_outputs");
    if !tiene_formato {
        return false;
    }

    // Criterio 4: temperatura, que es el control de estilo.
    tiene("temperature")
}

/// El identificador sin su variante: `deepseek-v4.1-flash:free` -> `deepseek-v4.1-flash`.
///
/// El sufijo despues de los dos puntos no forma parte del nombre del modelo: es la variante que
/// ofrece un revendedor —gratis, de pago, con otro limite—, y el modelo es el mismo. Sin quitarlo
/// no se emparejaria nunca con el catalogo de OpenRouter, que lo publica sin sufijo.
#[must_use]
pub fn normalizar_id(id: &str) -> String {
    id.split(':').next().unwrap_or(id).trim().to_string()
}

/// Las claves con las que se puede reconocer un modelo en el mapa.
///
/// Dos y no una: OpenRouter publica `proveedor/modelo` —`deepseek/deepseek-chat`— y los
/// proveedores que hablan el dialecto de OpenAI publican el nombre a secas. El trozo de despues
/// de la barra es el que empareja los dos.
fn claves_de(id: &str) -> Vec<String> {
    let normalizado = normalizar_id(id).to_ascii_lowercase();
    let mut claves = vec![normalizado.clone()];
    if let Some((_, corto)) = normalizado.rsplit_once('/')
        && !corto.is_empty()
        && corto != normalizado
    {
        claves.push(corto.to_string());
    }
    claves
}

/// El mapa `identificador -> sirve para traducir` de un catalogo de OpenRouter.
///
/// Se construye **una vez por descubrimiento** y se consulta por modelo: pedir el catalogo dentro
/// del bucle seria una peticion por modelo, y ese catalogo pesa.
///
/// Cuando dos entradas dan la misma clave —`x/y` y `y`— gana el **si**: en el peor caso se ofrece
/// un modelo que no traduce, y eso se nota al usarlo; al reves se esconde uno que si traduce y no
/// hay forma de saberlo.
#[must_use]
pub fn mapa_de_traduccion(catalogo: &Value) -> BTreeMap<String, bool> {
    let mut mapa: BTreeMap<String, bool> = BTreeMap::new();
    for modelo in parse_catalog(catalogo) {
        let Some(supported) = modelo.supported_parameters.as_deref() else {
            // Sin parametros declarados no hay juicio que dar, ni a favor ni en contra.
            continue;
        };
        let sirve = es_modelo_de_traduccion(modelo.caps.output_modalities.as_deref(), supported);
        for clave in claves_de(&modelo.id) {
            let anterior = mapa.get(&clave).copied();
            mapa.insert(clave, sirve || anterior.unwrap_or(false));
        }
    }
    mapa
}

/// Lo que dice el respaldo sobre un modelo del proveedor, si dice algo.
///
/// `None` es «no esta en el catalogo de OpenRouter»: no se descarta, se deja en desconocido.
#[must_use]
pub fn juicio_de_openrouter(mapa: &BTreeMap<String, bool>, id: &str) -> Option<Tri> {
    claves_de(id)
        .iter()
        .find_map(|clave| mapa.get(clave).copied())
        .map(|sirve| if sirve { Tri::Yes } else { Tri::No })
}

/// Si el catalogo del proveedor es **mudo** para la traduccion.
///
/// Mudo es que **ningun** modelo declara sus parametros. Si alguno los declara, el proveedor sabe
/// describirse y se le cree lo que dice de cada modelo; al que no los declara se le deja en
/// desconocido en vez de ir a buscarlo fuera, porque el respaldo es por proveedor y no por
/// modelo: un catalogo a medias no es un catalogo pobre.
#[must_use]
pub fn el_catalogo_es_mudo(modelos: &[CatalogModel]) -> bool {
    !modelos.is_empty() && modelos.iter().all(|m| m.supported_parameters.is_none())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn params(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|p| (*p).to_string()).collect()
    }

    fn texto() -> Option<Vec<String>> {
        Some(params(&["text"]))
    }

    #[test]
    fn un_modelo_de_texto_con_formato_y_temperatura_sirve() {
        let supported = params(&["temperature", "response_format"]);
        assert!(es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn structured_outputs_vale_igual_que_response_format() {
        // Son dos nombres del mismo oficio: pedir una respuesta con forma. Un catalogo usa uno u
        // otro y los dos sirven. Exigir el nombre concreto dejaria fuera a medio catalogo.
        let supported = params(&["temperature", "structured_outputs"]);
        assert!(es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn sin_formato_no_sirve_aunque_tenga_temperatura() {
        let supported = params(&["temperature"]);
        assert!(!es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn sin_temperatura_no_sirve_aunque_tenga_formato() {
        // La temperatura es el control de estilo: sin ella no se puede pedir un tono concreto,
        // que es la mitad del trabajo de traducir subtitulos.
        let supported = params(&["response_format"]);
        assert!(!es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn un_modelo_que_solo_saca_imagenes_no_traduce() {
        let supported = params(&["temperature", "response_format"]);
        assert!(!es_modelo_de_traduccion(
            Some(&params(&["image", "text"])),
            &supported
        ));
        assert!(!es_modelo_de_traduccion(
            Some(&params(&["image"])),
            &supported
        ));
        assert!(!es_modelo_de_traduccion(
            Some(&params(&["audio"])),
            &supported
        ));
    }

    #[test]
    fn un_especializado_puro_no_traduce() {
        // Solo razonamiento o herramientas, y nada de formato ni temperatura: no es un modelo de
        // traducir lineas cortas, y se descarta por el criterio 2 y no por «le falta el formato»,
        // que seria cierto pero dice menos.
        let supported = params(&["reasoning"]);
        assert!(!es_modelo_de_traduccion(texto().as_deref(), &supported));
        let supported = params(&["reasoning", "tools"]);
        assert!(!es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn un_especializado_que_ademas_acepta_formato_y_temperatura_si_sirve() {
        // El criterio 2 dice «solo» especializado. Un modelo de razonamiento que tambien acepta
        // temperatura y formato cumple los cuatro y se ofrece: es la diferencia entre «no puede» y
        // «no es su oficio».
        let supported = params(&["reasoning", "temperature", "response_format"]);
        assert!(es_modelo_de_traduccion(texto().as_deref(), &supported));
    }

    #[test]
    fn una_lista_vacia_de_parametros_no_sirve() {
        // El proveedor lo dice y no acepta nada: es una afirmacion suya, no un silencio.
        assert!(!es_modelo_de_traduccion(texto().as_deref(), &params(&[])));
    }

    #[test]
    fn sin_modalidades_declaradas_se_juzga_por_los_parametros() {
        // Muchos catalogos no publican `architecture`: de eso no se deduce un no.
        let supported = params(&["temperature", "response_format"]);
        assert!(es_modelo_de_traduccion(None, &supported));
    }

    #[test]
    fn el_sufijo_de_variante_no_es_parte_del_nombre() {
        assert_eq!(
            normalizar_id("deepseek-v4.1-flash:free"),
            "deepseek-v4.1-flash"
        );
        assert_eq!(normalizar_id("deepseek-v4.1-flash"), "deepseek-v4.1-flash");
        assert_eq!(normalizar_id("x:paid:extra"), "x");
    }

    #[test]
    fn el_respaldo_encuentra_el_modelo_sin_su_sufijo() {
        // La prueba de la fase: Token Harbor publica `deepseek-v4.1-flash:free`, OpenRouter publica
        // `deepseek-v4.1-flash` y dice que sirve. El descubrimiento tiene que verlo asi.
        let catalogo = serde_json::json!({
            "data": [{
                "id": "deepseek-v4.1-flash",
                "supported_parameters": ["temperature", "response_format"],
                "architecture": { "output_modalities": ["text"] }
            }]
        });
        let mapa = mapa_de_traduccion(&catalogo);
        assert_eq!(
            juicio_de_openrouter(&mapa, "deepseek-v4.1-flash:free"),
            Some(Tri::Yes)
        );
    }

    #[test]
    fn el_respaldo_empareja_por_el_nombre_despues_de_la_barra() {
        // OpenRouter los publica como `proveedor/modelo` y los proveedores del dialecto de OpenAI
        // como el nombre a secas: sin esa parte no se emparejaria ninguno.
        let catalogo = serde_json::json!({
            "data": [{
                "id": "deepseek/deepseek-chat",
                "supported_parameters": ["temperature", "response_format"],
                "architecture": { "output_modalities": ["text"] }
            }]
        });
        let mapa = mapa_de_traduccion(&catalogo);
        assert_eq!(juicio_de_openrouter(&mapa, "deepseek-chat"), Some(Tri::Yes));
        assert_eq!(
            juicio_de_openrouter(&mapa, "deepseek-chat:free"),
            Some(Tri::Yes)
        );
    }

    #[test]
    fn lo_que_no_esta_en_el_catalogo_de_openrouter_queda_en_desconocido() {
        let catalogo = serde_json::json!({
            "data": [{
                "id": "otro/modelo",
                "supported_parameters": ["temperature", "response_format"],
                "architecture": { "output_modalities": ["text"] }
            }]
        });
        let mapa = mapa_de_traduccion(&catalogo);
        assert_eq!(
            juicio_de_openrouter(&mapa, "modelo-solo-del-proveedor"),
            None
        );
    }

    #[test]
    fn un_modelo_que_openrouter_descarta_se_descarta_tambien_por_el_respaldo() {
        let catalogo = serde_json::json!({
            "data": [{
                "id": "solo-razona",
                "supported_parameters": ["reasoning"],
                "architecture": { "output_modalities": ["text"] }
            }]
        });
        let mapa = mapa_de_traduccion(&catalogo);
        assert_eq!(juicio_de_openrouter(&mapa, "solo-razona"), Some(Tri::No));
    }

    #[test]
    fn un_modelo_sin_parametros_en_openrouter_no_recibe_juicio() {
        // Pasa en el propio catalogo: hay entradas sin `supported_parameters`. No se sabe si sirve,
        // y decir «no» por no tener datos seria inventarse una negativa.
        let catalogo = serde_json::json!({
            "data": [{ "id": "sin-parametros" }]
        });
        let mapa = mapa_de_traduccion(&catalogo);
        assert_eq!(juicio_de_openrouter(&mapa, "sin-parametros"), None);
    }

    #[test]
    fn el_catalogo_es_mudo_solo_si_ningun_modelo_declara_parametros() {
        let sin = parse_catalog(&serde_json::json!({
            "data": [{ "id": "a" }, { "id": "b" }]
        }));
        assert!(el_catalogo_es_mudo(&sin));

        // Con que uno los declare, el proveedor sabe describirse y se le cree a el.
        let con = parse_catalog(&serde_json::json!({
            "data": [{ "id": "a" }, { "id": "b", "supported_parameters": ["temperature"] }]
        }));
        assert!(!el_catalogo_es_mudo(&con));

        // Un catalogo vacio no es mudo: no hay nada que preguntar.
        assert!(!el_catalogo_es_mudo(&[]));
    }
}
