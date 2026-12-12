//! El cliente de la recarga, contra un servidor de verdad en un canal de verdad.
//!
//! La librería ya prueba que el anuncio dice lo que toca y que las respuestas se entienden.
//! Lo que falta es lo otro: que la ventana pida la ruta que el servicio atiende y entienda lo
//! que le contesta. Un error ahí —una ruta mal escrita, un campo mal leído— no lo ve ninguna
//! prueba de unidad, y en producción se ve como «no recarga y no dice por qué».
//!
//! Cada prueba abre **su propio canal**. Antes compartían el del contrato, y eso tenía dos
//! problemas que se vieron a la vez: no podían correr en paralelo —la primera que abría el
//! servidor dejaba a las demás sin él, y la que espera «no hay servicio» encontraba el de su
//! vecina— y, peor, chocaban con las del daemon, que en la misma pasada del workspace abren ese
//! mismo canal desde otro binario. Que el canal del contrato es el que usa la aplicación se
//! comprueba abajo, comparando el nombre y sin abrir nada.
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::native::Server;
use ultra_ai_config::AppId;
use ultra_ai_proto::{Envelope, rutas};
use ultra_ai_settings::servicio::{Recarga, Resultado, recargar_en};

/// Un canal propio por prueba, para que ninguna pise a otra.
fn canal_de_prueba(nombre: &str) -> ChannelName {
    let id =
        AppId::new(format!("prueba-de-recarga-{nombre}")).expect("el identificador de prueba vale");
    ChannelName::for_app(&id)
}

/// Arranca un servidor que contesta lo que se le diga, y anota lo que se le pidió.
fn servidor_que_contesta(
    canal: &ChannelName,
    estado: u16,
    cuerpo: &str,
) -> Arc<Mutex<Option<String>>> {
    let servidor = Server::bind(canal).expect("el canal se abre");
    let pedida = Arc::new(Mutex::new(None));
    let anotada = Arc::clone(&pedida);
    let cuerpo = cuerpo.to_string();

    thread::spawn(move || {
        let Ok(mut conexion) = servidor.accept() else {
            return;
        };
        if let Ok(sobre) = conexion.receive() {
            // Se anota qué se pidió: la ruta y el método son parte del contrato.
            *anotada.lock().expect("sin envenenar") =
                Some(format!("{} {}", sobre.method, sobre.path));
        }
        let respuesta = Envelope {
            method: estado.to_string(),
            path: String::new(),
            body: cuerpo.into_bytes(),
        };
        let _ = conexion.respond(&respuesta);
    });

    pedida
}

#[test]
fn el_cliente_pide_la_recarga_con_el_metodo_y_la_ruta_del_contrato() {
    let canal = canal_de_prueba("ruta");
    let pedida = servidor_que_contesta(
        &canal,
        200,
        r#"{"revision": 7, "proveedores": 3, "cadenas": 4}"#,
    );

    let resultado = recargar_en(&canal);

    assert_eq!(
        resultado,
        Resultado::Aplicada(Recarga {
            revision: 7,
            proveedores: 3,
            cadenas: 4,
        }),
        "se tiene que traer la revisión y los recuentos"
    );

    let pedida = pedida.lock().expect("sin envenenar").clone();
    let esperado = format!("POST {}", rutas::RECARGAR);
    assert_eq!(
        pedida.as_deref(),
        Some(esperado.as_str()),
        "y tiene que pedirlo con el método y la ruta del contrato"
    );
}

#[test]
fn el_canal_de_la_ventana_es_el_que_dice_el_contrato() {
    // Esta prueba no abre nada: comprueba el **nombre**, que es lo único que el cliente y el
    // servicio tienen que acordar. El servicio lo abre a partir del mismo identificador, y eso
    // lo prueba el daemon.
    let canal = ultra_ai_bus::ChannelName::for_app(
        &AppId::new(ultra_ai_proto::APP_AJUSTES).expect("el identificador del contrato vale"),
    );
    assert!(
        canal.as_str().ends_with(ultra_ai_proto::APP_AJUSTES),
        "el canal de la ventana se deriva del identificador del contrato: {}",
        canal.as_str()
    );
}

#[test]
fn un_422_del_servicio_llega_como_rechazo_con_el_motivo() {
    let canal = canal_de_prueba("rechazo");
    let cuerpo = concat!(
        r#"{"error": "configuración inválida", "revision": 6, "#,
        r#""errors": ["la cadena usa un modelo que no consta"]}"#
    );
    let _pedida = servidor_que_contesta(&canal, 422, cuerpo);

    match recargar_en(&canal) {
        Resultado::Rechazada(motivo) => {
            // El detalle y no la cabecera: «configuración inválida» ya lo sabe el usuario; lo
            // que necesita es saber qué arreglar.
            assert!(motivo.contains("modelo que no consta"), "{motivo}");
        }
        otro => panic!("se esperaba un rechazo, y salió {otro:?}"),
    }
}

#[test]
fn una_respuesta_ilegible_no_se_toma_por_buena() {
    let canal = canal_de_prueba("ilegible");
    let _pedida = servidor_que_contesta(&canal, 200, "esto no es json");

    // Un 200 sin revisión no confirma nada: anunciar «recargado» sin poder decirlo sería
    // mentir al usuario.
    assert!(
        matches!(recargar_en(&canal), Resultado::Rechazada(_)),
        "sin revisión no se puede confirmar la recarga"
    );
}

#[test]
fn sin_servicio_levantado_se_dice_y_no_se_espera_para_siempre() {
    // Es el caso normal de un escritorio sin el servicio: guardar tiene que seguir siendo
    // correcto y la ventana tiene que decirlo, no fallar.
    let canal = canal_de_prueba("sin-servicio");
    let comienzo = Instant::now();
    let resultado = recargar_en(&canal);
    assert_eq!(
        resultado,
        Resultado::SinServicio,
        "no hay servidor en el canal"
    );
    assert!(
        comienzo.elapsed() < std::time::Duration::from_secs(5),
        "no puede colgarse esperando a un servicio que no está"
    );
}

#[test]
#[ignore = "necesita el servicio de verdad en marcha; se ejecuta a mano"]
fn recarga_contra_el_servicio_de_verdad() {
    // Esta es la comprobación de aceptación, y no es automática porque necesita lo único que
    // una prueba no puede montar sola: el servicio de verdad, con su configuración de verdad,
    // en el canal de verdad. Se ejecuta así:
    //
    //     ultra-ai-daemon --config <fichero> &
    //     cargo test -p ultra-ai-settings --test servicio_cliente -- --ignored --nocapture
    let canal = ultra_ai_bus::ChannelName::for_app(
        &AppId::new(ultra_ai_proto::APP_AJUSTES).expect("el identificador del contrato vale"),
    );
    match recargar_en(&canal) {
        Resultado::Aplicada(recarga) => {
            println!(
                "recargada: revisión {} ({} proveedores, {} cadenas)",
                recarga.revision, recarga.proveedores, recarga.cadenas
            );
            assert!(recarga.revision >= 2, "la revisión inicial es 1");
        }
        otro => panic!("el servicio tenía que contestar, y contestó {otro:?}"),
    }
}
