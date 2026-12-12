//! El cliente del servicio, para pedirle que recargue la configuración.
//!
//! La ventana escribe el fichero; el servicio es el que lo tiene cargado. Guardar sin avisar
//! dejaría lo guardado sin efecto hasta el siguiente arranque, que es justo lo que venía a
//! arreglar la recarga en caliente.
//!
//! Todo lo de aquí es **opcional por diseño**: si el servicio no está en marcha, guardar sigue
//! siendo correcto —la configuración está en el fichero, y el servicio la leerá cuando
//! arranque—. Por eso lo que se devuelve distingue «no hay servicio» de «el servicio dijo que
//! no», que son dos cosas distintas y se cuentan de dos maneras distintas.
use std::time::Duration;
use ultra_ai_bus::ChannelName;
use ultra_ai_config::AppId;
use ultra_ai_proto::{Envelope, rutas};

/// Lo que se espera a que el servicio abra su canal.
///
/// Es corto a propósito. La ventana no arranca el servicio: si no está, no hay nada que
/// recargar y esperar más solo alargaría la espera para nada. Y cuando sí está, el canal ya
/// existe, así que se sale por la primera vuelta.
const PLAZO: Duration = Duration::from_millis(500);

/// La configuración se recargó, y esto es lo que quedó sirviendo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recarga {
    /// La revisión **nueva**, ya aplicada por el servicio.
    pub revision: u64,
    /// Cuántos proveedores tiene la configuración que se aplicó.
    pub proveedores: usize,
    /// Cuántas cadenas tiene.
    pub cadenas: usize,
}

/// Qué pasó al pedir la recarga.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    /// Se aplicó: el servicio ya usa la configuración nueva.
    Aplicada(Recarga),
    /// El servicio no está en marcha. **No es un fallo**: lo leerá al arrancar.
    SinServicio,
    /// El servicio contestó que no la aplicaba, y dijo por qué. La configuración anterior sigue
    /// sirviendo, así que el usuario tiene que enterarse.
    Rechazada(String),
}

/// Pide al servicio que relea la configuración y la aplique.
///
/// No arranca el servicio ni lo despierta: la ventana no es su dueña, y guardar unos ajustes no
/// es motivo para levantar un proceso en segundo plano. Si no está, se dice y ya está.
#[must_use]
pub fn recargar() -> Resultado {
    let Some(canal) = canal() else {
        // No debería pasar: el identificador es una constante del contrato. Se trata como
        // «no hay servicio» porque el efecto para el usuario es el mismo.
        return Resultado::SinServicio;
    };
    recargar_en(&canal)
}

/// Lo mismo, pero por un canal concreto.
///
/// Existe para las pruebas, y no es un atajo: el canal del contrato es **uno solo**, así que
/// dos pruebas que lo abran a la vez se pisan —y se pisaban, incluso entre paquetes distintos
/// que corren en paralelo—. Con esto cada prueba abre el suyo y la aplicación sigue usando el
/// del contrato.
#[doc(hidden)]
#[must_use]
pub fn recargar_en(canal: &ChannelName) -> Resultado {
    // `esperar_cliente` y no `Client::connect` a pelo: el servicio puede estar arrancando justo
    // ahora —la ventana la abre él, así que lo normal es que ya esté— y el canal tarda un
    // instante más en existir que el proceso.
    let Ok(mut cliente) = ultra_ai_bus::servicio::esperar_cliente(canal, PLAZO) else {
        return Resultado::SinServicio;
    };

    let respuesta = match cliente.request(&Envelope::post(rutas::RECARGAR, Vec::new())) {
        Ok(respuesta) => respuesta,
        Err(error) => return Resultado::Rechazada(format!("el servicio no contestó: {error}")),
    };

    // El cuerpo se lee **antes** de mirar el estado: cuando el servicio dice que no, el motivo
    // va en el cuerpo y es lo único que explica qué arreglar.
    let json: serde_json::Value =
        serde_json::from_slice(&respuesta.body).unwrap_or(serde_json::Value::Null);

    if respuesta.method != "200" {
        return Resultado::Rechazada(motivo_del_cuerpo(&json, &respuesta.body));
    }

    // Un 200 sin revisión legible sería una respuesta que no se entiende: se dice, en vez de
    // anunciar una recarga que no se puede confirmar.
    let Some(revision) = json.get("revision").and_then(serde_json::Value::as_u64) else {
        return Resultado::Rechazada("la respuesta no trae la revisión".to_string());
    };

    Resultado::Aplicada(Recarga {
        revision,
        proveedores: numero(&json, "proveedores"),
        cadenas: numero(&json, "cadenas"),
    })
}

/// El canal de la ventana de configuración.
fn canal() -> Option<ChannelName> {
    let id = AppId::new(ultra_ai_proto::APP_AJUSTES)?;
    Some(ChannelName::for_app(&id))
}

/// Cuenta que trae el cuerpo, o cero si no la trae.
fn numero(json: &serde_json::Value, campo: &str) -> usize {
    json.get(campo)
        .and_then(serde_json::Value::as_u64)
        .and_then(|valor| usize::try_from(valor).ok())
        .unwrap_or(0)
}

/// El motivo que trae el cuerpo de una negativa.
///
/// La lista de errores de la validación es lo más útil cuando está: dice **qué** está mal. El
/// campo `error` es la cabecera, y el cuerpo en crudo queda como último recurso para que nunca
/// se anuncie un fallo sin decir nada.
fn motivo_del_cuerpo(json: &serde_json::Value, crudo: &[u8]) -> String {
    let errores: Vec<String> = json
        .get("errors")
        .and_then(serde_json::Value::as_array)
        .map(|lista| {
            lista
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if !errores.is_empty() {
        return errores.join("; ");
    }

    if let Some(error) = json.get("error").and_then(serde_json::Value::as_str) {
        return error.to_string();
    }

    let texto = String::from_utf8_lossy(crudo).trim().to_string();
    if texto.is_empty() {
        "el servicio no dijo por qué".to_string()
    } else {
        texto
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn una_negativa_por_validacion_dice_que_esta_mal() {
        // Es el caso que importa: el fichero se guarda, el servicio no lo acepta, y el usuario
        // tiene que saber **qué** arreglar. Un «no se pudo recargar» a secas le dejaría
        // mirando el fichero a ver si lo adivina.
        let json = serde_json::json!({
            "error": "configuración inválida",
            "revision": 6,
            "errors": ["la cadena de «speech-to-text+word» usa un modelo que no consta"],
        });
        let motivo = motivo_del_cuerpo(&json, b"{}");
        assert!(motivo.contains("speech-to-text+word"), "{motivo}");
        assert!(
            !motivo.contains("configuración inválida"),
            "el detalle, no la cabecera"
        );
    }

    #[test]
    fn varios_errores_se_cuentan_todos() {
        let json = serde_json::json!({ "errors": ["uno", "dos"] });
        assert_eq!(motivo_del_cuerpo(&json, b""), "uno; dos");
    }

    #[test]
    fn sin_errores_ni_cabecera_se_usa_el_cuerpo_crudo() {
        let json = serde_json::json!({});
        assert_eq!(motivo_del_cuerpo(&json, b"  algo raro  "), "algo raro");
    }

    #[test]
    fn un_cuerpo_vacio_no_deja_el_motivo_en_blanco() {
        // Nunca se anuncia un fallo sin decir nada: un aviso vacío es peor que no avisar.
        let json = serde_json::Value::Null;
        assert!(!motivo_del_cuerpo(&json, b"").is_empty());
    }

    #[test]
    fn una_respuesta_sin_campos_no_inventa_cuentas() {
        let json = serde_json::json!({ "revision": 7 });
        assert_eq!(numero(&json, "proveedores"), 0);
        assert_eq!(numero(&json, "cadenas"), 0);
    }
}
