//! Proveedores: de dónde sale la inferencia y cómo se referencia su credencial.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::capability::Capability;

/// Identificador de un proveedor dentro de la configuración.
///
/// Es una cadena y no un enumerado a propósito: un proveedor nuevo es una entrada
/// de configuración, no una versión nueva del programa.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProviderId(String);

impl ProviderId {
    /// Crea un identificador. Devuelve `None` si viene vacío o solo con espacios,
    /// porque un identificador en blanco no se puede nombrar ni diagnosticar.
    #[must_use]
    pub fn new(valor: impl Into<String>) -> Option<Self> {
        let valor = valor.into();
        let limpio = valor.trim();
        if limpio.is_empty() {
            return None;
        }
        // Mismo juego de caracteres que el identificador de una aplicación: este nombre
        // va en el fichero de configuración, en los mensajes de error y en la línea de
        // órdenes, y un espacio en medio lo vuelve inservible para las tres cosas.
        let valido = limpio
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
        if !valido {
            return None;
        }
        Some(Self(limpio.to_string()))
    }

    /// El identificador como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ProviderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Forma de la API de un proveedor remoto.
///
/// Existe porque «compatible con OpenAI» es una familia entera: casi todos los
/// servicios autoalojados hablan su dialecto, y sin esta pista habría que elegir a
/// mano el adaptador de cada uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApiFlavour {
    /// El dialecto de OpenAI, que es el que hablan casi todos.
    ///
    /// Incluye a los proveedores que lo imitan, y por eso no tienen entrada propia:
    /// **Groq** y **Mistral** se usan por aquí. Groq lo dice en su documentación —«we
    /// designed Groq API to be mostly compatible with OpenAI's client libraries»— y ofrece
    /// el mismo esquema en `/openai/v1`; Mistral documenta «OpenAI compatibility» para las
    /// peticiones de conversación. Sus diferencias están en funciones de más (endpoints
    /// propios, parámetros suyos), no en la forma del mensaje que se envía, que es lo único
    /// que este campo decide.
    ///
    /// Antes había una entrada por cada uno, y no valía de nada: **ningún sitio del código
    /// las distinguía**. Eran una promesa que el código no cumplía, y en el desplegable se
    /// veían como tres formas de decir lo mismo. Lo que separa a dos proveedores aquí es su
    /// dirección base, su credencial y sus modelos, no esto.
    #[serde(alias = "groq", alias = "mistral")]
    OpenAiCompatible,
    /// La API de Anthropic.
    Anthropic,
    /// La API de Google.
    Google,
}

/// Motor de ejecución local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocalRuntime {
    /// Whisper en esta máquina.
    Whisper,
    /// Un servidor de inferencia local (llama.cpp, vLLM y similares).
    LocalServer,
}

/// Si los pesos están o no.
///
/// Un proveedor local sin pesos no debe estar disponible, pero tampoco debe borrar
/// la entrada: el usuario tiene que poder ver **por qué** no se usa y descargarlos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WeightsState {
    /// Los pesos están y se puede ejecutar.
    Ready,
    /// Faltan los pesos, y hasta que estén este proveedor no cuenta.
    Missing,
    /// Los pesos están en un camino que no se ha podido comprobar.
    Unknown,
}

/// La carpeta del motor, a partir de la ruta de su ejecutable.
///
/// Devuelve `None` si lo que se dio es un nombre suelto —el motor buscado en el PATH— o una
/// ruta sin carpeta: de ahí no se puede deducir dónde están sus modelos, y suponer la carpeta
/// actual sería inventarse una ruta que después no aparece por ninguna parte.
///
/// Es libre y no un método para que la use también quien tiene la ruta del ejecutable pero no una
/// `ProviderLocation` a mano: el proveedor local resuelve `--model` desde el ejecutable que
/// **va a lanzar**, que es el que de verdad importa.
#[must_use]
pub fn carpeta_del_motor(motor: &Path) -> Option<PathBuf> {
    motor
        .parent()
        .filter(|carpeta| !carpeta.as_os_str().is_empty())
        .map(Path::to_path_buf)
}

/// Donde viven los modelos de un motor, a partir de la ruta de su ejecutable.
///
/// `None` en los mismos casos que `carpeta_del_motor`: sin carpeta no hay nada de lo que
/// colgar los pesos.
#[must_use]
pub fn carpeta_de_modelos_del_motor(motor: &Path) -> Option<PathBuf> {
    carpeta_del_motor(motor).map(|carpeta| carpeta.join(CARPETA_DE_MODELOS))
}

/// El fichero de un modelo, a partir de la ruta del ejecutable del motor.
///
/// Es lo que se le pasa a whisper-cli con `--model`: sin esto el motor usa su valor por defecto
/// —`models/ggml-base.en.bin`, **solo inglés** y relativo a donde se ejecute—, que no es lo que
/// nadie ha pedido y falla de una forma que no dice por qué.
#[must_use]
pub fn archivo_del_modelo_del_motor(motor: &Path, id: &str) -> Option<PathBuf> {
    carpeta_de_modelos_del_motor(motor).map(|carpeta| carpeta.join(fichero_del_modelo(id)))
}

/// La carpeta de modelos que Whisper busca junto a su motor.
///
/// Es una constante y no una cadena suelta por un motivo medido: el valor por defecto de
/// `--model` en whisper-cli es `models/ggml-base.en.bin`, **relativo a donde se ejecute**, así
/// que «models» es la convención del motor y no una elección nuestra. Ver
/// `ProviderLocation::carpeta_de_modelos`.
pub const CARPETA_DE_MODELOS: &str = "models";

/// El nombre del fichero de un modelo, tal y como lo nombra whisper.cpp.
///
///
/// Uno solo para los dos lados, y esa es la razón de que viva aquí: **la aplicación lo descarga y
/// el servicio lo ejecuta**, así que si cada uno construyera el nombre por su cuenta, el día que
/// uno cambiara el motor no encontraría lo que el otro bajó y el síntoma sería «no hay modelo»
/// con el modelo delante.
#[must_use]
pub fn fichero_del_modelo(id: &str) -> String {
    format!("ggml-{id}.bin")
}

/// Dónde se ejecuta. Los tres casos que pide la suite, y son excluyentes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "where")]
pub enum ProviderLocation {
    /// Una API remota por HTTP.
    RemoteApi {
        base_url: String,
        flavour: ApiFlavour,
    },
    /// En esta máquina. No obliga a tener pesos si el usuario elige la nube.
    Local {
        runtime: LocalRuntime,
        weights: WeightsState,
        /// El ejecutable del motor, si el usuario ha dicho cuál es.
        ///
        /// Es **opcional** y no se escribe cuando falta: una configuración sin él tiene que
        /// seguir leyéndose —las de antes no lo traían— y entonces el motor se busca junto a la
        /// aplicación y en el PATH, que es como venía funcionando.
        ///
        /// De aquí sale algo más que el ejecutable: **la carpeta de modelos cuelga de la suya**,
        /// que es la convención de whisper.cpp. Ver carpeta_de_modelos.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        program: Option<PathBuf>,
    },
    /// Una GPU remota o serverless (Modal y similares) por HTTP.
    RemoteGpu {
        endpoint: String,
        /// Cuánto puede tardar en arrancar en frío, para no contarlo como caída.
        cold_start_seconds: Option<u32>,
    },
}

impl ProviderLocation {
    /// La carpeta del motor local, si se ha dicho dónde está.
    ///
    /// Devuelve `None` cuando no es un motor local, cuando no se ha fijado el ejecutable, o
    /// cuando lo que se fijó es un nombre suelto sin carpeta —`whisper-cli`, buscado en el
    /// PATH—: de un nombre así no se puede deducir dónde poner los modelos, y suponer «la carpeta
    /// actual» sería inventarse una ruta que luego no aparece por ninguna parte.
    #[must_use]
    pub fn carpeta_del_motor(&self) -> Option<PathBuf> {
        let Self::Local {
            program: Some(programa),
            ..
        } = self
        else {
            return None;
        };

        carpeta_del_motor(programa)
    }

    /// El ejecutable del motor, si la configuración lo dice.
    ///
    /// Es lo que eligió el usuario en la ventana de ajustes, y manda sobre lo que la aplicación
    /// encuentre por su cuenta: si alguien ha dicho dónde está su Whisper, buscar otro por ahí
    /// sería hacerle caso a medias.
    #[must_use]
    pub fn programa_del_motor(&self) -> Option<PathBuf> {
        match self {
            Self::Local { program, .. } => program.clone(),
            _ => None,
        }
    }

    /// Donde viven los modelos de este motor local.
    ///
    /// Junto al motor y no en los datos de la aplicación, por dos razones: es la convención de
    /// whisper.cpp —su `--model` por defecto ya es relativo a la carpeta desde la que se
    /// ejecuta—, y así los modelos viajan con el motor que los usa. Medido el 13 de diciembre de
    /// 2026: los 2,9 GB del Large v3 estaban en el disco del sistema mientras el motor vivía en
    /// otro, que es exactamente lo que no se quiere.
    #[must_use]
    pub fn carpeta_de_modelos(&self) -> Option<PathBuf> {
        self.carpeta_del_motor()
            .map(|motor| motor.join(CARPETA_DE_MODELOS))
    }

    /// El fichero de un modelo concreto, si este proveedor tiene motor local con carpeta.
    #[must_use]
    pub fn archivo_del_modelo(&self, id: &str) -> Option<PathBuf> {
        self.carpeta_de_modelos()
            .map(|carpeta| carpeta.join(fichero_del_modelo(id)))
    }

    /// Si esta ubicación puede atenderse ahora mismo.
    ///
    /// Un proveedor local sin pesos **no** está listo: incluirlo en una cadena haría
    /// que cada petición fallara al llegar, después de gastar el intento.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        match self {
            Self::RemoteApi { .. } | Self::RemoteGpu { .. } => true,
            Self::Local { weights, .. } => !matches!(weights, WeightsState::Missing),
        }
    }
}

/// Una credencial se **referencia**, no se copia.
///
/// Es una decisión de seguridad, no de estilo: el fichero de configuración se
/// comparte, se versiona, se adjunta a un informe de fallo y acaba en una captura
/// de pantalla. Una clave dentro de él está perdida. Aquí solo viaja **dónde está**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "from")]
pub enum CredentialRef {
    /// Una variable de entorno.
    EnvVar { name: String },
    /// El almacén de credenciales del sistema, por nombre de entrada.
    Keyring { entry: String },
    /// Sin credencial: los servicios locales no la piden.
    None,
}

/// Un proveedor con lo que sabe hacer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    /// Nombre para el diagnóstico.
    pub display_name: String,
    /// Dónde se ejecuta.
    pub location: ProviderLocation,
    /// Qué capacidades cubre. Es lo que filtra las cadenas.
    pub capabilities: BTreeSet<Capability>,
    /// De dónde sale la credencial.
    pub credential: CredentialRef,
    /// Modelo por defecto, si el proveedor lo necesita.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
    /// Segundos antes de considerar que la petición se ha perdido.
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u32,
    /// Si está desactivado a mano, no entra en ninguna cadena.
    #[serde(default)]
    pub disabled: bool,
}

/// Treinta segundos: por debajo, una transcripción larga se corta sola.
#[must_use]
pub fn default_timeout_seconds() -> u32 {
    30
}

impl Provider {
    /// Si puede atender esta capacidad ahora mismo.
    #[must_use]
    pub fn serves(&self, capability: &Capability) -> bool {
        !self.disabled && self.location.is_ready() && self.capabilities.contains(capability)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn proveedor(ubicacion: ProviderLocation, capacidad: Capability) -> Provider {
        Provider {
            display_name: "de prueba".to_string(),
            location: ubicacion,
            capabilities: BTreeSet::from([capacidad]),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: default_timeout_seconds(),
            disabled: false,
        }
    }

    #[test]
    fn un_identificador_en_blanco_no_vale() {
        assert!(ProviderId::new("  ").is_none());
        assert!(ProviderId::new("").is_none());
    }

    #[test]
    fn un_identificador_con_espacios_o_barras_no_vale() {
        // Va en el fichero de configuración, en los mensajes y en la línea de órdenes: un
        // espacio en medio lo rompe para las tres.
        assert!(ProviderId::new("con espacios").is_none());
        assert!(ProviderId::new("con/barras").is_none());
        assert!(ProviderId::new("groq-principal").is_some());
        assert!(ProviderId::new("modal.europa").is_some());
        assert_eq!(
            ProviderId::new(" groq ").map(|p| p.as_str().to_string()),
            Some("groq".to_string())
        );
    }

    #[test]
    fn un_local_sin_pesos_no_sirve() {
        // Este es el caso que evita gastar el intento: está en la configuración, se
        // ve, y no se elige hasta que los pesos estén.
        let capacidad = Capability::TextGeneration;
        let sin_pesos = proveedor(
            ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Missing,
                program: None,
            },
            capacidad.clone(),
        );
        assert!(!sin_pesos.serves(&capacidad));

        let con_pesos = proveedor(
            ProviderLocation::Local {
                runtime: LocalRuntime::Whisper,
                weights: WeightsState::Ready,
                program: None,
            },
            capacidad.clone(),
        );
        assert!(con_pesos.serves(&capacidad));
    }

    #[test]
    fn un_proveedor_desactivado_no_sirve_aunque_este_listo() {
        let capacidad = Capability::Embeddings;
        let mut p = proveedor(
            ProviderLocation::RemoteApi {
                base_url: "https://ejemplo.invalido".to_string(),
                flavour: ApiFlavour::OpenAiCompatible,
            },
            capacidad.clone(),
        );
        assert!(p.serves(&capacidad));
        p.disabled = true;
        assert!(!p.serves(&capacidad));
    }

    #[test]
    fn los_modelos_de_un_motor_local_viven_junto_al_motor() {
        // La decisión, medida: el `--model` por defecto de whisper-cli es
        // `models/ggml-base.en.bin`, **relativo a donde se ejecute**. Así que los pesos van con
        // el motor que los usa, no en los datos de la aplicación, que es donde estaban —2,9 GB
        // en el disco del sistema con el motor en otro—.
        let ubicacion = ProviderLocation::Local {
            runtime: LocalRuntime::Whisper,
            weights: WeightsState::Ready,
            program: Some(PathBuf::from("G:/motor/whisper-cli.exe")),
        };
        assert_eq!(
            ubicacion.carpeta_del_motor(),
            Some(PathBuf::from("G:/motor"))
        );
        assert_eq!(
            ubicacion.carpeta_de_modelos(),
            Some(PathBuf::from("G:/motor/models"))
        );
        assert_eq!(
            ubicacion.archivo_del_modelo("large-v3"),
            Some(PathBuf::from("G:/motor/models/ggml-large-v3.bin"))
        );
    }

    #[test]
    fn sin_motor_no_se_inventa_donde_estan_los_modelos() {
        // `None` es «no se sabe», y quien llama tiene que caer en el sitio de siempre. Inventarse
        // una carpeta relativa daría una ruta que después no aparece por ninguna parte, que es
        // peor que no tenerla.
        let sin_ruta = ProviderLocation::Local {
            runtime: LocalRuntime::Whisper,
            weights: WeightsState::Ready,
            program: None,
        };
        assert_eq!(sin_ruta.carpeta_de_modelos(), None);
        assert_eq!(sin_ruta.archivo_del_modelo("base"), None);

        // Y un nombre suelto —buscado en el PATH— tampoco tiene carpeta de la que colgar nada.
        let sin_carpeta = ProviderLocation::Local {
            runtime: LocalRuntime::Whisper,
            weights: WeightsState::Ready,
            program: Some(PathBuf::from("whisper-cli")),
        };
        assert_eq!(sin_carpeta.carpeta_del_motor(), None);
        assert_eq!(sin_carpeta.carpeta_de_modelos(), None);
    }

    #[test]
    fn un_local_sin_ruta_sigue_leyendose_y_no_se_escribe_al_guardar() {
        // Compatibilidad: las configuraciones que ya existen no traen `program`. Tienen que
        // seguir cargando, y cuando no está no se escribe, para que el fichero no se llene de
        // campos vacíos.
        #[derive(Debug, Serialize, Deserialize)]
        struct Envoltorio {
            location: ProviderLocation,
        }

        let toml = r#"
            [location]
            where = "local"
            runtime = "whisper"
            weights = "ready"
        "#;
        let envuelto: Envoltorio = toml::from_str(toml).expect("se lee sin el campo");
        assert!(matches!(
            envuelto.location,
            ProviderLocation::Local { program: None, .. }
        ));

        let texto = toml::to_string(&envuelto).expect("se escribe");
        assert!(
            !texto.contains("program"),
            "no se escribe lo que no hay: {texto}"
        );
    }
}
