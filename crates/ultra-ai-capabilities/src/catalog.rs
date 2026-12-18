//! Lectura del catalogo de modelos (`GET {base_url}/models`).
//!
//! El estandar OpenAI solo garantiza `id`. Todo lo demas es opcional y cada
//! proveedor lo inventa, asi que aqui se recogen las variantes conocidas:
//!
//! - Mistral: `capabilities` (15 booleanos) + `audio_speech_capabilities`.
//! - OpenRouter: `architecture.input_modalities` / `output_modalities`.
//! - Cloudflare: `task.name` ("Text-to-Speech", "Automatic Speech Recognition").
//! - DeepSeek nativo: `input_modalities` / `output_modalities`.
//! - Token Harbor y similares: `tool_call`, `function_call`, `reasoning`.
//!
//! Un campo ausente es "desconocido", nunca "no soportado".

use serde_json::Value;

use crate::types::{Tri, tri};

/// Una entrada del catalogo, ya normalizada.
#[derive(Debug, Clone, Default)]
pub struct CatalogModel {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub context_window: Option<u64>,
    /// Datos extra que el proveedor publica y que merece la pena mostrar.
    pub extra: Vec<(String, String)>,
    /// Capacidades leidas del catalogo (una parte puede quedar Unknown).
    pub caps: CatalogCaps,
    /// Los parametros que el proveedor declara aceptar, si los publica.
    ///
    /// `None` es «no lo dice» y `Some(vec![])` es «lo dice y no acepta ninguno». La diferencia
    /// importa: el filtro de traduccion no puede tratar igual a un proveedor mudo —hay que ir a
    /// buscar los metadatos a otro sitio— que a uno que ha publicado una lista vacia, que es una
    /// afirmacion suya y se cree.
    pub supported_parameters: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct CatalogCaps {
    pub vision: Tri,
    pub text_to_speech: Tri,
    pub speech_to_text: Tri,
    pub embeddings: Tri,
    pub image_generation: Tri,
    pub tool_calling: Tri,
    pub reasoning: Tri,
    pub ocr: Tri,
    pub moderation: Tri,
    /// Las modalidades de salida declaradas (`["text"]`, `["image", "text"]`...).
    ///
    /// Se guarda aquie y no solo se colapsa en `image_generation` porque el filtro de traduccion
    /// necesita el dato crudo: un modelo que **tambien** saca imagenes no se descarta por eso,
    /// pero uno cuya salida es solo imagen o solo audio no puede traducir texto.
    pub output_modalities: Option<Vec<String>>,
}

/// Devuelve el catalogo normalizado y, si el proveedor expone el JSON crudo de
/// algun modelo, ese JSON (para la salida `--format raw`).
pub fn parse_catalog(body: &Value) -> Vec<CatalogModel> {
    let items = body
        .get("data")
        .and_then(Value::as_array)
        .or_else(|| body.get("models").and_then(Value::as_array))
        .cloned()
        .unwrap_or_default();

    items.iter().filter_map(parse_model).collect()
}

fn parse_model(item: &Value) -> Option<CatalogModel> {
    let id = model_id(item)?;
    let mut model = CatalogModel {
        id: id.clone(),
        ..Default::default()
    };

    model.name = str_at(item, &["name", "label", "display_name"]);
    model.description = str_at(item, &["description", "blurb", "summary"]);
    model.context_window = u64_at(
        item,
        &[
            "max_context_length",
            "context_length",
            "context_window",
            "contextWindow",
            // Google: la ventana de entrada. Es el dato que corresponde a la ventana de
            // contexto, y sin el los modelos de Gemini salian sin ventana ninguna.
            "inputTokenLimit",
        ],
    );

    let caps_obj = item.get("capabilities").filter(|v| v.is_object());
    let task = item
        .get("task")
        .and_then(|t| t.get("name"))
        .and_then(Value::as_str)
        .map(|s| s.to_ascii_lowercase());

    // --- los metodos declarados, que es lo que publica Google ---
    //
    // La lista es una **enumeracion** de lo que el modelo sabe hacer, pero la regla de este
    // fichero es que un campo ausente es desconocido y nunca un no, asi que solo se lee lo que
    // **esta**: eso si es una afirmacion directa del proveedor. Medido el 13 de diciembre de
    // 2026: en esa cuenta los 50 modelos declaran countTokens,generateContent, o sea que el
    // campo sirve sobre todo para descartar familias, no para confirmarlas.
    if let Some(metodos) = item
        .get("supportedGenerationMethods")
        .and_then(Value::as_array)
    {
        let lista: Vec<String> = metodos
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
        let tiene = |nombre: &str| {
            lista
                .iter()
                .any(|metodo| metodo.eq_ignore_ascii_case(nombre))
        };

        if tiene("embedContent") || tiene("batchEmbedContents") || tiene("embedText") {
            model.caps.embeddings = Tri::Yes;
        }
        if tiene("predict") || tiene("generateImages") || tiene("generateImage") {
            model.caps.image_generation = Tri::Yes;
        }
        if !lista.is_empty() {
            model
                .extra
                .push(("metodos".to_string(), lista.join(", ").to_string()));
        }
    }

    // --- señales por nombre de campo ---
    if let Some(caps) = caps_obj {
        model.caps.vision = tri(caps.get("vision"));
        model.caps.text_to_speech = tri(caps.get("audio_speech"));
        model.caps.speech_to_text = tri_or(
            caps.get("audio_transcription"),
            caps.get("audio_transcription_realtime"),
        );
        model.caps.embeddings = tri(caps.get("embedding"));
        model.caps.tool_calling = tri(caps.get("function_calling"));
        model.caps.reasoning = tri(caps.get("reasoning"));
        model.caps.ocr = tri(caps.get("ocr"));
        model.caps.moderation = tri(caps.get("moderation"));
    }

    // --- modalidades estilo OpenRouter / DeepSeek ---
    let input_modalities =
        modalities_at(item, &["input_modalities", "inputModalities"]).or_else(|| {
            item.get("architecture")
                .and_then(|a| a.get("input_modalities"))
                .and_then(Value::as_array)
                .map(|a| to_strings(a))
        });
    let output_modalities = modalities_at(item, &["output_modalities", "outputModalities"])
        .or_else(|| {
            item.get("architecture")
                .and_then(|a| a.get("output_modalities"))
                .and_then(Value::as_array)
                .map(|a| to_strings(a))
        });

    if let Some(list) = &input_modalities
        && model.caps.vision.is_unknown()
    {
        model.caps.vision = if list.iter().any(|m| m == "image") {
            Tri::Yes
        } else {
            Tri::No
        };
    }
    // Se guardan crudas ademas de colapsarse: el filtro de traduccion necesita saber si la salida
    // es **solo** texto, y eso no se puede deducir de `image_generation`.
    model.caps.output_modalities = output_modalities.clone();

    // --- parametros declarados (OpenRouter y quien copie su catalogo) ---
    model.supported_parameters =
        array_de_texto(item, &["supported_parameters", "supportedParameters"]);

    if let Some(list) = &output_modalities
        && model.caps.image_generation.is_unknown()
    {
        model.caps.image_generation = if list.iter().any(|m| m == "image") {
            Tri::Yes
        } else {
            Tri::No
        };
    }

    // --- señales por tarea (Cloudflare) ---
    if let Some(task) = &task {
        match task.as_str() {
            t if t.contains("text-to-speech") => model.caps.text_to_speech = Tri::Yes,
            // Cloudflare publica "Automatic Speech Recognition", con espacios. La version
            // que se copio buscaba solo "speech-recognition", con guion, asi que **no
            // reconocia la forma real** y el modelo quedaba en desconocido: lo destapo la
            // prueba de este crate, y lo confirma el propio README de la herramienta, que
            // da "Automatic Speech Recognition" como ejemplo. Se aceptan las dos formas.
            t if t.contains("speech-recognition")
                || t.contains("speech recognition")
                || t.contains("speech-to-text")
                || t.contains("speech to text") =>
            {
                model.caps.speech_to_text = Tri::Yes
            }
            t if t.contains("text-to-image") => model.caps.image_generation = Tri::Yes,
            t if t.contains("embeddings") => model.caps.embeddings = Tri::Yes,
            _ => {}
        }
    }

    // --- señales sueltas de agregadores ---
    if model.caps.tool_calling.is_unknown() {
        model.caps.tool_calling = tri_or(item.get("tool_call"), item.get("function_call"));
    }
    if model.caps.reasoning.is_unknown() {
        model.caps.reasoning = tri(item.get("reasoning"));
    }
    if model.caps.embeddings.is_unknown()
        && let Some(t) = item.get("type").and_then(Value::as_str)
        && t.eq_ignore_ascii_case("embedding")
    {
        model.caps.embeddings = Tri::Yes;
    }
    if model.caps.vision.is_unknown()
        && let Some(t) = item.get("type").and_then(Value::as_str)
        && t.eq_ignore_ascii_case("vision")
    {
        model.caps.vision = Tri::Yes;
    }
    // Mistral marca los TTS con un objeto de capacidades de audio.
    if model.caps.text_to_speech.is_unknown()
        && item
            .get("audio_speech_capabilities")
            .is_some_and(|v| !v.is_null())
    {
        model.caps.text_to_speech = Tri::Yes;
    }

    // --- extras utiles para el usuario ---
    if let Some(owner) = item.get("owned_by").and_then(Value::as_str) {
        model.extra.push(("owned_by".into(), owner.into()));
    }
    if let Some(price) = item.get("pricing").and_then(|p| p.get("input_usd_per_1m")) {
        model
            .extra
            .push(("precio_entrada_1M".into(), format!("{price} USD")));
    }
    if let Some(tier) = item.get("tier").and_then(Value::as_str) {
        model.extra.push(("tier".into(), tier.into()));
    }
    if let Some(dep) = item.get("deprecation").and_then(Value::as_str) {
        model.extra.push(("obsoleto_desde".into(), dep.into()));
    }
    if let Some(alias) = item.get("aliases").and_then(Value::as_array) {
        let list = to_strings(alias);
        if !list.is_empty() {
            model.extra.push(("aliases".into(), list.join(", ")));
        }
    }

    Some(model)
}

fn model_id(item: &Value) -> Option<String> {
    for key in ["id", "model", "name", "slug"] {
        if let Some(value) = item.get(key).and_then(Value::as_str)
            && !value.is_empty()
        {
            return Some(sin_prefijo_del_recurso(value));
        }
    }
    None
}

/// Quita el prefijo de recurso que usa Google: `models/gemini-2.5-flash` -> `gemini-2.5-flash`.
///
/// No es cosmetico: la ruta nativa nombra los modelos con ese prefijo y el dialecto compatible
/// con OpenAI los llama sin el. Guardarlo tal cual daria un identificador que **no existe** al
/// usarlo para conversar, y el fallo seria un 404 lejos de aqui.
fn sin_prefijo_del_recurso(valor: &str) -> String {
    valor.strip_prefix("models/").unwrap_or(valor).to_string()
}

fn str_at(item: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|k| item.get(*k).and_then(Value::as_str))
        .map(str::to_string)
}

fn u64_at(item: &Value, keys: &[&str]) -> Option<u64> {
    keys.iter().find_map(|k| {
        item.get(*k).and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_f64().map(|f| f as u64))
                .or_else(|| v.as_str().and_then(|s| s.parse::<u64>().ok()))
        })
    })
}

fn to_strings(list: &[Value]) -> Vec<String> {
    list.iter()
        .filter_map(Value::as_str)
        .map(|s| s.to_ascii_lowercase())
        .collect()
}

fn modalities_at(item: &Value, keys: &[&str]) -> Option<Vec<String>> {
    keys.iter().find_map(|k| {
        item.get(*k).and_then(|v| {
            v.as_array()
                .map(|a| to_strings(a))
                .or_else(|| v.as_str().map(|s| vec![s.to_ascii_lowercase()]))
        })
    })
}

/// Una lista de cadenas, o `None` si el campo no esta.
///
/// La diferencia entre ausente y vacia se conserva: ver `CatalogModel::supported_parameters`.
fn array_de_texto(item: &Value, claves: &[&str]) -> Option<Vec<String>> {
    let lista = claves.iter().find_map(|clave| item.get(*clave))?;
    let lista = lista.as_array()?;
    Some(to_strings(lista))
}

fn tri_or(a: Option<&Value>, b: Option<&Value>) -> Tri {
    let first = tri(a);
    if first.is_unknown() { tri(b) } else { first }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::types::Tri;
    use serde_json::json;

    /// El catalogo tiene que traer un modelo y solo uno: si el analisis se dejara
    /// alguno por el camino, las pruebas de abajo pasarian por el modelo equivocado.
    fn solo_uno(body: Value) -> CatalogModel {
        let mut lista = parse_catalog(&body);
        assert_eq!(lista.len(), 1, "se esperaba un modelo");
        lista.remove(0)
    }

    #[test]
    fn mistral_lo_declara_en_su_objeto_de_capacidades() {
        let modelo = solo_uno(json!({
            "data": [{
                "id": "mistral-medium-latest",
                "capabilities": {
                    "vision": true,
                    "audio_speech": false,
                    "audio_transcription": true,
                    "function_calling": true,
                    "reasoning": true
                }
            }]
        }));
        assert_eq!(modelo.caps.vision, Tri::Yes);
        assert_eq!(modelo.caps.text_to_speech, Tri::No);
        assert_eq!(modelo.caps.speech_to_text, Tri::Yes);
        assert_eq!(modelo.caps.tool_calling, Tri::Yes);
        assert_eq!(modelo.caps.reasoning, Tri::Yes);
        // Lo que el proveedor calla queda desconocido, nunca en no.
        assert_eq!(modelo.caps.embeddings, Tri::Unknown);
    }

    #[test]
    fn openrouter_lo_dice_por_modalidades_en_architecture() {
        let modelo = solo_uno(json!({
            "data": [{
                "id": "google/gemini-pro",
                "architecture": {
                    "input_modalities": ["text", "image"],
                    "output_modalities": ["text"]
                }
            }]
        }));
        assert_eq!(modelo.caps.vision, Tri::Yes);
        // La salida es solo texto: generar imagenes queda negado, no desconocido.
        assert_eq!(modelo.caps.image_generation, Tri::No);
    }

    #[test]
    fn cloudflare_lo_dice_por_el_nombre_de_la_tarea() {
        let modelo = solo_uno(json!({
            "data": [{
                "id": "@cf/openai/whisper",
                "task": { "name": "Automatic Speech Recognition" }
            }]
        }));
        assert_eq!(modelo.caps.speech_to_text, Tri::Yes);
        assert_eq!(modelo.caps.vision, Tri::Unknown);
    }

    #[test]
    fn deepseek_lo_dice_con_las_modalidades_sueltas() {
        let modelo = solo_uno(json!({
            "data": [{
                "id": "deepseek-vl",
                "input_modalities": ["text", "image"],
                "output_modalities": ["text", "image"]
            }]
        }));
        assert_eq!(modelo.caps.vision, Tri::Yes);
        assert_eq!(modelo.caps.image_generation, Tri::Yes);
    }

    #[test]
    fn el_catalogo_nativo_de_google_se_lee_entero() {
        // La forma exacta que devuelve la ruta nativa de Google, copiada de una respuesta de
        // verdad (13 de diciembre de 2026). Es el unico listado que existe para Google: su
        // dialecto compatible con OpenAI no tiene /models, devuelve 404.
        let cuerpo = json!({
            "models": [
                {
                    "name": "models/gemini-2.5-flash",
                    "displayName": "Gemini 2.5 Flash",
                    "description": "Un modelo rapido",
                    "inputTokenLimit": 1048576,
                    "outputTokenLimit": 65536,
                    "supportedGenerationMethods": ["batchGenerateContent", "countTokens", "generateContent"]
                },
                {
                    "name": "models/gemini-embedding-001",
                    "inputTokenLimit": 2048,
                    "supportedGenerationMethods": ["embedContent", "countTokens"]
                }
            ]
        });

        let modelos = parse_catalog(&cuerpo);
        assert_eq!(modelos.len(), 2);

        // El prefijo del recurso se quita: la ruta nativa nombra los modelos con el, y el
        // dialecto compatible con OpenAI los llama sin el. Guardarlo daria un identificador
        // que no existe al ir a conversar, y el fallo seria un 404 lejos de aqui.
        assert_eq!(modelos[0].id, "gemini-2.5-flash");
        // Y la ventana de contexto viene como inputTokenLimit, que no es ninguno de los
        // nombres que usan los proveedores compatibles con OpenAI.
        assert_eq!(modelos[0].context_window, Some(1_048_576));
        assert_eq!(modelos[1].id, "gemini-embedding-001");
        assert_eq!(modelos[1].context_window, Some(2048));

        // Los metodos se guardan para poder verlos, y el que afirma embeddings se lee: una
        // lista de metodos es una afirmacion directa del proveedor.
        assert!(
            modelos[1]
                .extra
                .iter()
                .any(|(clave, valor)| clave == "metodos" && valor.contains("embedContent")),
            "los metodos tienen que quedar a la vista: {:?}",
            modelos[1].extra
        );
        assert_eq!(modelos[1].caps.embeddings, Tri::Yes);
        // Generar contenido no dice nada de embeddings: eso se queda desconocido, que es lo
        // que manda la regla del fichero: un campo ausente nunca es un no.
        assert_eq!(modelos[0].caps.embeddings, Tri::Unknown);
    }

    #[test]
    fn un_catalogo_sin_capacidades_no_inventa_ninguna() {
        // El caso mas comun y el que mas dano hace si se interpreta mal: un proveedor
        // que solo publica identificadores. Todo tiene que quedar desconocido.
        let modelo = solo_uno(json!({ "data": [{ "id": "modelo-a" }] }));
        for (nombre, valor) in [
            ("vision", modelo.caps.vision),
            ("tts", modelo.caps.text_to_speech),
            ("stt", modelo.caps.speech_to_text),
            ("embeddings", modelo.caps.embeddings),
            ("imagenes", modelo.caps.image_generation),
            ("tools", modelo.caps.tool_calling),
            ("reasoning", modelo.caps.reasoning),
        ] {
            assert_eq!(valor, Tri::Unknown, "{nombre} deberia quedar desconocido");
        }
    }

    #[test]
    fn los_extras_y_el_contexto_se_recogen() {
        let modelo = solo_uno(json!({
            "data": [{
                "id": "modelo-x",
                "name": "Modelo X",
                "context_length": 128000,
                "owned_by": "acme",
                "tier": "pro"
            }]
        }));
        assert_eq!(modelo.name.as_deref(), Some("Modelo X"));
        assert_eq!(modelo.context_window, Some(128000));
        assert!(
            modelo
                .extra
                .iter()
                .any(|(k, v)| k == "owned_by" && v == "acme")
        );
        assert!(modelo.extra.iter().any(|(k, v)| k == "tier" && v == "pro"));
    }

    #[test]
    fn tambien_entiende_la_clave_models() {
        // No todo el mundo publica `data`: algunos agregadores usan `models`.
        let modelo = solo_uno(json!({ "models": [{ "id": "modelo-m" }] }));
        assert_eq!(modelo.id, "modelo-m");
    }

    #[test]
    fn un_modelo_sin_identificador_se_descarta() {
        // Ojo con la trampa: `name` y `slug` **si** valen como identificador de respaldo,
        // asi que un modelo con nombre no se descarta. Lo que se descarta es el que no trae
        // ninguna de las cuatro claves, que es un objeto del que no se sabe a quien llamar.
        let lista = parse_catalog(&json!({ "data": [{ "owned_by": "acme" }] }));
        assert!(lista.is_empty(), "sin identificador no hay a quien llamar");
    }

    #[test]
    fn el_nombre_vale_como_identificador_de_respaldo() {
        // Algunos proveedores no publican `id`. Su `name` es lo unico que hay, y es lo
        // que hay que usar para llamarlos.
        let modelo = solo_uno(json!({ "data": [{ "name": "modelo-por-nombre" }] }));
        assert_eq!(modelo.id, "modelo-por-nombre");
    }
}
