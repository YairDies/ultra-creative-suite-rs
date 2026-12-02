//! Los modelos GGML de Whisper: qué hay, cuáles están y cómo se bajan.
//!
//! # Por qué se descargan aquí y no con el motor
//!
//! El motor de transcripción es externo —está explicado en `docs/motor-whisper.md`—, pero los
//! **modelos no dependen del motor**: son ficheros `GGML` del repositorio `ggerganov/whisper.cpp`
//! en Hugging Face, y cualquier motor que hable ese formato los usa. Descargarlos aquí tiene una
//! ventaja concreta: el día que se cambie de motor, los modelos ya descargados siguen sirviendo.
//!
//! # El catálogo
//!
//! Solo van los **multilingües**. Los que terminan en `.en` son solo para inglés y ocupan lo
//! mismo; ofrecerlos en un editor de subtítulos que trabaja en 74 idiomas sería una trampa.
//!
//! Los tamaños son los que declara el repositorio, medidos y no estimados: se preguntaron a su
//! API y son los bytes reales de cada fichero.
use std::io::{Read, Write};
use std::path::PathBuf;

use crate::ffmpeg::{Error, Progreso};

/// De dónde se descargan los modelos.
const BASE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// Un modelo del catálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modelo {
    /// El identificador, que es el nombre del fichero sin extensión ni prefijo.
    pub id: &'static str,
    /// Cómo se llama en pantalla.
    pub nombre: &'static str,
    /// Cuánto ocupa, en bytes.
    pub bytes: u64,
    /// Para qué sirve, en una línea.
    pub nota: &'static str,
}

impl Modelo {
    /// El nombre del fichero que hay que descargar.
    #[must_use]
    pub fn fichero(&self) -> String {
        format!("ggml-{}.bin", self.id)
    }

    /// Su tamaño en megabytes, redondeado, para enseñarlo.
    #[must_use]
    pub fn megabytes(&self) -> u64 {
        self.bytes.div_ceil(1024 * 1024)
    }
}

/// Los modelos que se ofrecen, **de menor a mayor tamaño**.
///
/// El orden importa por dos motivos: quien no sepa cuál elegir cogerá el primero, y el primero
/// es el que funciona en cualquier equipo; y ver la lista crecer deja claro lo que cuesta subir
/// de calidad. Por eso va por tamaño y no agrupado por familia: el cuantizado de un modelo es
/// más pequeño que el modelo, y agruparlos rompería esa lectura.
#[must_use]
pub fn catalogo() -> &'static [Modelo] {
    // En una constante estática y no en un array temporal: devolver una referencia a un
    // temporal no compila, y además así la lista se construye una vez y no en cada consulta.
    static CATALOGO: [Modelo; 11] = [
        m(
            "base-q5_1",
            "Base (cuantizado q5_1)",
            59_721_011,
            "Como el Base pero ocupando menos de la mitad.",
        ),
        m(
            "tiny",
            "Tiny",
            77_691_713,
            "El más rápido y el menos preciso: sirve para probar que todo funciona.",
        ),
        m(
            "base",
            "Base",
            147_951_465,
            "Rápido y ligero; suficiente para audio limpio.",
        ),
        m(
            "small-q5_1",
            "Small (cuantizado q5_1)",
            190_085_487,
            "Como el Small pero ocupando menos de la mitad.",
        ),
        m(
            "small",
            "Small",
            487_601_967,
            "El equilibrio habitual entre calidad y velocidad.",
        ),
        m(
            "medium-q5_0",
            "Medium (cuantizado q5_0)",
            539_084_641,
            "La calidad del Medium con un tercio del tamaño.",
        ),
        m(
            "large-v3-turbo-q5_0",
            "Large v3 Turbo (cuantizado q5_0)",
            574_041_761,
            "El que mejor relación calidad-tamaño tiene hoy.",
        ),
        m(
            "large-v3-q5_0",
            "Large v3 (cuantizado q5_0)",
            1_081_140_401,
            "El Large ocupando un tercio, con muy poca pérdida.",
        ),
        m(
            "medium",
            "Medium",
            1_533_774_781,
            "Buena calidad en varios idiomas; pide un equipo con holgura.",
        ),
        m(
            "large-v3-turbo",
            "Large v3 Turbo",
            1_624_555_275,
            "Casi la calidad del Large con la velocidad de un Medium.",
        ),
        m(
            "large-v3",
            "Large v3",
            3_094_623_691,
            "La mayor calidad; el más lento y el que más disco pide.",
        ),
    ];
    &CATALOGO
}

/// Ayuda para escribir el catálogo sin repetir la estructura once veces.
const fn m(id: &'static str, nombre: &'static str, bytes: u64, nota: &'static str) -> Modelo {
    Modelo {
        id,
        nombre,
        bytes,
        nota,
    }
}
/// La dirección desde la que se descarga un modelo.
#[must_use]
pub fn url(id: &str) -> String {
    format!("{BASE}/ggml-{id}.bin")
}

/// El fichero de un modelo dentro de la carpeta de modelos.
///
/// # Errors
///
/// Devuelve el motivo si el sistema no dice dónde están los datos del usuario.
pub fn ruta_en_cache(id: &str) -> Result<PathBuf, Error> {
    let carpeta = crate::ubicacion::carpeta_de_modelos().map_err(Error::Ubicacion)?;
    Ok(carpeta.join(format!("ggml-{id}.bin")))
}

/// Si un modelo ya está descargado.
///
/// Se comprueba que el fichero esté **y tenga el tamaño que debe**: una descarga cortada deja
/// un fichero que existe, y darlo por bueno haría fallar la transcripción mucho después y en
/// otro sitio.
#[must_use]
pub fn esta_en_cache(id: &str) -> bool {
    let Some(modelo) = catalogo().iter().find(|m| m.id == id) else {
        return false;
    };
    let Ok(ruta) = ruta_en_cache(id) else {
        return false;
    };
    std::fs::metadata(ruta).is_ok_and(|datos| datos.len() == modelo.bytes)
}

/// Por qué no se pudo borrar un modelo.
///
/// Se distingue «ya no estaba» de «no se pudo» porque la interfaz **tiene que decir cosas
/// distintas**: si el fichero ya no estaba, el resultado deseado se cumplió y basta con
/// refrescar; si falló el disco, hay que decirlo y dejar que el usuario lo intente otra vez.
/// Un `Ok` silencioso cuando no había nada que borrar ocultaría que la caché y la lista se
/// habían desincronizado.
#[derive(Debug, thiserror::Error)]
pub enum ErrorAlBorrar {
    /// El fichero no estaba: o nunca se descargó, o alguien lo quitó por fuera.
    #[error("el modelo no estaba descargado")]
    NoExiste,
    /// El fichero está, pero no se pudo borrar: permisos, disco, o está en uso.
    #[error("no se pudo borrar el modelo: {0}")]
    FalloIo(#[from] std::io::Error),
}

/// Borra un modelo de la caché.
///
/// Solo toca **el fichero de ese modelo**: la caché se comparte entre todos, y un borrado que se
/// llevara por delante un directorio entero se llevaría también los demás.
///
/// # Errors
///
/// Devuelve [`ErrorAlBorrar::NoExiste`] si el fichero no está, y [`ErrorAlBorrar::FalloIo`] si
/// está pero no se pudo borrar.
pub fn borrar(id: &str) -> Result<(), ErrorAlBorrar> {
    let ruta = ruta_en_cache(id)
        .map_err(|fallo| ErrorAlBorrar::FalloIo(std::io::Error::other(fallo.to_string())))?;
    borrar_ruta(&ruta)
}

/// El borrado en si, sobre una ruta.
///
/// Esta separado de la funcion publica para poder **probarlo de verdad**: la ruta la resuelve
/// ruta_en_cache, que depende de la configuracion del equipo, y una prueba que escribiera en la
/// cache real seria peor que no tenerla. Aqui se le pasa una ruta temporal y se comprueba el
/// contrato entero: borra, no se lleva los demas, y distingue no-estaba de no-se-pudo.
fn borrar_ruta(ruta: &std::path::Path) -> Result<(), ErrorAlBorrar> {
    match std::fs::remove_file(ruta) {
        Ok(()) => Ok(()),
        Err(fallo) if fallo.kind() == std::io::ErrorKind::NotFound => Err(ErrorAlBorrar::NoExiste),
        Err(fallo) => Err(ErrorAlBorrar::FalloIo(fallo)),
    }
}

/// Descarga un modelo, avisando del avance.
///
/// El fichero se escribe en `.parcial` y **solo se renombra al terminar**: si se corta la
/// conexión, no queda un modelo a medio escribir con el nombre definitivo, que sería peor que no
/// tenerlo. El renombrado es atómico dentro del mismo sistema de ficheros.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si falla la red, el disco, o si el modelo no está en el
/// catálogo.
pub fn descargar(id: &str, avisar: &mut dyn FnMut(Progreso)) -> Result<PathBuf, Error> {
    if !catalogo().iter().any(|m| m.id == id) {
        return Err(Error::Ubicacion(format!("no conozco el modelo {id}")));
    }
    let destino = ruta_en_cache(id)?;
    if esta_en_cache(id) {
        avisar(Progreso::Instalado(destino.clone()));
        return Ok(destino);
    }
    if let Some(carpeta) = destino.parent() {
        std::fs::create_dir_all(carpeta)?;
    }

    let parcial = destino.with_extension("bin.parcial");
    descargar_a(&url(id), &parcial, avisar)?;
    std::fs::rename(&parcial, &destino)?;
    avisar(Progreso::Instalado(destino.clone()));
    Ok(destino)
}

/// Baja una dirección a un fichero contando el avance.
fn descargar_a(
    url: &str,
    destino: &std::path::Path,
    avisar: &mut dyn FnMut(Progreso),
) -> Result<(), Error> {
    let cliente = reqwest::blocking::Client::builder()
        .user_agent(concat!("ultra-suite/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let mut respuesta = cliente.get(url).send()?.error_for_status()?;
    let total = respuesta.content_length();
    avisar(Progreso::Descargando { total });

    let mut fichero = std::fs::File::create(destino)?;
    let mut buffer = vec![0u8; 64 * 1024];
    let mut hechos: u64 = 0;
    loop {
        let leidos = respuesta.read(&mut buffer)?;
        if leidos == 0 {
            break;
        }
        fichero.write_all(&buffer[..leidos])?;
        hechos += leidos as u64;
        avisar(Progreso::Avance { hechos, total });
    }
    fichero.flush()?;
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_catalogo_no_ofrece_modelos_solo_para_ingles() {
        // Un editor de subtítulos que trabaja en 74 idiomas no debe ofrecer modelos que solo
        // entienden inglés: ocuparían lo mismo y no servirían para casi nada.
        for modelo in catalogo() {
            assert!(!modelo.id.ends_with(".en"), "{}", modelo.id);
        }
    }

    #[test]
    fn el_catalogo_esta_ordenado_de_menor_a_mayor() {
        let tamanos: Vec<u64> = catalogo().iter().map(|m| m.bytes).collect();
        let mut ordenados = tamanos.clone();
        ordenados.sort_unstable();
        assert_eq!(tamanos, ordenados, "el orden ayuda a elegir al que no sabe");
    }

    #[test]
    fn cada_modelo_tiene_un_nombre_y_una_nota() {
        for modelo in catalogo() {
            assert!(!modelo.nombre.is_empty(), "{}", modelo.id);
            assert!(!modelo.nota.is_empty(), "{}", modelo.id);
            assert!(modelo.bytes > 0, "{}", modelo.id);
            assert_eq!(modelo.fichero(), format!("ggml-{}.bin", modelo.id));
        }
    }

    #[test]
    fn el_tamano_en_megabytes_no_miente() {
        // El que se enseña en pantalla es el que se compara con el fichero descargado, así que
        // tiene que salir de los mismos bytes.
        for modelo in catalogo() {
            let declarado = modelo.megabytes();
            let real = modelo.bytes.div_ceil(1024 * 1024);
            assert_eq!(declarado, real, "{}", modelo.id);
        }
    }

    #[test]
    fn un_modelo_que_no_esta_en_el_catalogo_no_cuenta_como_descargado() {
        assert!(!esta_en_cache("inventado"));
    }

    #[test]
    fn descargar_algo_que_no_esta_en_el_catalogo_falla_sin_tocar_la_red() {
        let mut avisos = 0;
        let resultado = descargar("inventado", &mut |_| avisos += 1);
        assert!(resultado.is_err());
        assert_eq!(avisos, 0, "no se avisa de nada si no hay nada que hacer");
    }

    #[test]
    fn borrar_un_modelo_que_no_esta_da_no_existe_y_no_un_ok() {
        // Esta prueba **no escribe en la caché**: el contrato que se comprueba es el de los
        // errores, y para eso basta con un modelo que no esté descargado. Una prueba que
        // escribiera y borrara ficheros de verdad en la caché de quien la ejecuta sería peor
        // que no tenerla, y redirigir la caché con la variable de entorno no vale: es global
        // del proceso y se la cambia a las demás pruebas que corran a la vez.
        let candidato = catalogo().iter().find(|modelo| !esta_en_cache(modelo.id));
        let Some(modelo) = candidato else {
            // En un equipo con los once modelos descargados no hay nada que comprobar.
            return;
        };

        match borrar(modelo.id) {
            Err(ErrorAlBorrar::NoExiste) => {}
            otro => panic!("se esperaba NoExiste y salió {otro:?}"),
        }
    }

    #[test]
    fn borrar_quita_solo_el_fichero_que_se_le_dice() {
        // Se prueba sobre rutas temporales propias, no sobre la cache del equipo: el borrado es
        // el mismo codigo, y asi la prueba no le toca nada a quien la ejecuta.
        let carpeta = std::env::temp_dir().join(format!("ultra-borrar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&carpeta);
        std::fs::create_dir_all(&carpeta).expect("se puede crear la carpeta temporal");
        let uno = carpeta.join("ggml-uno.bin");
        let otro = carpeta.join("ggml-otro.bin");
        std::fs::write(&uno, [0u8; 16]).expect("se escribe el primero");
        std::fs::write(&otro, [0u8; 16]).expect("se escribe el segundo");

        borrar_ruta(&uno).expect("borrar el que esta tiene que funcionar");
        assert!(!uno.exists(), "el borrado no puede dejar el fichero");
        assert!(otro.exists(), "borrar uno no puede llevarse los demas");

        // Y sobre el que ya no esta: error distinguible, no un Ok silencioso.
        match borrar_ruta(&uno) {
            Err(ErrorAlBorrar::NoExiste) => {}
            otro => panic!("se esperaba NoExiste y salio {otro:?}"),
        }

        // Un directorio donde se espera un fichero da FalloIo y no NoExiste: es la diferencia
        // entre no-estaba y no-se-pudo, que es lo que la interfaz necesita distinguir.
        match borrar_ruta(&carpeta) {
            Err(ErrorAlBorrar::FalloIo(_)) => {}
            otro => panic!("se esperaba FalloIo y salio {otro:?}"),
        }

        let _ = std::fs::remove_dir_all(&carpeta);
    }

    #[test]
    fn borrar_un_modelo_inventado_tampoco_da_ok() {
        // No está en el catálogo, así que no hay fichero: el mismo contrato, por el otro lado.
        match borrar("inventado") {
            Err(ErrorAlBorrar::NoExiste) => {}
            otro => panic!("se esperaba NoExiste y salió {otro:?}"),
        }
    }
}
