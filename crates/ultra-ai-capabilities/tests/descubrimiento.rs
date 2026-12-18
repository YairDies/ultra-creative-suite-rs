//! Descubrimiento contra un servidor simulado.
//!
//! El servidor se escribe a mano con `tokio::net` y no se trae `wiremock`: el proyecto ya
//! resuelve esto asi en `crates/ultra-ai-bus/tests/ida_y_vuelta.rs`, y una prueba no
//! justifica meter decenas de paquetes en el arbol.
//!
//! Lo que se comprueba aqui es la decision que da sentido al crate: **quien confirma o
//! niega una capacidad es el proveedor, no el nombre del modelo**, y lo que nadie dice
//! queda desconocido.

use std::sync::Arc;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::net::TcpStream;

use ultra_ai_capabilities::{
    Capability, DiscoveryOptions, Tri, capability_by_name, discover, normalize_base,
};

/// Un catalogo con dos modelos y sin ninguna capacidad declarada: los dos tienen que
/// pasar por la sonda.
const CATALOGO_SIN_DECLARAR: &str = r#"{"data":[{"id":"con-vision"},{"id":"sin-vision"}]}"#;

/// Respuesta de una ruta que el proveedor no sirve.
const SIN_ENDPOINT: &str = r#"{"error":{"message":"unknown endpoint"}}"#;

/// El rechazo que si cuenta como un no: habla de la modalidad, no de la cuota.
const RECHAZA_IMAGEN: &str = r#"{"error":{"message":"This model does not accept image input"}}"#;

/// Transcripcion correcta: lleva la lista de palabras.
const TRANSCRIPCION_CON_PALABRAS: &str =
    r#"{"text":"","words":[{"word":"hola","start":0.0,"end":0.4}]}"#;

/// Transcripcion que responde 200 pero **sin** el campo de palabras: es el caso del
/// proveedor que ignora el parametro en silencio, y no puede contar como un si.
const TRANSCRIPCION_SIN_PALABRAS: &str = r#"{"text":""}"#;

/// El rechazo que si es un no: nombra la granularidad que no admite.
const RECHAZA_GRANULARIDAD: &str =
    r#"{"error":{"message":"timestamp_granularities is not supported"}}"#;

/// El catalogo de un proveedor mudo: identificadores con sufijo de variante y nada mas.
const CATALOGO_MUDO: &str = r#"{"data":[{"id":"deepseek-v4.1-flash:free"}]}"#;

/// El catalogo del respaldo: el mismo modelo, sin sufijo y con sus parametros.
const CATALOGO_DE_OPENROUTER: &str = r#"{"data":[
    {"id":"deepseek-v4.1-flash",
     "supported_parameters":["temperature","response_format"],
     "architecture":{"output_modalities":["text"]}},
    {"id":"solo-razona",
     "supported_parameters":["reasoning"],
     "architecture":{"output_modalities":["text"]}}
]}"#;

/// El modelo de estas pruebas tiene que parecer de la familia de transcripcion: en modo
/// dirigido, `looks_like_family` es lo que decide que se le sondee la voz a texto.
const CATALOGO_TRANSCRIPCION: &str = r#"{"data":[{"id":"whisper-de-prueba"}]}"#;

/// Que responde el proveedor a las marcas por palabra.
#[derive(Clone, Copy)]
enum Palabras {
    Presentes,
    Ausentes,
    Rechazadas,
    SinPermiso,
}

/// Que hace el servidor en cada prueba.
#[derive(Clone)]
enum Guion {
    /// El catalogo responde con dos modelos y el chat acepta o rechaza la imagen segun
    /// el modelo que se le pida.
    Catalogo { catalogo: String },
    /// Todo responde 401: la credencial no vale.
    CredencialMala,
    /// Un proveedor de transcripcion, con la respuesta que se quiera a las palabras.
    Transcripcion { palabras: Palabras },
    /// Un proveedor con catalogo pobre —solo identificadores— y el respaldo a su lado.
    ///
    /// Es el caso de Token Harbor: publica `deepseek-v4.1-flash:free` y nada mas, asi que los
    /// cuatro criterios de traduccion no se pueden aplicar con lo que da. El respaldo responde en
    /// su propia ruta, como si fuera otro servidor: en la prueba es el mismo, que para el caso
    /// da igual porque lo que se comprueba es a quien se le pregunta y que se hace con la
    /// respuesta.
    Respaldo,
}

/// Servidor HTTP minimo para las pruebas.
struct Servidor {
    base: String,
}

impl Servidor {
    /// Levanta el servidor en un puerto libre y devuelve su direccion base.
    async fn arrancar(guion: Guion) -> Self {
        let guion = Arc::new(guion);
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("escuchar");
        let puerto = listener.local_addr().expect("direccion").port();
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let guion = Arc::clone(&guion);
                tokio::spawn(async move {
                    let peticion = leer_peticion(&mut socket).await;
                    let ruta = peticion
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or("/")
                        .to_string();
                    let (estado, cuerpo) = responder(&guion, &ruta, &peticion);
                    let motivo = match estado {
                        200 => "OK",
                        400 => "Bad Request",
                        401 => "Unauthorized",
                        _ => "Not Found",
                    };
                    let cabecera = format!(
                        "HTTP/1.1 {estado} {motivo}\r\nContent-Type: application/json\r\nContent-Length: {}",
                        cuerpo.len()
                    );
                    let respuesta = format!("{cabecera}\r\nConnection: close\r\n\r\n{cuerpo}");
                    let _ = socket.write_all(respuesta.as_bytes()).await;
                    let _ = socket.shutdown().await;
                });
            }
        });
        Self {
            base: format!("http://127.0.0.1:{puerto}/v1"),
        }
    }

    fn base(&self) -> String {
        self.base.clone()
    }

    /// La raiz, sin `/v1`: para montar una direccion que no cuelga del dialecto.
    fn raiz(&self) -> String {
        self.base.trim_end_matches("/v1").to_string()
    }
}

/// Lee la peticion **entera**, cuerpo incluido.
///
/// Leer una sola vez no vale para las sondas de transcripcion: el cuerpo es multipart y
/// lleva el WAV, asi que puede llegar partido en varios paquetes. Si se contestara con
/// la primera mitad, la sonda de palabras no encontraria su parametro y la prueba mediria
/// el transporte en vez del descubrimiento. Se lee hasta tener lo que anuncia
/// `Content-Length`.
async fn leer_peticion(socket: &mut TcpStream) -> String {
    let mut datos: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 8192];
    let mut fin_cabeceras: Option<usize> = None;
    let mut largo: Option<usize> = None;
    loop {
        match socket.read(&mut buffer).await {
            Ok(0) => break,
            Ok(leidos) => datos.extend_from_slice(&buffer[..leidos]),
            Err(_) => return String::new(),
        }
        if fin_cabeceras.is_none()
            && let Some(posicion) = encontrar(&datos, b"\r\n\r\n")
        {
            fin_cabeceras = Some(posicion + 4);
            let cabeceras = String::from_utf8_lossy(&datos[..posicion]).to_lowercase();
            largo = Some(
                cabeceras
                    .lines()
                    .find_map(|linea| {
                        linea
                            .strip_prefix("content-length:")
                            .map(|valor| valor.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0),
            );
        }
        if let (Some(fin), Some(tamano)) = (fin_cabeceras, largo)
            && datos.len() >= fin + tamano
        {
            break;
        }
    }
    String::from_utf8_lossy(&datos).to_string()
}

/// Posicion de una secuencia dentro de otra, sin traerse una dependencia por esto.
fn encontrar(donde: &[u8], que: &[u8]) -> Option<usize> {
    donde.windows(que.len()).position(|ventana| ventana == que)
}

/// Decide la respuesta de una peticion.
fn responder(guion: &Guion, ruta: &str, peticion: &str) -> (u16, String) {
    match guion {
        Guion::CredencialMala => (
            401,
            r#"{"error":{"message":"invalid api key"}}"#.to_string(),
        ),
        Guion::Catalogo { catalogo } => match ruta {
            "/v1/models" => (200, catalogo.clone()),
            "/v1/chat/completions" => {
                // La clave de esta prueba: el proveedor distingue por modelo, y solo el
                // que no acepta imagenes contesta con un rechazo que habla de la modalidad.
                if peticion.contains("sin-vision") {
                    (400, RECHAZA_IMAGEN.to_string())
                } else {
                    (200, "{}".to_string())
                }
            }
            _ => (404, SIN_ENDPOINT.to_string()),
        },
        Guion::Respaldo => match ruta {
            "/v1/models" => (200, CATALOGO_MUDO.to_string()),
            "/catalogo-openrouter" => (200, CATALOGO_DE_OPENROUTER.to_string()),
            _ => (404, SIN_ENDPOINT.to_string()),
        },
        Guion::Transcripcion { palabras } => match ruta {
            "/v1/models" => (200, CATALOGO_TRANSCRIPCION.to_string()),
            "/v1/audio/transcriptions" => {
                // La unica forma de distinguir las dos sondas: la de palabras manda el
                // parametro, y la base no.
                let es_la_de_palabras = peticion.contains("timestamp_granularities");
                match (palabras, es_la_de_palabras) {
                    (Palabras::SinPermiso, _) => (
                        401,
                        r#"{"error":{"message":"invalid api key"}}"#.to_string(),
                    ),
                    (_, false) => (200, r#"{"text":""}"#.to_string()),
                    (Palabras::Presentes, true) => (200, TRANSCRIPCION_CON_PALABRAS.to_string()),
                    (Palabras::Ausentes, true) => (200, TRANSCRIPCION_SIN_PALABRAS.to_string()),
                    (Palabras::Rechazadas, true) => (400, RECHAZA_GRANULARIDAD.to_string()),
                }
            }
            _ => (404, SIN_ENDPOINT.to_string()),
        },
    }
}

/// Opciones de sondeo limitadas a las capacidades que prueba cada caso.
fn opciones(servidor: &Servidor, capacidades: Vec<Capability>) -> DiscoveryOptions {
    let mut opciones = DiscoveryOptions::for_provider(servidor.base(), "clave-de-prueba");
    opciones.capabilities = capacidades;
    opciones
}

/// Las dos capacidades de voz a texto, que siempre se prueban juntas.
fn las_dos_de_transcripcion() -> Vec<Capability> {
    vec![Capability::SpeechToText, Capability::SpeechToTextWords]
}

#[tokio::test]
async fn la_vision_se_confirma_solo_donde_el_proveedor_la_acepta() {
    let servidor = Servidor::arrancar(Guion::Catalogo {
        catalogo: CATALOGO_SIN_DECLARAR.to_string(),
    })
    .await;

    let informe = discover(opciones(&servidor, vec![Capability::Vision]))
        .await
        .expect("el descubrimiento no deberia fallar");

    assert_eq!(informe.models.len(), 2, "el catalogo traia dos modelos");
    // Ordenados por identificador: con-vision va antes que sin-vision.
    let con = &informe.models[0];
    let sin = &informe.models[1];
    assert_eq!(con.id, "con-vision");
    assert_eq!(sin.id, "sin-vision");

    assert_eq!(con.value(Capability::Vision), Tri::Yes);
    assert_eq!(sin.value(Capability::Vision), Tri::No);
    // El valor sale de haber probado el modelo, no de lo que dijera el catalogo.
    assert_eq!(con.origin(Capability::Vision), "prueba");
    assert_eq!(sin.origin(Capability::Vision), "prueba");
    let evidencias = &sin.caps.get(&Capability::Vision).expect("estado").evidence;
    assert!(
        evidencias
            .iter()
            .any(|e| e.note.contains("rechaza la modalidad")),
        "la evidencia deberia decir que el proveedor rechazo la modalidad: {evidencias:?}"
    );
}

#[tokio::test]
async fn la_transcripcion_con_palabras_se_confirma_cuando_el_cuerpo_las_trae() {
    let servidor = Servidor::arrancar(Guion::Transcripcion {
        palabras: Palabras::Presentes,
    })
    .await;

    let informe = discover(opciones(&servidor, las_dos_de_transcripcion()))
        .await
        .expect("descubrir");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::SpeechToText), Tri::Yes);
    assert_eq!(modelo.value(Capability::SpeechToTextWords), Tri::Yes);
}

#[tokio::test]
async fn un_200_sin_el_campo_de_palabras_no_es_un_si() {
    // El caso que justifica mirar el cuerpo: el proveedor acepta el parametro y lo ignora.
    // Un 2xx aqui no demuestra nada, y darlo por bueno llenaria la cadena +word con quien
    // no puede cumplirla.
    let servidor = Servidor::arrancar(Guion::Transcripcion {
        palabras: Palabras::Ausentes,
    })
    .await;

    let informe = discover(opciones(&servidor, las_dos_de_transcripcion()))
        .await
        .expect("descubrir");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::SpeechToText), Tri::Yes);
    assert_eq!(modelo.value(Capability::SpeechToTextWords), Tri::Unknown);
    let evidencias = &modelo
        .caps
        .get(&Capability::SpeechToTextWords)
        .expect("estado")
        .evidence;
    assert!(
        evidencias
            .iter()
            .any(|e| e.note.contains("sin el campo de palabras")),
        "la evidencia deberia decir que respondio sin el campo: {evidencias:?}"
    );
}

#[tokio::test]
async fn un_400_que_nombra_la_granularidad_si_es_un_no() {
    let servidor = Servidor::arrancar(Guion::Transcripcion {
        palabras: Palabras::Rechazadas,
    })
    .await;

    let informe = discover(opciones(&servidor, las_dos_de_transcripcion()))
        .await
        .expect("descubrir");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::SpeechToText), Tri::Yes);
    assert_eq!(modelo.value(Capability::SpeechToTextWords), Tri::No);
}

#[tokio::test]
async fn si_la_base_queda_sin_determinar_las_palabras_tampoco_se_inventan() {
    // Con un 401 no se sabe si el modelo transcribe. Decir entonces que no hace marcas por
    // palabra seria colapsar desconocido en no, que es justo el error que el crate impide.
    let servidor = Servidor::arrancar(Guion::Transcripcion {
        palabras: Palabras::SinPermiso,
    })
    .await;

    let informe = discover(opciones(&servidor, las_dos_de_transcripcion()))
        .await
        .expect("un 401 no debe tumbar el descubrimiento");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::SpeechToText), Tri::Unknown);
    assert_eq!(modelo.value(Capability::SpeechToTextWords), Tri::Unknown);
    let evidencias = &modelo
        .caps
        .get(&Capability::SpeechToTextWords)
        .expect("estado")
        .evidence;
    assert!(
        evidencias.iter().any(|e| e.note.contains("sin determinar")),
        "la evidencia deberia explicar por que no se pudo comprobar: {evidencias:?}"
    );
}

#[tokio::test]
async fn una_familia_que_no_existe_deja_su_capacidad_en_no() {
    // El catalogo responde, pero /audio/voices contesta "unknown endpoint": ninguna
    // capacidad de esa familia puede existir, y no hace falta sondear modelo a modelo.
    let servidor = Servidor::arrancar(Guion::Catalogo {
        catalogo: r#"{"data":[{"id":"modelo-tts"}]}"#.to_string(),
    })
    .await;

    let informe = discover(opciones(&servidor, vec![Capability::TextToSpeech]))
        .await
        .expect("el descubrimiento no deberia fallar");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::TextToSpeech), Tri::No);
    assert!(
        informe.warnings.iter().any(|w| w.contains("audio/voices")),
        "el informe deberia avisar de la familia ausente: {:?}",
        informe.warnings
    );
}

#[tokio::test]
async fn un_catalogo_que_rechaza_la_credencial_no_es_un_error_fatal() {
    // Este es exactamente el caso que la regla de oro protege: un 401 no dice que el
    // modelo no sepa hacer nada, dice que no se pudo preguntar. El descubrimiento
    // termina con un aviso, no con un fallo.
    let servidor = Servidor::arrancar(Guion::CredencialMala).await;

    let informe = discover(opciones(&servidor, vec![Capability::Vision]))
        .await
        .expect("un 401 no debe tumbar el descubrimiento");

    assert!(
        informe.models.is_empty(),
        "sin catalogo no hay modelos que informar"
    );
    assert!(!informe.warnings.is_empty(), "y tiene que quedar el aviso");
    assert!(
        informe.warnings.iter().any(|w| w.contains("401")),
        "el aviso deberia decir que la credencial fue rechazada: {:?}",
        informe.warnings
    );
}

#[tokio::test]
async fn una_direccion_vacia_es_un_error() {
    let opciones = DiscoveryOptions::for_provider("   ", "clave");
    assert!(discover(opciones).await.is_err());
}

#[tokio::test]
async fn la_traza_solo_se_recoge_si_se_pide() {
    let servidor = Servidor::arrancar(Guion::Catalogo {
        catalogo: CATALOGO_SIN_DECLARAR.to_string(),
    })
    .await;

    let silencioso = discover(opciones(&servidor, vec![Capability::Vision]))
        .await
        .expect("descubrir");
    assert!(
        silencioso.trace.is_empty(),
        "sin verbose no se guarda traza"
    );

    let mut hablador = opciones(&servidor, vec![Capability::Vision]);
    hablador.verbose = true;
    let con_traza = discover(hablador).await.expect("descubrir");
    assert!(
        con_traza.trace.iter().any(|l| l.contains("/models")),
        "con verbose tiene que quedar constancia del catalogo: {:?}",
        con_traza.trace
    );
}

#[test]
fn la_direccion_base_se_normaliza_con_o_sin_v1() {
    assert_eq!(
        normalize_base("https://api.mistral.ai"),
        "https://api.mistral.ai/v1"
    );
    assert_eq!(
        normalize_base("https://api.mistral.ai/"),
        "https://api.mistral.ai/v1"
    );
    assert_eq!(
        normalize_base("https://api.mistral.ai/v1"),
        "https://api.mistral.ai/v1"
    );
    assert_eq!(
        normalize_base("https://api.mistral.ai/v1/"),
        "https://api.mistral.ai/v1"
    );
    // Pegar la direccion con /models de mas no puede duplicar la ruta.
    assert_eq!(
        normalize_base("https://api.mistral.ai/v1/models"),
        "https://api.mistral.ai/v1"
    );
}

#[test]
fn los_nombres_escritos_a_mano_se_entienden() {
    assert_eq!(capability_by_name("vision"), Some(Capability::Vision));
    assert_eq!(capability_by_name("  IMAGEN "), Some(Capability::Vision));
    assert_eq!(capability_by_name("voice"), Some(Capability::TextToSpeech));
    assert_eq!(
        capability_by_name("functions"),
        Some(Capability::ToolCalling)
    );
    assert_eq!(
        capability_by_name("stt_words"),
        Some(Capability::SpeechToTextWords)
    );
    assert_eq!(
        capability_by_name("words"),
        Some(Capability::SpeechToTextWords)
    );
    assert_eq!(capability_by_name("traducir-a-marte"), None);
}

/// La unica prueba que habla con un proveedor de verdad, y por eso esta ignorada por
/// defecto: necesita credenciales y **gasta cuota**.
///
/// Se ejecuta a mano, asi:
///
/// ```text
/// ULTRA_AI_BASE_URL=https://api.mistral.ai/v1 ULTRA_AI_API_KEY=... cargo test -p ultra-ai-capabilities -- --ignored
/// ```
///
/// Se aceptan tambien los nombres MODELCAP_BASE_URL y MODELCAP_API_KEY, que son los que
/// usaba el binario del que sale el crate, para no romper a quien ya los tuviera puestos.
///
/// Con `ULTRA_AI_PROBE_STT=1` se prueba ademas la sonda de marcas por palabra.
#[tokio::test]
#[ignore = "habla con un proveedor real: necesita credenciales y gasta cuota"]
async fn descubre_contra_un_proveedor_real() {
    let base = std::env::var("ULTRA_AI_BASE_URL")
        .or_else(|_| std::env::var("MODELCAP_BASE_URL"))
        .ok();
    let clave = std::env::var("ULTRA_AI_API_KEY")
        .or_else(|_| std::env::var("MODELCAP_API_KEY"))
        .ok();
    let (Some(base), Some(clave)) = (base, clave) else {
        // Sin credenciales no se falla: se sale en silencio, que es lo que permite
        // tenerla ignorada sin sorpresas.
        return;
    };

    let con_stt = std::env::var("ULTRA_AI_PROBE_STT").is_ok_and(|v| v == "1");
    let mut capacidades = vec![Capability::Vision];
    if con_stt {
        capacidades.push(Capability::SpeechToText);
        capacidades.push(Capability::SpeechToTextWords);
    }
    // Con ULTRA_AI_CAPS se eligen a mano, separadas por comas: sirve para mirar una familia
    // concreta sin lanzar el sondeo entero contra los cincuenta modelos de un proveedor.
    if let Ok(lista) = std::env::var("ULTRA_AI_CAPS") {
        capacidades = lista
            .split(',')
            .filter_map(|nombre| capability_by_name(nombre.trim()))
            .collect();
        assert!(
            !capacidades.is_empty(),
            "ULTRA_AI_CAPS no nombraba ninguna capacidad conocida: {lista}"
        );
    }
    // Y con ULTRA_AI_MODELS se acota la lista de modelos (coincidencia por subcadena).
    let filtro: Option<Vec<String>> = std::env::var("ULTRA_AI_MODELS")
        .ok()
        .map(|lista| lista.split(',').map(|s| s.trim().to_string()).collect());

    let mut opciones = DiscoveryOptions::for_provider(base, clave);
    opciones.capabilities = capacidades.clone();
    opciones.models_filter = filtro;

    let informe = discover(opciones)
        .await
        .expect("el descubrimiento no deberia fallar");
    assert!(
        !informe.models.is_empty(),
        "el proveedor no devolvio ningun modelo: {}",
        informe.warnings.join("; ")
    );

    // Al menos uno de los modelos tiene que tener la vision resuelta, aunque sea con un no:
    // si todos quedaran desconocidos, el proveedor estaria rechazando todas las peticiones
    // (credencial, saldo o cuota) y eso hay que verlo, no dejarlo pasar.
    // La comprobacion de que el proveedor contesta solo vale para lo que se le pregunto: con
    // ULTRA_AI_CAPS se puede pedir una familia suelta, y entonces la vision ni se sondea.
    let resueltos = informe
        .models
        .iter()
        .filter(|modelo| !modelo.value(Capability::Vision).is_unknown())
        .count();
    if capacidades.contains(&Capability::Vision) {
        assert!(
            resueltos > 0,
            "ningun modelo tiene la vision resuelta; el proveedor rechazo todas las peticiones: {:?}",
            informe.warnings
        );
    }

    // Y se cuenta lo que se vio, para poder mirarlo a mano: una prueba que pasa sin decir que
    // encontro deja sin saber si de verdad miro algo.
    println!("=== direccion usada: {}", informe.base_url);
    println!("=== modelos: {}", informe.models.len());
    for aviso in &informe.warnings {
        println!("=== aviso: {aviso}");
    }
    for modelo in informe.models.iter().take(8) {
        let resumen: Vec<String> = capacidades
            .iter()
            .map(|c| {
                let signo = match modelo.value(*c) {
                    Tri::Yes => "si",
                    Tri::No => "no",
                    Tri::Unknown => "?",
                };
                format!("{}={signo}", c.label())
            })
            .collect();
        println!(
            "=== {:<40} {} ventana={:?}",
            modelo.id,
            resumen.join(" "),
            modelo.context_window
        );
    }
    println!(
        "=== con la vision resuelta: {resueltos} de {}",
        informe.models.len()
    );
}

// ── La traduccion: el respaldo de OpenRouter ────────────────────────────────

/// Un catalogo que declara los parametros: el proveedor sabe describirse.
const CATALOGO_CON_PARAMETROS: &str = r#"{"data":[{"id":"con-parametros","supported_parameters":["temperature","response_format"],"architecture":{"output_modalities":["text"]}}]}"#;

#[tokio::test]
async fn un_catalogo_mudo_se_resuelve_con_el_catalogo_del_respaldo() {
    // El caso de Token Harbor: su catalogo trae el modelo con sufijo de variante y nada mas,
    // asi que los cuatro criterios no se pueden aplicar. El respaldo publica el mismo modelo sin
    // el sufijo y con sus parametros, y de ahi sale el si.
    let servidor = Servidor::arrancar(Guion::Respaldo).await;

    let mut opciones = opciones(&servidor, vec![Capability::Translation]);
    opciones.openrouter_catalog_url = format!("{}/catalogo-openrouter", servidor.raiz());
    let informe = discover(opciones).await.expect("descubrir");

    assert_eq!(informe.models.len(), 1);
    let modelo = &informe.models[0];
    assert_eq!(modelo.id, "deepseek-v4.1-flash:free");
    assert_eq!(
        modelo.value(Capability::Translation),
        Tri::Yes,
        "el respaldo tenia que encontrarlo sin el sufijo: {:?}",
        modelo.caps.get(&Capability::Translation)
    );
    assert_eq!(modelo.origin(Capability::Translation), "catalogo");
    assert!(
        !informe.warnings.iter().any(|w| w.contains("OpenRouter")),
        "no deberia haber avisos del respaldo: {:?}",
        informe.warnings
    );
}

#[tokio::test]
async fn sin_respaldo_el_modelo_queda_en_desconocido_y_no_en_no() {
    // La regla del crate: no saber no es negar. Si el respaldo esta apagado, el modelo del
    // catalogo mudo queda sin juicio, y eso es distinto de que no sirva.
    let servidor = Servidor::arrancar(Guion::Respaldo).await;
    let mut opciones = opciones(&servidor, vec![Capability::Translation]);
    opciones.openrouter_fallback = false;
    let informe = discover(opciones).await.expect("descubrir");

    let modelo = &informe.models[0];
    assert_eq!(modelo.value(Capability::Translation), Tri::Unknown);
    assert_eq!(modelo.origin(Capability::Translation), "desconocido");
}

#[tokio::test]
async fn un_catalogo_que_si_declara_parametros_no_va_al_respaldo() {
    // Si el proveedor sabe describirse, se le cree a el: el respaldo es para el mudo. Se
    // comprueba por la traza, que es la unica forma de ver que no se pidio.
    let servidor = Servidor::arrancar(Guion::Catalogo {
        catalogo: CATALOGO_CON_PARAMETROS.to_string(),
    })
    .await;

    let mut opciones = opciones(&servidor, vec![Capability::Translation]);
    opciones.verbose = true;
    let informe = discover(opciones).await.expect("descubrir");

    assert_eq!(informe.models[0].value(Capability::Translation), Tri::Yes);
    assert!(
        !informe.trace.iter().any(|l| l.contains("OpenRouter")),
        "no habia que consultar el respaldo: {:?}",
        informe.trace
    );
}

#[tokio::test]
async fn si_el_respaldo_no_responde_se_avisa_y_se_sigue() {
    // Un respaldo caido no puede tumbar un descubrimiento: el proveedor esta bien, y lo unico
    // que falta es saber si traduce. Se dice en los avisos y se deja en desconocido.
    let servidor = Servidor::arrancar(Guion::Respaldo).await;
    let mut opciones = opciones(&servidor, vec![Capability::Translation]);
    // Una ruta que el servidor simulado no sirve: responde 404.
    opciones.openrouter_catalog_url = format!("{}/no-existe", servidor.raiz());
    let informe = discover(opciones).await.expect("descubrir");

    assert_eq!(
        informe.models[0].value(Capability::Translation),
        Tri::Unknown
    );
    assert!(
        informe.warnings.iter().any(|w| w.contains("OpenRouter")),
        "tiene que avisar de que no pudo consultarlo: {:?}",
        informe.warnings
    );
}
