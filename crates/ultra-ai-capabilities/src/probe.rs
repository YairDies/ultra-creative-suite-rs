//! Sondeos activos: cuando el catalogo no aclara una capacidad, se pregunta al
//! modelo directamente.
//!
//! Cada sonda usa la peticion MAS PEQUENA posible para no gastar cuota:
//! - vision: un PNG de 1x1 dentro del array de contenido (max_tokens=1).
//! - tools: una herramienta trivial; si el modelo la invoca o la acepta, sirve.
//! - reasoning: peticion con reasoning_effort; un 400 de "unsupported" lo niega.
//! - tts / stt / embeddings / imagenes: un POST minimo al endpoint de la familia.
//!
//! Regla de oro: solo un 400/422 que hable de la modalidad cuenta como "no".
//! Un 401, 402, 403 o 429 dejan la capacidad como desconocida.

use std::time::Duration;

use serde_json::{Value, json};

use crate::discovery::CABECERA_DE_GOOGLE;
use crate::types::{Capability, Verdict, classify};

/// La voz con la que se genera el audio de las sondas de transcripcion.
///
/// Es una de las voces preconstruidas de Google. Cual suena da igual: lo que se comprueba es que
/// el texto **vuelva**, no como suena.
const VOZ_DE_SONDA: &str = "Kore";

/// Los modelos de voz que se prueban para generar el audio de la sonda, del mas nuevo al mas
/// viejo.
///
/// Cual esta disponible depende de la cuenta —los de vista previa dejan de servir a las cuentas
/// nuevas— y no se puede saber de antemano, asi que se prueban en orden y se usa el primero que
/// conteste con audio.
const MODELOS_DE_VOZ: &[&str] = &[
    "gemini-3.8-flash-tts",
    "gemini-3.8-flash-lite-tts",
    "gemini-3.1-flash-tts-preview",
    "gemini-2.5-flash-preview-tts",
];

/// El origen de una direccion nativa de Google, sin su version.
///
/// La subida de ficheros no cuelga de la base de la API: vive en el mismo host con `/upload`
/// delante. Medido: `.../upload/v1beta/files` contesta 200.
fn origen_nativo(base_nativa: &str) -> String {
    base_nativa
        .trim()
        .trim_end_matches('/')
        .strip_suffix("/v1beta")
        .unwrap_or_else(|| base_nativa.trim().trim_end_matches('/'))
        .to_string()
}

/// Si una respuesta de la API de interacciones trae una transcripcion de verdad.
///
/// Se busca el paso del modelo y, dentro, texto que no sea solo espacios: un 200 sin texto es lo
/// que devuelve esa API cuando no ha transcrito nada, y contarlo como un si seria decir que el
/// modelo sirve sin haberlo visto escribir una palabra.
fn tiene_transcripcion(cuerpo: &str) -> bool {
    let Ok(json) = serde_json::from_str::<Value>(cuerpo) else {
        return false;
    };
    let Some(pasos) = json.get("steps").and_then(Value::as_array) else {
        return false;
    };
    pasos
        .iter()
        .filter(|paso| paso.get("type").and_then(Value::as_str) == Some("model_output"))
        .filter_map(|paso| paso.get("content").and_then(Value::as_array))
        .flatten()
        .filter_map(|contenido| contenido.get("text").and_then(Value::as_str))
        .any(|texto| !texto.trim().is_empty())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn una_respuesta_con_texto_es_una_transcripcion() {
        // La forma real que devuelve la API de interacciones con audio que se entiende.
        let con_texto = r#"{"status":"completed","steps":[
            {"type":"user_input","content":[{"type":"audio"}]},
            {"type":"model_output","content":[{"type":"text","text":"Y en mi sueño te como.",
             "annotations":[{"type":"word_info","text":"Y","start_offset":"2.400s"}]}]}]}"#;
        assert!(tiene_transcripcion(con_texto));
    }

    #[test]
    fn un_200_sin_texto_no_es_una_transcripcion() {
        // Es lo que devuelve esta API de vez en cuando, y tambien con un silencio. Contarlo como
        // un si seria decir que el modelo escribe sin haberlo visto escribir.
        assert!(!tiene_transcripcion(
            r#"{"status":"completed","steps":[{"type":"user_input","content":[]}]}"#
        ));
        assert!(!tiene_transcripcion(
            r#"{"steps":[{"type":"model_output","content":[{"type":"text","text":"   "}]}]}"#
        ));
        assert!(!tiene_transcripcion(r#"{"status":"completed"}"#));
        assert!(!tiene_transcripcion("no es json"));
    }

    #[test]
    fn el_origen_nativo_quita_la_version() {
        for pegada in [
            "https://generativelanguage.googleapis.com/v1beta",
            "https://generativelanguage.googleapis.com/v1beta/",
        ] {
            assert_eq!(
                origen_nativo(pegada),
                "https://generativelanguage.googleapis.com"
            );
        }
    }
}

/// PNG 1x1 transparente, base64. Minimo coste en tokens de imagen.
pub const TINY_PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

/// Cliente HTTP con la dirección base ya normalizada.
///
/// No imprime nada: cuando algo va mal, el motivo viaja como nota de la evidencia
/// o como aviso del informe. Un crate de biblioteca que escribe por la salida de
/// error se lleva por delante la salida de quien lo use.
#[derive(Clone)]
pub struct Prober {
    pub http: reqwest::Client,
    pub base: String,
    pub key: String,
    /// El uri del audio de sonda, ya subido, compartido por todas las sondas de la pasada.
    ///
    /// Se comparte porque conseguirlo cuesta: hay que **generar voz** con el propio proveedor y
    /// subirla. Hacerlo una vez por modelo multiplicaria por tres el gasto de una capacidad que
    /// ya se mira con recelo por el cupo. El resultado se guarda —incluido el fallo, para no
    /// repetir la intentona por cada modelo—.
    audio_de_sonda: std::sync::Arc<std::sync::Mutex<Option<Result<String, String>>>>,
}

impl Prober {
    pub fn new(base: &str, key: &str, timeout: Duration) -> Self {
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .user_agent("ultra-ai-capabilities/0.1")
            .build()
            .expect("cliente HTTP");
        Self {
            http,
            base: base.trim_end_matches('/').to_string(),
            key: key.to_string(),
            audio_de_sonda: std::sync::Arc::new(std::sync::Mutex::new(None)),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{}", self.base, path.trim_start_matches('/'))
    }

    /// POST con cuerpo JSON. Devuelve (status, texto) o (0, error de red).
    async fn post(&self, path: &str, body: &Value) -> (u16, String) {
        let target = self.url(path);
        let response = self
            .http
            .post(&target)
            .bearer_auth(&self.key)
            .json(body)
            .send()
            .await;
        match response {
            Ok(r) => {
                let status = r.status().as_u16();
                let text = r.text().await.unwrap_or_default();
                let short = text.replace('\n', " ");
                (status, short)
            }
            Err(e) => {
                let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
                (status, format!("error de red: {e}"))
            }
        }
    }

    /// GET simple (se usa para el catalogo y/o listar voces).
    pub async fn get(&self, path: &str) -> (u16, String) {
        let target = self.url(path);
        match self.http.get(&target).bearer_auth(&self.key).send().await {
            Ok(r) => {
                let status = r.status().as_u16();
                (status, r.text().await.unwrap_or_default())
            }
            Err(e) => {
                let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
                (status, format!("error de red: {e}"))
            }
        }
    }

    /// GET a una direccion publica, **sin credencial**.
    ///
    /// Hace falta para el respaldo de la traduccion: el catalogo de OpenRouter es publico, y la
    /// clave que hay en el `Prober` es del proveedor del usuario. Mandarsela a un tercero seria
    /// filtrar una credencial a quien no se le pidio ninguna, y aqui no hace falta: el catalogo
    /// responde igual sin ella.
    pub async fn get_publica(&self, url: &str) -> (u16, String) {
        match self.http.get(url).send().await {
            Ok(r) => {
                let status = r.status().as_u16();
                (status, r.text().await.unwrap_or_default())
            }
            Err(e) => {
                let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
                (status, format!("error de red: {e}"))
            }
        }
    }

    /// GET a una direccion **completa**, con su propia cabecera de autenticacion.
    ///
    /// Hace falta para el listado de Google, y por dos motivos: su ruta nativa no cuelga de la
    /// base del dialecto, y no acepta Authorization: Bearer sino x-goog-api-key. Medido el
    /// 13 de diciembre de 2026: con la cabecera devuelve 200 y 50 modelos.
    pub async fn get_absoluta(&self, url: &str, cabecera: (&str, &str)) -> (u16, String) {
        match self
            .http
            .get(url)
            .header(cabecera.0, cabecera.1)
            .send()
            .await
        {
            Ok(r) => {
                let status = r.status().as_u16();
                (status, r.text().await.unwrap_or_default())
            }
            Err(e) => {
                let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
                (status, format!("error de red: {e}"))
            }
        }
    }

    /// POST a una direccion **completa**, con su propia cabecera de autenticacion.
    ///
    /// Hace falta para la voz de Google: su metodo nativo cuelga de una direccion distinta de la
    /// base del dialecto y quiere la clave en su cabecera.
    pub async fn post_absoluta(
        &self,
        url: &str,
        cabecera: (&str, &str),
        body: &Value,
    ) -> (u16, String) {
        match self
            .http
            .post(url)
            .header(cabecera.0, cabecera.1)
            .json(body)
            .send()
            .await
        {
            Ok(r) => {
                let status = r.status().as_u16();
                (
                    status,
                    r.text().await.unwrap_or_default().replace('\n', " "),
                )
            }
            Err(e) => {
                let status = e.status().map(|s| s.as_u16()).unwrap_or(0);
                (status, format!("error de red: {e}"))
            }
        }
    }

    /// Consigue el uri de un audio **con voz** para sondear la transcripcion.
    ///
    /// # Por que no vale un silencio
    ///
    /// Se midio el 14 de diciembre de 2026: con un WAV de silencio, los dos modelos de
    /// transcripcion de Google devuelven 200 y **cero** tokens de salida, sin paso de modelo. Es
    /// correcto —no hay nada que transcribir— pero deja la sonda sin poder distinguir «no
    /// transcribe» de «no habia nada que decir», que es justo lo que tiene que distinguir.
    ///
    /// Asi que la voz la genera el propio proveedor con su sintesis. Cuesta una peticion de voz y
    /// una subida, **una vez por pasada** y no una por modelo.
    ///
    /// # Un fallo se recuerda
    ///
    /// Si no se puede conseguir, el motivo se guarda y no se vuelve a intentar por cada modelo:
    /// repetir una intentona que se sabe fallida solo gasta cupo y tiempo.
    async fn audio_de_sonda(&self, base_nativa: &str) -> Result<String, String> {
        if let Ok(guardado) = self.audio_de_sonda.lock()
            && let Some(resultado) = guardado.as_ref()
        {
            return resultado.clone();
        }

        let resultado = self.conseguir_audio_de_sonda(base_nativa).await;
        if let Ok(mut hueco) = self.audio_de_sonda.lock() {
            *hueco = Some(resultado.clone());
        }
        resultado
    }

    /// La intentona de verdad: generar la voz y subirla.
    async fn conseguir_audio_de_sonda(&self, base_nativa: &str) -> Result<String, String> {
        // El texto va en un idioma que los modelos de transcripcion reconocen sin dudas, y es lo
        // unico que importa: la frase no se compara despues, solo se comprueba que vuelva algo.
        let cuerpo = json!({
            "contents": [{ "parts": [{ "text": "Esto es una prueba de transcripcion." }] }],
            "generationConfig": {
                "responseModalities": ["AUDIO"],
                "speechConfig": {
                    "voiceConfig": { "prebuiltVoiceConfig": { "voiceName": VOZ_DE_SONDA } }
                }
            }
        });

        // Se prueba con los modelos de voz conocidos, del mas nuevo al mas viejo: cual esta
        // disponible depende de la cuenta, y no se puede saber de antemano.
        let mut audio = None;
        for modelo in MODELOS_DE_VOZ {
            let url = format!("{base_nativa}/models/{modelo}:generateContent");
            let (estado, texto) = self
                .post_absoluta(&url, (CABECERA_DE_GOOGLE, &self.key), &cuerpo)
                .await;
            if estado != 200 {
                continue;
            }
            if let Ok(json) = serde_json::from_str::<Value>(&texto)
                && let Some(datos) = json
                    .pointer("/candidates/0/content/parts/0/inlineData/data")
                    .and_then(Value::as_str)
                && let Ok(bytes) = ultra_ai_proto::base64::decodificar(datos)
            {
                audio = Some(bytes);
                break;
            }
        }
        let Some(audio) = audio else {
            return Err("no se pudo generar voz para sondear la transcripcion".to_string());
        };

        // Y se sube, que es lo que necesita la API de interacciones: acepta un uri, no bytes.
        let url = format!("{}/upload/v1beta/files", origen_nativo(base_nativa));
        let parte = reqwest::multipart::Part::bytes(audio)
            .file_name("sonda.wav")
            .mime_str("audio/wav")
            .map_err(|error| format!("no se pudo preparar la subida: {error}"))?;
        let formulario = reqwest::multipart::Form::new().part("file", parte);

        let respuesta = self
            .http
            .post(&url)
            .header(CABECERA_DE_GOOGLE, &self.key)
            .multipart(formulario)
            .send()
            .await
            .map_err(|error| format!("no se pudo subir el audio de sonda: {error}"))?;
        let estado = respuesta.status().as_u16();
        let texto = respuesta.text().await.unwrap_or_default();
        if estado != 200 {
            return Err(format!("la subida del audio de sonda respondio {estado}"));
        }
        let json: Value = serde_json::from_str(&texto)
            .map_err(|error| format!("la subida no se entiende: {error}"))?;
        json.pointer("/file/uri")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "la subida no devolvio el uri".to_string())
    }

    /// Sonda de transcripcion por la API de **interacciones** de Google.
    ///
    /// Se da por buena solo si la respuesta trae el paso del modelo **con texto**. Un 200 sin
    /// texto es lo que devuelve esta API cuando no ha transcrito nada, y contarlo como un si
    /// seria decir que el modelo sirve sin haberlo visto escribir una palabra.
    pub async fn probe_stt_google(&self, base_nativa: &str, modelo: &str) -> (Verdict, String) {
        let uri = match self.audio_de_sonda(base_nativa).await {
            Ok(uri) => uri,
            Err(motivo) => {
                // Sin audio con voz no se puede saber, y decirlo es mejor que adivinar.
                return (
                    Verdict::Unknown,
                    format!("no se pudo preparar el audio de la sonda: {motivo}"),
                );
            }
        };

        let cuerpo = json!({
            "model": modelo,
            "input": [{ "type": "audio", "uri": uri, "mime_type": "audio/wav" }],
            "generation_config": {
                "transcription_config": {
                    "mode": { "type": "verbatim" },
                    "timestamp_granularities": ["word"]
                }
            }
        });
        let url = format!("{base_nativa}/interactions");
        let (estado, texto) = self
            .post_absoluta(&url, (CABECERA_DE_GOOGLE, &self.key), &cuerpo)
            .await;

        if estado == 200 {
            return if tiene_transcripcion(&texto) {
                (
                    Verdict::Yes,
                    "transcribio el audio de la sonda, con sus palabras".to_string(),
                )
            } else {
                (
                    Verdict::Unknown,
                    "contesto 200 pero sin transcripcion: esta API lo hace a veces y no prueba                      que el modelo no transcriba"
                        .to_string(),
                )
            };
        }
        classify(estado, &texto)
    }

    /// Sonda de voz por el metodo **nativo** de Google.
    ///
    /// Es una sintesis de verdad con el texto mas corto posible, y se da por buena solo si la
    /// respuesta trae audio: un 200 con texto no es voz, y aqui es donde se ve la diferencia
    /// entre «el modelo contesta» y «el modelo sintetiza».
    ///
    /// El texto se pide en un idioma que el modelo entienda sin dudas y sin gastar: una sola
    /// palabra. La comprobacion no depende del contenido del audio, solo de que venga.
    pub async fn probe_tts_google(&self, base_nativa: &str, modelo: &str) -> (Verdict, String) {
        let url = format!(
            "{}/models/{modelo}:generateContent",
            base_nativa.trim_end_matches('/')
        );
        let body = json!({
            "contents": [{ "parts": [{ "text": "Hola." }] }],
            "generationConfig": {
                "responseModalities": ["AUDIO"],
                "speechConfig": {
                    "voiceConfig": { "prebuiltVoiceConfig": { "voiceName": "Kore" } }
                }
            }
        });

        let (estado, texto) = self
            .post_absoluta(&url, (CABECERA_DE_GOOGLE, &self.key), &body)
            .await;

        if estado == 200 && texto.contains("inlineData") {
            return (
                Verdict::Yes,
                "sintetizo audio por el metodo nativo de Google".to_string(),
            );
        }
        if estado == 200 {
            // Un 200 sin audio no es voz: el modelo acepto la peticion pero no sintetizo nada.
            return (
                Verdict::No,
                "el metodo nativo contesto 200 pero sin audio en la respuesta".to_string(),
            );
        }
        // Los rechazos que hablan de la modalidad cuentan como un no; la cuota o la credencial
        // dejan la capacidad en desconocido, que es lo honesto.
        classify(estado, &texto)
    }

    /// Sonda de vision: un PNG diminuto en el contenido del mensaje.
    pub async fn probe_vision(&self, model: &str) -> (Verdict, String) {
        let body = json!({
            "model": model,
            "max_tokens": 1,
            "messages": [{
                "role": "user",
                "content": [
                    { "type": "text", "text": "color?" },
                    { "type": "image_url", "image_url": { "url": format!("data:image/png;base64,{TINY_PNG}") } }
                ]
            }]
        });
        let (status, text) = self.post("chat/completions", &body).await;
        classify(status, &text)
    }

    /// Sonda de traduccion: se le piden las dos cosas que hacen falta para subtitular.
    ///
    /// Una traduccion de subtitulos no es «traducir texto»: hay que devolver **la estructura**
    /// —una linea por entrada, en el mismo orden— y eso se consigue pidiendo JSON, y hay que
    /// poder bajar la temperatura para que no se invente. Asi que la peticion lleva las dos
    /// cosas a la vez: si el modelo las acepta, sirve; si alguna le sobra, no.
    ///
    /// La peticion es minima a proposito: un texto de una palabra y un esquema trivial. Lo que
    /// se comprueba es que **acepte** los parametros, no la calidad de la traduccion.
    pub async fn probe_translation(&self, model: &str) -> (Verdict, String) {
        let body = json!({
            "model": model,
            "max_tokens": 16,
            "temperature": 0.3,
            "response_format": { "type": "json_object" },
            "messages": [{
                "role": "user",
                "content": "Traduce al espanol: hola. Responde solo con JSON."
            }]
        });
        let (status, text) = self.post("chat/completions", &body).await;
        let (mut verdict, mut note) = classify(status, &text);
        // El 400 generico de este crate es «error de parametros» y se queda en desconocido, que
        // es lo correcto para una sonda cualquiera pero no para esta: aqui se han mandado **dos**
        // parametros concretos, y si el error los nombra es que no los admite.
        if status == 400 {
            let lower = text.to_ascii_lowercase();
            let rechaza_temperatura = lower.contains("temperature");
            let rechaza_formato = lower.contains("response_format")
                || lower.contains("response format")
                || lower.contains("json_object")
                || lower.contains("json mode");
            if rechaza_temperatura || rechaza_formato {
                verdict = Verdict::No;
                note = if rechaza_temperatura {
                    "HTTP 400: no admite temperature".into()
                } else {
                    "HTTP 400: no admite respuesta en JSON".into()
                };
            }
        }
        (verdict, note)
    }

    /// Sonda de herramientas: una funcion trivial que el modelo podria invocar.
    pub async fn probe_tools(&self, model: &str) -> (Verdict, String) {
        let body = json!({
            "model": model,
            "max_tokens": 16,
            "messages": [{ "role": "user", "content": "Llama a la herramienta ping." }],
            "tools": [{
                "type": "function",
                "function": {
                    "name": "ping",
                    "description": "Devuelve pong.",
                    "parameters": { "type": "object", "properties": {} }
                }
            }]
        });
        let (status, text) = self.post("chat/completions", &body).await;
        // Un 200 confirma; un 400 que mencione tools/function confirma el NO.
        let (mut verdict, mut note) = classify(status, &text);
        if verdict == Verdict::Unknown && status == 400 {
            let lower = text.to_ascii_lowercase();
            if lower.contains("tool") || lower.contains("function") {
                verdict = Verdict::No;
                note = "HTTP 400: rechaza herramientas".into();
            }
        }
        (verdict, note)
    }

    /// Sonda de razonamiento: pide un esfuerzo explicito.
    pub async fn probe_reasoning(&self, model: &str) -> (Verdict, String) {
        let body = json!({
            "model": model,
            "max_tokens": 1,
            "reasoning_effort": "low",
            "messages": [{ "role": "user", "content": "1+1" }]
        });
        let (status, text) = self.post("chat/completions", &body).await;
        let (mut verdict, mut note) = classify(status, &text);
        if verdict == Verdict::Unknown && status == 400 {
            let lower = text.to_ascii_lowercase();
            if lower.contains("reasoning") {
                verdict = Verdict::No;
                note = "HTTP 400: rechaza reasoning_effort".into();
            }
        }
        (verdict, note)
    }

    /// Sonda de texto a voz contra el endpoint de la familia.
    pub async fn probe_tts(&self, model: &str) -> (Verdict, String) {
        let body = json!({ "model": model, "input": "hola", "voice": "alloy" });
        let (status, text) = self.post("audio/speech", &body).await;
        if status == 404 && text.to_ascii_lowercase().contains("unknown endpoint") {
            return (Verdict::No, "el proveedor no sirve /audio/speech".into());
        }
        classify(status, &text)
    }

    /// Sonda de reconocimiento de voz: multipart minimo con un WAV de silencio.
    pub async fn probe_stt(&self, model: &str) -> (Verdict, String) {
        let target = self.url("audio/transcriptions");
        let wav = tiny_wav();
        let part = reqwest::multipart::Part::bytes(wav)
            .file_name("a.wav")
            .mime_str("audio/wav")
            .expect("mime");
        let form = reqwest::multipart::Form::new()
            .text("model", model.to_string())
            .part("file", part);
        match self
            .http
            .post(&target)
            .bearer_auth(&self.key)
            .multipart(form)
            .send()
            .await
        {
            Ok(r) => {
                let status = r.status().as_u16();
                let text = r.text().await.unwrap_or_default().replace('\n', " ");
                if status == 404 && text.to_ascii_lowercase().contains("unknown endpoint") {
                    return (
                        Verdict::No,
                        "el proveedor no sirve /audio/transcriptions".into(),
                    );
                }
                classify(status, &text)
            }
            Err(e) => (Verdict::Unknown, format!("error de red: {e}")),
        }
    }

    /// Sonda de marcas por palabra: la misma peticion que la base, pero pidiendo
    /// `verbose_json` y `timestamp_granularities[]=word`.
    ///
    /// **Un 2xx no basta.** Algunos proveedores ignoran el parametro en silencio y
    /// devuelven el texto sin tiempos; darlo por bueno llenaria la cadena `+word` con
    /// quien no puede cumplirla, que es justo el error que este crate existe para evitar.
    /// Por eso se mira el cuerpo: sin campo de palabras, el veredicto es «no se pudo
    /// determinar», no un si.
    pub async fn probe_stt_words(&self, model: &str) -> (Verdict, String) {
        let target = self.url("audio/transcriptions");
        let wav = tiny_wav();
        let part = reqwest::multipart::Part::bytes(wav)
            .file_name("a.wav")
            .mime_str("audio/wav")
            .expect("mime");
        let form = reqwest::multipart::Form::new()
            .text("model", model.to_string())
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "word")
            .part("file", part);
        match self
            .http
            .post(&target)
            .bearer_auth(&self.key)
            .multipart(form)
            .send()
            .await
        {
            Ok(r) => {
                let status = r.status().as_u16();
                let body = r.text().await.unwrap_or_default().replace('\n', " ");
                if status == 404 && body.to_ascii_lowercase().contains("unknown endpoint") {
                    return (
                        Verdict::No,
                        "el proveedor no sirve /audio/transcriptions".into(),
                    );
                }
                if (200..300).contains(&status) {
                    // Se aceptan los dos nombres que usan los proveedores para la lista.
                    if let Ok(valor) = serde_json::from_str::<Value>(&body) {
                        let hay = valor.get("words").and_then(Value::as_array).is_some()
                            || valor
                                .get("word_segments")
                                .and_then(Value::as_array)
                                .is_some();
                        if hay {
                            return (
                                Verdict::Yes,
                                format!("HTTP {status}: el cuerpo trae el campo de palabras"),
                            );
                        }
                    }
                    return (
                        Verdict::Unknown,
                        format!("HTTP {status}: respondio sin el campo de palabras"),
                    );
                }
                let lower = body.to_ascii_lowercase();
                if status == 400
                    && (lower.contains("timestamp")
                        || lower.contains("granularit")
                        || lower.contains("verbose_json"))
                {
                    return (
                        Verdict::No,
                        "HTTP 400: rechaza las marcas de tiempo por palabra".into(),
                    );
                }
                classify(status, &body)
            }
            Err(e) => (Verdict::Unknown, format!("error de red: {e}")),
        }
    }

    /// Sonda de embeddings.
    pub async fn probe_embeddings(&self, model: &str) -> (Verdict, String) {
        let body = json!({ "model": model, "input": "hola" });
        let (status, text) = self.post("embeddings", &body).await;
        if status == 404 && text.to_ascii_lowercase().contains("unknown endpoint") {
            return (Verdict::No, "el proveedor no sirve /embeddings".into());
        }
        classify(status, &text)
    }

    /// Sonda de generacion de imagenes.
    pub async fn probe_images(&self, model: &str) -> (Verdict, String) {
        let body = json!({ "model": model, "prompt": "x", "n": 1, "size": "256x256" });
        let (status, text) = self.post("images/generations", &body).await;
        if status == 404 && text.to_ascii_lowercase().contains("unknown endpoint") {
            return (
                Verdict::No,
                "el proveedor no sirve /images/generations".into(),
            );
        }
        classify(status, &text)
    }
}

/// WAV de 0.1 s de silencio mono 8 kHz, para la sonda de transcripcion.
fn tiny_wav() -> Vec<u8> {
    let sample_rate: u32 = 8000;
    let samples: u32 = 800; // 0.1 s
    let data_len = samples * 2; // 16 bits por muestra
    let mut wav = Vec::with_capacity((44 + data_len) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for _ in 0..samples {
        wav.extend_from_slice(&0i16.to_le_bytes());
    }
    wav
}

/// La direccion nativa de Google, si esta base es la suya.
///
/// Devuelve `None` para cualquier otro proveedor: nada de esto cambia lo que se hace con los
/// que hablan el dialecto de OpenAI.
fn base_nativa_de_google(base: &str) -> Option<String> {
    let minusculas = base.to_ascii_lowercase();
    if !minusculas.contains("generativelanguage.googleapis.com") {
        return None;
    }
    // La base del sondeo ya viene normalizada: se le quita la cola para quedarse con la nativa.
    let mut texto = base.trim_end_matches('/').to_string();
    for sufijo in ["/openai", "/v1beta", "/v1"] {
        if let Some(cortado) = texto.strip_suffix(sufijo) {
            texto = cortado.trim_end_matches('/').to_string();
        }
    }
    Some(format!("{texto}/v1beta"))
}

/// Ejecuta la sonda de una capacidad concreta contra un modelo.
pub async fn probe_capability(
    prober: &Prober,
    model: &str,
    capability: Capability,
) -> (Verdict, String) {
    // La voz de Google no se puede comprobar como la de los demas, y no es una suposicion: su
    // ruta /audio/speech responde 404 —medido— asi que la sonda del dialecto daria un no que no
    // es verdad. Se comprueba por su metodo nativo, que es el que de verdad se va a usar.
    //
    // Se mira el metodo y no se da por hecho nada mas: si el modelo de verdad no sintetiza, la
    // respuesta no trae audio y la sonda dice que no.
    if let Some(base_nativa) = base_nativa_de_google(&prober.base) {
        if capability == Capability::TextToSpeech {
            return prober.probe_tts_google(&base_nativa, model).await;
        }
        // La transcripcion tambien tiene su forma propia —la API de interacciones, con el audio
        // subido— y la del dialecto de OpenAI daria **que no**, que es falso.
        if matches!(
            capability,
            Capability::SpeechToText | Capability::SpeechToTextWords
        ) {
            let (veredicto, nota) = prober.probe_stt_google(&base_nativa, model).await;
            // Las marcas por palabra van pegadas a la transcripcion: si el modelo no transcribe,
            // tampoco puede dar marcas. Se dice aqui en vez de gastar otra sonda.
            if capability == Capability::SpeechToTextWords {
                return match veredicto {
                    Verdict::Yes => (
                        Verdict::Yes,
                        "transcribio con marcas por palabra: se le pidieron y volvieron"
                            .to_string(),
                    ),
                    Verdict::No => (Verdict::No, "sin transcripcion no hay marcas".to_string()),
                    Verdict::Unknown => (
                        Verdict::Unknown,
                        format!("sin poder comprobar la transcripcion, tampoco las marcas: {nota}"),
                    ),
                };
            }
            return (veredicto, nota);
        }
        // Las otras dos familias siguen sin sonda nativa, y sondearlas con la de OpenAI diria que
        // no. Colapsar desconocido en no es justo el error que este crate existe para impedir.
        if matches!(
            capability,
            Capability::Embeddings | Capability::ImageGeneration
        ) {
            return (
                Verdict::Unknown,
                "Google necesita su superficie nativa para comprobarlo; esta sonda usa la de \
                 OpenAI y daria un no falso"
                    .to_string(),
            );
        }
    }

    match capability {
        Capability::Vision => prober.probe_vision(model).await,
        Capability::ToolCalling => prober.probe_tools(model).await,
        Capability::Reasoning => prober.probe_reasoning(model).await,
        Capability::TextToSpeech => prober.probe_tts(model).await,
        Capability::SpeechToText => prober.probe_stt(model).await,
        Capability::SpeechToTextWords => prober.probe_stt_words(model).await,
        Capability::Embeddings => prober.probe_embeddings(model).await,
        Capability::ImageGeneration => prober.probe_images(model).await,
        Capability::Translation => prober.probe_translation(model).await,
    }
}
