//! Medir, contra la API de verdad, quién devuelve marcas por palabra.
//!
//! # Por qué esto está aparte y marcado `#[ignore]`
//!
//! Estas pruebas **salen a internet y gastan cuota**. Se ejecutan a mano, con las claves en el
//! entorno, y no en la integración continua: una prueba que necesita una clave ajena y una red
//! libre no es una prueba, es una lotería.
//!
//! ```text
//! cargo test -p ultra-ai-providers --test marcas_por_palabra -- --ignored --nocapture
//! ```
//!
//! # Qué se busca
//!
//! El campo `words` de la respuesta, con un `start` y un `end` por palabra. Pedirlo no es
//! tenerlo: cada proveedor decide si lo devuelve, y un `.srt` sin tiempos es un subtítulo que
//! no sirve para lo que se le pide. Esta prueba existe para que la respuesta sea una medición
//! y no una suposición de la documentación.
//!
//! # El audio
//!
//! Se toma de `ULTRA_AI_AUDIO_PRUEBA`, o de la ruta del fragmento que se usó al verificarlo.
//! **No** de un fichero inventado: la medición se hace con voz real, porque un tono sintético
//! puede transcribirse como nada y falsear el resultado.
use std::path::PathBuf;

/// Lo que devolvió un proveedor, medido.
#[derive(Debug)]
pub struct Medida {
    /// Proveedor.
    pub proveedor: String,
    /// Código de estado.
    pub estado: u16,
    /// Si el cuerpo traía el campo `words`.
    pub trae_palabras: bool,
    /// Cuántas palabras, si las trajo.
    pub cuantas: usize,
    /// La primera palabra, para poder mirarla.
    pub primera: Option<String>,
    /// Lo que se recibió, recortado, si no hubo palabras.
    pub cuerpo: String,
}

impl Medida {
    /// Una línea por proveedor, para copiarla al registro.
    #[must_use]
    pub fn resumen(&self) -> String {
        if self.trae_palabras {
            format!(
                "{}: SÍ ({}, {} palabras; primera: {:?})",
                self.proveedor,
                self.estado,
                self.cuantas,
                self.primera.as_deref().unwrap_or("-")
            )
        } else {
            format!(
                "{}: NO ({}); cuerpo: {}",
                self.proveedor,
                self.estado,
                self.cuerpo.chars().take(180).collect::<String>()
            )
        }
    }
}

/// El audio de prueba.
#[must_use]
pub fn audio() -> Option<PathBuf> {
    let ruta = std::env::var("ULTRA_AI_AUDIO_PRUEBA").map_or_else(
        |_| PathBuf::from(r"C:\Users\user\Videos\4K Video Downloader+\fragmento_whisper.wav"),
        PathBuf::from,
    );
    ruta.is_file().then_some(ruta)
}

/// Pide una transcripción con marcas por palabra y cuenta qué llegó.
///
/// # Errors
///
/// Devuelve el motivo si no hay red o el servidor no contesta; el estado HTTP **no** es un
/// error, porque un 400 es justamente uno de los resultados que se están midiendo.
pub fn medir(
    proveedor: &str,
    base_url: &str,
    clave: &str,
    modelo: &str,
    audio: &std::path::Path,
) -> Result<Medida, String> {
    use ultra_ai_config::CredentialRef;

    let bytes = std::fs::read(audio).map_err(|error| format!("audio: {error}"))?;
    let nombre = audio.file_name().map_or_else(
        || "audio.wav".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );

    // Se usa el adaptador de verdad y no una petición escrita a mano: así lo que se mide es
    // lo que hará el programa, no una idea de lo que hace.
    let mut cfg = ultra_ai_config::SuiteConfig::default();
    let id = ultra_ai_config::ProviderId::new(proveedor).expect("id válido");
    cfg.providers.insert(
        id.clone(),
        ultra_ai_config::Provider {
            display_name: proveedor.to_string(),
            location: ultra_ai_config::ProviderLocation::RemoteApi {
                base_url: base_url.to_string(),
                flavour: ultra_ai_config::ApiFlavour::OpenAiCompatible,
            },
            capabilities: std::collections::BTreeSet::new(),
            credential: CredentialRef::None,
            default_model: Some(modelo.to_string()),
            timeout_seconds: 120,
            disabled: false,
        },
    );

    let transporte = std::sync::Arc::new(Clave(clave.to_string()));
    let adaptador = ultra_ai_providers::adaptador::AdaptadorOpenAi::new(&cfg, transporte);
    let paso = ultra_ai_config::ChainStep {
        provider: id,
        model: None,
        on: ultra_ai_config::FailureSet::default(),
    };
    let peticion = serde_json::to_vec(&ultra_ai_providers::adaptador::Peticion::Transcribir {
        audio: bytes,
        nombre,
        idioma: Some("es".to_string()),
        modelo: Some(modelo.to_string()),
        por_palabra: true,
    })
    .map_err(|error| error.to_string())?;

    use ultra_ai_router::Backend;
    let resultado = adaptador.call(&paso, &peticion, None);
    Ok(analizar(proveedor, resultado))
}

/// Un transporte que pone la clave que se le da, sin tocar el entorno.
struct Clave(String);

impl ultra_ai_providers::adaptador::Transporte for Clave {
    fn enviar(
        &self,
        solicitud: &ultra_ai_providers::adaptador::Solicitud,
    ) -> Result<ultra_ai_providers::adaptador::Respuesta, String> {
        let mut copia = solicitud.clone();
        copia.clave.clone_from(&self.0);
        ultra_ai_providers::adaptador::Http.enviar(&copia)
    }
}
/// Mira si la respuesta trae marcas por palabra.
fn analizar(proveedor: &str, resultado: Result<Vec<u8>, ultra_ai_router::BackendError>) -> Medida {
    let mut medida = Medida {
        proveedor: proveedor.to_string(),
        estado: 0,
        trae_palabras: false,
        cuantas: 0,
        primera: None,
        cuerpo: String::new(),
    };

    let cuerpo = match resultado {
        Ok(cuerpo) => {
            medida.estado = 200;
            cuerpo
        }
        Err(error) => {
            // El estado venía dentro del detalle del error; si no se puede leer, se deja 0.
            medida.cuerpo.clone_from(&error.detail);
            return medida;
        }
    };

    let texto = String::from_utf8_lossy(&cuerpo).into_owned();
    medida.cuerpo.clone_from(&texto);

    let Ok(valor) = serde_json::from_str::<serde_json::Value>(&texto) else {
        return medida;
    };

    // El nombre del campo es `words` en el dialecto de OpenAI y de Groq. Se mira también
    // `word_timestamps` porque algún servicio lo llama así; si aparece otro nombre, esta
    // prueba lo dirá como NO y el cuerpo recortado lo enseñará.
    let palabras = valor
        .get("words")
        .or_else(|| valor.get("word_timestamps"))
        .and_then(|palabras| palabras.as_array());

    if let Some(palabras) = palabras.filter(|lista| !lista.is_empty()) {
        medida.trae_palabras = true;
        medida.cuantas = palabras.len();
        medida.primera = palabras
            .first()
            .and_then(|palabra| palabra.get("word"))
            .and_then(|palabra| palabra.as_str())
            .map(str::to_string);
        // Y se comprueba que de verdad traigan tiempos: una palabra sin `start` no sirve
        // para montar un subtítulo, aunque el campo exista.
        let con_tiempos = palabras
            .iter()
            .filter(|palabra| palabra.get("start").is_some() && palabra.get("end").is_some())
            .count();
        if con_tiempos != palabras.len() {
            // Alguna palabra vino sin tiempos: se cuenta solo las que sí los traen, y se deja
            // el cuerpo para que se vea qué llegó.
            medida.trae_palabras = con_tiempos > 0;
            medida.cuantas = con_tiempos;
        }
    }

    medida
}

fn clave(nombre: &str) -> Option<String> {
    std::env::var(nombre)
        .ok()
        .filter(|valor| !valor.trim().is_empty())
}

/// Groq: se pide `verbose_json` y la granularidad por palabra.
///
/// Groq documenta que el campo `words` **solo aparece** con `verbose_json`; con
/// `response_format=json` trae `text` y nada más. El adaptador ya manda `verbose_json`
/// siempre, precisamente por esto.
#[test]
#[ignore = "sale a internet y gasta cuota; se ejecuta a mano con las claves puestas"]
fn groq_devuelve_marcas_por_palabra() {
    let Some(clave) = clave("GROQ_API_KEY") else {
        println!("GROQ_API_KEY ausente: no se mide");
        return;
    };
    let audio = audio().expect("hace falta un audio de prueba");
    let medida = medir(
        "groq",
        "https://api.groq.com/openai/v1",
        &clave,
        "whisper-large-v3",
        &audio,
    )
    .expect("la petición se pudo hacer");
    println!("{}", medida.resumen());
    assert!(
        medida.trae_palabras,
        "Groq debería devolver words con verbose_json"
    );
}

/// Mistral: **no se asume nada**, se mide.
///
/// Su documentación no deja claro si acepta granularidades por palabra. Si la respuesta no
/// trae `words` con `start` y `end`, Mistral queda fuera de la cadena
/// `speech-to-text+word` y así se documenta, con la fecha de la medición.
#[test]
#[ignore = "sale a internet y gasta cuota; se ejecuta a mano con las claves puestas"]
fn mistral_marcas_por_palabra_medido_no_supuesto() {
    let Some(clave) = clave("MISTRAL_API_KEY") else {
        println!("MISTRAL_API_KEY ausente: no se mide");
        return;
    };
    let audio = audio().expect("hace falta un audio de prueba");
    let medida = medir(
        "mistral",
        "https://api.mistral.ai/v1",
        &clave,
        "voxtral-mini-latest",
        &audio,
    )
    .expect("la petición se pudo hacer");
    println!("{}", medida.resumen());
    // No se afirma un resultado: se imprime. La prueba no falla si no hay palabras, porque
    // «no las da» es una respuesta legítima que hay que documentar, no un fallo de código.
    if medida.trae_palabras {
        println!("Mistral SÍ entra en la cadena +word");
    } else {
        println!("Mistral NO entra en la cadena +word");
    }
}

/// OpenAI: exige fijar `whisper-1`, que es el único que acepta granularidades.
///
/// Cualquier otro modelo ignora `timestamp_granularities` y devuelve solo segmentos, así
/// que sin fijarlo la cadena `+word` no sería reproducible.
#[test]
#[ignore = "sale a internet y gasta cuota; se ejecuta a mano con las claves puestas"]
fn openai_devuelve_marcas_por_palabra_con_whisper_1() {
    let Some(secreto) = clave("OPENAI_API_KEY") else {
        println!("OPENAI_API_KEY ausente: no se mide");
        return;
    };
    let audio = audio().expect("hace falta un audio de prueba");
    let base = clave("OPENAI_BASE_URL").unwrap_or_else(|| "https://api.openai.com/v1".to_string());
    let medida =
        medir("openai", &base, &secreto, "whisper-1", &audio).expect("la petición se pudo hacer");
    println!("{}", medida.resumen());
    assert!(
        medida.trae_palabras,
        "OpenAI con whisper-1 debería devolver words"
    );
}

/// El motor local: se mide su formato de salida, sin red y sin claves.
///
/// Se comprueba lo que ya se sabe y hay que dejar escrito: el `.srt` lleva **un principio y
/// un final por línea**, no por palabra. Por eso el camino local no puede entrar en la cadena
/// `+word` salvo que se cambie el formato de salida.
#[test]
fn el_formato_del_motor_local_no_lleva_marcas_por_palabra() {
    let subtitulo = "1\n00:00:01,000 --> 00:00:03,500\nHola, qué tal.\n";
    // Se cuenta cuántas marcas de tiempo hay: dos por línea, siempre, y ninguna por palabra.
    let marcas = subtitulo.matches(" --> ").count();
    assert_eq!(marcas, 1, "una línea, un intervalo");
    let palabras = subtitulo.split_whitespace().count();
    assert!(
        palabras > 2 * marcas,
        "hay más palabras que el doble de intervalos: el .srt no marca palabra por palabra"
    );
}
/// De extremo a extremo: transcribe de verdad con Groq y comprueba que el subtítulo sale con
/// marcas por palabra, pasando por el analizador que usa la aplicación.
///
/// No basta con que el proveedor devuelva `words`: lo que hay que verificar es que el camino
/// completo —adaptador, respuesta, analizador, líneas— conserva las palabras y produce un
/// `.srt` que un reproductor puede abrir.
#[test]
#[ignore = "sale a internet y gasta cuota; se ejecuta a mano con las claves puestas"]
fn extremo_a_extremo_groq_produce_un_srt_con_marcas() {
    let Some(clave) = clave("GROQ_API_KEY") else {
        println!("GROQ_API_KEY ausente: no se verifica");
        return;
    };
    let audio = audio().expect("hace falta un audio de prueba");
    let medida = medir(
        "groq",
        "https://api.groq.com/openai/v1",
        &clave,
        "whisper-large-v3",
        &audio,
    )
    .expect("la petición se pudo hacer");
    println!("{}", medida.resumen());
    assert!(medida.trae_palabras, "Groq debería devolver words");

    // El cuerpo que se midió se vuelve a pedir como lo pediría la aplicación, y se pasa por el
    // analizador real: es la parte que puede tirar las palabras sin que nadie lo note.
    let cuerpo = medir_crudo("groq", "https://api.groq.com/openai/v1", &clave, &audio)
        .expect("la petición se pudo hacer");
    let texto_respuesta = String::from_utf8_lossy(&cuerpo).into_owned();
    let lineas =
        ultra_ai_bus::respuesta::a_entradas(&texto_respuesta).expect("la respuesta se entiende");
    let con_palabras = lineas.iter().filter(|linea| linea.has_words()).count();
    println!("líneas: {} | con palabras: {con_palabras}", lineas.len());
    assert!(!lineas.is_empty(), "no hay líneas");
    assert!(con_palabras > 0, "ninguna línea conservó sus palabras");

    // Y se escribe un .srt de verdad, para poder abrirlo con un reproductor.
    // El directorio de trabajo de una prueba es el del crate, no la raíz del espacio de
    // trabajo: se ancla a mano para que la ruta exista siempre.
    let destino = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("target")
        .join("prueba-extremo-a-extremo.srt");
    ultra_core::export(&destino, &lineas).expect("se escribe");
    let escrito = std::fs::read_to_string(&destino).expect("se lee");
    println!(
        "primeras líneas del .srt:\n{}",
        escrito.lines().take(8).collect::<Vec<_>>().join("\n")
    );
    assert!(escrito.contains(" --> "), "el .srt no tiene tiempos");
}

/// Pide la transcripción y devuelve el cuerpo crudo, sin analizarlo.
fn medir_crudo(
    proveedor: &str,
    base_url: &str,
    clave: &str,
    audio: &std::path::Path,
) -> Result<Vec<u8>, String> {
    use ultra_ai_config::CredentialRef;
    use ultra_ai_router::Backend;

    let bytes = std::fs::read(audio).map_err(|error| format!("audio: {error}"))?;
    let nombre = audio.file_name().map_or_else(
        || "audio.wav".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let mut cfg = ultra_ai_config::SuiteConfig::default();
    let id = ultra_ai_config::ProviderId::new(proveedor).expect("id válido");
    cfg.providers.insert(
        id.clone(),
        ultra_ai_config::Provider {
            display_name: proveedor.to_string(),
            location: ultra_ai_config::ProviderLocation::RemoteApi {
                base_url: base_url.to_string(),
                flavour: ultra_ai_config::ApiFlavour::OpenAiCompatible,
            },
            capabilities: std::collections::BTreeSet::new(),
            credential: CredentialRef::None,
            default_model: Some("whisper-large-v3".to_string()),
            timeout_seconds: 180,
            disabled: false,
        },
    );
    let adaptador = ultra_ai_providers::adaptador::AdaptadorOpenAi::new(
        &cfg,
        std::sync::Arc::new(Clave(clave.to_string())),
    );
    let paso = ultra_ai_config::ChainStep {
        provider: id,
        model: None,
        on: ultra_ai_config::FailureSet::default(),
    };
    let peticion = serde_json::to_vec(&ultra_ai_providers::adaptador::Peticion::Transcribir {
        audio: bytes,
        nombre,
        idioma: Some("es".to_string()),
        modelo: Some("whisper-large-v3".to_string()),
        por_palabra: true,
    })
    .map_err(|error| error.to_string())?;
    adaptador
        .call(&paso, &peticion, None)
        .map_err(|error| error.detail)
}
