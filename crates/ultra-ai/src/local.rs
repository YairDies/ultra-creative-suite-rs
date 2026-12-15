//! Whisper en la propia máquina.
//!
//! Se hace igual que en la obra original: se busca un ejecutable de Whisper
//! instalado y se le pide un `.srt`, que luego se lee con **el mismo analizador
//! que usa el resto del programa**. No hay red, no hay clave y nada sale de la
//! máquina.
//!
//! La alternativa —Whisper en proceso con `whisper-rs`— compila C++ y haría
//! pagar ese coste en cada compilación y en cada plataforma del flujo de
//! integración continua, así que queda como paso posterior.

use crate::chat::ChatMessage;
use crate::config::ProviderConfig;
use crate::error::AiError;
use crate::provider::AiProvider;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use ultra_core::CaptionEntry;

/// Nombres con los que se busca el ejecutable, según la plataforma.
fn executable_names() -> &'static [&'static str] {
    // Sin «whisper» ni «whisper.exe» a secas: eso es el Whisper de Python, y este proyecto no
    // trabaja con él. No es una preferencia de estilo: los argumentos que se le pasan al motor
    // son los de whisper.cpp (-m, -f, --output-srt) y el de Python los rechaza, así que elegirlo
    // por error daría un fallo de argumentos que no dice qué ha pasado.
    if cfg!(windows) {
        &["whisper-cli.exe", "faster-whisper-xxl.exe"]
    } else {
        &["whisper-cli", "faster-whisper-xxl"]
    }
}

/// Ruta del ejecutable de Whisper, si hay uno.
///
/// Se mira primero junto al propio programa, que es donde lo dejará quien lo
/// distribuya con la aplicación, y después en el PATH.
pub fn find_whisper() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(executable) = std::env::current_exe()
        && let Some(dir) = executable.parent()
    {
        for name in executable_names() {
            candidates.push(dir.join(name));
            candidates.push(dir.join("Whisper").join(name));
            candidates.push(dir.join("Tools").join(name));
        }
    }

    candidates.extend(executable_names().iter().map(PathBuf::from));

    candidates.into_iter().find(|candidate| runs(candidate))
}

/// Si hay un Whisper utilizable.
pub fn whisper_available() -> bool {
    find_whisper().is_some()
}

fn runs(program: &Path) -> bool {
    Command::new(program)
        .arg("--help")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Proveedor de Whisper local.
pub struct LocalWhisperProvider {
    config: ProviderConfig,
}

impl LocalWhisperProvider {
    /// Prepara el proveedor. No necesita clave ni red.
    pub fn new(config: ProviderConfig) -> Result<Self, AiError> {
        Ok(Self { config })
    }

    fn run_whisper(
        &self,
        whisper: &Path,
        audio: &Path,
        language: Option<&str>,
        work_dir: &Path,
    ) -> Result<Vec<CaptionEntry>, AiError> {
        let mut command = Command::new(whisper);
        command
            .arg(audio)
            .args(["--output_format", "srt", "--output_dir"])
            .arg(work_dir);

        if let Some(language) = language.map(str::trim).filter(|l| !l.is_empty()) {
            command.args(["--language", language]);
        }

        let output = command.output()?;

        if !output.status.success() {
            return Err(AiError::Unsupported(format!(
                "Whisper terminó con error: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }

        let stem = audio
            .file_stem()
            .map_or_else(|| "audio".to_string(), |s| s.to_string_lossy().into_owned());
        let srt_path = work_dir.join(format!("{stem}.srt"));

        if !srt_path.exists() {
            return Err(AiError::ToolMissing(
                "Whisper terminó pero no generó ningún fichero .srt".to_string(),
            ));
        }

        // Se reutiliza el analizador del núcleo: una transcripción local y otra
        // remota acaban siendo exactamente el mismo tipo de dato.
        Ok(ultra_core::import(&srt_path)?)
    }
}

impl AiProvider for LocalWhisperProvider {
    fn config(&self) -> &ProviderConfig {
        &self.config
    }

    fn transcribe(
        &self,
        audio: &Path,
        language: Option<&str>,
    ) -> Result<Vec<CaptionEntry>, AiError> {
        let whisper = find_whisper().ok_or_else(|| {
            AiError::ToolMissing(
                "no se encontró el motor de Whisper. Este proyecto usa whisper.cpp, no el \
                 Whisper de Python: se puede descargar desde la ventana de ajustes, en \
                 «Componentes locales», o instalarlo desde \
                 https://github.com/ggml-org/whisper.cpp"
                    .to_string(),
            )
        })?;

        // Carpeta propia para no pisar nada, y con el identificador del proceso
        // y la marca de tiempo para que dos transcripciones a la vez no choquen.
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0);
        let work_dir =
            std::env::temp_dir().join(format!("UltraCaptions-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&work_dir)?;

        let result = self.run_whisper(&whisper, audio, language, &work_dir);

        // La limpieza se hace pase lo que pase: si la transcripción falla, la
        // carpeta temporal no se puede quedar por ahí.
        let _ = std::fs::remove_dir_all(&work_dir);

        result
    }

    fn chat(&self, _messages: &[ChatMessage]) -> Result<String, AiError> {
        Err(AiError::Unsupported(
            "Whisper solo transcribe; para conversar hace falta otro proveedor".to_string(),
        ))
    }
}
