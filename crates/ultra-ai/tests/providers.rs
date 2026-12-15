//! Pruebas de la capa de proveedores.
//!
//! Hay dos partes. La primera prueba la lógica pura: componer direcciones,
//! validar los ajustes y leer las respuestas. La segunda habla de verdad con un
//! servidor HTTP local que se levanta en la propia prueba, de modo que se
//! comprueba la petición que se envía —método, ruta, cabeceras y cuerpo— y no
//! solo el resultado. Nada de esto sale a internet ni necesita credenciales
//! reales.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use ultra_ai::{
    AiError, ChatMessage, MemoryStore, ProviderConfig, ProviderKind, SecretStore, build, join_url,
    parse_chat_response, parse_messages_response, parse_transcription_response,
};

// ── Un servidor de mentira, para mirar lo que enviamos ──────────────────────

/// Lo que el servidor recibió.
#[derive(Debug, Clone)]
struct Received {
    /// Primera línea: método y ruta.
    request_line: String,
    /// Cabeceras completas, en minúsculas para comparar sin sustos.
    headers: String,
    /// Cuerpo de la petición.
    body: String,
}

impl Received {
    fn path(&self) -> &str {
        self.request_line
            .split_whitespace()
            .nth(1)
            .unwrap_or_default()
    }
}

/// Un servidor que responde siempre lo mismo y guarda lo que le llega.
struct MockServer {
    base_url: String,
    received: Arc<Mutex<Vec<Received>>>,
}

impl MockServer {
    /// Levanta el servidor en un puerto libre.
    fn start(status: u16, body: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("debería poder abrirse un puerto");
        let port = listener
            .local_addr()
            .expect("el puerto debería tener dirección")
            .port();
        let received = Arc::new(Mutex::new(Vec::new()));
        let shared = Arc::clone(&received);

        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

                // Si la petición no se pudo leer, **no se contesta**: se cierra la conexión
                // y el cliente se entera de que no hubo respuesta.
                //
                // Antes se contestaba igual, y eso era peor que no hacer nada: la llamada
                // se daba por buena y la prueba seguía hasta fallar en un `last()` vacío,
                // que señala un sitio que no es el fallo. El fallo de verdad era este.
                let Some(request) = read_request(&mut stream) else {
                    continue;
                };

                // Y se apunta **antes** de contestar: cuando el cliente reciba la
                // respuesta, la petición ya está en la lista.
                {
                    let Ok(mut list) = shared.lock() else {
                        continue;
                    };
                    list.push(request);
                }

                let reason = if status == 200 { "OK" } else { "Error" };
                let response = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
                let _ = stream.flush();
            }
        });

        Self {
            base_url: format!("http://127.0.0.1:{port}"),
            received,
        }
    }

    /// La última petición recibida.
    fn last(&self) -> Received {
        self.received
            .lock()
            .expect("la lista no debería estar envenenada")
            .last()
            .cloned()
            .expect("debería haber llegado alguna petición")
    }

    /// La dirección, sin el `http://`, para abrirle una conexión a mano.
    fn direccion(&self) -> &str {
        self.base_url
            .strip_prefix("http://")
            .expect("la dirección se arma con http://")
    }

    /// Cuántas peticiones llegaron.
    fn count(&self) -> usize {
        self.received
            .lock()
            .expect("la lista no debería estar envenenada")
            .len()
    }
}

/// Lee una petición completa: cabeceras y, según su longitud, el cuerpo.
fn read_request(stream: &mut TcpStream) -> Option<Received> {
    let mut data = Vec::new();
    let mut chunk = [0_u8; 8192];

    let header_end = loop {
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            return None;
        }
        data.extend_from_slice(&chunk[..read]);
        if let Some(position) = find(&data, b"\r\n\r\n") {
            break position + 4;
        }
    };

    let head = String::from_utf8_lossy(&data[..header_end]).into_owned();
    let content_length = head
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
        .unwrap_or(0);

    while data.len() < header_end + content_length {
        let read = stream.read(&mut chunk).ok()?;
        if read == 0 {
            break;
        }
        data.extend_from_slice(&chunk[..read]);
    }

    let raw = String::from_utf8_lossy(&data).into_owned();
    let (head, body) = raw.split_at(header_end.min(raw.len()));
    let mut lines = head.lines();

    Some(Received {
        request_line: lines.next().unwrap_or_default().to_string(),
        headers: head.to_lowercase(),
        body: body.to_string(),
    })
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// Un proveedor compatible con OpenAI apuntando al servidor de pruebas.
fn openai_config(server: &MockServer) -> ProviderConfig {
    let mut config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    config.base_url = server.base_url.clone();
    config.transcription_model = "whisper-1".to_string();
    config.chat_model = "modelo-de-charla".to_string();
    config
}

fn store_with_key(account: &str, key: &str) -> Arc<MemoryStore> {
    let store = Arc::new(MemoryStore::new());
    store
        .set(account, key)
        .expect("el almacén en memoria debería aceptar la clave");
    store
}

// ── Composición de direcciones ──────────────────────────────────────────────

#[test]
fn compone_las_direcciones_sin_duplicar_barras() {
    assert_eq!(
        join_url("https://api.openai.com/v1", "chat/completions"),
        "https://api.openai.com/v1/chat/completions"
    );
    // Con barra final no puede salir una barra doble.
    assert_eq!(
        join_url("https://api.openai.com/v1/", "chat/completions"),
        "https://api.openai.com/v1/chat/completions"
    );
    // Y con barra inicial tampoco.
    assert_eq!(
        join_url("https://api.openai.com/v1", "/chat/completions"),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        join_url("http://127.0.0.1:8080", "v1/messages"),
        "http://127.0.0.1:8080/v1/messages"
    );
    assert_eq!(join_url("http://x", ""), "http://x");
}

#[test]
fn cada_proveedor_arma_sus_direcciones() {
    let mut config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    assert_eq!(
        config.chat_endpoint(),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        config.transcription_endpoint().as_deref(),
        Some("https://api.openai.com/v1/audio/transcriptions")
    );

    // Anthropic usa otra ruta y no tiene transcripción.
    config = ProviderConfig::for_kind(ProviderKind::Anthropic);
    assert_eq!(
        config.chat_endpoint(),
        "https://api.anthropic.com/v1/messages"
    );
    assert_eq!(config.transcription_endpoint(), None);

    // Un servicio propio: se respeta la dirección tal cual.
    config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    config.base_url = "http://192.168.1.10:8000/v1".to_string();
    assert_eq!(
        config.chat_endpoint(),
        "http://192.168.1.10:8000/v1/chat/completions"
    );
}

// ── Validación de los ajustes ───────────────────────────────────────────────

#[test]
fn los_ajustes_por_defecto_traen_direccion_pero_no_modelos() {
    // Los nombres de modelo cambian cada pocos meses: un valor por defecto
    // equivocado es peor que un hueco que hay que rellenar.
    for kind in ProviderKind::ALL {
        let config = ProviderConfig::for_kind(kind);
        assert_eq!(config.kind, kind);
        assert_eq!(config.account, kind.code());
        assert!(config.transcription_model.is_empty());
        assert!(config.chat_model.is_empty());
    }
    assert_eq!(
        ProviderConfig::for_kind(ProviderKind::OpenAiCompatible).base_url,
        "https://api.openai.com/v1"
    );
}

#[test]
fn la_validacion_enumera_todo_lo_que_falta() {
    let mut config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    config.chat_model = "algo".to_string();
    // Falta solo el modelo de transcripción.
    assert_eq!(config.problems(), vec!["falta el modelo de transcripción"]);

    config.transcription_model = "algo".to_string();
    assert!(config.problems().is_empty());
    assert!(config.validate().is_ok());
}

#[test]
fn una_direccion_que_no_lo_parece_se_rechaza() {
    let mut config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    config.transcription_model = "a".to_string();
    config.chat_model = "b".to_string();
    config.base_url = "api.openai.com".to_string();

    let problems = config.problems();
    assert_eq!(problems.len(), 1, "salió: {problems:?}");
    assert!(problems[0].contains("no parece una dirección"));
}

#[test]
fn el_proveedor_local_no_exige_direccion_ni_modelo_de_transcripcion() {
    let mut config = ProviderConfig::for_kind(ProviderKind::LocalWhisper);
    config.chat_model = "no se usa".to_string();

    // Sin dirección y sin modelo de transcripción, los ajustes valen.
    assert!(
        config.problems().is_empty(),
        "salió: {:?}",
        config.problems()
    );
    assert!(!ProviderKind::LocalWhisper.needs_key());
    assert!(ProviderKind::LocalWhisper.can_transcribe());
    assert!(!ProviderKind::Anthropic.can_transcribe());
}

// ── Lectura de respuestas ───────────────────────────────────────────────────

#[test]
fn lee_el_texto_de_una_respuesta_de_conversacion() {
    let body = r#"{"choices":[{"message":{"role":"assistant","content":"Hola."}}]}"#;
    assert_eq!(parse_chat_response(body).expect("debería leerse"), "Hola.");
}

#[test]
fn avisa_si_la_respuesta_de_conversacion_no_trae_texto() {
    let body = r#"{"choices":[]}"#;
    let error = parse_chat_response(body).expect_err("debería fallar");
    assert!(matches!(error, AiError::Response(_)), "salió: {error:?}");

    let basura = parse_chat_response("no es json").expect_err("debería fallar");
    assert!(matches!(basura, AiError::Response(_)), "salió: {basura:?}");
}

#[test]
fn arma_las_lineas_con_los_segmentos() {
    let body = r#"{
        "text": "Hola mundo",
        "segments": [
            {"start": 0.5, "end": 2.25, "text": " Hola "},
            {"start": 2.25, "end": 4.0, "text": "mundo"}
        ]
    }"#;
    let lines = parse_transcription_response(body).expect("debería leerse");

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text, "Hola");
    assert_eq!(lines[0].start, Duration::from_millis(500));
    assert_eq!(lines[0].end, Duration::from_millis(2250));
    assert_eq!(lines[1].text, "mundo");
}

#[test]
fn aprovecha_el_texto_cuando_no_hay_segmentos() {
    // Es peor que tener tiempos, pero mucho mejor que perder la transcripción.
    let body = r#"{"text":"Todo el texto de golpe"}"#;
    let lines = parse_transcription_response(body).expect("debería leerse");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "Todo el texto de golpe");
    assert_eq!(lines[0].start, Duration::ZERO);
}

#[test]
fn avisa_si_la_transcripcion_no_trae_nada() {
    let error = parse_transcription_response(r#"{"text":"   "}"#).expect_err("debería fallar");
    assert!(matches!(error, AiError::Response(_)), "salió: {error:?}");

    // Tiempos imposibles no se convierten en duraciones.
    let raro = parse_transcription_response(r#"{"segments":[{"start":-5,"end":0,"text":"x"}]}"#)
        .expect("debería leerse");
    assert_eq!(raro[0].start, Duration::ZERO);
    assert_eq!(raro[0].end, Duration::ZERO);
}

#[test]
fn une_los_bloques_de_una_respuesta_de_anthropic() {
    let body =
        r#"{"content":[{"type":"text","text":"Parte uno. "},{"type":"text","text":"Parte dos."}]}"#;
    assert_eq!(
        parse_messages_response(body).expect("debería leerse"),
        "Parte uno. Parte dos."
    );
}

#[test]
fn avisa_si_la_respuesta_de_anthropic_viene_vacia() {
    let error = parse_messages_response(r#"{"content":[]}"#).expect_err("debería fallar");
    assert!(matches!(error, AiError::Response(_)), "salió: {error:?}");
}

// ── El almacén de claves ────────────────────────────────────────────────────

#[test]
fn el_almacen_en_memoria_guarda_lee_y_borra() {
    let store = MemoryStore::new();
    assert!(store.is_empty());
    assert_eq!(store.get("x").expect("debería responder"), None);

    store.set("x", "secreta").expect("debería guardar");
    assert_eq!(store.len(), 1);
    assert_eq!(
        store.get("x").expect("debería responder").as_deref(),
        Some("secreta")
    );

    store.delete("x").expect("debería borrar");
    assert!(store.is_empty());
    // Borrar lo que no existe no es un error.
    store
        .delete("x")
        .expect("borrar dos veces no debería fallar");
}

// ── Contra un servicio de verdad, pero local ────────────────────────────────

#[test]
fn conversa_con_un_servicio_compatible_con_openai() {
    let server = MockServer::start(
        200,
        r#"{"choices":[{"message":{"content":"Respuesta del servicio."}}]}"#,
    );
    let config = openai_config(&server);
    let store = store_with_key(&config.account, "clave-de-prueba");
    let provider = build(config, store).expect("debería construirse");

    let answer = provider
        .chat(&[ChatMessage::user("Corrige esto")])
        .expect("debería responder");

    assert_eq!(answer, "Respuesta del servicio.");

    let request = server.last();
    assert!(request.request_line.starts_with("POST "), "{request:?}");
    assert_eq!(request.path(), "/chat/completions");
    assert!(
        request
            .headers
            .contains("authorization: bearer clave-de-prueba"),
        "faltó la cabecera de autorización: {}",
        request.headers
    );
    assert!(
        request.body.contains("modelo-de-charla"),
        "{}",
        request.body
    );
    assert!(request.body.contains("Corrige esto"), "{}", request.body);
}

#[test]
fn transcribe_contra_un_servicio_compatible_con_openai() {
    let server = MockServer::start(
        200,
        r#"{"text":"Hola","segments":[{"start":0.0,"end":1.5,"text":"Hola"}]}"#,
    );
    let config = openai_config(&server);
    let store = store_with_key(&config.account, "clave-de-prueba");
    let provider = build(config, store).expect("debería construirse");

    // Se le pasa este mismo fichero como si fuera audio: lo que se comprueba es
    // que se adjunta y que se pide el formato con tiempos.
    let audio = std::env::current_exe().expect("debería haber un ejecutable");
    let lines = provider
        .transcribe(&audio, Some("es"))
        .expect("debería transcribir");

    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].end, Duration::from_millis(1500));

    let request = server.last();
    assert_eq!(request.path(), "/audio/transcriptions");
    assert!(
        request
            .headers
            .contains("content-type: multipart/form-data; boundary="),
        "{}",
        request.headers
    );
    assert!(request.body.contains("name=\"model\""), "{}", request.body);
    assert!(request.body.contains("whisper-1"), "{}", request.body);
    assert!(
        request.body.contains("verbose_json"),
        "se debería pedir tiempos por segmento: {}",
        request.body
    );
    assert!(
        request.body.contains("name=\"language\""),
        "{}",
        request.body
    );
    assert!(request.body.contains("name=\"file\""), "{}", request.body);
}

#[test]
fn conversa_con_anthropic_usando_sus_cabeceras() {
    let server = MockServer::start(200, r#"{"content":[{"type":"text","text":"Hecho."}]}"#);
    let mut config = ProviderConfig::for_kind(ProviderKind::Anthropic);
    config.base_url = server.base_url.clone();
    config.chat_model = "modelo-de-claude".to_string();
    config.transcription_model = "no se usa".to_string();
    let store = store_with_key(&config.account, "clave-anthropic");
    let provider = build(config, store).expect("debería construirse");

    let answer = provider
        .chat(&[ChatMessage::user("Resume")])
        .expect("debería responder");

    assert_eq!(answer, "Hecho.");

    let request = server.last();
    assert_eq!(request.path(), "/v1/messages");
    assert!(
        request.headers.contains("x-api-key: clave-anthropic"),
        "{}",
        request.headers
    );
    assert!(
        request.headers.contains("anthropic-version: 2023-06-01"),
        "{}",
        request.headers
    );
    assert!(request.body.contains("max_tokens"), "{}", request.body);
}

#[test]
fn anthropic_avisa_de_que_no_transcribe_sin_salir_a_la_red() {
    let server = MockServer::start(200, "{}");
    let mut config = ProviderConfig::for_kind(ProviderKind::Anthropic);
    config.base_url = server.base_url.clone();
    config.chat_model = "modelo".to_string();
    config.transcription_model = "no se usa".to_string();
    let store = store_with_key(&config.account, "clave");
    let provider = build(config, store).expect("debería construirse");

    let audio = std::env::current_exe().expect("debería haber un ejecutable");
    let error = provider
        .transcribe(&audio, None)
        .expect_err("Anthropic no transcribe");

    assert!(matches!(error, AiError::Unsupported(_)), "salió: {error:?}");
    assert_eq!(server.count(), 0, "no debería haberse llamado al servicio");
}

#[test]
fn sin_clave_avisa_antes_de_salir_a_la_red() {
    let server = MockServer::start(200, "{}");
    let config = openai_config(&server);
    let store = Arc::new(MemoryStore::new());
    let provider = build(config, store).expect("debería construirse");

    let error = provider
        .chat(&[ChatMessage::user("hola")])
        .expect_err("sin clave no se puede conversar");

    match error {
        AiError::MissingKey(account) => assert_eq!(account, "openai"),
        other => panic!("se esperaba que faltara la clave, y salió: {other:?}"),
    }
    assert_eq!(server.count(), 0, "no debería haberse llamado al servicio");
}

#[test]
fn un_error_del_servicio_conserva_el_motivo() {
    let server = MockServer::start(401, r#"{"error":{"message":"clave inválida"}}"#);
    let config = openai_config(&server);
    let store = store_with_key(&config.account, "clave-mala");
    let provider = build(config, store).expect("debería construirse");

    let error = provider
        .chat(&[ChatMessage::user("hola")])
        .expect_err("debería fallar");

    match error {
        AiError::Http { status, body } => {
            assert_eq!(status, 401);
            // El motivo del servicio es lo que permite explicarle al usuario qué
            // pasa; perderlo dejaría un simple número.
            assert!(body.contains("clave inválida"), "cuerpo: {body}");
        }
        other => panic!("se esperaba un error del servicio, y salió: {other:?}"),
    }
}

#[test]
fn unos_ajustes_incompletos_no_dejan_construir_el_proveedor() {
    let config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    let store = Arc::new(MemoryStore::new());

    // No se usa `expect_err` porque el tipo correcto del resultado es un trait
    // object, y los trait objects no se pueden imprimir en un mensaje de fallo.
    match build(config, store) {
        Ok(_) => panic!("sin modelos no debería construirse"),
        Err(AiError::NotConfigured(detail)) => {
            assert!(detail.contains("transcripción"), "detalle: {detail}");
            assert!(detail.contains("conversación"), "detalle: {detail}");
        }
        Err(other) => panic!("se esperaba un aviso de configuración, y salió: {other:?}"),
    }
}

#[test]
fn el_proveedor_local_no_necesita_clave_para_construirse() {
    let mut config = ProviderConfig::for_kind(ProviderKind::LocalWhisper);
    config.chat_model = "no se usa".to_string();
    let store = Arc::new(MemoryStore::new());

    let provider = build(config, store).expect("no debería necesitar clave");
    assert_eq!(provider.config().kind, ProviderKind::LocalWhisper);
}

#[test]
fn el_proveedor_local_avisa_si_no_hay_whisper_instalado() {
    if ultra_ai::whisper_available() {
        eprintln!("aviso: hay Whisper instalado, se omite esta prueba");
        return;
    }

    let mut config = ProviderConfig::for_kind(ProviderKind::LocalWhisper);
    config.chat_model = "no se usa".to_string();
    let provider = build(config, Arc::new(MemoryStore::new())).expect("debería construirse");

    let audio = std::env::current_exe().expect("debería haber un ejecutable");
    let error = provider
        .transcribe(&audio, None)
        .expect_err("sin Whisper no se puede transcribir");

    match error {
        // Falta la herramienta, que no es lo mismo que el proveedor no sepa
        // hacerlo: el mensaje tiene que llevar a instalarla, no a cambiar de
        // proveedor.
        AiError::ToolMissing(detail) => {
            // El mensaje tiene que decir **dónde se consigue**, y que es whisper.cpp y no el
            // Whisper de Python: antes mandaba a «pip install openai-whisper», que no es el motor
            // con el que trabaja este proyecto. Y la palabra que importa no es «install» —eso lo
            // decía el «pip install» de antes, y por eso esta prueba pasaba con el mensaje
            // equivocado—, sino que se puede descargar desde los ajustes.
            assert!(detail.contains("Whisper"), "mensaje: {detail}");
            assert!(detail.contains("whisper.cpp"), "mensaje: {detail}");
            assert!(detail.contains("descargar"), "mensaje: {detail}");
        }
        other => panic!("se esperaba un aviso claro, y salió: {other:?}"),
    }
}

// ── El servidor de mentira, por dentro ──────────────────────────────────────

/// **La prueba del propio servidor**: solo contesta lo que pudo leer.
///
/// Existe por un fallo real y difícil de leer. Cuando al servidor le llegaba una petición
/// que no podía leer entera —una lectura cortada, un plazo agotado en una máquina
/// cargada—, **contestaba igual**, así que la llamada parecía buena y la prueba seguía
/// hasta caer en un `last()` vacío, con «debería haber llegado alguna petición». Ese
/// mensaje señala al sitio equivocado: el fallo estaba aquí, en haber contestado sin
/// haber leído. Ahora, si no se pudo leer, no hay respuesta y el cliente lo ve.
///
/// Se comprueban las **dos** mitades, la que calla y la que contesta: sin la segunda, una
/// prueba de que «no contesta» pasaría igual si el servidor no contestara nunca.
#[test]
fn el_servidor_de_mentira_solo_contesta_lo_que_pudo_leer() {
    let server = MockServer::start(200, r#"{"ok":true}"#);

    // 1. Una petición a medias: se manda la primera línea y se cierra la escritura **sin**
    //    la línea en blanco que termina las cabeceras, así que no se puede leer entera.
    let mut a_medias = TcpStream::connect(server.direccion()).expect("debería conectarse");
    a_medias
        .write_all(b"POST /incompleta HTTP/1.1\r\nHost: prueba\r\n")
        .expect("debería poder escribirse");
    a_medias
        .shutdown(std::net::Shutdown::Write)
        .expect("debería poder cerrarse la escritura");
    a_medias
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("debería aceptarse el plazo");

    let mut respuesta = Vec::new();
    let leidos = a_medias
        .read_to_end(&mut respuesta)
        .expect("debería poder leerse el cierre");
    assert_eq!(
        leidos,
        0,
        "contestó a una petición que no pudo leer: {:?}",
        String::from_utf8_lossy(&respuesta)
    );
    assert_eq!(server.count(), 0, "y no debería haberla apuntado");

    // 2. Y una petición entera sí se contesta y sí se apunta.
    let mut entera = TcpStream::connect(server.direccion()).expect("debería conectarse");
    entera
        .write_all(b"GET /entera HTTP/1.1\r\nHost: prueba\r\n\r\n")
        .expect("debería poder escribirse");
    entera
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("debería aceptarse el plazo");

    let mut respuesta = String::new();
    entera
        .read_to_string(&mut respuesta)
        .expect("debería poder leerse la respuesta");
    assert!(
        respuesta.starts_with("HTTP/1.1 200 OK"),
        "se esperaba una respuesta: {respuesta:?}"
    );
    assert_eq!(server.count(), 1, "debería haberse apuntado");
    assert_eq!(server.last().path(), "/entera");
}
