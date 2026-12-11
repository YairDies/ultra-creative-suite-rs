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

/// Que hace el servidor en cada prueba.
#[derive(Clone)]
enum Guion {
    /// El catalogo responde con dos modelos y el chat acepta o rechaza la imagen segun
    /// el modelo que se le pida.
    Catalogo { catalogo: String },
    /// Todo responde 401: la credencial no vale.
    CredencialMala,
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
                    let mut buffer = vec![0u8; 16384];
                    let Ok(leidos) = socket.read(&mut buffer).await else {
                        return;
                    };
                    let peticion = String::from_utf8_lossy(&buffer[..leidos]).to_string();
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
    }
}

/// Opciones de sondeo limitadas a las capacidades que prueba cada caso.
fn opciones(servidor: &Servidor, capacidades: Vec<Capability>) -> DiscoveryOptions {
    let mut opciones = DiscoveryOptions::for_provider(servidor.base(), "clave-de-prueba");
    opciones.capabilities = capacidades;
    opciones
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
    // Y queda la evidencia de por que se decidio eso.
    let evidencias = &sin.caps.get(&Capability::Vision).expect("estado").evidence;
    assert!(
        evidencias
            .iter()
            .any(|e| e.note.contains("rechaza la modalidad")),
        "la evidencia deberia decir que el proveedor rechazo la modalidad: {evidencias:?}"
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
        // Sin credenciales no se falla: se sale en silencio, que es lo que hace que esta
        // prueba pueda estar marcada como ignorada sin sorpresas.
        return;
    };

    let mut opciones = DiscoveryOptions::for_provider(base, clave);
    // Solo vision: es lo mas barato de sondear (un PNG de 1x1 con max_tokens a 1).
    opciones.capabilities = vec![Capability::Vision];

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
    let resueltos = informe
        .models
        .iter()
        .filter(|modelo| !modelo.value(Capability::Vision).is_unknown())
        .count();
    assert!(
        resueltos > 0,
        "ningun modelo tiene la vision resuelta; el proveedor rechazo todas las peticiones: {:?}",
        informe.warnings
    );
}
