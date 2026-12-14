//! Comprobar que un proveedor contesta, antes de guardarlo.
//!
//! # Por qué una petición mínima y no una transcripción
//!
//! Lo que se quiere saber al configurar es si **la dirección y la clave sirven**, y eso lo dice
//! el listado de modelos: es la petición más barata que existe, no gasta cuota de audio y
//! responde lo mismo que respondería una transcripción con la credencial mal puesta.
//!
//! # La clave no sale de aquí
//!
//! Se recibe como `Clave`, que no se puede imprimir, y **no aparece en ningún mensaje de
//! error**: si el proveedor la rechaza, se cuenta que la rechazó, no cuál era.
use std::time::Duration;

use crate::llavero::Clave;

/// Cuánto se espera antes de dar por perdida la conexión.
///
/// Corto a propósito: es una comprobación que el usuario está mirando, y un proveedor que tarda
/// medio minuto en listar modelos no es un proveedor con el que se quiera seguir.
const ESPERA: Duration = Duration::from_secs(15);

/// La dirección del listado de modelos a partir de la del proveedor.
///
/// Se normaliza la barra final porque las dos formas se escriben: con y sin ella. Y se añade
/// `/models` a lo que el usuario haya puesto, que es la base —`https://api.groq.com/openai/v1`—
/// y no el recurso.
#[must_use]
pub fn url_de_modelos(base_url: &str) -> String {
    format!("{}/models", base_url.trim().trim_end_matches('/'))
}

/// Cuántos modelos lista un proveedor, o por qué no se pudo saber.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras. Nunca incluye la clave.
pub fn conexion(base_url: &str, clave: Option<&Clave>) -> Result<usize, String> {
    let destino = url_de_modelos(base_url);
    if base_url.trim().is_empty() {
        return Err("no hay dirección configurada".to_string());
    }

    let cliente = reqwest::blocking::Client::builder()
        .timeout(ESPERA)
        .build()
        .map_err(|error| format!("no se pudo preparar la conexión: {error}"))?;

    // Google no acepta la cabecera del portador en su ruta nativa: pide la suya, y con la otra
    // contesta 401 «credenciales de autenticacion no validas». Medido el 14 de diciembre de 2026.
    // Es la misma distincion que hace el adaptador, y por eso se mira **la direccion**: al
    // proveedor de Google solo se le puede hablar como compatible con OpenAI, asi que quien lo
    // configure bien tendra ese dialecto puesto.
    let es_google = base_url
        .to_ascii_lowercase()
        .contains("generativelanguage.googleapis.com");

    let mut peticion = cliente.get(&destino);
    if let Some(clave) = clave.filter(|clave| !clave.esta_vacia()) {
        peticion = if es_google {
            peticion.header("x-goog-api-key", clave.exponer())
        } else {
            peticion.bearer_auth(clave.exponer())
        };
    }

    let respuesta = peticion
        .send()
        .map_err(|error| format!("no se pudo conectar con {destino}: {error}"))?;

    let estado = respuesta.status();
    let cuerpo = respuesta.text().unwrap_or_default();
    if !estado.is_success() {
        // El motivo del proveedor se recorta: puede ser largo y no aporta más allá del principio.
        let recorte: String = cuerpo.chars().take(200).collect();
        return Err(format!("el proveedor contestó {estado}: {recorte}"));
    }

    // Se cuentan los modelos en vez de decir «correcta» a secas: un listado vacío es una
    // respuesta correcta y un proveedor inservible, y eso hay que poder verlo.
    //
    // Y se cuentan **por el nombre con el que cada dialecto los llama**: la respuesta de Google
    // no trae la clave «id» por ninguna parte —sus modelos se llaman «name» y llevan el prefijo
    // del recurso— asi que contarlos como los de OpenAI daria cero y pareceria que el proveedor
    // no tiene ninguno.
    if es_google {
        return Ok(cuerpo.matches("\"name\"").count());
    }
    Ok(cuerpo.matches("\"id\"").count())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_direccion_de_modelos_se_compone_igual_con_barra_y_sin_ella() {
        // Las dos formas se escriben a mano; que den direcciones distintas sería un fallo que
        // solo aparece en el equipo de quien la escribió al revés.
        assert_eq!(
            url_de_modelos("https://api.groq.com/openai/v1"),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(
            url_de_modelos("https://api.groq.com/openai/v1/"),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(url_de_modelos("  https://x/v1  "), "https://x/v1/models");
    }

    #[test]
    fn sin_direccion_no_se_intenta_nada() {
        // Fallar antes de salir a la red: sin dirección no hay nada que comprobar, y una
        // petición a una dirección vacía solo produce un error confuso.
        let error = conexion("   ", None).expect_err("no hay dirección");
        assert!(error.contains("no hay dirección"), "{error}");
    }

    #[test]
    #[ignore = "sale a internet; se ejecuta a mano con la clave puesta"]
    fn probar_contra_un_proveedor_real() {
        // Medir la función suelta antes de culpar al cableado: si esto funciona, el fallo está
        // en quien la llama; si no, está aquí.
        let clave = std::env::var("GROQ_API_KEY")
            .ok()
            .map(crate::llavero::Clave::nueva);
        let resultado = conexion("https://api.groq.com/openai/v1", clave.as_ref());
        println!("resultado: {resultado:?}");
        assert!(resultado.is_ok(), "la petición falló: {resultado:?}");
    }
}
