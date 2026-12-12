//! El cliente de la recarga, contra un servidor de verdad en el canal de verdad.
//!
//! La librería ya prueba que el anuncio dice lo que toca y que las respuestas se entienden.
//! Lo que falta es lo otro: que la ventana hable por el canal que el servicio abre y pida la
//! ruta que el servicio atiende. Un error ahí —un nombre de canal distinto, una ruta mal
//! escrita— no lo ve ninguna prueba de unidad, y en producción se ve como «no recarga y no dice
//! por qué».
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Instant;
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::native::Server;
use ultra_ai_config::AppId;
use ultra_ai_proto::{Envelope, rutas};
use ultra_ai_settings::servicio::{Recarga, Resultado, recargar};

/// El canal es **uno solo**, el del contrato, y eso manda: las pruebas de este fichero no
/// pueden correr a la vez, porque la primera que abra el servidor deja a las demás sin él —y
/// la que espera «no hay servicio» encontraría el de su vecina—. Se serializan con esto.
static TURNO: Mutex<()> = Mutex::new(());

fn turno() -> MutexGuard<'static, ()> {
    // Si otra prueba entró en pánico con el cerrojo tomado, el dato no está corrupto: es un
    // `()`. Recuperarse y seguir permite que un fallo no arrastre a los demás.
    TURNO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// El canal de la ventana de ajustes, tal como lo calcula la aplicación.
fn canal() -> ChannelName {
    let id = AppId::new(ultra_ai_proto::APP_AJUSTES).expect("el identificador del contrato vale");
    // El del contrato y no uno inventado: es justo lo que hay que comprobar, que la ventana y
    // el servicio coinciden en el nombre. Con uno de prueba, esto pasaría y la aplicación no
    // funcionaría.
    ChannelName::for_app(&id)
}

/// Arranca un servidor que contesta lo que se le diga, y anota lo que se le pidió.
fn servidor_que_contesta(estado: u16, cuerpo: &str) -> Arc<Mutex<Option<String>>> {
    let servidor = Server::bind(&canal()).expect("el canal se abre");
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
fn el_cliente_pide_la_recarga_por_el_canal_del_servicio() {
    let _turno = turno();
    let pedida = servidor_que_contesta(200, r#"{"revision": 7, "proveedores": 3, "cadenas": 4}"#);

    let resultado = recargar();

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
fn un_422_del_servicio_llega_como_rechazo_con_el_motivo() {
    let _turno = turno();
    let cuerpo = concat!(
        r#"{"error": "configuración inválida", "revision": 6, "#,
        r#""errors": ["la cadena usa un modelo que no consta"]}"#
    );
    let _pedida = servidor_que_contesta(422, cuerpo);

    match recargar() {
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
    let _turno = turno();
    let _pedida = servidor_que_contesta(200, "esto no es json");

    // Un 200 sin revisión no confirma nada: anunciar «recargado» sin poder decirlo sería
    // mentir al usuario.
    assert!(
        matches!(recargar(), Resultado::Rechazada(_)),
        "sin revisión no se puede confirmar la recarga"
    );
}

#[test]
fn sin_servicio_levantado_se_dice_y_no_se_espera_para_siempre() {
    // Es el caso normal de un escritorio sin el servicio: guardar tiene que seguir siendo
    // correcto y la ventana tiene que decirlo, no fallar.
    let _turno = turno();
    let comienzo = Instant::now();
    let resultado = recargar();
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
    // Esta es la comprobación de aceptación de la recarga en caliente, y no es automática
    // porque necesita lo único que una prueba no puede montar sola: el servicio de verdad, con
    // su configuración de verdad, en el canal de verdad. Se ejecuta así:
    //
    //     ultra-ai-daemon --config <fichero> &
    //     cargo test -p ultra-ai-settings --test servicio_cliente -- --ignored --nocapture
    //
    // Y así se comprueba lo que de verdad importa: que la ventana y el servicio se encuentran.
    let _turno = turno();
    match recargar() {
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
