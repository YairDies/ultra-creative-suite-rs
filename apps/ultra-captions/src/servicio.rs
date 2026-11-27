//! El cliente del servicio central de IA.
//!
//! La aplicación dejó de tener proveedores y claves propias: ahora pregunta al servicio
//! **qué proveedor y qué modelo** atienden su capacidad, y pide que se abra la ventana de
//! configuración cuando el usuario la pide.
//!
//! Todo lo de aquí es opcional por diseño: si el servicio no está levantado, que es el
//! caso normal de un escritorio recién encendido, la aplicación tiene que poder seguir
//! funcionando. Por eso no hay un `unwrap` en el módulo y todo devuelve un resultado que
//! quien llama puede contar y seguir.
use ultra_ai_bus::ChannelName;
use ultra_ai_bus::native::Client;
use ultra_ai_config::{AppId, Capability, TimestampNeed};
use ultra_ai_proto::{Envelope, rutas};
/// El identificador con el que esta aplicación aparece en el catálogo del servicio.
pub const APP_ID: &str = "ultra-captions";
/// La capacidad que pide esta aplicación.
///
/// Transcripción con marcas por **palabra**, que es lo que necesita un editor de
/// subtítulos: con marcas por línea no se puede ajustar el corte de una frase.
#[must_use]
pub fn capacidad() -> Capability {
    Capability::SpeechToText {
        timestamps: TimestampNeed::Word,
    }
}
/// El canal de esta aplicación en el servicio.
fn canal() -> Option<ChannelName> {
    let id = AppId::new(APP_ID)?;
    Some(ChannelName::for_app(&id))
}
/// Pregunta al servicio qué proveedor atendería la transcripción.
///
/// Devuelve los proveedores en orden de preferencia, que es lo que hay que enseñar en el
/// diagnóstico.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está o si contesta algo que no se
/// entiende. En los dos casos la aplicación sigue sin él.
pub fn ruta_de_transcripcion() -> Result<Vec<String>, String> {
    let canal = canal().ok_or("el identificador de la aplicación no vale")?;
    let mut cliente = conectar(&canal)?;

    let respuesta = cliente
        .request(&Envelope::post(
            rutas::RESOLVER,
            capacidad().slug().into_bytes(),
        ))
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
/// Se conecta al canal, esperando un poco a que el servicio lo abra.
///
/// La espera no es un adorno: el servicio que se acaba de lanzar tarda un instante en crear
/// sus canales, y conectarse en ese hueco falla con «el archivo especificado no existe». Se
/// le da un margen corto, el mismo que tarda en arrancar de verdad.
fn conectar(canal: &ChannelName) -> Result<Client, String> {
    // Antes de esperar el canal, se asegura de que el servicio exista: el botón de
    // proveedores tiene que valer por sí solo, aunque nadie haya arrancado el servicio antes.
    let _ = ultra_ai_bus::servicio::asegurar();

    // El margen es amplio a propósito: si el servicio tiene que elevarse, aquí se está
    // esperando a que alguien conteste al aviso de Windows, y eso tarda más que un programa
    // en arrancar. Cinco segundos se quedaban cortos con el UAC delante.
    ultra_ai_bus::servicio::esperar_cliente(canal, std::time::Duration::from_secs(30))
        .map_err(|error| format!("sin servicio: {error}"))
}

/// Se asegura de que el servicio esté en marcha, lanzándolo si hace falta.
///
/// La aplicación es la dueña natural del servicio: solo se usa mientras se trabaja con ella,
/// así que si no está, se arranca; y si ya está, no se toca. Devuelve una línea contando lo
/// que pasó, apta para enseñar tal cual —es lo que hace que la prueba de aceptación se pueda
/// leer sin adivinar—.
///
/// Nunca es un error que impida seguir: si no se puede arrancar, se cuenta y la aplicación
/// continúa sin servicio, que es el caso normal en un escritorio recién encendido.
pub fn asegurar_en_marcha() -> String {
    // Hay comprobaciones que necesitan un escritorio **sin** servicio: la de la integración
    // continua es la principal, porque ahí no hay configuración y el servicio saldría con
    // error. Se les deja pedirlo por el entorno en vez de que esas pruebas dependan de que
    // nadie arranque nada.
    if std::env::var_os("ULTRA_AI_SIN_ARRANQUE").is_some() {
        return "servicio: arranque automático desactivado por el entorno".to_string();
    }

    match ultra_ai_bus::servicio::asegurar() {
        Ok(ultra_ai_bus::servicio::Arranque::YaEstaba) => {
            "servicio: ya estaba corriendo".to_string()
        }
        Ok(ultra_ai_bus::servicio::Arranque::Lanzado) => {
            "servicio: no estaba, se ha arrancado".to_string()
        }
        Err(motivo) => format!("servicio: no se pudo arrancar ({motivo})"),
    }
}

/// Pide al servicio que abra la ventana de configuración.
///
/// # Errors
///
/// Devuelve el motivo si el servicio no está o no pudo abrirla.
pub fn abrir_configuracion() -> Result<String, String> {
    let canal = canal().ok_or("el identificador de la aplicación no vale")?;
    let mut cliente = conectar(&canal)?;

    let respuesta = cliente
        .request(&Envelope::post(rutas::ABRIR_AJUSTES, Vec::new()))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    let cuerpo = String::from_utf8_lossy(&respuesta.body).to_string();
    if respuesta.method != "200" {
        return Err(cuerpo);
    }
    Ok(cuerpo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_capacidad_es_transcripcion_por_palabra() {
        // Es el contrato con el servicio: si aquí se pidiera otra cosa, el servicio
        // elegiría un proveedor sin marcas de tiempo y el editor no podría cortar frases.
        assert_eq!(capacidad().slug(), "speech-to-text+word");
    }

    #[test]
    fn el_canal_se_deriva_del_identificador() {
        let canal = canal().expect("el identificador vale");
        assert_eq!(canal.as_str(), "ultra-ai.ultra-captions");
    }

    #[test]
    fn consultar_la_ruta_nunca_entra_en_panico() {
        // Esta prueba NO puede exigir «no hay servicio»: en una máquina con el daemon
        // levantado lo hay, y una prueba que depende de lo que esté corriendo en el
        // equipo falla por motivos ajenos al código. Lo que se comprueba es lo único que
        // está en nuestra mano: que consulte lo que consulte, no se cae, y que cuando
        // falla lo explica.
        match ruta_de_transcripcion() {
            Ok(pasos) => {
                // Si hay servicio, contesta con los proveedores que atienden.
                for paso in pasos {
                    assert!(!paso.is_empty(), "un paso sin nombre no es un paso");
                }
            }
            Err(motivo) => {
                // Si no lo hay, el motivo dice qué pasó y no es una cadena vacía.
                assert!(!motivo.is_empty(), "un fallo sin explicación no sirve");
                assert!(
                    motivo.contains("sin servicio")
                        || motivo.contains("no contestó")
                        || motivo.contains("contestó"),
                    "el motivo no explica nada: {motivo}"
                );
            }
        }
    }
}
