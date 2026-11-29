//! Preparar un audio que no cabe en el límite de un proveedor.
//!
//! # El límite, y de quién es
//!
//! Groq impone **25 MB por petición** en el plan gratuito (100 MB en el de pago), y OpenAI el
//! mismo número. No es un límite de duración sino de tamaño: un WAV de 44,1 kHz y 16 bits gasta
//! 10 MB por minuto, así que **dos minutos y medio** ya lo pasan, mientras que el mismo audio en
//! MP3 de 32 kbps cabe holgado. Por eso lo primero no es partir, es **recodificar**.
//!
//! # El orden de las cosas, que importa
//!
//! 1. **Recodificar** a 16 kHz mono y 32 kbps. Para reconocimiento de voz no se pierde nada que
//!    el modelo vaya a usar, y el tamaño baja a una décima parte. Casi siempre basta.
//! 2. **Partir**, solo si aun así no cabe. Con solapamiento, para no cortar una palabra por la
//!    mitad, y con los tiempos desplazados por el principio de cada trozo.
//!
//! Partir sin recodificar primero sería cortar en trozos que siguen sin caber.
use std::path::{Path, PathBuf};

/// El límite que imponen los proveedores, en bytes.
///
/// Se usa el del plan gratuito porque es el que se puede suponer: si alguien tiene el de pago,
/// recodificar de más no le cuesta nada, y de menos le cuesta un 413.
pub const LIMITE_BYTES: u64 = 25 * 1024 * 1024;

/// Por debajo de esto no se toca nada: recodificar un audio que ya cabe solo añade una
/// generación de pérdida.
const MARGEN: u64 = 24 * 1024 * 1024;

/// Segundos de solapamiento entre trozos.
///
/// Cinco segundos es más que la palabra más larga y menos que una frase: suficiente para que
/// ninguna palabra quede partida, y poco como para que el solapamiento importe en el total.
pub const SOLAPAMIENTO: f64 = 5.0;

/// Qué hay que hacer con un audio, según lo que ocupe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// Cabe tal cual.
    TalCual,
    /// Hay que recodificarlo, y con eso cabe.
    Recodificar,
    /// Hay que recodificarlo y además partirlo.
    Partir,
}

/// Decide qué hacer con un audio de `bytes` bytes.
///
/// La decisión sobre «partir» es una estimación prudente: se supone que la recodificación deja
/// el audio en torno a una décima parte, que es lo medido con 16 kHz mono 32 kbps frente a un
/// WAV de 44,1 kHz. Si al recodificar resulta que aún no cabe, se parte igualmente: el plan es
/// una guía para no trabajar de más, no una promesa.
#[must_use]
pub const fn plan(bytes: u64) -> Plan {
    if bytes <= MARGEN {
        Plan::TalCual
    } else if bytes / 10 <= MARGEN {
        Plan::Recodificar
    } else {
        Plan::Partir
    }
}

/// Los argumentos de `ffmpeg` para recodificar a lo que el reconocimiento necesita.
///
/// 16 kHz mono porque es lo que el modelo usa de todas formas —lo dice la documentación de Groq,
/// que además lo hace por su cuenta—, y 32 kbps de MP3 porque a esa tasa la voz se entiende
/// igual y el fichero baja a una décima parte.
#[must_use]
pub fn argumentos_recodificar(entrada: &Path, salida: &Path) -> Vec<String> {
    vec![
        "-i".to_string(),
        entrada.display().to_string(),
        "-ac".to_string(),
        "1".to_string(),
        "-ar".to_string(),
        "16000".to_string(),
        "-b:a".to_string(),
        "32k".to_string(),
        "-y".to_string(),
        salida.display().to_string(),
    ]
}

/// Los argumentos para sacar un trozo de un audio, sin recodificarlo otra vez.
///
/// Se usa `-c copy` para no pagar una segunda generación de pérdida: el trozo ya viene de un
/// fichero comprimido y volver a comprimirlo solo empeora la voz.
#[must_use]
pub fn argumentos_trozo(entrada: &Path, desde: f64, duracion: f64, salida: &Path) -> Vec<String> {
    vec![
        "-ss".to_string(),
        format!("{desde:.3}"),
        "-t".to_string(),
        format!("{duracion:.3}"),
        "-i".to_string(),
        entrada.display().to_string(),
        "-c".to_string(),
        "copy".to_string(),
        "-y".to_string(),
        salida.display().to_string(),
    ]
}

/// Dónde queda un trozo, con los tiempos ya desplazados.
///
/// Es la cuenta que evita el fallo silencioso del troceo: si no se desplaza, cada trozo empieza
/// en cero y el subtítulo final tiene todos los tiempos repetidos desde el principio.
#[must_use]
pub fn desplazar(inicio: std::time::Duration, palabra: std::time::Duration) -> std::time::Duration {
    inicio.saturating_add(palabra)
}

/// El nombre de un trozo, junto al original.
#[must_use]
pub fn nombre_de_trozo(original: &Path, indice: usize) -> PathBuf {
    let tallo = original
        .file_stem()
        .map_or_else(|| "audio".to_string(), |t| t.to_string_lossy().into_owned());
    original.with_file_name(format!("{tallo}.parte{indice:03}.mp3"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::time::Duration;

    #[test]
    fn lo_que_ya_cabe_no_se_toca() {
        // Recodificar un audio que cabe solo añade una generación de pérdida.
        assert_eq!(plan(10 * 1024 * 1024), Plan::TalCual);
        assert_eq!(plan(0), Plan::TalCual);
    }

    #[test]
    fn un_wav_normal_se_arregla_recodificando() {
        // 13,86 MB es el fragmento de prueba; 50 MB es un WAV de cinco minutos: los dos caben
        // después de recodificar y no hace falta partir.
        assert_eq!(plan(50 * 1024 * 1024), Plan::Recodificar);
    }

    #[test]
    fn un_audio_muy_largo_hay_que_partirlo() {
        assert_eq!(plan(400 * 1024 * 1024), Plan::Partir);
    }

    #[test]
    fn la_recodificacion_pide_lo_que_el_modelo_usa() {
        let args = argumentos_recodificar(Path::new("a.wav"), Path::new("b.mp3"));
        assert!(args.contains(&"-ac".to_string()));
        assert!(args.contains(&"1".to_string()), "mono");
        assert!(args.contains(&"16000".to_string()), "16 kHz");
        assert!(args.contains(&"32k".to_string()));
    }

    #[test]
    fn el_trozo_no_se_recomprime() {
        // Una segunda generación de pérdida sobre voz ya comprimida se nota, y no hace falta.
        let args = argumentos_trozo(Path::new("a.mp3"), 10.0, 5.0, Path::new("b.mp3"));
        assert!(args.contains(&"copy".to_string()));
    }

    #[test]
    fn los_tiempos_de_un_trozo_se_desplazan_por_su_inicio() {
        // Sin esto, cada trozo empezaría en cero y el subtítulo tendría los tiempos repetidos.
        let desplazado = desplazar(Duration::from_secs(60), Duration::from_millis(1500));
        assert_eq!(desplazado, Duration::from_millis(61_500));
    }

    #[test]
    fn el_nombre_del_trozo_no_pisa_el_original() {
        let trozo = nombre_de_trozo(Path::new("charla.mp3"), 3);
        assert!(trozo.to_string_lossy().contains("charla.parte003"));
        assert_ne!(trozo, Path::new("charla.mp3"));
    }
}
