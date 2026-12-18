//! Traducir un documento entero contra un servicio de mentira.
//!
//! Lo que se fija aquí es el **recorrido**: agrupar, pedir por el canal de verdad, leer la
//! respuesta, aplicarla y contar. Las piezas por separado —el prompt, el reparto en lotes, el
//! contexto, el lector de la respuesta— están probadas en `ultra-core`; lo que solo se puede
//! probar aquí es que el cuerpo que viaja habla el contrato del adaptador, que un lote que
//! falla para la traducción entera y que los tiempos y las palabras no se tocan.
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::inferencia::traducir_documento;
use ultra_ai_bus::native::Server;
use ultra_ai_config::AppId;
use ultra_ai_proto::{CONTRACT_VERSION, Envelope, InferenceRequest, InferenceResponse, rutas};
use ultra_core::{CaptionEntry, CaptionWord, EncargoDeTraduccion, ResumenDeTraduccion, Tono};

/// Lo que hace el servicio de mentira con cada lote: pares a devolver, o el motivo del fallo.
type Conducta =
    Arc<dyn Fn(usize, &[(u64, String)]) -> Result<Vec<(u64, String)>, String> + Send + Sync>;

/// Lo que el servicio vio llegar, para poder mirarlo después.
#[derive(Debug, Clone)]
struct Vista {
    capacidad: String,
    idioma: Option<String>,
    cuerpo: Value,
}

struct Banco {
    peticiones: Arc<Mutex<Vec<Vista>>>,
    hilo: Option<thread::JoinHandle<()>>,
}

impl Banco {
    /// Arranca el servicio de mentira en el canal de `nombre` y lo deja atendiendo.
    ///
    /// `conexiones` es cuántas va a aceptar: una por lote pedido, porque el cliente abre una
    /// conexión nueva por cada `traducir`. Se cuenta en vez de dejarlo abierto para poder
    /// esperar al hilo al final y no dejar nada colgando.
    fn arrancar(nombre: &str, conexiones: usize, conducta: Conducta) -> Self {
        let app = AppId::new(nombre).expect("el identificador de prueba vale");
        let canal = ChannelName::for_app(&app);
        let servidor = Server::bind(&canal).expect("el canal se abre");
        let peticiones: Arc<Mutex<Vec<Vista>>> = Arc::new(Mutex::new(Vec::new()));
        let vistas = Arc::clone(&peticiones);

        let hilo = thread::spawn(move || {
            for _ in 0..conexiones {
                let Ok(mut conexion) = servidor.accept() else {
                    break;
                };
                while let Ok(peticion) = conexion.receive() {
                    let respuesta = atender(&peticion, &conducta, &vistas);
                    if conexion.respond(&respuesta).is_err() {
                        break;
                    }
                }
            }
        });

        Self {
            peticiones,
            hilo: Some(hilo),
        }
    }

    fn vistas(&self) -> Vec<Vista> {
        self.peticiones.lock().expect("sin envenenar").clone()
    }

    fn esperar(mut self) {
        if let Some(hilo) = self.hilo.take() {
            hilo.join().expect("el servicio terminó bien");
        }
    }
}

/// Contesta a una petición del cliente como lo haría el servicio: la salud dice su versión, la
/// inferencia se la pasa a la conducta.
fn atender(sobre: &Envelope, conducta: &Conducta, vistas: &Arc<Mutex<Vec<Vista>>>) -> Envelope {
    if sobre.path == rutas::SALUD {
        return Envelope {
            method: "200".to_string(),
            path: rutas::SALUD.to_string(),
            body: json!({ "version_del_contrato": CONTRACT_VERSION, "compilado": 0 })
                .to_string()
                .into_bytes(),
        };
    }
    if sobre.path != rutas::INFERIR {
        return Envelope {
            method: "404".to_string(),
            path: sobre.path.clone(),
            body: json!({ "error": "esa ruta no la atiende este servicio" })
                .to_string()
                .into_bytes(),
        };
    }

    let peticion: InferenceRequest = match serde_json::from_slice(&sobre.body) {
        Ok(peticion) => peticion,
        Err(error) => return fallo(&sobre.path, format!("la petición no se entiende: {error}")),
    };
    let cuerpo: Value = match serde_json::from_slice(&peticion.body) {
        Ok(cuerpo) => cuerpo,
        Err(error) => return fallo(&sobre.path, format!("el cuerpo no es JSON: {error}")),
    };
    let lote = match lote_del_cuerpo(&cuerpo) {
        Ok(lote) => lote,
        Err(motivo) => return fallo(&sobre.path, motivo),
    };

    let indice = {
        let mut vistas = vistas.lock().expect("sin envenenar");
        let indice = vistas.len();
        vistas.push(Vista {
            capacidad: peticion.capability.clone(),
            idioma: peticion.language.clone(),
            cuerpo,
        });
        indice
    };

    match conducta(indice, &lote) {
        Ok(pares) => {
            let contenido = serde_json::to_string(
                &pares
                    .iter()
                    .map(|(id, texto)| json!({ "id": id, "text": texto }))
                    .collect::<Vec<_>>(),
            )
            .expect("se serializa");
            let cuerpo_de_respuesta =
                json!({ "choices": [{ "message": { "content": contenido } }] });
            let respuesta = InferenceResponse {
                body: serde_json::to_vec(&cuerpo_de_respuesta).expect("se serializa"),
                served_by: "mentira".to_string(),
                attempts: 1,
                failures: Vec::new(),
                revision: 0,
            };
            Envelope {
                method: "200".to_string(),
                path: rutas::INFERIR.to_string(),
                body: serde_json::to_vec(&respuesta).expect("se serializa"),
            }
        }
        Err(motivo) => fallo(&sobre.path, motivo),
    }
}

fn fallo(ruta: &str, motivo: String) -> Envelope {
    Envelope {
        method: "502".to_string(),
        path: ruta.to_string(),
        body: json!({ "error": motivo }).to_string().into_bytes(),
    }
}

/// Saca del cuerpo lo que se está mandando traducir: el array JSON del mensaje de usuario.
///
/// Se lee la forma del contrato y no se da por buena: si el mensaje de usuario no es
/// `{"contenido": {"texto": …}}`, el adaptador tampoco lo entendería, y un servicio de mentira
/// que se tragara la forma mala haría pasar por bueno un cuerpo que en producción no funciona.
fn lote_del_cuerpo(cuerpo: &Value) -> Result<Vec<(u64, String)>, String> {
    let mensajes = cuerpo
        .get("mensajes")
        .and_then(Value::as_array)
        .ok_or("el cuerpo no trae mensajes")?;
    let usuario = mensajes
        .iter()
        .find(|mensaje| mensaje.get("rol").and_then(Value::as_str) == Some("user"))
        .ok_or("no hay mensaje de usuario")?;
    let texto = usuario
        .get("contenido")
        .and_then(|contenido| contenido.get("texto"))
        .and_then(Value::as_str)
        .ok_or("el contenido del usuario no es un objeto con texto")?;
    let elementos: Vec<Value> =
        serde_json::from_str(texto).map_err(|error| format!("el lote no es JSON: {error}"))?;

    elementos
        .iter()
        .map(|elemento| {
            let id = elemento
                .get("id")
                .and_then(Value::as_u64)
                .ok_or("un elemento del lote no trae id")?;
            let texto = elemento
                .get("text")
                .and_then(Value::as_str)
                .ok_or("un elemento del lote no trae texto")?;
            Ok((id, texto.to_string()))
        })
        .collect()
}

fn nombre_de_prueba(etiqueta: &str) -> String {
    let marca = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("el reloj va hacia adelante")
        .as_nanos();
    format!("prueba-traducir-{etiqueta}-{marca}-{}", std::process::id())
}

fn documento() -> Vec<CaptionEntry> {
    (0..5u64)
        .map(|indice| {
            let inicio = Duration::from_millis(1_000 + indice * 2_000);
            let fin = inicio + Duration::from_millis(1_500);
            CaptionEntry::new(inicio, fin, format!("linea {}", indice + 1)).con_palabras(vec![
                CaptionWord::new(inicio, inicio + Duration::from_millis(700), "linea"),
                CaptionWord::new(
                    inicio + Duration::from_millis(700),
                    fin,
                    format!("{}", indice + 1),
                ),
            ])
        })
        .collect()
}

fn encargo() -> EncargoDeTraduccion {
    EncargoDeTraduccion {
        idioma_destino: "es".to_string(),
        tono: Tono::Neutral,
        tamano_lote: 2,
        ventana: 1,
        ..Default::default()
    }
}

#[test]
fn traduce_por_lotes_y_no_toca_tiempos_ni_palabras() {
    let nombre = nombre_de_prueba("lotes");
    let banco = Banco::arrancar(
        &nombre,
        3,
        Arc::new(|_, lote| {
            Ok(lote
                .iter()
                .map(|(id, texto)| (*id, format!("es {texto}")))
                .collect())
        }),
    );

    let originales = documento();
    let mut lineas = originales.clone();
    let mut avances = Vec::new();
    let resumen = traducir_documento(&nombre, &mut lineas, &encargo(), |hechos, total| {
        avances.push((hechos, total))
    })
    .expect("la traducción termina bien");

    // Cinco líneas en lotes de dos: 2 + 2 + 1.
    assert_eq!(
        resumen,
        ResumenDeTraduccion {
            traducidas: 5,
            fallidas: Vec::new(),
            lotes: 3,
        }
    );
    assert_eq!(avances, vec![(1, 3), (2, 3), (3, 3)]);

    for (indice, (linea, original)) in lineas.iter().zip(&originales).enumerate() {
        assert_eq!(
            linea.text,
            format!("es linea {}", indice + 1),
            "la línea {indice} no se tradujo"
        );
        // Lo que es la obra: cuándo se oye y qué palabras la forman. La traducción no lo toca.
        assert_eq!(
            linea.start, original.start,
            "la línea {indice} movió el inicio"
        );
        assert_eq!(linea.end, original.end, "la línea {indice} movió el fin");
        assert_eq!(
            linea.words, original.words,
            "la línea {indice} tocó sus palabras"
        );
    }

    let vistas = banco.vistas();
    assert_eq!(vistas.len(), 3, "un lote, una petición");
    for vista in &vistas {
        assert_eq!(vista.capacidad, "translation");
        // El idioma va en el contrato de la tarea, reducido a ISO-639-1.
        assert_eq!(vista.idioma.as_deref(), Some("es"));
    }

    // El cuerpo habla el contrato del adaptador: contenido es un objeto con texto, no una
    // cadena. Con la cadena el adaptador contestaba «unknown variant» y no se traducía nada.
    let primero = &vistas[0].cuerpo;
    assert_eq!(primero["operacion"], "conversar");
    let mensajes = primero["mensajes"].as_array().expect("trae mensajes");
    assert_eq!(mensajes.len(), 2);
    assert_eq!(mensajes[0]["rol"], "system");
    assert_eq!(mensajes[1]["rol"], "user");
    for mensaje in mensajes {
        assert!(
            mensaje["contenido"]
                .get("texto")
                .and_then(Value::as_str)
                .is_some(),
            "el contenido no es un objeto con texto: {}",
            mensaje["contenido"]
        );
    }

    // Las órdenes van en el sistema; el lote, en el usuario.
    let ordenes = mensajes[0]["contenido"]["texto"].as_str().expect("texto");
    assert!(ordenes.contains("Translate into es"), "salio: {ordenes}");
    let lote = mensajes[1]["contenido"]["texto"].as_str().expect("texto");
    assert_eq!(
        lote,
        r#"[{"id":0,"text":"linea 1"},{"id":1,"text":"linea 2"}]"#
    );

    // El contexto va en el prompt y no se traduce: el primer lote no tiene nada antes y sí algo
    // después; el segundo tiene de las dos partes; el tercero solo antes.
    let prompts: Vec<&str> = vistas
        .iter()
        .map(|vista| {
            vista.cuerpo["mensajes"][0]["contenido"]["texto"]
                .as_str()
                .expect("texto")
        })
        .collect();
    assert!(
        !prompts[0].contains("Previous lines:"),
        "el primero no tiene antes"
    );
    assert!(
        prompts[0].contains("Following lines:"),
        "el primero tiene después"
    );
    assert!(prompts[1].contains("Previous lines:"));
    assert!(prompts[1].contains("Following lines:"));
    assert!(prompts[2].contains("Previous lines:"));
    assert!(
        !prompts[2].contains("Following lines:"),
        "el último no tiene después"
    );

    banco.esperar();
}

#[test]
fn un_lote_que_falla_para_la_traduccion_y_marca_sus_lineas() {
    let nombre = nombre_de_prueba("corta");
    let banco = Banco::arrancar(
        &nombre,
        2,
        Arc::new(|indice, lote| {
            if indice == 1 {
                return Err("se acabó la cuota".to_string());
            }
            Ok(lote
                .iter()
                .map(|(id, texto)| (*id, format!("es {texto}")))
                .collect())
        }),
    );

    let originales = documento();
    let mut lineas = originales.clone();
    let mut avances = Vec::new();
    let fallo = traducir_documento(&nombre, &mut lineas, &encargo(), |hechos, total| {
        avances.push((hechos, total))
    })
    .expect_err("el segundo lote falla");

    assert!(
        fallo.mensaje.contains("se acabó la cuota"),
        "salio: {}",
        fallo.mensaje
    );
    // Se tradujo el primer lote; el segundo se quedó como estaba y se marca entero; el tercero
    // no se llegó a pedir y por eso no se marca.
    assert_eq!(
        fallo.resumen,
        ResumenDeTraduccion {
            traducidas: 2,
            fallidas: vec![2, 3],
            lotes: 3,
        }
    );
    assert_eq!(avances, vec![(1, 3)]);
    assert_eq!(lineas[0].text, "es linea 1");
    assert_eq!(lineas[1].text, "es linea 2");
    assert_eq!(lineas[2].text, "linea 3");
    assert_eq!(lineas[3].text, "linea 4");
    assert_eq!(lineas[4].text, "linea 5");
    assert_eq!(banco.vistas().len(), 2, "no se pide el lote siguiente");

    banco.esperar();
}

#[test]
fn una_linea_que_el_modelo_no_devuelve_se_queda_y_se_marca() {
    let nombre = nombre_de_prueba("omite");
    let banco = Banco::arrancar(
        &nombre,
        1,
        Arc::new(|_, lote| {
            // El modelo se salta la línea de id 1.
            Ok(lote
                .iter()
                .filter(|(id, _)| *id != 1)
                .map(|(id, texto)| (*id, format!("es {texto}")))
                .collect())
        }),
    );

    let originales = documento();
    let mut lineas = originales.clone();
    // Un solo lote: las cinco líneas caben de sobra en el tamaño por defecto, y así lo que se
    // está mirando es la línea que falta y no el reparto.
    let encargo = EncargoDeTraduccion {
        tamano_lote: ultra_core::LOTE_POR_DEFECTO,
        ..encargo()
    };
    let resumen = traducir_documento(&nombre, &mut lineas, &encargo, |_, _| {})
        .expect("el lote contesta, aunque se salte una línea");

    assert_eq!(
        resumen,
        ResumenDeTraduccion {
            traducidas: 4,
            fallidas: vec![1],
            lotes: 1,
        }
    );
    assert_eq!(lineas[0].text, "es linea 1");
    assert_eq!(lineas[1].text, "linea 2", "la que faltó conserva su texto");
    assert_eq!(lineas[2].text, "es linea 3");

    banco.esperar();
}

#[test]
fn los_cambios_son_solo_las_lineas_que_cambiaron() {
    // El mismo texto de vuelta no es un cambio: contarlo haría que la ventana reescribiera el
    // documento entero —y anunciara «5 traducidas»— sin que se hubiera traducido nada.
    let nombre = nombre_de_prueba("igual");
    let banco = Banco::arrancar(
        &nombre,
        1,
        Arc::new(|_, lote| {
            Ok(lote
                .iter()
                .map(|(id, texto)| (*id, texto.clone()))
                .collect())
        }),
    );

    let mut lineas = documento();
    let encargo = EncargoDeTraduccion {
        tamano_lote: ultra_core::LOTE_POR_DEFECTO,
        ..encargo()
    };
    let resultado = ultra_ai_bus::inferencia::traducir_documento_a_cambios(
        &nombre,
        &mut lineas,
        &encargo,
        |_, _| {},
    );

    assert!(resultado.cambios.is_empty(), "no cambió ninguna línea");
    assert_eq!(resultado.motivo, None);
    assert_eq!(resultado.resumen.traducidas, 0);
    assert_eq!(resultado.resumen.fallidas, Vec::<usize>::new());

    banco.esperar();
}

#[test]
fn los_cambios_de_una_traduccion_cortada_llevan_lo_hecho_y_el_motivo() {
    let nombre = nombre_de_prueba("cortada-cambios");
    let banco = Banco::arrancar(
        &nombre,
        2,
        Arc::new(|indice, lote| {
            if indice == 1 {
                return Err("el proveedor dijo que no".to_string());
            }
            Ok(lote
                .iter()
                .map(|(id, texto)| (*id, format!("es {texto}")))
                .collect())
        }),
    );

    let mut lineas = documento();
    let resultado = ultra_ai_bus::inferencia::traducir_documento_a_cambios(
        &nombre,
        &mut lineas,
        &encargo(),
        |_, _| {},
    );

    // Solo el primer lote llegó: sus dos líneas son los cambios, y el motivo viaja con ellos.
    assert_eq!(
        resultado.cambios,
        vec![(0, "es linea 1".to_string()), (1, "es linea 2".to_string())]
    );
    assert!(
        resultado
            .motivo
            .as_deref()
            .is_some_and(|motivo| motivo.contains("el proveedor dijo que no")),
        "motivo: {:?}",
        resultado.motivo
    );
    assert_eq!(resultado.resumen.fallidas, vec![2, 3]);

    banco.esperar();
}
