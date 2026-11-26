//! Ida y vuelta de verdad por el canal local, con dos clientes a la vez.
//!
//! Simula lo que pasará en la suite: dos aplicaciones distintas (`ultra-captions` y una
//! segunda que aún no existe) preguntando al mismo tiempo al servicio, cada una por su
//! canal, y recibiendo su respuesta. No es un simulacro con funciones falsas: se abren
//! named pipes de verdad en Windows y sockets de dominio Unix en Linux.
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::native::{Client, Server};
use ultra_ai_config::AppId;
use ultra_ai_proto::{Envelope, rutas};
/// Un identificador único por ejecución: dos ejecuciones a la vez no deben chocar en el
/// mismo nombre de canal.
fn canal_de_prueba(nombre: &str) -> (AppId, ChannelName) {
    let marca = Instant::now().elapsed().as_nanos();
    let id = AppId::new(format!("prueba-{nombre}-{marca}-{}", std::process::id()))
        .expect("identificador de prueba válido");
    let canal = ChannelName::for_app(&id);
    (id, canal)
}
#[test]
fn dos_clientes_concurrentes_reciben_su_respuesta() {
    let (_id, canal) = canal_de_prueba("dos-clientes");
    let servidor = Server::bind(&canal).expect("el canal se abre");

    // El servidor atiende dos conexiones, cada una en su hilo, y hace de eco marcando la
    // ruta: así el cliente puede comprobar que la respuesta es SUYA y no la de otro.
    let hilo_servidor = thread::spawn(move || {
        let mut atendidas = 0;
        while atendidas < 2 {
            let Ok(mut conexion) = servidor.accept() else {
                break;
            };
            atendidas += 1;
            thread::spawn(move || {
                while let Ok(peticion) = conexion.receive() {
                    let respuesta = Envelope {
                        method: "200".to_string(),
                        path: peticion.path.clone(),
                        body: peticion.body.clone(),
                    };
                    if conexion.respond(&respuesta).is_err() {
                        break;
                    }
                }
            });
        }
    });

    // Los dos clientes arrancan a la vez y mandan varios mensajes cada uno.
    let mut clientes = Vec::new();
    for indice in 0..2u32 {
        let canal = canal.clone();
        clientes.push(thread::spawn(move || {
            let mut cliente = Client::connect(&canal).expect("el cliente se conecta");
            for numero in 0..5u32 {
                let cuerpo = format!("cliente {indice} mensaje {numero}").into_bytes();
                let respuesta = cliente
                    .request(&Envelope::post(rutas::INFERIR, cuerpo.clone()))
                    .expect("llega la respuesta");
                assert_eq!(respuesta.method, "200");
                assert_eq!(respuesta.path, rutas::INFERIR);
                // Cada cliente recibe lo suyo, no lo del otro.
                assert_eq!(respuesta.body, cuerpo);
            }
            indice
        }));
    }

    for cliente in clientes {
        cliente.join().expect("el cliente terminó bien");
    }
    hilo_servidor.join().expect("el servidor terminó bien");
}
#[test]
fn quien_pregunta_antes_de_que_haya_servicio_recibe_aviso_y_no_se_cae() {
    // Es el caso del escritorio recién encendido: la aplicación arranca antes que el
    // daemon. Tiene que poder seguir, con un aviso, y no caerse.
    let (_id, canal) = canal_de_prueba("sin-servicio");
    // No se usa `expect_err` porque eso pediría que el caso bueno implementara
    // `Debug`, y un cliente conectado no tiene por qué volcarse en un mensaje.
    let texto = match Client::connect(&canal) {
        Ok(_) => panic!("no debería haber servicio en ese canal"),
        Err(error) => error.to_string(),
    };
    assert!(texto.contains("todavía no existe"), "salio: {texto}");
}
#[test]
fn el_servidor_contesta_una_peticion_sin_cuerpo() {
    // La ruta de salud es la primera que usará el daemon, y no lleva cuerpo.
    let (_id, canal) = canal_de_prueba("salud");
    let servidor = Server::bind(&canal).expect("el canal se abre");
    let (aviso, espera) = mpsc::channel();

    let hilo_servidor = thread::spawn(move || {
        let mut conexion = servidor.accept().expect("llega la conexión");
        let peticion = conexion.receive().expect("llega la petición");
        let _ = aviso.send(peticion.path.clone());
        conexion
            .respond(&Envelope {
                method: "200".to_string(),
                path: peticion.path,
                body: b"vivo".to_vec(),
            })
            .expect("se contesta");
    });

    let mut cliente = Client::connect(&canal).expect("el cliente se conecta");
    // Un margen prudente: en Windows el pipe se publica justo después de crearse.
    thread::sleep(Duration::from_millis(20));
    let respuesta = cliente
        .request(&Envelope::get(rutas::SALUD))
        .expect("llega la respuesta");

    assert_eq!(respuesta.body, b"vivo".to_vec());
    assert_eq!(
        espera.recv().expect("el servidor vio la ruta"),
        rutas::SALUD
    );
    hilo_servidor.join().expect("el servidor terminó bien");
}
