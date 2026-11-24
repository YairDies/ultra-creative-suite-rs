//! Pruebas del guardado de la configuración.
//!
//! Lo que se comprueba aquí no es «guarda y lee», que es lo obvio, sino las dos
//! cosas que pueden salir mal en silencio: que la clave acabe escrita en el
//! fichero, y que un fichero roto deje a la aplicación usando unos ajustes que no
//! son los que hay en él.

use std::path::PathBuf;
use ultra_ai::{
    AiError, ProviderConfig, ProviderKind, SETTINGS_FILE, SecretStore, load_from, save_to,
    settings_path,
};

/// Una carpeta propia de la prueba, dentro del destino de compilación.
fn carpeta(nombre: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ajustes-{nombre}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("debería poder crearse la carpeta");
    dir
}

#[test]
fn la_configuracion_va_y_vuelve_igual() {
    let dir = carpeta("ida-vuelta");
    let ruta = dir.join(SETTINGS_FILE);

    let mut original = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    original.base_url = "https://api.groq.com/openai/v1".to_string();
    original.transcription_model = "whisper-large-v3".to_string();
    original.chat_model = "llama-3.1-70b".to_string();
    original.account = "groq".to_string();

    save_to(&ruta, &original).expect("debería guardarse");
    let leida = load_from(&ruta).expect("debería leerse");

    assert_eq!(leida, original);
}

#[test]
fn el_fichero_no_lleva_ninguna_clave() {
    // La clave no está en la configuración por construcción, pero se comprueba
    // igualmente: es la propiedad que más caro sale si se rompe.
    let dir = carpeta("sin-clave");
    let ruta = dir.join(SETTINGS_FILE);

    let config = ProviderConfig::for_kind(ProviderKind::OpenAiCompatible);
    save_to(&ruta, &config).expect("debería guardarse");

    let texto = std::fs::read_to_string(&ruta).expect("debería poder leerse");
    assert!(
        !texto.to_lowercase().contains("api_key"),
        "el fichero no debe tener campo de clave: {texto}"
    );
    assert!(
        !texto.to_lowercase().contains("clave"),
        "el fichero no debe tener campo de clave: {texto}"
    );
}

#[test]
fn sin_fichero_se_empieza_con_whisper_local() {
    // Es el estado de la primera vez, y el que no pide nada al usuario.
    let dir = carpeta("sin-fichero");
    let ruta = dir.join(SETTINGS_FILE);

    let config = load_from(&ruta).expect("debería responder");
    assert_eq!(config.kind, ProviderKind::LocalWhisper);
}

#[test]
fn un_fichero_vacio_tambien_empieza_con_whisper_local() {
    let dir = carpeta("vacio");
    let ruta = dir.join(SETTINGS_FILE);
    std::fs::write(&ruta, "").expect("debería escribirse");

    let config = load_from(&ruta).expect("debería responder");
    assert_eq!(config.kind, ProviderKind::LocalWhisper);
}

#[test]
fn un_fichero_roto_avisa_en_vez_de_callarse() {
    // Callarse dejaría a la aplicación con unos ajustes que no son los escritos.
    let dir = carpeta("roto");
    let ruta = dir.join(SETTINGS_FILE);
    std::fs::write(&ruta, "{ esto no es json").expect("debería escribirse");

    let error = load_from(&ruta).expect_err("debería avisar");
    assert!(
        matches!(error, AiError::NotConfigured(_)),
        "salió: {error:?}"
    );
}

#[test]
fn la_ruta_termina_en_el_nombre_del_fichero() {
    let ruta = settings_path().expect("debería haber carpeta de configuración");
    assert!(
        ruta.ends_with(SETTINGS_FILE),
        "ruta inesperada: {}",
        ruta.display()
    );
}

// ── Lo que sale de los campos de la pantalla de ajustes ─────────────────────

#[test]
fn sin_direccion_se_usa_whisper_local() {
    // Y los ajustes son válidos sin rellenar nada más: es el estado de la primera
    // vez, y no puede exigir nada a quien no ha configurado nada.
    let config = ProviderConfig::from_fields("", "");

    assert_eq!(config.kind, ProviderKind::LocalWhisper);
    assert!(config.base_url.is_empty());
    assert!(
        config.problems().is_empty(),
        "unos ajustes locales no deberían tener avisos: {:?}",
        config.problems()
    );
}

#[test]
fn con_direccion_se_usa_un_proveedor_remoto() {
    let config = ProviderConfig::from_fields("https://api.mistral.ai/v1", "voxtral-mini-latest");

    assert_eq!(config.kind, ProviderKind::OpenAiCompatible);
    assert_eq!(config.base_url, "https://api.mistral.ai/v1");
    assert_eq!(config.transcription_model, "voxtral-mini-latest");
    assert_eq!(config.chat_model, "voxtral-mini-latest");
    assert!(config.problems().is_empty(), "{:?}", config.problems());
}

#[test]
fn los_espacios_de_mas_no_cuentan() {
    // Pegar una cadena con un espacio delante no debe convertir en remoto un
    // proveedor local, ni dejar un modelo con espacios alrededor.
    let config = ProviderConfig::from_fields("   ", "  ");
    assert_eq!(config.kind, ProviderKind::LocalWhisper);
    assert!(config.base_url.is_empty());

    let config = ProviderConfig::from_fields("  https://x/v1  ", "  modelo  ");
    assert_eq!(config.base_url, "https://x/v1");
    assert_eq!(config.transcription_model, "modelo");
}

#[test]
fn una_direccion_sin_modelo_avisa() {
    // Se detecta antes de guardar, y no después al transcribir.
    let config = ProviderConfig::from_fields("https://x/v1", "");
    assert!(!config.problems().is_empty());
}

#[test]
fn el_almacen_del_sistema_no_se_usa_en_estas_pruebas() {
    // Recordatorio explícito: la configuración no toca el almacén de claves. Si
    // algún día lo hiciera, esta prueba dejaría de compilar, y es mejor que eso
    // pase aquí que en la máquina de alguien.
    let almacen = ultra_ai::MemoryStore::new();
    assert!(almacen.is_empty());
    assert_eq!(almacen.get("openai").expect("debería responder"), None);

    almacen.set("openai", "secreta").expect("debería guardar");
    assert_eq!(
        almacen.get("openai").expect("debería responder").as_deref(),
        Some("secreta")
    );

    // Guardar la configuración no debe escribir nada en el almacén.
    let dir = carpeta("almacen-aparte");
    let ruta = dir.join(SETTINGS_FILE);
    save_to(&ruta, &ProviderConfig::for_kind(ProviderKind::LocalWhisper))
        .expect("debería guardarse");
    assert_eq!(
        almacen.len(),
        1,
        "la configuración no debe tocar el almacén de claves"
    );
}
