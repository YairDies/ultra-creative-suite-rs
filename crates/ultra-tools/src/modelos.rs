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
use std::path::{Path, PathBuf};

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
    ///
    /// La regla vive en el contrato —`ultra_ai_config::fichero_del_modelo`— y no aquí: la
    /// aplicación descarga el fichero y el servicio lo ejecuta, así que tiene que ser **una sola**
    /// para los dos.
    #[must_use]
    pub fn fichero(&self) -> String {
        ultra_ai_config::fichero_del_modelo(self.id)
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
            59_707_625,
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
            539_212_467,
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
            1_533_763_059,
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
            3_095_033_483,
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

/// El fichero de un modelo dentro de la carpeta que se le diga.
///
/// Quién elige esa carpeta es `crate::ubicacion::carpeta_de_modelos`, que la pone junto al
/// motor cuando sabe cuál es. Aquí solo se compone la ruta.
pub fn ruta_en_cache(carpeta: &Path, id: &str) -> PathBuf {
    carpeta.join(ultra_ai_config::fichero_del_modelo(id))
}

/// Si un modelo ya está descargado en esa carpeta.
///
/// Se comprueba que el fichero esté **y que no le falte tamaño**: una descarga cortada deja un
/// fichero que existe, y darlo por bueno haría fallar la transcripción mucho después y en otro
/// sitio.
#[must_use]
pub fn esta_en_cache(carpeta: &Path, id: &str) -> bool {
    let Some(modelo) = catalogo().iter().find(|m| m.id == id) else {
        return false;
    };
    std::fs::metadata(ruta_en_cache(carpeta, id))
        .is_ok_and(|datos| el_tamano_sirve(datos.len(), modelo.bytes))
}

/// Los modelos del catálogo que están **descargados** en esa carpeta.
///
/// Es la respuesta a «¿qué puede hacer este motor ahora mismo?» sin preguntarle a nadie: los
/// ficheros que hay en su carpeta son exactamente los pesos que va a encontrar cuando se le pida
/// transcribir. Lo usan la comprobación de un proveedor local y la siembra de sus capacidades.
#[must_use]
pub fn descargados(carpeta: &Path) -> Vec<&'static str> {
    catalogo()
        .iter()
        .map(|modelo| modelo.id)
        .filter(|id| esta_en_cache(carpeta, id))
        .collect()
}

/// Se lleva a la carpeta del motor los modelos que ya estuvieran en otra.
///
/// Es el caso del que descarga los pesos **antes** de tener motor: van a la carpeta de datos de la
/// aplicación y, en cuanto se elige un motor, sus pesos se buscan junto a él. Sin esto, el modelo
/// que se acaba de bajar aparece como «pendiente de descarga» —y se vuelve a bajar— solo porque
/// cambió la carpeta: es el fallo que ya costó tres gigabytes una vez (ver ubicacion.rs).
///
/// No se pisa nada: lo que ya esté en el destino se queda. Devuelve los identificadores que se
/// movieron, y un modelo que no se pueda mover se queda donde estaba —no se pierde— en vez de
/// impedir que se muevan los demás.
///
/// # Errors
///
/// Devuelve el error del disco si no se puede crear la carpeta de destino.
pub fn adoptar(origen: &Path, destino: &Path) -> Result<Vec<&'static str>, std::io::Error> {
    if origen == destino {
        return Ok(Vec::new());
    }
    let mut movidos = Vec::new();
    for id in descargados(origen) {
        let desde = ruta_en_cache(origen, id);
        let hacia = ruta_en_cache(destino, id);
        if hacia.exists() {
            continue;
        }
        if let Some(carpeta) = hacia.parent() {
            std::fs::create_dir_all(carpeta)?;
        }
        // Renombrar es lo barato y lo único que no deja una copia ocupando lo mismo dos veces.
        // Entre discos distintos no vale, y entonces se copia y se borra el original.
        let movido = std::fs::rename(&desde, &hacia).is_ok()
            || (std::fs::copy(&desde, &hacia).is_ok() && std::fs::remove_file(&desde).is_ok());
        if movido {
            movidos.push(id);
        }
    }
    Ok(movidos)
}

/// Si un fichero del tamaño que hay en el disco sirve como el modelo declarado.
///
/// Se acepta **igual o mayor**, no solo igual, y eso no es laxitud: el número del catálogo es el
/// tamaño que tenía el fichero el día que se apuntó, y los de arriba se vuelven a generar de vez
/// en cuando. Medido el 13 de diciembre de 2026 contra el servidor: **cuatro de los nueve**
/// habían cambiado (el Large v3, 409 792 bytes más), así que exigir la igualdad exacta convertía
/// un modelo perfectamente descargado en «pendiente» y el usuario volvía a bajarse tres
/// gigabytes que ya tenía. Lo que sí hay que rechazar es un fichero **más pequeño**, que es la
/// forma que tiene una descarga cortada.
fn el_tamano_sirve(en_el_disco: u64, declarado: u64) -> bool {
    en_el_disco >= declarado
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
pub fn borrar(carpeta: &Path, id: &str) -> Result<(), ErrorAlBorrar> {
    borrar_ruta(&ruta_en_cache(carpeta, id))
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
pub fn descargar(
    carpeta: &Path,
    id: &str,
    avisar: &mut dyn FnMut(Progreso),
) -> Result<PathBuf, Error> {
    if !catalogo().iter().any(|m| m.id == id) {
        return Err(Error::Ubicacion(format!("no conozco el modelo {id}")));
    }
    let destino = ruta_en_cache(carpeta, id);
    if esta_en_cache(carpeta, id) {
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

    /// Una carpeta vacía y propia de la prueba.
    ///
    /// Se usa una carpeta temporal y **nunca la caché real**: una prueba que escribiera o
    /// borrara modelos de quien la ejecuta sería peor que no tenerla. Y es por carpeta y no por
    /// variable de entorno porque la variable es del proceso entero y se la cambiaría a las
    /// demás pruebas que corren a la vez.
    fn carpeta_de_prueba(nombre: &str) -> PathBuf {
        let carpeta =
            std::env::temp_dir().join(format!("ultra-modelos-{}-{nombre}", std::process::id()));
        let _ = std::fs::remove_dir_all(&carpeta);
        std::fs::create_dir_all(&carpeta).expect("se puede crear la carpeta temporal");
        carpeta
    }

    #[test]
    fn un_modelo_que_no_esta_en_el_catalogo_no_cuenta_como_descargado() {
        assert!(!esta_en_cache(&carpeta_de_prueba("inventado"), "inventado"));
    }

    #[test]
    fn un_fichero_mas_grande_sigue_valiendo_y_uno_mas_pequeno_no() {
        // Los ficheros de arriba se regeneran y el tamaño apuntado se queda viejo. Medido el
        // 13 de diciembre de 2026: el Large v3 que el usuario tenía descargado entero medía
        // 409 792 bytes más que lo apuntado en el catálogo, así que la igualdad exacta lo daba
        // por pendiente y le hacía bajar otros tres gigabytes. Lo que no puede valer nunca es
        // un fichero más pequeño: así es como se ve una descarga cortada.
        assert!(el_tamano_sirve(1000, 1000), "igual vale");
        assert!(el_tamano_sirve(1001, 1000), "más grande vale");
        assert!(!el_tamano_sirve(999, 1000), "más pequeño está a medias");
        assert!(!el_tamano_sirve(0, 1000), "vacío no vale");
    }

    /// Comprueba que el servidor sigue sirviendo **al menos** lo que dice el catálogo.
    ///
    /// Va `#[ignore]` porque sale a internet: nueve peticiones `HEAD`, sin clave y sin gastar
    /// cuota, pero de red al fin y al cabo.
    ///
    /// Vigila un fallo concreto y **ya visto**: la caché rechaza un fichero más pequeño que lo
    /// apuntado, así que si arriba encogen uno por debajo de ese número, una descarga recién
    /// hecha se quedaría «pendiente» para siempre y el usuario volvería a bajársela. Es
    /// exactamente lo que pasó con el Large v3. Que **crezca** no rompe nada —`el_tamano_sirve`
    /// lo acepta—, pero se imprime, para poder refrescar el número del catálogo de una vez.
    #[test]
    #[ignore = "sale a internet; se ejecuta a mano"]
    fn el_servidor_sigue_sirviendo_lo_que_dice_el_catalogo() {
        let cliente = reqwest::blocking::Client::builder()
            .user_agent(concat!("ultra-suite/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("se puede crear el cliente");
        let mut desfasados = 0;
        for modelo in catalogo() {
            let respuesta = cliente
                .head(url(modelo.id))
                .send()
                .expect("el servidor contesta al HEAD");
            assert!(
                respuesta.status().is_success(),
                "{}: contestó {}",
                modelo.id,
                respuesta.status()
            );
            let largo = respuesta
                .content_length()
                .expect("el servidor tiene que decir cuánto mide");
            assert!(
                largo >= modelo.bytes,
                "{}: el servidor sirve {largo} bytes y el catálogo dice {}: actualiza el catálogo",
                modelo.id,
                modelo.bytes
            );
            if largo != modelo.bytes {
                desfasados += 1;
                println!(
                    "{}: el servidor sirve {largo} y el catálogo dice {}",
                    modelo.id, modelo.bytes
                );
            }
        }
        println!("modelos con el tamaño desfasado: {desfasados}");
    }

    #[test]
    fn descargar_algo_que_no_esta_en_el_catalogo_falla_sin_tocar_la_red() {
        let mut avisos = 0;
        let resultado = descargar(&carpeta_de_prueba("no-catalogo"), "inventado", &mut |_| {
            avisos += 1;
        });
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
        let carpeta = carpeta_de_prueba("no-esta");
        let Some(modelo) = catalogo().first() else {
            return;
        };

        match borrar(&carpeta, modelo.id) {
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
        match borrar(&carpeta_de_prueba("inventado-borrar"), "inventado") {
            Err(ErrorAlBorrar::NoExiste) => {}
            otro => panic!("se esperaba NoExiste y salió {otro:?}"),
        }
    }
}
