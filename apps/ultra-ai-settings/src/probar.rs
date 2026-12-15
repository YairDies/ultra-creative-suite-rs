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
use std::path::{Path, PathBuf};
use std::time::Duration;

use ultra_ai_config::ProviderLocation;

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

/// Lo que se pudo comprobar de un proveedor: **datos, no texto**.
///
/// Las dos ventanas —Windows y Linux— dicen lo mismo de la misma comprobación, así que el
/// resultado viaja como dato y el texto se compone donde están las traducciones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Comprobado {
    /// Una API contestó, y lista estos modelos.
    Remoto {
        /// Cuántos modelos lista.
        modelos: usize,
    },
    /// Un motor local: el ejecutable está **aquí** y tiene estos modelos descargados.
    Local {
        /// La ruta del ejecutable que se comprobó.
        programa: PathBuf,
        /// Cuántos modelos hay descargados en su carpeta.
        modelos: usize,
    },
}

/// Comprueba un proveedor: por la red si es remoto, por el disco si es local.
///
/// La dirección escrita a mano manda sobre lo que diga la configuración, porque es lo que el
/// usuario tiene delante. Un motor local **no tiene dirección**: pedirle una es lo que hacía que
/// «probar conexión» contestara «no hay dirección configurada» con un Whisper perfectamente
/// instalado.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras: el que dio el proveedor, o lo que falte en el disco.
pub fn comprobacion(
    ubicacion: Option<&ProviderLocation>,
    base_escrita: &str,
    clave: Option<&Clave>,
) -> Result<Comprobado, String> {
    match ubicacion {
        Some(ProviderLocation::Local { program, .. }) => motor_local(program.as_deref()),
        // Una GPU remota sí tiene dirección, aunque el formulario no la enseñe: su campo es el
        // del extremo del servicio. Se usa cuando el de la dirección está vacío.
        Some(ProviderLocation::RemoteGpu { endpoint, .. }) if base_escrita.trim().is_empty() => {
            conexion(endpoint, clave).map(|modelos| Comprobado::Remoto { modelos })
        }
        _ => conexion(base_escrita, clave).map(|modelos| Comprobado::Remoto { modelos }),
    }
}

/// Comprueba un motor local: que el ejecutable esté y que tenga modelos descargados.
///
/// Son las dos cosas que hacen falta para transcribir, y ninguna se pregunta por la red. Las dos
/// se dicen **con su ruta**, que es el dato con el que se arregla el problema: «falta un modelo» a
/// secas manda a buscar a ciegas.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras: no hay ejecutable configurado, la ruta no lleva a ningún
/// fichero, no se puede saber dónde están los pesos, o no hay ninguno descargado.
pub fn motor_local(programa: Option<&Path>) -> Result<Comprobado, String> {
    let Some(programa) = programa.filter(|ruta| !ruta.as_os_str().is_empty()) else {
        return Err(
            "este proveedor es un motor local y no tiene ejecutable configurado: elige su ruta \
             en «Componentes locales»"
                .to_string(),
        );
    };
    if !es_ejecutable(programa) {
        return Err(format!(
            "no hay ningún motor que ejecutar en {}: revisa la ruta en «Componentes locales»",
            programa.display()
        ));
    }
    let Some(carpeta) = ultra_ai_config::carpeta_de_modelos_del_motor(programa) else {
        return Err(format!(
            "la ruta del motor —{}— no tiene carpeta de la que colgar los modelos",
            programa.display()
        ));
    };
    let modelos = ultra_tools::modelos::descargados(&carpeta).len();
    if modelos == 0 {
        return Err(format!(
            "el motor de {} está, pero no hay ningún modelo descargado en {}: descarga uno en \
             «Modelos de Whisper»",
            programa.display(),
            carpeta.display()
        ));
    }
    Ok(Comprobado::Local {
        programa: programa.to_path_buf(),
        modelos,
    })
}

/// Si un fichero está y se puede ejecutar.
///
/// En Linux un fichero descargado puede llegar sin permiso de ejecución, y entonces el motor está
/// y no arranca: comprobarlo aquí evita decir «todo bien» y fallar al transcribir.
fn es_ejecutable(ruta: &Path) -> bool {
    let Ok(datos) = std::fs::metadata(ruta) else {
        return false;
    };
    #[cfg(unix)]
    let permiso = {
        use std::os::unix::fs::PermissionsExt;
        datos.permissions().mode() & 0o111 != 0
    };
    #[cfg(not(unix))]
    let permiso = true;
    datos.is_file() && permiso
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

    /// Una carpeta propia de la prueba, dentro de `target`.
    ///
    /// Dentro de `target` y no en la carpeta temporal del sistema: en un proceso de integridad
    /// baja escribir en `%TEMP%` se rechaza con «acceso denegado», y dentro de `target` siempre
    /// se puede. Se borra al empezar, para que dos pasadas no se pisen.
    fn carpeta_de_prueba(nombre: &str) -> std::path::PathBuf {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/pruebas-probar-motor")
            .join(nombre);
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("se puede crear");
        base
    }

    /// Escribe un motor de mentira y, en Linux, le da permiso de ejecución.
    ///
    /// En Linux `motor_local` exige el bit de ejecución, y hace bien: un binario descargado puede
    /// llegar sin él, y entonces el motor está pero no arranca. Las pruebas tienen que crear un
    /// motor que se parezca al de verdad, y un fichero recién escrito **no** lo es: nace sin ese
    /// permiso. Sin esto, las pruebas pasaban en Windows y fallaban en Ubuntu, que es justo lo que
    /// la verificación de la máquina virtual existe para cazar.
    fn escribir_motor(ruta: &std::path::Path) {
        std::fs::write(ruta, b"no soy un motor de verdad").expect("se puede escribir");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permisos = std::fs::metadata(ruta)
                .expect("se puede leer")
                .permissions();
            permisos.set_mode(permisos.mode() | 0o755);
            std::fs::set_permissions(ruta, permisos).expect("se puede dar permiso");
        }
    }

    /// Un motor de mentira con un modelo de mentira, del tamaño que el catálogo declara.
    ///
    /// El fichero se crea **disperso** con `set_len`: ocupar 57 MB de ceros de verdad en cada
    /// pasada de pruebas sería un desperdicio, y lo que se comprueba es el tamaño, que es lo que
    /// mira `esta_en_cache`.
    fn motor_con_modelo(nombre: &str) -> std::path::PathBuf {
        let base = carpeta_de_prueba(nombre);
        let motor = base.join(if cfg!(windows) {
            "whisper-cli.exe"
        } else {
            "whisper-cli"
        });
        escribir_motor(&motor);
        let modelos = base.join("models");
        std::fs::create_dir_all(&modelos).expect("se puede crear");
        let modelo = modelos.join("ggml-base-q5_1.bin");
        let fichero = std::fs::File::create(&modelo).expect("se puede crear");
        fichero.set_len(59_707_625).expect("se puede dar tamaño");
        motor
    }

    #[test]
    fn un_motor_local_sin_ejecutable_no_se_da_por_bueno() {
        // Es el caso del proveedor que viene en la configuración y no se ha configurado nunca:
        // antes contestaba «no hay dirección configurada», que no dice nada de lo que falta.
        let error = motor_local(None).expect_err("sin ejecutable no hay nada que probar");
        assert!(error.contains("motor local"), "{error}");
        assert!(error.contains("Componentes locales"), "{error}");

        let error = motor_local(Some(Path::new(""))).expect_err("vacío tampoco vale");
        assert!(error.contains("motor local"), "{error}");
    }

    #[test]
    fn un_motor_local_que_no_esta_dice_la_ruta_que_se_miro() {
        let ruta = Path::new("no-existe-este-motor/whisper-cli");
        let error = motor_local(Some(ruta)).expect_err("no está");
        assert!(error.contains("no-existe-este-motor"), "{error}");
    }

    #[test]
    fn un_motor_local_sin_modelos_dice_donde_los_busca() {
        let base = carpeta_de_prueba("sin-modelos");
        let motor = base.join(if cfg!(windows) {
            "whisper-cli.exe"
        } else {
            "whisper-cli"
        });
        escribir_motor(&motor);

        let error = motor_local(Some(&motor)).expect_err("no hay modelos");
        assert!(error.contains("models"), "{error}");
        assert!(error.contains("Modelos de Whisper"), "{error}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn un_motor_con_modelos_dice_cuantos_y_donde() {
        let motor = motor_con_modelo("con-modelo");
        let comprobado = motor_local(Some(&motor)).expect("está todo");
        match &comprobado {
            Comprobado::Local { programa, modelos } => {
                assert_eq!(programa, &motor);
                assert_eq!(*modelos, 1, "el modelo de mentira cuenta como descargado");
            }
            Comprobado::Remoto { .. } => panic!("un motor local no es remoto: {comprobado:?}"),
        }
        let _ = std::fs::remove_dir_all(motor.parent().expect("tiene carpeta"));
    }

    #[test]
    fn un_proveedor_remoto_sigue_yendo_por_la_red_y_no_por_el_disco() {
        // La rama remota no cambia con este arreglo: sin dirección se sigue diciendo, y es lo que
        // se espera de una API.
        let comprobado = comprobacion(None, "   ", None).expect_err("sin dirección no se prueba");
        assert!(comprobado.contains("no hay dirección"), "{comprobado}");

        let ubicacion = ProviderLocation::RemoteApi {
            base_url: "https://ejemplo.invalido/v1".to_string(),
            flavour: ultra_ai_config::ApiFlavour::OpenAiCompatible,
        };
        // No se llega a la red: se comprueba que la dirección que se usa es la del campo cuando
        // la hay, que es lo que el usuario acaba de escribir.
        let sin_campo = comprobacion(Some(&ubicacion), "", None);
        assert!(sin_campo.is_err(), "una dirección vacía no sale a la red");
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
