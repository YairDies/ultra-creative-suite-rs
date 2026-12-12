//! El servicio, por el canal de verdad: cliente que pregunta y daemon que atiende.
//!
//! Las pruebas de la librería comprueban qué contesta cada ruta; esta comprueba lo otro,
//! que es que la respuesta **llega**. Sin esto, un servicio que contesta bien en memoria y
//! no habla con nadie pasaría todas las pruebas.
use std::sync::Arc;
use std::thread;
use std::time::Instant;
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::native::{Client, Server};
use ultra_ai_config::AppId;
use ultra_ai_daemon::{LanzadorDeAjustes, ServiceState, atender};
use ultra_ai_proto::{Envelope, rutas};
use ultra_ai_providers::SinAdaptador;
/// Un canal distinto por ejecución, para que dos pruebas a la vez no choquen.
fn canal_de_prueba(nombre: &str) -> ChannelName {
    let marca = Instant::now().elapsed().as_nanos();
    let id = AppId::new(format!("daemon-{nombre}-{marca}-{}", std::process::id()))
        .expect("identificador de prueba válido");
    ChannelName::for_app(&id)
}
fn estado() -> Arc<ServiceState> {
    let lanzador: LanzadorDeAjustes = Arc::new(|| Ok("ultra-ai-settings".to_string()));
    Arc::new(ServiceState::new(
        ultra_ai_config::SuiteConfig::default(),
        lanzador,
        Arc::new(SinAdaptador),
        // Una ruta que no existe: esta prueba no recarga, y si lo intentara tiene que
        // fallar sin tocar nada, que es justo el comportamiento que se busca.
        std::path::PathBuf::from("no-existe-esta-prueba.toml"),
    ))
}
#[test]
fn el_cliente_recibe_la_salud_y_el_enrutado_por_el_canal() {
    let canal = canal_de_prueba("ida");
    let servidor = Server::bind(&canal).expect("el canal se abre");
    let estado = estado();

    // El servidor atiende una conexión en su hilo, como hará el daemon.
    let hilo = thread::spawn(move || {
        let mut conexion = servidor.accept().expect("llega la conexión");
        atender(&mut conexion, &estado)
    });

    let mut cliente = Client::connect(&canal).expect("el cliente se conecta");

    let salud = cliente
        .request(&Envelope::get(rutas::SALUD))
        .expect("llega la salud");
    assert_eq!(salud.method, "200");
    let json: serde_json::Value = serde_json::from_slice(&salud.body).expect("es JSON");
    assert_eq!(json["estado"], "ok");
    assert_eq!(json["revision"], 1);

    // Una capacidad sin cadena: el servicio contesta y NO finge que la hay.
    let ruta = cliente
        .request(&Envelope::post(
            rutas::RESOLVER,
            b"text-generation".to_vec(),
        ))
        .expect("llega la respuesta");
    assert_eq!(ruta.method, "200");
    let json: serde_json::Value = serde_json::from_slice(&ruta.body).expect("es JSON");
    assert_eq!(json["enrutable"], false);

    // Y la de ajustes, que es la que usará el botón de configuración de cada app.
    let ajustes = cliente
        .request(&Envelope::post(rutas::ABRIR_AJUSTES, Vec::new()))
        .expect("llega la respuesta");
    assert_eq!(ajustes.method, "200");

    // Al cerrar el cliente, el servidor termina: tres peticiones atendidas.
    drop(cliente);
    assert_eq!(hilo.join().expect("el servidor termina"), 3);
}

/// La recarga, por el canal y con un cliente de verdad.
///
/// Las pruebas de la librería llaman a `handle` directamente, que es lo correcto para probar
/// qué contesta cada ruta. Esto comprueba lo otro: que la ventana de configuración **tiene un
/// canal**, que lo abre el servicio, y que pedir la recarga por él llega y contesta. Si el canal
/// de ajustes se cayera del plan, la ventana se quedaría sin poder pedir nada y ninguna prueba de
/// la librería lo notaría.
#[test]
fn el_canal_de_la_ventana_de_ajustes_atiende_la_recarga() {
    // El canal sale del plan de verdad, no de un `ChannelName::for_app` escrito a mano: es el
    // plan el que decide qué se abre.
    let config = ultra_ai_config::SuiteConfig::default();
    let canales = ultra_ai_bus::channel_plan(&config);
    let canal = canales
        .iter()
        .find(|canal| canal.as_str().ends_with(ultra_ai_proto::APP_AJUSTES))
        .expect("el canal de ajustes tiene que estar en el plan");
    let canal = canal.clone();

    let servidor = Server::bind(&canal).expect("el canal se abre");

    // Un fichero de configuración de verdad, con las dos cadenas que el daemon ya probó.
    let ruta = std::env::temp_dir().join(format!(
        "ultra-daemon-canal-{}-{}.toml",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ));
    std::fs::write(&ruta, "[providers]\n").expect("se escribe la configuración de prueba");

    let lanzador: LanzadorDeAjustes = Arc::new(|| Ok("ultra-ai-settings".to_string()));
    let estado = Arc::new(ServiceState::new(
        ultra_ai_config::SuiteConfig::default(),
        lanzador,
        Arc::new(SinAdaptador),
        ruta.clone(),
    ));

    let estado_servidor = Arc::clone(&estado);
    let hilo = thread::spawn(move || {
        let mut conexion = servidor.accept().expect("llega la conexión");
        atender(&mut conexion, &estado_servidor)
    });

    let mut cliente = Client::connect(&canal).expect("el cliente se conecta");
    let respuesta = cliente
        .request(&Envelope::post(rutas::RECARGAR, Vec::new()))
        .expect("llega la respuesta");

    assert_eq!(
        respuesta.method, "200",
        "la configuración de prueba es válida y vacía"
    );
    let json: serde_json::Value = serde_json::from_slice(&respuesta.body).expect("es JSON");
    assert_eq!(
        json["revision"], 2,
        "la revisión se incrementa: la inicial era 1"
    );
    assert_eq!(estado.revision(), 2);

    drop(cliente);
    let atendidas = hilo.join().expect("el hilo del servidor termina");
    assert_eq!(atendidas, 1);
    let _ = std::fs::remove_file(&ruta);
}
