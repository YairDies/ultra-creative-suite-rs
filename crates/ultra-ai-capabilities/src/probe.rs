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
        // Las demas familias no se pueden comprobar con las sondas del dialecto de OpenAI: sus
        // rutas de audio responden 404 en Google. Sondearlas diria **que no**, que es falso, y
        // colapsar desconocido en no es justo el error que este crate existe para impedir. Se
        // dejan en desconocido con el motivo, hasta que tengan su sonda nativa.
        if matches!(
            capability,
            Capability::SpeechToText
                | Capability::SpeechToTextWords
                | Capability::Embeddings
                | Capability::ImageGeneration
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
    }
}
