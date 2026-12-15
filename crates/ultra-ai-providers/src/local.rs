//! Whisper en la propia máquina, como un `Backend` más.
//!
//! # Lo que se porta y lo que no
//!
//! La lógica viene de `ultra_ai::local` y **no se ha reescrito**: se busca el ejecutable donde
//! lo dejó quien distribuyó la aplicación y luego en el `PATH`, se le pide un `.srt` y se lee
//! con el mismo analizador que usa el resto del programa. Así una transcripción local y una
//! remota acaban siendo el mismo tipo de dato, que es lo que permite que la cadena cambie de
//! una a otra sin que nadie más se entere.
//!
//! Lo que sí cambia es **cómo se prueba**: aquí el proceso no se lanza directamente, se le pide
//! a un `Ejecutor`. En producción es el sistema; en las pruebas, un doble que escribe un
//! `.srt` fijo. Un guion de prueba del sistema no valdría: en Windows tendría que ser un
//! `@.bat`@ y en Linux un `#!/bin/sh`, y esas dos cosas no se comportan igual. El doble deja
//! la prueba igual en las dos plataformas y sin depender de que el motor esté instalado.
use std::path::{Path, PathBuf};
use std::process::Command;

use ultra_ai_config::{
    ChainStep, FailureKind, Provider, ProviderId, ProviderLocation, SuiteConfig,
};
use ultra_ai_router::{Backend, BackendError, BackendResult};

/// Los nombres con los que se busca el ejecutable, según la plataforma.
#[must_use]
pub fn nombres_del_ejecutable() -> &'static [&'static str] {
    // Sin «whisper» ni «whisper.exe» a secas: eso es el Whisper de Python, y este proyecto no
    // trabaja con él. No es una preferencia: los argumentos que se le pasan son los de
    // whisper.cpp (-m, -f, --output-srt), y el de Python los rechaza, así que elegirlo por error
    // daría un fallo de argumentos que no dice qué ha pasado.
    if cfg!(windows) {
        &["whisper-cli.exe", "faster-whisper-xxl.exe"]
    } else {
        &["whisper-cli", "faster-whisper-xxl"]
    }
}

/// Dónde se busca el ejecutable: primero junto a la aplicación, después en el `PATH`.
///
/// Junto al programa es donde lo deja quien distribuye la aplicación con ella; el `PATH`,
/// donde lo deja el paquete de la distribución o el propio usuario.
#[must_use]
pub fn candidatos() -> Vec<PathBuf> {
    let mut sitios = Vec::new();
    if let Ok(ejecutable) = std::env::current_exe()
        && let Some(carpeta) = ejecutable.parent()
    {
        for nombre in nombres_del_ejecutable() {
            sitios.push(carpeta.join(nombre));
            sitios.push(carpeta.join("Whisper").join(nombre));
            sitios.push(carpeta.join("Tools").join(nombre));
        }
    }
    sitios.extend(nombres_del_ejecutable().iter().map(PathBuf::from));
    sitios
}

/// Cómo se lanza un proceso.
///
/// Es un trait para que la prueba no dependa de qué haya instalado la máquina ni de qué
/// shell tenga: pide ejecutar, y el doble escribe el fichero que habría escrito el motor.
/// El motor con el que se transcribe: dónde está y con qué pesos.
///
/// Van juntos y no como dos parámetros sueltos porque **los pesos se buscan junto al motor**:
/// un ejecutable y un modelo que no se corresponden no sirven para nada, y separarlos invitaría
/// a pasar uno de cada sitio.
#[derive(Debug, Clone, Copy)]
pub struct Motor<'a> {
    /// El ejecutable.
    pub programa: &'a Path,
    /// El fichero del modelo, en la carpeta `models` de al lado.
    pub modelo: &'a Path,
}

pub trait Ejecutor: Send + Sync {
    /// Ejecuta el motor sobre un audio y deja el JSON donde se le dice.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo ya en palabras si el proceso no arranca o termina con error.
    fn ejecutar(
        &self,
        motor: Motor<'_>,
        audio: &Path,
        idioma: Option<&str>,
        salida: &Path,
    ) -> Result<(), String>;
}

/// El nombre, sin extensión, del fichero que se le pide al motor.
const NOMBRE_SALIDA: &str = "salida";

/// Los nombres con los que se busca FFmpeg, según la plataforma.
#[must_use]
pub fn nombres_de_ffmpeg() -> &'static [&'static str] {
    if cfg!(windows) {
        &["ffmpeg.exe"]
    } else {
        &["ffmpeg"]
    }
}

/// FFmpeg, si hay uno que responda.
///
/// Se comprueba **ejecutándolo**: en un PATH puede haber un nombre que no lleve a nada, y dar
/// por hecho que está cuando no lo está convertiría el fallo en un «no se pudo preparar el
/// audio» sin decir que lo que falta es FFmpeg.
fn hay_ffmpeg() -> Option<PathBuf> {
    let mut sitios = Vec::new();
    if let Ok(ejecutable) = std::env::current_exe()
        && let Some(carpeta) = ejecutable.parent()
    {
        sitios.extend(
            nombres_de_ffmpeg()
                .iter()
                .map(|nombre| carpeta.join(nombre)),
        );
        for nombre in nombres_de_ffmpeg() {
            sitios.push(carpeta.join("bin").join(nombre));
        }
    }
    sitios.extend(nombres_de_ffmpeg().iter().map(PathBuf::from));

    sitios.into_iter().find(|ruta| {
        Command::new(ruta)
            .arg("-version")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|estado| estado.success())
    })
}

/// Deja el audio en el formato que **este** motor sabe leer, y devuelve de dónde leerlo.
///
/// # Por qué esto vive aquí y no en quien manda el audio
///
/// Porque es un detalle de este motor. Whisper en C++ **no decodifica audio**: lee WAV de 16
/// bits y 16 kHz, y con cualquier otra cosa falla con «must be 16 kHz» o no lo entiende
/// directamente. Su propio README recomienda convertir con FFmpeg antes, y para leer más
/// formatos hay que compilarlo con WHISPER_COMMON_FFMPEG, que **no viene por defecto**.
///
/// Lo que llega aquí es mp3, y a propósito: la capa de medios comprime para no reventar el
/// límite de 25 MB de los servicios ni el de 64 MiB del transporte. Convertirlo es cosa de
/// quien conoce su motor, no de quien manda los bytes: si mañana entra otro motor local que lea
/// mp3 nativamente, solo cambia esto.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si no hay con qué convertir y lo que llegó no es un WAV, o
/// si FFmpeg no pudo con el audio.
fn en_el_formato_del_motor(carpeta: &Path, ruta_audio: &Path) -> Result<PathBuf, String> {
    let Some(ffmpeg) = hay_ffmpeg() else {
        // Sin FFmpeg queda una carta: si lo que llegó ya es un WAV, se intenta tal cual. No se
        // promete que sirva —podría no estar a 16 kHz— pero es mejor intentarlo que rendirse
        // sin más; y si no es un WAV no hay ninguna posibilidad, así que se dice por qué.
        if ruta_audio
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("wav"))
        {
            return Ok(ruta_audio.to_path_buf());
        }
        return Err(
            "este motor solo lee WAV y no hay FFmpeg para convertir el audio: instálalo o dale \
             un WAV"
                .to_string(),
        );
    };

    let destino = carpeta.join("audio-para-el-motor.wav");
    let salida = Command::new(&ffmpeg)
        .arg("-hide_banner")
        .args(["-v", "error"])
        .arg("-i")
        .arg(ruta_audio)
        // Exactamente lo que pide el motor: sin vídeo, un canal, 16 kHz y PCM de 16 bits.
        .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
        .arg(&destino)
        .arg("-y")
        .output()
        .map_err(|error| format!("no se pudo ejecutar FFmpeg: {error}"))?;

    if !salida.status.success() {
        return Err(format!(
            "FFmpeg no pudo preparar el audio para el motor: {}",
            String::from_utf8_lossy(&salida.stderr).trim()
        ));
    }

    Ok(destino)
}

/// Los argumentos con los que se invoca al motor.
///
/// # Por qué JSON y no SRT
///
/// El daemon **no monta subtítulos**: transporta y enruta. Devolver un `.srt` sería decidir
/// cómo se agrupan las palabras en líneas, que es una decisión de edición y corresponde a quien
/// edita. Con `-oj` el motor devuelve su JSON —segmentos con sus tiempos— y el daemon lo
/// entrega tal cual, igual que hace con la respuesta de un proveedor remoto.
///
/// # Las marcas por palabra, y por qué se piden así
///
/// `--max-len 1` limita el segmento a **un carácter**, que en la práctica es una palabra, y
/// eso tiene un efecto que no se ve en el nombre: en el código de `whisper.cpp`,
/// `token_timestamps` se activa cuando `max_len > 0`, así que es **la forma de pedir tiempos
/// por palabra** por línea de comandos. Con `--split-on-word` el corte cae en la frontera de
/// la palabra y no en medio de un token.
///
/// El resultado es un `.srt` con **un subtítulo por palabra**, que agrupa
/// `ultra_core::en_lineas`: el motor da el dato fino, y la aplicación decide cómo se lee.
#[must_use]
pub fn argumentos(
    por_palabra: bool,
    idioma: Option<&str>,
    modelo: &Path,
    salida: &Path,
) -> Vec<String> {
    // El nombre del fichero de salida lo elige el adaptador, no el audio: así no depende de
    // cómo se llame el original ni de que su nombre traiga caracteres raros.
    let tallo_salida = NOMBRE_SALIDA;
    // JSON, no SRT: el daemon entrega datos, no subtítulos.
    //
    // Se usa `-oj` y `-of`, y **no** `--output_format json --output_dir`: ese par de
    // banderas era de otra convención y en el motor actual **no existe**. Con ellas el binario
    // imprime la ayuda y no escribe nada, que es peor que fallar: parece que funciona. Se
    // comprobó ejecutándolo de verdad, no leyendo la documentación.
    let mut args = vec![
        // **El modelo, primero y explícito.** El valor por defecto de whisper-cli es
        // `models/ggml-base.en.bin`: un fichero que no hemos descargado, solo para inglés, y
        // buscado **relativo a la carpeta desde la que se ejecuta**. Sin esta bandera el motor
        // falla con un mensaje que no dice que lo que falta es el modelo, y con un audio en
        // español lo peor no sería fallar: sería transcribirlo como si fuera inglés.
        "-m".to_string(),
        modelo.display().to_string(),
        "-oj".to_string(),
        "-of".to_string(),
        // Sin extensión: el motor la añade según el formato.
        salida.join(tallo_salida).display().to_string(),
    ];
    if por_palabra {
        args.push("--max-len".to_string());
        args.push("1".to_string());
        args.push("--split-on-word".to_string());
    }
    if let Some(idioma) = idioma.map(str::trim).filter(|l| !l.is_empty()) {
        args.push("--language".to_string());
        args.push(idioma.to_string());
    }
    args
}

/// El ejecutor de verdad: lanza el motor como un proceso.
#[derive(Debug, Clone, Copy)]
pub struct Proceso;

impl Ejecutor for Proceso {
    fn ejecutar(
        &self,
        motor: Motor<'_>,
        audio: &Path,
        idioma: Option<&str>,
        salida: &Path,
    ) -> Result<(), String> {
        // **Antes de arrancar el motor**, el audio se deja en el formato que el motor sabe leer.
        // Va aquí y no en el camino de la transcripción a propósito: quien lanza el proceso es
        // quien sabe cómo hay que darle el audio, y así el doble de las pruebas —que no lanza
        // ningún proceso y no tiene por qué tener FFmpeg— no se ve afectado. Ver
        // en_el_formato_del_motor.
        let audio = en_el_formato_del_motor(salida, audio)?;

        let mut orden = Command::new(motor.programa);
        orden.arg(&audio);
        // Se piden siempre las marcas por palabra, y no lo que haya pedido el cliente: una sola
        // invocación sirve para las dos cosas, y el `.srt` de una palabra por línea se agrupa
        // después cuando hacen falta líneas. Pedir menos obligaría a transcribir dos veces.
        orden.args(argumentos(true, idioma, motor.modelo, salida));
        let resultado = orden
            .output()
            .map_err(|error| format!("no se pudo ejecutar el motor: {error}"))?;
        if !resultado.status.success() {
            return Err(format!(
                "el motor terminó con error: {}",
                String::from_utf8_lossy(&resultado.stderr).trim()
            ));
        }
        Ok(())
    }
}

/// El motor de Whisper local, como `Backend`.
pub struct WhisperLocal {
    proveedores: Vec<(ProviderId, Provider)>,
    ejecutor: std::sync::Arc<dyn Ejecutor>,
    /// Dónde está el ejecutable. Se resuelve al preparar y no en cada llamada.
    programa: Option<PathBuf>,
    /// Dónde se preparan las carpetas de trabajo.
    ///
    /// Es un campo y no una llamada suelta a `temp_dir()` porque hay entornos donde la
    /// carpeta temporal del sistema no es escribible —un proceso con integridad baja en
    /// Windows, por ejemplo— y ahí la aplicación debe poder decir dónde sí.
    base: PathBuf,
}

impl std::fmt::Debug for WhisperLocal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperLocal")
            .field("programa", &self.programa)
            .finish_non_exhaustive()
    }
}

impl WhisperLocal {
    /// Prepara el motor con los proveedores locales de la configuración.
    #[must_use]
    pub fn new(config: &SuiteConfig, ejecutor: std::sync::Arc<dyn Ejecutor>) -> Self {
        Self {
            proveedores: config
                .providers
                .iter()
                .filter(|(_, proveedor)| {
                    matches!(proveedor.location, ProviderLocation::Local { .. })
                })
                .map(|(id, proveedor)| (id.clone(), proveedor.clone()))
                .collect(),
            ejecutor,
            programa: buscar_ejecutable(),
            base: std::env::temp_dir(),
        }
    }

    /// Prepara el motor con el ejecutor del sistema, y con un ejecutable concreto si se
    /// conoce. Es lo que usa el daemon.
    #[must_use]
    pub fn con_proceso(config: &SuiteConfig) -> Self {
        Self::new(config, std::sync::Arc::new(Proceso))
    }

    /// Fija a mano el ejecutable, que es lo que hace el campo de ruta de los ajustes.
    #[must_use]
    pub fn con_programa(mut self, programa: Option<PathBuf>) -> Self {
        self.programa = programa;
        self
    }

    /// Fija dónde se preparan las carpetas de trabajo.
    #[must_use]
    pub fn con_carpeta(mut self, base: PathBuf) -> Self {
        self.base = base;
        self
    }

    /// Si el motor está disponible.
    #[must_use]
    pub fn disponible(&self) -> bool {
        // Vale cualquiera de los dos: el que trae la configuración de un proveedor local, o el
        // que se encontró junto a la aplicación o en el PATH.
        self.programa.is_some()
            || self
                .proveedores
                .iter()
                .any(|(_, proveedor)| proveedor.location.programa_del_motor().is_some())
    }
}

/// El primer ejecutable de los candidatos que exista.
fn buscar_ejecutable() -> Option<PathBuf> {
    candidatos().into_iter().find(|ruta| ruta.is_file())
}
impl Backend for WhisperLocal {
    fn call(
        &self,
        paso: &ChainStep,
        peticion: &[u8],
        idioma_pedido: Option<&str>,
    ) -> BackendResult {
        let fallo = |detalle: String| BackendError {
            provider: paso.provider.to_string(),
            kind: FailureKind::Unhealthy,
            detail: detalle,
        };

        let Some((_, proveedor)) = self.proveedores.iter().find(|(id, _)| *id == paso.provider)
        else {
            return Err(fallo(
                "el proveedor no es local, o no está en la configuración".to_string(),
            ));
        };

        // **Qué modelo, dicho explícitamente.** El escalón de la cadena es lo primero, porque un
        // mismo motor puede tener varios pesos bajados y el que manda es el que eligió quien
        // configuró la cadena; si el escalón no lo dice, se usa el del proveedor.
        //
        // Y si no lo dice ninguno, se falla: dejar que el motor caiga en su valor por defecto
        // —`models/ggml-base.en.bin`, solo inglés— haría que un audio en español se transcribiera
        // en inglés y sin avisar, que es mucho peor que no transcribirlo.
        let Some(modelo_id) = paso.model.as_deref().or(proveedor.default_model.as_deref()) else {
            return Err(fallo(
                "no se ha dicho qué modelo de Whisper usar: elígelo en la cadena o como modelo \
                 por defecto del proveedor"
                    .to_string(),
            ));
        };

        // El ejecutable sale de la configuración **del proveedor** y no de un campo único del
        // motor: con varios proveedores locales cada uno tiene el suyo, y el que eligió el
        // usuario manda sobre lo que se haya encontrado por ahí. Si la configuración no dice
        // nada —todavía no se ha elegido, o se está en una prueba—, se usa el que se encontró
        // junto a la aplicación o en el PATH.
        let programa = proveedor
            .location
            .programa_del_motor()
            .or_else(|| self.programa.clone());
        let Some(programa) = programa else {
            // No se trata como un fallo de red: no hay nada que reintentar, lo que falta es
            // instalar el motor. La cadena decidirá si hay otro que pueda atender.
            return Err(fallo(
                "no se encontró el motor de Whisper: se puede descargar desde la ventana de \
                 ajustes, en «Componentes locales», o instalarlo desde \
                 https://github.com/ggml-org/whisper.cpp, y fijar aquí su ruta"
                    .to_string(),
            ));
        };

        // El fichero del modelo, a partir del ejecutable que se va a lanzar: los pesos viven
        // junto al motor, y usar la ruta del ejecutable —y no la de la configuración— es lo
        // correcto porque es **el motor que de verdad corre**.
        let Some(modelo) = ultra_ai_config::archivo_del_modelo_del_motor(&programa, modelo_id)
        else {
            return Err(fallo(format!(
                "no se sabe dónde está el modelo {modelo_id}: la ruta del motor —{}— no tiene \
                 carpeta de la que colgar los pesos",
                programa.display()
            )));
        };

        let pedido: crate::adaptador::Peticion = serde_json::from_slice(peticion)
            .map_err(|error| fallo(format!("la petición no se entiende: {error}")))?;
        let crate::adaptador::Peticion::Transcribir {
            audio,
            nombre,
            idioma,
            por_palabra,
            ..
        } = pedido
        else {
            return Err(fallo(
                "Whisper solo transcribe; para conversar hace falta otro proveedor".to_string(),
            ));
        };

        // Que los pesos **estén** se mira antes de arrancar nada, y después de entender la
        // petición: el motor, con un fichero que no existe, tarda lo suyo en morir y su error no
        // dice qué falta ni dónde se esperaba. Así el usuario sabe qué descargar, que es lo único
        // accionable. Antes de esto, porque «yo solo transcribo» es un problema más de fondo.
        if !modelo.is_file() {
            return Err(fallo(format!(
                "falta el modelo {}: se esperaba en {} — descárgalo desde los ajustes, en \
                 componentes locales",
                modelo_id,
                modelo.display()
            )));
        }

        // Carpeta propia por llamada: dos transcripciones a la vez no deben pisarse, y se
        // borra pase lo que pase.
        let marca = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|transcurrido| transcurrido.as_nanos())
            .unwrap_or(0);
        let carpeta = self
            .base
            .join(format!("ultra-whisper-{}-{marca}", std::process::id()));
        std::fs::create_dir_all(&carpeta)
            .map_err(|error| fallo(format!("no se pudo preparar la carpeta temporal: {error}")))?;

        // El idioma de la **tarea** manda sobre el que venga dentro de la petición del
        // adaptador: si la aplicación lo dijo en el contrato, esa es la última palabra,
        // porque es la que ve el usuario en su interfaz. Si no lo dijo, se usa el de la
        // petición, que es como viajaba antes de que existiera el del contrato.
        let idioma = idioma_pedido.or(idioma.as_deref());
        let resultado = self.transcribir(
            Motor {
                programa: &programa,
                modelo: &modelo,
            },
            &audio,
            &nombre,
            idioma,
            por_palabra,
            &carpeta,
        );
        let _ = std::fs::remove_dir_all(&carpeta);
        resultado.map_err(fallo)
    }
}

impl WhisperLocal {
    /// Deja el audio en la carpeta, pide el JSON y devuelve su contenido tal cual.
    fn transcribir(
        &self,
        motor: Motor<'_>,
        audio: &[u8],
        nombre: &str,
        idioma: Option<&str>,
        por_palabra: bool,
        carpeta: &Path,
    ) -> Result<Vec<u8>, String> {
        // El motor necesita un fichero, no bytes: se escribe con el nombre que traía para
        // que deduzca el formato por la extensión.
        let seguro: String = nombre
            .chars()
            .map(|caracter| {
                if caracter.is_alphanumeric() || caracter == '.' || caracter == '-' {
                    caracter
                } else {
                    '_'
                }
            })
            .collect();
        let ruta_audio = carpeta.join(if seguro.is_empty() {
            "audio.bin".to_string()
        } else {
            seguro
        });
        std::fs::write(&ruta_audio, audio)
            .map_err(|error| format!("no se pudo escribir el audio: {error}"))?;

        self.ejecutor
            .ejecutar(motor, &ruta_audio, idioma, carpeta)?;

        let json = carpeta.join(format!("{NOMBRE_SALIDA}.json"));
        if !json.is_file() {
            return Err("el motor terminó pero no generó ningún fichero .json".to_string());
        }
        let contenido = std::fs::read(&json)
            .map_err(|error| format!("no se pudo leer el subtítulo: {error}"))?;

        // El formato .srt no lleva marcas por palabra: lleva líneas con un principio y un
        // final. Se devuelve tal cual y se dice, porque quien pidió marcas por palabra tiene
        // que saber que este camino no las da y no descubrirlo con un subtítulo sin tiempos.
        let _ = por_palabra;
        Ok(contenido)
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::Mutex;
    use ultra_ai_config::{Capability, FailureSet, LocalRuntime, TimestampNeed, WeightsState};

    /// El JSON que escribe el motor con `--output_format json`, recortado a dos segmentos.
    ///
    /// Se imita **el JSON y no un subtítulo** a propósito: el motor devuelve datos, y si el
    /// doble devolviera un `.srt` la prueba estaría validando justo lo que hay que quitar.
    const SUBTITULO: &str = r#"{"transcription":[
        {"offsets":{"from":1000,"to":3500},"text":" Hola, qué tal."},
        {"offsets":{"from":4000,"to":6250},"text":" Bien, gracias."}
    ]}"#;

    /// Un ejecutor que no lanza nada: escribe el JSON que habría escrito el motor.
    ///
    /// Se hace así y no con un guion del sistema porque en Windows haría falta un `.bat` y en
    /// Linux un `#!/bin/sh`, y esas dos cosas no se comportan igual; el doble deja la prueba
    /// idéntica en las dos plataformas y sin depender de que el motor esté instalado.
    struct Doble {
        visto: Mutex<Option<(Option<String>, usize, String)>>,
    }

    impl Doble {
        fn new() -> Self {
            Self {
                visto: Mutex::new(None),
            }
        }
    }

    impl Ejecutor for Doble {
        fn ejecutar(
            &self,
            motor: Motor<'_>,
            audio: &Path,
            idioma: Option<&str>,
            salida: &Path,
        ) -> Result<(), String> {
            let bytes = std::fs::read(audio).map_or(0, |datos| datos.len());
            if let Ok(mut hueco) = self.visto.lock() {
                *hueco = Some((
                    idioma.map(str::to_string),
                    bytes,
                    motor.modelo.display().to_string(),
                ));
            }
            std::fs::write(salida.join(format!("{NOMBRE_SALIDA}.json")), SUBTITULO)
                .map_err(|error| error.to_string())?;
            Ok(())
        }
    }

    /// Una carpeta escribible para la prueba, dentro de `target/`.
    fn carpeta_de_prueba(nombre: &str) -> PathBuf {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("target")
            .join("pruebas-whisper")
            .join(nombre);
        std::fs::create_dir_all(&base).expect("se puede crear");
        base
    }

    /// Un motor de mentira, con su modelo **en su sitio**.
    ///
    /// Devuelve la ruta del ejecutable. El fichero del modelo se crea de verdad porque el
    /// proveedor comprueba que los pesos estén antes de arrancar el motor: sin él no se llega ni
    /// al doble. Todo dentro de target, para no escribir en el repositorio ni en el disco de
    /// nadie, y con un nombre por prueba porque las pruebas corren a la vez.
    fn motor_de_mentira(nombre: &str) -> PathBuf {
        let raiz = carpeta_de_prueba(nombre);
        let motor = raiz.join("whisper-cli.exe");
        let modelo = ultra_ai_config::archivo_del_modelo_del_motor(&motor, "base")
            .expect("el motor tiene carpeta");
        std::fs::create_dir_all(modelo.parent().expect("tiene carpeta")).expect("se crea");
        std::fs::write(&modelo, b"pesos de mentira").expect("se escribe");
        motor
    }

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }

    /// La misma configuración, con el ejecutable del motor fijado como lo deja la ventana.
    fn configuracion_con_motor(programa: &str) -> SuiteConfig {
        let mut cfg = configuracion();
        let proveedor = cfg
            .providers
            .get_mut(&id("whisper-local"))
            .expect("está puesto");
        proveedor.location = ProviderLocation::Local {
            runtime: LocalRuntime::Whisper,
            weights: WeightsState::Ready,
            program: Some(PathBuf::from(programa)),
        };
        cfg
    }

    fn configuracion() -> SuiteConfig {
        let mut cfg = SuiteConfig::default();
        cfg.providers.insert(
            id("whisper-local"),
            Provider {
                display_name: "Whisper local".to_string(),
                location: ProviderLocation::Local {
                    runtime: LocalRuntime::Whisper,
                    weights: WeightsState::Ready,
                    program: None,
                },
                capabilities: [Capability::SpeechToText {
                    timestamps: TimestampNeed::Segment,
                }]
                .into_iter()
                .collect(),
                credential: ultra_ai_config::CredentialRef::None,
                default_model: None,
                timeout_seconds: 30,
                disabled: false,
            },
        );
        cfg
    }

    fn paso(proveedor: &str) -> ChainStep {
        ChainStep {
            provider: id(proveedor),
            // El modelo lo dice la cadena, como en la configuración de verdad. Dejarlo en
            // `None` es lo que hacía que el motor cayera en su valor por defecto.
            model: Some("base".to_string()),
            on: FailureSet::default(),
        }
    }

    fn peticion(por_palabra: bool) -> Vec<u8> {
        serde_json::to_vec(&crate::adaptador::Peticion::Transcribir {
            audio: b"audio-de-mentira".to_vec(),
            nombre: "charla.mp3".to_string(),
            idioma: Some("es".to_string()),
            modelo: None,
            por_palabra,
        })
        .expect("serializa")
    }

    /// Lee del WAV lo que el motor exige: canales, frecuencia y bits por muestra.
    ///
    /// Se leen los campos de la cabecera a mano —son desplazamientos fijos del formato RIFF— y
    /// no con una biblioteca: lo que se comprueba es justo eso, que el fichero **dice** ser
    /// mono, 16 kHz y 16 bits.
    fn wav_declarado(datos: &[u8]) -> Option<(u16, u32, u16)> {
        if datos.len() < 36 || &datos[0..4] != b"RIFF" || &datos[8..12] != b"WAVE" {
            return None;
        }
        let canales = u16::from_le_bytes([datos[22], datos[23]]);
        let frecuencia = u32::from_le_bytes([datos[24], datos[25], datos[26], datos[27]]);
        let bits = u16::from_le_bytes([datos[34], datos[35]]);
        Some((canales, frecuencia, bits))
    }

    #[test]
    fn el_audio_se_convierte_al_wav_que_el_motor_exige() {
        // Es el fallo que casi se comete: la capa de medios comprime el audio a mp3 para que quepa
        // en el sobre y en el límite de 25 MB de los servicios, y Whisper en C++ **no decodifica
        // mp3**: lee WAV de 16 bits a 16 kHz y con lo demás falla. Se comprobó en su README y en
        // su discusión #1399, no se supuso.
        let Some(ffmpeg) = hay_ffmpeg() else {
            eprintln!("sin FFmpeg: se salta");
            return;
        };

        let carpeta = carpeta_de_prueba("formato-del-motor");
        let mp3 = carpeta.join("entrada.mp3");
        // Un mp3 de verdad, hecho con el mismo FFmpeg que después lo va a convertir: un fichero de
        // mentira no serviría, porque lo que se comprueba es una conversión de verdad.
        let generado = Command::new(&ffmpeg)
            .args(["-hide_banner", "-v", "error", "-f", "lavfi"])
            .args(["-i", "anoisesrc=duration=1:color=white:sample_rate=44100"])
            .args(["-ac", "2", "-c:a", "libmp3lame"])
            .arg(&mp3)
            .arg("-y")
            .status()
            .expect("FFmpeg arranca");
        if !generado.success() {
            eprintln!("este FFmpeg no puede generar mp3: se salta");
            return;
        }

        let preparado = en_el_formato_del_motor(&carpeta, &mp3).expect("se convierte");
        assert_ne!(preparado, mp3, "no puede devolver el mp3 tal cual");
        let datos = std::fs::read(&preparado).expect("el fichero existe");
        assert_eq!(
            wav_declarado(&datos),
            Some((1, 16_000, 16)),
            "el motor exige mono, 16 kHz y 16 bits"
        );

        let _ = std::fs::remove_dir_all(&carpeta);
    }

    #[test]
    fn el_motor_recibe_el_modelo_y_no_cae_en_su_valor_por_defecto() {
        // El fallo que esto fija: **no se pasaba `-m`**, así que whisper-cli usaba su valor por
        // defecto —`models/ggml-base.en.bin`—, que es un fichero que no descargamos, solo para
        // inglés, y buscado relativo a la carpeta desde la que se ejecute. Con un audio en
        // español, lo peor no era fallar: era transcribirlo como si fuera inglés.
        let args = argumentos(
            true,
            None,
            Path::new("G:/motor/models/ggml-large-v3.bin"),
            Path::new("salida"),
        );
        let posicion = args.iter().position(|arg| arg == "-m").expect(
            "`-m` tiene que estar: es lo que hace que el motor use el modelo que le decimos",
        );
        assert_eq!(args[posicion + 1], "G:/motor/models/ggml-large-v3.bin");
    }

    #[test]
    fn se_piden_las_marcas_por_palabra_al_motor() {
        // `--max-len 1` no solo limita el segmento: en whisper.cpp es lo que activa
        // `token_timestamps`, así que sin estas banderas no hay tiempos por palabra.
        let args = argumentos(
            true,
            Some("es"),
            Path::new("modelo.bin"),
            Path::new("salida"),
        );
        assert!(args.contains(&"--max-len".to_string()));
        assert!(args.contains(&"1".to_string()));
        assert!(args.contains(&"--split-on-word".to_string()));
        assert!(args.contains(&"--language".to_string()));
        assert!(args.contains(&"es".to_string()));
    }

    #[test]
    fn sin_idioma_no_se_manda_la_bandera_de_idioma() {
        let args = argumentos(true, None, Path::new("modelo.bin"), Path::new("salida"));
        assert!(!args.contains(&"--language".to_string()));
    }

    #[test]
    fn el_motor_local_devuelve_json_y_no_un_subtitulo() {
        let doble = std::sync::Arc::new(Doble::new());
        let motor = WhisperLocal::new(&configuracion(), doble.clone())
            .con_programa(Some(motor_de_mentira("local-srt-motor")))
            // La carpeta temporal del sistema no es escribible para todos los procesos, así
            // que la prueba usa una suya dentro de `target/` en vez de suponerlo.
            .con_carpeta(carpeta_de_prueba("local-srt"));
        let cuerpo = motor
            .call(&paso("whisper-local"), &peticion(false), None)
            .expect("atendido");

        let texto = String::from_utf8(cuerpo).expect("es texto");
        // Lo que se comprueba es que devuelve **datos**, no un subtítulo montado: el daemon
        // transporta y enruta, y agrupar en líneas es cosa de quien edita.
        assert!(
            texto.contains("\"transcription\""),
            "no es el JSON del motor: {texto}"
        );
        assert!(texto.contains("\"offsets\""), "sin offsets no hay tiempos");
        assert!(
            !texto.contains(" --> "),
            "el daemon no debe devolver un .srt"
        );
        // Y con el idioma que se pidió: sin él, un audio en español puede salir en inglés.
        let visto = doble.visto.lock().expect("sin envenenar").clone();
        let (idioma, bytes, _modelo) = visto.expect("se ejecutó");
        assert_eq!(idioma.as_deref(), Some("es"));
        assert_eq!(bytes, "audio-de-mentira".len());
    }

    #[test]
    fn si_falta_el_modelo_se_dice_donde_se_esperaba() {
        // Un fichero que no está hacía que el motor tardara en morir y contestara con un error
        // suyo que no dice qué falta. El usuario necesita saber **qué** descargar y **dónde**.
        // La carpeta se crea, pero **el fichero del modelo no**: es el caso que se quiere medir.
        let motor = WhisperLocal::new(&configuracion(), std::sync::Arc::new(Doble::new()))
            .con_programa(Some(
                carpeta_de_prueba("local-sin-modelo").join("whisper-cli.exe"),
            ))
            .con_carpeta(carpeta_de_prueba("local-sin-modelo-trabajo"));
        let error = motor
            .call(&paso("whisper-local"), &peticion(false), None)
            .expect_err("el modelo no está");

        assert!(error.detail.contains("falta el modelo"), "{}", error.detail);
        assert!(error.detail.contains("base"), "dice cuál: {}", error.detail);
        // Y la ruta, que es lo que permite comprobar que está en el sitio equivocado.
        assert!(
            error.detail.contains("models"),
            "dice dónde: {}",
            error.detail
        );
    }

    #[test]
    fn el_modelo_que_se_le_pasa_al_motor_esta_junto_al_motor() {
        // El camino entero, que es lo que fallaba: la cadena dice el modelo, el ejecutable está
        // en su carpeta y los pesos se buscan **junto al motor**, que es donde los deja la
        // descarga desde que se decidió que vivan ahí.
        let doble = std::sync::Arc::new(Doble::new());
        let motor_ejecutable = motor_de_mentira("local-modelo-motor");
        let esperado = ultra_ai_config::archivo_del_modelo_del_motor(&motor_ejecutable, "base")
            .expect("el motor tiene carpeta");

        let motor = WhisperLocal::new(&configuracion(), doble.clone())
            .con_programa(Some(motor_ejecutable))
            .con_carpeta(carpeta_de_prueba("local-modelo-trabajo"));
        motor
            .call(&paso("whisper-local"), &peticion(false), None)
            .expect("atendido");

        let visto = doble.visto.lock().expect("sin envenenar").clone();
        let (_, _, modelo) = visto.expect("se ejecutó");
        assert_eq!(
            PathBuf::from(&modelo),
            esperado,
            "los pesos van en la carpeta models de al lado del motor"
        );
    }

    #[test]
    fn el_ejecutable_de_la_configuracion_manda_sobre_el_que_se_encuentre() {
        // Lo que el usuario eligió no puede quedar tapado por un motor que la aplicación
        // encuentre por su cuenta, y con varios proveedores locales cada uno tiene el suyo.
        let doble = std::sync::Arc::new(Doble::new());
        // Dos motores de verdad, cada uno con su carpeta y su modelo: el que dice la
        // configuración y el que se habría encontrado por ahí.
        let configurado = motor_de_mentira("motor-configurado");
        let encontrado = motor_de_mentira("motor-encontrado");
        let esperado = ultra_ai_config::archivo_del_modelo_del_motor(&configurado, "base")
            .expect("el motor tiene carpeta");

        let ejecutor: std::sync::Arc<dyn Ejecutor> = doble.clone();
        let motor = WhisperLocal::new(
            &configuracion_con_motor(&configurado.display().to_string()),
            ejecutor,
        )
        .con_programa(Some(encontrado));
        assert!(motor.disponible());

        motor
            .call(&paso("whisper-local"), &peticion(false), None)
            .expect("atendido: el motor es el de la configuración y el modelo lo dice la cadena");

        // Y los pesos se buscan junto a **ese** motor, no junto al que se encontró por ahí.
        let visto = doble.visto.lock().expect("sin envenenar").clone();
        let (_, _, modelo) = visto.expect("se ejecutó");
        assert_eq!(PathBuf::from(&modelo), esperado);
    }

    #[test]
    fn el_ejecutable_que_se_fija_a_mano_es_el_que_se_usa() {
        let doble = std::sync::Arc::new(Doble::new());
        let motor = WhisperLocal::new(&configuracion(), doble)
            .con_programa(Some(PathBuf::from("motor/mi-whisper")));
        assert!(motor.disponible());
    }

    #[test]
    fn sin_motor_no_se_inventa_nada_y_se_explica() {
        let motor = WhisperLocal::new(&configuracion(), std::sync::Arc::new(Doble::new()))
            .con_programa(None);
        let error = motor
            .call(&paso("whisper-local"), &peticion(false), None)
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
        assert!(
            error.detail.contains("no se encontró el motor"),
            "se dice qué falta: {}",
            error.detail
        );
    }

    #[test]
    fn un_proveedor_remoto_no_lo_atiende_el_motor_local() {
        let motor = WhisperLocal::new(&configuracion(), std::sync::Arc::new(Doble::new()))
            .con_programa(Some(motor_de_mentira("local-remoto-motor")));
        let error = motor
            .call(&paso("otro"), &peticion(false), None)
            .expect_err("falla");
        assert_eq!(error.kind, FailureKind::Unhealthy);
    }

    #[test]
    fn pedirle_conversacion_al_motor_local_avisa() {
        let motor = WhisperLocal::new(&configuracion(), std::sync::Arc::new(Doble::new()))
            .con_programa(Some(motor_de_mentira("local-conversacion-motor")));
        let conversacion = serde_json::to_vec(&crate::adaptador::Peticion::Conversar {
            mensajes: Vec::new(),
            modelo: None,
        })
        .expect("serializa");
        let error = motor
            .call(&paso("whisper-local"), &conversacion, None)
            .expect_err("falla");
        assert!(error.detail.contains("solo transcribe"));
    }

    #[test]
    fn el_nombre_del_audio_no_puede_escaparse_de_la_carpeta() {
        let motor = WhisperLocal::new(&configuracion(), std::sync::Arc::new(Doble::new()))
            .con_programa(Some(motor_de_mentira("local-nombre-motor")))
            .con_carpeta(carpeta_de_prueba("local-nombre-trabajo"));
        let con_rutas = serde_json::to_vec(&crate::adaptador::Peticion::Transcribir {
            audio: b"x".to_vec(),
            nombre: "../../etc/passwd".to_string(),
            idioma: None,
            modelo: None,
            por_palabra: false,
        })
        .expect("serializa");
        // Lo que se comprueba es que no falla: el nombre se saneó en vez de provocar una
        // escritura fuera de la carpeta temporal.
        motor
            .call(&paso("whisper-local"), &con_rutas, None)
            .expect("atendido");
    }
}
