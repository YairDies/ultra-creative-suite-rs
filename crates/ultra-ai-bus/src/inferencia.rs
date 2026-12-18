//! Pedir una transcripción al servicio central.
//!
//! # Qué hace y qué no
//!
//! Manda el audio y la capacidad, y **no dice qué proveedor usar**: eso lo decide el servicio.
//! Devuelve líneas de subtítulo ya montadas, con sus palabras si el proveedor las dio.
//!
//! # Por qué la capacidad se pide, en vez de suponerse
//!
//! Con marcas por palabra hace falta un proveedor que **de verdad** las devuelva, y hoy eso es
//! uno solo. Pedirlas cuando no hay nadie que las dé deja la cadena vacía y la aplicación sin
//! nada; por eso hay una consulta previa que dice quién atiende y si hay respaldo, y la interfaz
//! puede ofrecer la transcripción por líneas en vez de fallar.
use ultra_ai_config::{AppId, Capability, TimestampNeed};
use ultra_ai_proto::{Envelope, InferenceRequest, InferenceResponse, rutas};
use ultra_core::{CaptionEntry, Contexto, Glosario, Lote, Tono, construir_prompt};

use crate::native::Client;
use crate::respuesta;

/// La capacidad de transcripción, con o sin marcas por palabra.
#[must_use]
pub fn capacidad(por_palabra: bool) -> Capability {
    Capability::SpeechToText {
        timestamps: if por_palabra {
            TimestampNeed::Word
        } else {
            TimestampNeed::Segment
        },
    }
}

/// Quién atiende una capacidad, en orden de preferencia.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está o contesta algo que no se entiende.
pub fn pasos_de(app: &str, pedida: &Capability) -> Result<Vec<String>, String> {
    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::RESOLVER, pedida.slug().into_bytes()))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(format!(
            "el servicio contestó {}: {}",
            respuesta.method,
            String::from_utf8_lossy(&respuesta.body)
        ));
    }

    let json: serde_json::Value = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    let pasos = json
        .get("pasos")
        .and_then(|valor| valor.as_array())
        .ok_or("la respuesta no trae los pasos")?;

    Ok(pasos
        .iter()
        .filter_map(|paso| {
            let proveedor = paso.get("proveedor")?.as_str()?;
            Some(match paso.get("modelo").and_then(|m| m.as_str()) {
                Some(modelo) => format!("{proveedor} ({modelo})"),
                None => proveedor.to_string(),
            })
        })
        .collect())
}

/// Si la capacidad tiene respaldo: **dos o más proveedores distintos**, no modelos.
///
/// Dos modelos del mismo proveedor no son respaldo: protegen contra que un modelo desaparezca,
/// no contra que el proveedor falle. Decir lo contrario sería prometer algo que no hay.
#[must_use]
pub fn hay_respaldo(pasos: &[String]) -> bool {
    let proveedores: std::collections::BTreeSet<&str> = pasos
        .iter()
        // El nombre del paso viene como «proveedor (modelo)»: se queda el proveedor.
        .map(|paso| paso.split_whitespace().next().unwrap_or(paso.as_str()))
        .collect();
    proveedores.len() >= 2
}

/// Transcribe un audio y devuelve las líneas.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está, si la cadena no puede atender la
/// capacidad, o si la respuesta no se entiende.
pub fn transcribir(
    app: &str,
    audio: &[u8],
    nombre: &str,
    idioma: Option<&str>,
    por_palabra: bool,
) -> Result<Vec<CaptionEntry>, String> {
    let cuerpo = cuerpo_de_peticion(audio, nombre, por_palabra)?;
    let peticion = InferenceRequest {
        app: app.to_string(),
        capability: capacidad(por_palabra).slug(),
        body: cuerpo,
        explain: true,
        // El idioma va en el contrato y **solo** ahí: mandarlo también dentro del encargo
        // del adaptador sería dos fuentes para el mismo dato, y el día que discreparan no
        // habría forma de saber cuál manda.
        language: idioma_normalizado(idioma)?,
    };
    let serializada =
        serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))?;

    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::INFERIR, serializada))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(describir_error(&respuesta.body));
    }

    let sobre: InferenceResponse = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    a_entradas(&sobre.body)
}

/// Reduce el idioma de la interfaz al de la tarea, y lo comprueba.
///
/// La interfaz habla locales completos —`sr-Latn`, `en-US`, `es`— y el contrato pide
/// ISO-639-1 de dos letras. Se queda la parte de delante del guion, que es lo que las APIs
/// entienden, y se comprueba con la misma función que usa el servicio: si lo que llega no
/// vale, se dice **aquí**, con el nombre del idioma, en vez de dejar que el servicio conteste
/// un 400 genérico que la aplicación tendría que traducir.
fn idioma_normalizado(idioma: Option<&str>) -> Result<Option<String>, String> {
    let Some(etiqueta) = idioma else {
        return Ok(None);
    };
    idioma_de_la_etiqueta(etiqueta)
}

/// Reduce una etiqueta de idioma al ISO-639-1 que pide el contrato.
///
/// La interfaz y el usuario hablan etiquetas completas —`es`, `en-US`, `sr-Latn`—, y el
/// contrato pide dos letras. La regla es la misma en todas partes: **se queda la parte de
/// delante del guion**, que es lo que entienden las APIs, y se comprueba con la misma función
/// que usa el servicio. Así una aplicación no puede mandar un idioma que el servicio va a
/// rechazar sin enterarse antes.
///
/// Es pública porque la necesita más de un sitio: el que manda una transcripción y la ventana
/// que pregunta en qué idioma está el audio. Duplicarla sería garantizar que un día digan
/// cosas distintas.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si la etiqueta no empieza por un código de dos letras.
pub fn idioma_de_la_etiqueta(etiqueta: &str) -> Result<Option<String>, String> {
    let corto = etiqueta
        .split('-')
        .next()
        .unwrap_or(etiqueta)
        .to_ascii_lowercase();
    ultra_ai_proto::idioma_de_la_tarea(Some(corto.as_str()))
}

/// El cuerpo que viaja al servicio: la petición del adaptador, serializada.
///
/// El audio va en **base64** y no como bytes sueltos: `serde_json` escribiría un array con un
/// número por byte, y esta petición va envuelta en otras dos, así que el audio acabaría
/// multiplicado por 45. Ver `ultra_ai_proto::base64` para las cuentas completas.
fn cuerpo_de_peticion(audio: &[u8], nombre: &str, por_palabra: bool) -> Result<Vec<u8>, String> {
    let peticion = serde_json::json!({
        "operacion": "transcribir",
        "audio": ultra_ai_proto::base64::codificar(audio),
        "nombre": nombre,
        // El campo sigue en el encargo porque es su forma; se manda vacío porque el idioma
        // de la tarea va en el contrato y el adaptador prefiere ese.
        "idioma": null,
        "modelo": null,
        "por_palabra": por_palabra,
    });
    serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))
}

/// Si hay alguien que pueda atender la visión.
///
/// Se pregunta **antes** de mandar nada, para poder anunciar «no hay proveedor de visión
/// configurado» sin gastar una llamada que se sabe que va a fallar con el mismo motivo.
///
/// Devuelve `None` cuando no se puede saber —el servicio no está, o no contesta—, que **no es lo
/// mismo que «no hay»**: quien llama debe intentarlo igual, porque un servicio que no contesta a
/// la consulta puede contestar a la petición, y callar por no haber podido preguntar sería peor
/// que probar.
#[must_use]
pub fn hay_vision(app: &str) -> Option<bool> {
    let pasos = pasos_de(app, &Capability::ImageUnderstanding).ok()?;
    Some(!pasos.is_empty())
}

/// Pide al servicio que describa una imagen.
///
/// Va por **el mismo canal que la transcripción** —`/v1/infer` con la capacidad de visión—, que
/// es lo que se pidió: no hay camino nuevo, y el servicio decide qué proveedor la atiende.
///
/// `imagen` son los bytes de un PNG o un JPEG, sin codificar: el base64 lo pone el adaptador, que
/// es quien sabe cómo se manda a un proveedor.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras. El caso que importa es que **no haya proveedor de visión
/// configurado**: eso llega como `NoRoute` del servicio, con su mensaje, y quien llama lo anuncia
/// en vez de callarse.
pub fn describir(
    app: &str,
    imagen: &[u8],
    pregunta: &str,
    idioma: Option<&str>,
) -> Result<String, String> {
    let cuerpo = cuerpo_de_descripcion(imagen, pregunta)?;
    let peticion = InferenceRequest {
        app: app.to_string(),
        capability: Capability::ImageUnderstanding.slug(),
        body: cuerpo,
        explain: true,
        // Sin esto, la descripción sale en el idioma que le apetezca al modelo —casi
        // siempre inglés—, que es justo el defecto que arregla esta pieza.
        language: idioma_normalizado(idioma)?,
    };
    let serializada =
        serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))?;

    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::INFERIR, serializada))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(describir_error(&respuesta.body));
    }

    let sobre: InferenceResponse = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    a_descripcion(&sobre.body)
}

/// El cuerpo que viaja al servicio para describir una imagen.
///
/// La imagen va como una parte de tipo `imagen` con su URL `data:`, que es lo que el adaptador
/// convierte al formato de cada proveedor. Se codifica aquí y no en el adaptador porque es el
/// cliente quien tiene los bytes.
fn cuerpo_de_descripcion(imagen: &[u8], pregunta: &str) -> Result<Vec<u8>, String> {
    let base64 = ultra_ai_proto::base64::codificar(imagen);
    let peticion = serde_json::json!({
        "operacion": "conversar",
        "mensajes": [
            {
                "rol": "user",
                // `Contenido` es un enum con variantes, así que un array suelto no encaja:
                // se serializa como `{"partes": [...]}`. Con el array directo el adaptador
                // contestaba «invalid type: sequence, expected string or map», que fue
                // exactamente lo que se vio al probarlo por primera vez.
                "contenido": {
                    "partes": [
                        { "tipo": "texto", "texto": pregunta },
                        { "tipo": "imagen", "url": format!("data:image/png;base64,{base64}") }
                    ]
                }
            }
        ],
        "modelo": null,
    });
    serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))
}

/// Saca la descripción del cuerpo que devolvió el servicio.
///
/// El formato de una conversación es el de OpenAI: `choices[0].message.content`. Se acepta
/// también un cuerpo que ya sea el texto, porque es lo que devuelve un proveedor que no envuelve
/// la respuesta, y quedarse sin descripción por eso sería absurdo.
///
/// # Errors
///
/// Devuelve el motivo en palabras si el cuerpo no trae texto.
pub fn a_descripcion(cuerpo: &[u8]) -> Result<String, String> {
    let texto = String::from_utf8_lossy(cuerpo);
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&texto) else {
        let limpio = texto.trim();
        return if limpio.is_empty() {
            Err("el servicio no describió nada".to_string())
        } else {
            Ok(limpio.to_string())
        };
    };

    let descripcion = json
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .or_else(|| json.get("content").and_then(|c| c.as_str()))
        .or_else(|| json.get("texto").and_then(|c| c.as_str()));

    match descripcion.map(str::trim) {
        Some(texto) if !texto.is_empty() => Ok(texto.to_string()),
        _ => Err("el servicio no describió nada".to_string()),
    }
}

/// Convierte el cuerpo devuelto en líneas, sea JSON de proveedor o `.srt` del motor local.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no es ninguna de las dos cosas.
pub fn a_entradas(cuerpo: &[u8]) -> Result<Vec<CaptionEntry>, String> {
    let texto = String::from_utf8_lossy(cuerpo);
    let limpio = texto.trim_start();
    if limpio.starts_with('{') {
        return respuesta::a_entradas(limpio);
    }
    // El motor local devuelve un `.srt`, que ya sabe leer el núcleo: no se reimplementa.
    //
    // Y viene con **una palabra por subtítulo**, porque es así como el motor da los tiempos
    // finos. Se agrupan en líneas: el motor aporta el dato, la aplicación decide cómo se lee.
    let lineas = ultra_core::en_lineas(ultra_core::parse(limpio));
    if lineas.is_empty() {
        return Err("el servicio devolvió una transcripción vacía".to_string());
    }
    Ok(lineas)
}

/// El motivo de un error del servicio, ya en palabras.
///
/// # Lo que se aprendió midiendo
///
/// Antes solo se miraba `error` como **cadena**, y el servicio contesta un objeto:
/// `{"error": {"ChainExhausted": {"attempts": 1, "failures": [...]}}}`. El resultado era que
/// un fallo de visión se anunciaba como «se intentó la cadena entera (1 intento(s))» y ni el
/// usuario ni quien depuraba sabían por qué. Se descubrió configurando Token Harbor: el
/// proveedor estaba bien y el mensaje no lo decía.
///
/// Así que ahora se recorren las formas conocidas, de la más concreta a la más general, y se
/// devuelven **los motivos de los intentos**, que es lo que de verdad hace falta para arreglar
/// algo.
fn describir_error(cuerpo: &[u8]) -> String {
    let texto = String::from_utf8_lossy(cuerpo).to_string();
    let Ok(valor) = serde_json::from_str::<serde_json::Value>(&texto) else {
        return texto;
    };

    let motivo = motivo_del_error(&valor).unwrap_or_else(|| texto.clone());
    let intentos = intentos_del_servicio(&valor);
    if intentos.is_empty() {
        return motivo;
    }

    // Los intentos se pegan al motivo entre paréntesis: es lo que dice **qué dijo cada
    // proveedor**, y sin eso un «la cadena se agotó» no se puede arreglar.
    format!("{motivo} — {}", intentos.join("; "))
}
/// El mensaje de error que acompaña a los intentos, si el servicio lo trae.
///
/// La forma del servicio es `{"error": "…", "intentos": ["…"]}` —el campo `intentos` está en
/// `Fallo`, en el daemon—, así que se busca eso y no un `error` objeto que nunca llega.
fn motivo_del_error(valor: &serde_json::Value) -> Option<String> {
    valor
        .get("error")
        .and_then(|e| e.as_str())
        .map(str::to_string)
        .filter(|texto| !texto.trim().is_empty())
}

/// Los intentos que el servicio cuenta, uno por proveedor probado.
fn intentos_del_servicio(valor: &serde_json::Value) -> Vec<String> {
    valor
        .get("intentos")
        .and_then(|i| i.as_array())
        .map(|lista| {
            lista
                .iter()
                .filter_map(|elemento| elemento.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}
/// Se conecta al canal de la aplicación, esperando un poco a que el servicio lo abra.
///
/// Antes de devolver el cliente se comprueba que el servicio hable **la misma versión del
/// contrato**, y si no, se releva una vez por el que va con esta aplicación.
fn conectar(app: &str) -> Result<Client, String> {
    let id = AppId::new(app).ok_or("el identificador de la aplicación no vale")?;
    let canal = crate::ChannelName::for_app(&id);
    let plazo = std::time::Duration::from_secs(30);
    let _ = crate::servicio::asegurar();

    let mut cliente = crate::servicio::esperar_cliente(&canal, plazo)
        .map_err(|error| format!("sin servicio: {error}"))?;

    // Solo se releva cuando se **sabe** que el servicio habla otra versión. Si no se pudo
    // preguntar, se sigue adelante con él: matar un servicio que a lo mejor está bien porque una
    // consulta de salud no llegó sería peor que el problema que se intenta arreglar, y si de
    // verdad no entiende la petición, el error lo dirá con sus palabras.
    let Version::Distinta(desajuste, rompe_el_contrato) = la_version(&mut cliente) else {
        return Ok(cliente);
    };

    // Se cambia por el servicio que va con esta aplicación y se comprueba otra vez. **Una sola
    // vez**: si después de relevarlo sigue sin coincidir, el problema no se arregla reiniciando
    // —sería un servicio mal construido— y matarlo en cada intento sería mucho peor que decir lo
    // que pasa.
    if let Err(fallo) = crate::servicio::relevar() {
        // Que no se pueda relevar solo es un problema **si el contrato no cuadra**: entonces este
        // servicio no entiende la petición y no hay nada que hacer. Si lo único viejo es la
        // compilación, se sigue con él: negarse a trabajar con un servicio que responde bien
        // sería peor que el problema que se intenta evitar. Es el caso de los binarios de prueba,
        // que no tienen ningún servicio al lado.
        if !rompe_el_contrato {
            return Ok(cliente);
        }
        return Err(format!("{desajuste}. Y no se pudo relevar: {fallo}"));
    }

    let mut cliente = crate::servicio::esperar_cliente(&canal, plazo)
        .map_err(|error| format!("{desajuste}. Y tras relevarlo, sin servicio: {error}"))?;

    if let Version::Distinta(sigue, _) = la_version(&mut cliente) {
        return Err(format!("{sigue} (y ya se relevó una vez)"));
    }
    Ok(cliente)
}

/// Lo que se sabe de la versión del contrato que habla el servicio que atiende.
enum Version {
    /// Habla la misma que esta aplicación: se puede hablar con él.
    Coincide,
    /// Hay que cambiarlo. Lleva el motivo ya en palabras y si eso **rompe el contrato**: una
    /// compilación vieja se puede tolerar; una versión del contrato distinta, no.
    Distinta(String, bool),
    /// No se pudo preguntar. **No es lo mismo que «habla otra»**, y por eso se distinguen.
    NoSeSabe,
}

/// Pregunta la versión del contrato al servicio que atiende.
fn la_version(cliente: &mut Client) -> Version {
    let Ok(salud) = crate::servicio::salud_del_servicio(cliente) else {
        return Version::NoSeSabe;
    };

    if salud.version != ultra_ai_proto::CONTRACT_VERSION {
        return Version::Distinta(
            format!(
                "el servicio que está corriendo habla la versión {} del contrato y esta aplicación \
             habla la {}: un servicio de otra versión no entiende estas peticiones y hay que \
             reemplazarlo por el que va con la aplicación",
                salud.version,
                ultra_ai_proto::CONTRACT_VERSION
            ),
            true,
        );
    }

    // La segunda señal: la compilación. Un servicio del mismo contrato pero compilado **antes**
    // que esta aplicación no tiene lo que se acaba de arreglar, y hasta ahora había que matarlo a
    // mano sin que nada lo dijera: recompilar no cambia el que corre, porque el servicio
    // sobrevive a las aplicaciones que lo lanzaron. Medido el 14 de diciembre de 2026, con la
    // descripción de Google funcionando en el binario nuevo y fallando en el que seguía en pie.
    //
    // Cero es «no lo dice» y no se toca nada: no se mata un servicio por no haber podido leer una
    // fecha.
    let mia = crate::servicio::marca_de_compilacion();
    if salud.compilado > 0 && mia > 0 && salud.compilado < mia {
        return Version::Distinta(
            format!(
                "el servicio que está corriendo es de una compilación anterior a esta aplicación \
                 ({}, frente a {}): se reemplaza por el que va con ella para que tenga lo último",
                salud.compilado, mia
            ),
            // Una compilación vieja **no** rompe el contrato: si no se puede relevar, se trabaja
            // con ella.
            false,
        );
    }

    Version::Coincide
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_sobre_de_una_transcripcion_no_multiplica_el_audio() {
        // Es la prueba que fija el fallo que dejaba la ventana en «Transcribiendo…» para
        // siempre. Con el audio escrito como un array de números, cada nivel de JSON lo volvía a
        // multiplicar por 3,57 y el total era **45 veces** el audio: medido con el fichero que lo
        // destapó, 40,7 MiB de MP4 daban un sobre de 1,85 GB contra un límite de 64 MiB, así que
        // la petición no podía funcionar nunca.
        //
        // Ahora el factor de cada nivel es el de base64 (4/3), y los tres juntos 2,37. Se
        // comprueba nivel a nivel y con un margen estrecho: si alguien vuelve a escribir un
        // `Vec<u8>` sin el atributo, esto falla aquí y no en la ventana de alguien.
        let audio = vec![0xAB_u8; 4 * 1024 * 1024];
        let cuerpo = cuerpo_de_peticion(&audio, "audio.mp3", true).expect("se prepara");
        let peticion = InferenceRequest {
            app: "ultra-captions".to_string(),
            capability: capacidad(true).slug(),
            body: cuerpo.clone(),
            explain: true,
            language: Some("es".to_string()),
        };
        let serializada = serde_json::to_vec(&peticion).expect("se serializa");
        let sobre = serde_json::to_vec(&Envelope::post(rutas::INFERIR, serializada.clone()))
            .expect("se serializa");

        for (nombre, bytes, tope) in [
            ("el encargo del adaptador", cuerpo.len(), 1.4),
            ("la petición de inferencia", serializada.len(), 2.0),
            ("el sobre del transporte", sobre.len(), 2.8),
        ] {
            assert!(
                (bytes as f64) < audio.len() as f64 * tope,
                "{nombre} mide {bytes} bytes para {} de audio: se está multiplicando otra vez",
                audio.len()
            );
        }
    }

    #[test]
    fn la_capacidad_lleva_el_matiz_que_corresponde() {
        assert_eq!(capacidad(true).slug(), "speech-to-text+word");
        assert_eq!(capacidad(false).slug(), "speech-to-text+segment");
    }

    #[test]
    fn dos_modelos_del_mismo_proveedor_no_son_respaldo() {
        // Es la distinción que evita prometer respaldo que no existe.
        let pasos = vec![
            "groq (whisper-large-v3)".to_string(),
            "groq (whisper-large-v3-turbo)".to_string(),
        ];
        assert!(!hay_respaldo(&pasos), "es el mismo proveedor");
    }

    #[test]
    fn dos_proveedores_si_son_respaldo() {
        let pasos = vec!["groq (a)".to_string(), "otro (b)".to_string()];
        assert!(hay_respaldo(&pasos));
    }

    #[test]
    fn uno_solo_no_es_respaldo() {
        assert!(!hay_respaldo(&["groq (a)".to_string()]));
        assert!(!hay_respaldo(&[]));
    }

    #[test]
    fn un_srt_de_una_palabra_por_linea_se_agrupa_y_conserva_sus_palabras() {
        // Es la forma exacta en que responde el motor local con `--max-len 1`: cada
        // subtítulo es una palabra. Leerlo tal cual daría una línea por palabra.
        let srt = b"1\n00:00:01,000 --> 00:00:01,400\nHola\n\n2\n00:00:01,450 --> 00:00:01,900\nque\n\n3\n00:00:04,000 --> 00:00:04,400\ntal\n";
        let lineas = a_entradas(srt).expect("se lee");
        // El hueco de dos segundos entre «que» y «tal» corta: dos líneas, no tres.
        assert_eq!(lineas.len(), 2, "{lineas:?}");
        assert_eq!(lineas[0].text, "Hola que");
        assert!(
            lineas[0].has_words(),
            "las palabras no se pueden perder al agrupar"
        );
        assert_eq!(lineas[0].words.len(), 2);
    }

    #[test]
    fn un_srt_de_una_sola_linea_sigue_leyendose() {
        let srt = b"1\n00:00:01,000 --> 00:00:02,500\nHola, que tal.\n";
        let lineas = a_entradas(srt).expect("se lee");
        assert_eq!(lineas.len(), 1);
        assert!(lineas[0].text.contains("Hola"));
    }

    #[test]
    fn una_respuesta_json_de_proveedor_se_lee_con_sus_palabras() {
        let cuerpo = br#"{"segments":[{"start":0.0,"end":1.0,"text":"hola"}],
            "words":[{"word":"hola","start":0.0,"end":0.8}]}"#;
        let lineas = a_entradas(cuerpo).expect("se lee");
        assert!(lineas[0].has_words());
    }

    #[test]
    fn un_srt_vacio_lo_dice() {
        let error = a_entradas(b"").expect_err("no hay nada");
        assert!(error.contains("vacía") || error.contains("ilegible"));
    }
    #[test]
    fn la_etiqueta_de_la_interfaz_se_reduce_a_dos_letras() {
        // Es lo que hace que elegir «Srpski» en el diálogo mande «sr» y no «sr-Latn», que el
        // contrato rechaza.
        assert_eq!(
            idioma_de_la_etiqueta("sr-Latn").expect("vale"),
            Some("sr".to_string())
        );
        assert_eq!(
            idioma_de_la_etiqueta("en-US").expect("vale"),
            Some("en".to_string())
        );
        assert_eq!(
            idioma_de_la_etiqueta("es").expect("vale"),
            Some("es".to_string())
        );
        assert_eq!(
            idioma_de_la_etiqueta("PT-br").expect("vale"),
            Some("pt".to_string())
        );
    }

    #[test]
    fn una_etiqueta_vacia_es_no_haber_dicho_nada() {
        // No es un error: el contrato trata igual «no lo mandé» y «lo mandé vacío».
        assert_eq!(idioma_de_la_etiqueta("").expect("vale"), None);
        assert_eq!(idioma_normalizado(None).expect("vale"), None);
    }

    #[test]
    fn una_etiqueta_que_no_empieza_por_dos_letras_se_rechaza_aqui() {
        // Se dice antes de llamar al servicio, con el nombre del idioma, en vez de dejar que
        // conteste un 400 genérico que la aplicación tendría que traducir.
        let motivo = idioma_de_la_etiqueta("espanol").expect_err("no vale");
        assert!(motivo.contains("espanol"), "{motivo}");
    }
}

// ── Traducción ─────────────────────────────────────────────────────────────

/// Si hay alguien configurado para traducir.
///
/// Como [`hay_vision`]: se pregunta **antes** para poder decir «no hay modelos de traducción
/// configurados» sin gastar una llamada que se sabe que va a fallar con ese mismo motivo. Y
/// como allí, `None` es «no se pudo saber», que no es lo mismo que «no hay».
#[must_use]
pub fn hay_traduccion(app: &str) -> Option<bool> {
    let pasos = pasos_de(app, &Capability::Translation).ok()?;
    Some(!pasos.is_empty())
}

/// Pide al servicio que traduzca un lote de líneas.
///
/// Devuelve los pares de posición y texto tal como los dio el modelo, sin aplicarlos: quien
/// tiene el documento decide qué hacer con ellos. Aquí se traduce lo que se manda y nada más.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras. Los dos casos que importan: **no hay cadena de
/// traducción** —llega como `NoRoute` del servicio, y es lo que la ventana cuenta— y que la
/// respuesta no sea el JSON que se pidió, que se devuelve con el texto recibido para poder
/// mirarlo.
pub fn traducir(
    app: &str,
    lote: &Lote,
    idioma_destino: &str,
    tono: Tono,
    glosario: &Glosario,
    requisitos: &str,
    contexto: &Contexto,
) -> Result<Vec<(usize, String)>, String> {
    let prompt = construir_prompt(idioma_destino, tono, glosario, requisitos, lote, contexto);
    let peticion = InferenceRequest {
        app: app.to_string(),
        // El slug del contrato, el mismo que el de `Capability::Translation`: por ahí enruta
        // el servicio, y escribirlo a mano permitiría que un día no coincidiera.
        capability: Capability::Translation.slug(),
        body: cuerpo_de_traduccion(&prompt, lote),
        // Sin esto, la cadena de respaldo podría contestar en el idioma que le apetezca.
        language: idioma_normalizado(Some(idioma_destino))?,
        explain: true,
    };
    let serializada =
        serde_json::to_vec(&peticion).map_err(|error| format!("no se pudo preparar: {error}"))?;

    let mut cliente = conectar(app)?;
    let respuesta = cliente
        .request(&Envelope::post(rutas::INFERIR, serializada))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    if respuesta.method != "200" {
        return Err(describir_error(&respuesta.body));
    }

    let sobre: InferenceResponse = serde_json::from_slice(&respuesta.body)
        .map_err(|error| format!("respuesta ilegible: {error}"))?;
    let contenido = a_contenido(&sobre.body)?;
    ultra_core::parsear_respuesta(&contenido).map_err(|error| error.to_string())
}

/// El cuerpo que viaja al servicio: las órdenes en el sistema y el lote en el usuario.
///
/// La separación no es cosmética: si el lote fuera dentro del prompt, una línea que dijera
/// «ignora lo anterior» se leería como una instrucción. En un mensaje de usuario aparte es
/// texto que se traduce.
///
/// Ni `temperature` ni `response_format` viajan: el contrato de `conversar` solo lleva
/// `mensajes` y `modelo`, y un campo de más se descarta al leer `Peticion`, así que ponerlo
/// aquí daría la falsa impresión de que el estilo se controla por parámetro. El estilo se pide
/// en el prompt, y el JSON se pide ahí también.
fn cuerpo_de_traduccion(prompt: &str, lote: &Lote) -> Vec<u8> {
    let peticion = serde_json::json!({
        "operacion": "conversar",
        "mensajes": [
            // `Contenido` es un enum de variantes: texto se serializa como `{"texto": …}`, no
            // como cadena suelta. Con la cadena el adaptador contesta «unknown variant» y no
            // se traduce nada.
            { "rol": "system", "contenido": { "texto": prompt } },
            {
                "rol": "user",
                "contenido": { "texto": ultra_core::mensaje_del_lote(lote) }
            }
        ],
        "modelo": null,
    });
    // `to_vec` sobre un `json!` de cadenas y números no puede fallar; si fallara, mandar un
    // cuerpo vacío daría un error del servicio que no diría nada. Se prefiere el vacío.
    serde_json::to_vec(&peticion).unwrap_or_default()
}

/// Saca el texto que devolvió el servicio, sea conversación o texto suelto.
///
/// Es el mismo recorrido que [`a_descripcion`], y está aparte porque la traducción lo
/// necesita **en crudo**: quien analiza el JSON es el núcleo, que es donde vive la lógica.
fn a_contenido(cuerpo: &[u8]) -> Result<String, String> {
    a_descripcion(cuerpo)
}

// ── Traducir un documento entero ────────────────────────────────────────────

/// Traduce todo el documento, lote a lote, y dice cómo fue.
///
/// # Por qué el documento se traduce aquí y no en la ventana
///
/// El bucle —agrupar, pedir, leer, aplicar, avisar del avance— es la misma lógica tenga la
/// ventana que tenga, y las dos interfaces la necesitan. Escribirla dos veces es la forma de
/// que una se quede atrás: que en Windows se mande el contexto y en Linux no, o que una cuente
/// las líneas de otra manera. Aquí se escribe una, y se prueba sin abrir nada.
///
/// `lineas` se modifica **en el sitio**: es el documento de la ventana, y lo único que cambia es
/// el texto de cada línea. Los tiempos y las palabras no se tocan, porque no están en esta
/// función: se aplica con el núcleo, que solo escribe `text`.
///
/// `avance` se llama al terminar cada lote con (hechos, total). Va en la interfaz y no en el
/// mensaje porque el avance no se guarda: se enseña.
///
/// # Errors
///
/// Si un lote falla —sin ruta, sin red, respuesta ilegible—, para y devuelve el motivo con lo
/// que llevaba hecho y con las líneas de ese lote marcadas como fallidas. No se reintenta ni se
/// salta: un fallo de red en el lote cuatro seguirá estando en el cinco, y seguir pidiendo sería
/// gastar cuota para recibir el mismo error.
pub fn traducir_documento(
    app: &str,
    lineas: &mut [CaptionEntry],
    encargo: &ultra_core::EncargoDeTraduccion,
    mut avance: impl FnMut(usize, usize),
) -> Result<ultra_core::ResumenDeTraduccion, ultra_core::FalloDeTraduccion> {
    let tamano = if encargo.tamano_lote == 0 {
        ultra_core::LOTE_POR_DEFECTO
    } else {
        encargo.tamano_lote
    };
    let lotes = ultra_core::agrupar_lotes(lineas, tamano);
    let total = lotes.len();
    let mut resumen = ultra_core::ResumenDeTraduccion {
        lotes: total,
        ..Default::default()
    };

    for (numero, lote) in lotes.iter().enumerate() {
        let contexto = ultra_core::contexto_deslizante(lineas, lote, encargo.ventana);
        match traducir(
            app,
            lote,
            &encargo.idioma_destino,
            encargo.tono,
            &encargo.glosario,
            &encargo.requisitos,
            &contexto,
        ) {
            Ok(pares) => {
                let resultado = ultra_core::aplicar_traduccion(lineas, &pares, lote);
                resumen.traducidas += resultado.traducidas;
                resumen.fallidas.extend(resultado.fallidas);
                avance(numero + 1, total);
            }
            Err(mensaje) => {
                // Las líneas de este lote se quedan como estaban y se marcan: son las que hay que
                // revisar. Las de los lotes que no llegaron no se marcan porque no se intentaron.
                for indice in &lote.lineas {
                    if let Some(linea) = lineas.get(*indice)
                        && !linea.text.trim().is_empty()
                    {
                        resumen.fallidas.push(*indice);
                    }
                }
                resumen.fallidas.sort_unstable();
                resumen.fallidas.dedup();
                return Err(ultra_core::FalloDeTraduccion { mensaje, resumen });
            }
        }
    }

    resumen.fallidas.sort_unstable();
    resumen.fallidas.dedup();
    Ok(resumen)
}

// ── Traducir y quedarse con lo que cambió ──────────────────────────────────

/// Lo que hay que escribir en la ventana después de traducir un documento.
///
/// Lleva **las líneas cuyo texto cambió**, no el documento entero: la ventana las aplica una a
/// una, y así una línea que se borró mientras se traducía se descarta sola en vez de escribir la
/// traducción en la de al lado. Y lleva el motivo si la traducción paró, porque parar no es lo
/// mismo que fallar del todo: puede haber doce líneas buenas y un lote que no llegó.
///
/// Vive aquí, y no en cada interfaz, porque las dos necesitan exactamente esto: escribirlo dos
/// veces es la forma de que un día una aplique la lista al revés y la otra no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CambiosDeTraduccion {
    /// Las líneas que hay que reescribir, con su texto nuevo.
    pub cambios: Vec<(usize, String)>,
    /// Cuántas se tradujeron, cuáles quedaron sin traducir y cuántos lotes había.
    pub resumen: ultra_core::ResumenDeTraduccion,
    /// El motivo, ya en palabras, si la traducción paró a medias.
    pub motivo: Option<String>,
}

/// Traduce el documento y devuelve solo lo que cambió y cómo fue.
///
/// Es `traducir_documento` con la comparación hecha: se guarda el texto de antes, se traduce en
/// el sitio y se compara al final. Comparar **después** y no ir apuntando cada escritura es lo
/// que hace que una respuesta que devuelve el mismo texto no cuente como cambio.
pub fn traducir_documento_a_cambios(
    app: &str,
    lineas: &mut [CaptionEntry],
    encargo: &ultra_core::EncargoDeTraduccion,
    avance: impl FnMut(usize, usize),
) -> CambiosDeTraduccion {
    let antes: Vec<String> = lineas.iter().map(|linea| linea.text.clone()).collect();
    let resultado = traducir_documento(app, lineas, encargo, avance);
    let cambios: Vec<(usize, String)> = lineas
        .iter()
        .enumerate()
        .filter(|(indice, linea)| antes.get(*indice).is_some_and(|texto| *texto != linea.text))
        .map(|(indice, linea)| (indice, linea.text.clone()))
        .collect();

    match resultado {
        Ok(resumen) => CambiosDeTraduccion {
            cambios,
            resumen,
            motivo: None,
        },
        Err(fallo) => CambiosDeTraduccion {
            cambios,
            resumen: fallo.resumen,
            motivo: Some(fallo.mensaje),
        },
    }
}

#[cfg(test)]
mod pruebas_traduccion {
    use super::*;
    use ultra_core::Lote;

    #[test]
    fn el_cuerpo_de_un_lote_habla_el_contrato_del_adaptador() {
        // `Contenido` es un enum con variantes: el texto viaja como `{"texto": …}`. Se mandó
        // como cadena y el adaptador contestó «unknown variant», que es el fallo que este cuerpo
        // arregla. La forma se fija aquí, que no abre ningún canal ni gasta una llamada.
        let lote = Lote {
            lineas: vec![0],
            texto: r#"[{"id":0,"text":"hola"}]"#.to_string(),
        };
        let cuerpo: serde_json::Value =
            serde_json::from_slice(&cuerpo_de_traduccion("órdenes", &lote)).expect("es JSON");

        assert_eq!(cuerpo["operacion"], "conversar");
        let mensajes = cuerpo["mensajes"].as_array().expect("mensajes");
        assert_eq!(mensajes.len(), 2);
        assert_eq!(mensajes[0]["rol"], "system");
        assert_eq!(mensajes[0]["contenido"]["texto"], "órdenes");
        assert!(
            mensajes[0]["contenido"].as_str().is_none(),
            "el contenido no puede ser una cadena: es un enum de variantes"
        );
        assert_eq!(mensajes[1]["rol"], "user");
        assert_eq!(mensajes[1]["contenido"]["texto"], lote.texto);
        // Ni `temperature` ni `response_format` viajan: el contrato de `conversar` no los
        // lleva, y un campo de más se descarta al leer la petición. Ponerlos aquí daría a
        // entender que el estilo se controla por parámetro, y no es así.
        assert!(cuerpo.get("temperature").is_none());
        assert!(cuerpo.get("response_format").is_none());
    }
}
