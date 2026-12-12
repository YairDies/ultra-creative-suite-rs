//! El canal local entre una aplicación y el servicio.
//!
//! # La topología, y por qué es esta
//!
//! `slotbus` se presenta como **hub/worker**: quien pregunta crea la región de memoria
//! (`SlotBus::create`) y **la posee**, y quien responde la abre (`SlotWorker::open`).
//! Su documentación lo dice sin rodeos: «Create one `SlotBus` per connected worker. It
//! owns the SHM control region and named events». No hay un `open` del lado que
//! pregunta, así que **dos aplicaciones no pueden compartir una región**: la segunda
//! que llamara a `create` sobre un nombre ya tomado lo adoptaría, y las dos creerían
//! poseerlo.
//!
//! Por eso la única topología segura con esta biblioteca es **un canal por aplicación**,
//! con el nombre derivado del identificador:
//!
//! ```text
//! ultra-captions ──(crea la región «ultra-ai.ultra-captions»)──┐
//! ultra-doblaje  ──(crea la región «ultra-ai.ultra-doblaje»)───┤
//! …                                                           ├─► el daemon abre un
//!                                                             │   worker por cada una
//!                                                             ┘
//! ```
//!
//! Es más regiones que un canal único, y es el precio de no depender de un
//! comportamiento no documentado. Las ocho aplicaciones caben de sobra: cada canal
//! lleva 32 peticiones en vuelo.
//!
//! # El aviso que hay que leer antes de encender la feature
//!
//! **Medido en este equipo (Windows, Rust 1.95):** con `slotbus 0.2.1` enlazado, el
//! binario de pruebas de este crate termina con `STATUS_ACCESS_VIOLATION`
//! (`0xc0000005`) **antes de ejecutar la primera prueba**, y las pruebas de este crate
//! no llaman a la biblioteca: prueban el plan de canales, que es lógica pura. Es un
//! fallo de carga/enlace, no de uso.
//!
//! Por eso la feature `slotbus` está **apagada por defecto** y esto no se disimula: el
//! andamiaje compila y se prueba sin ella, y el día que se integre el transporte hay que
//! resolver primero esto. `TODO(bus)` Reproducirlo y acotarlo: probar la misma versión
//! en Linux, mirar si es el script de construcción o la carga de `shared_memory`, y
//! subir el caso al proyecto. Con la feature encendida, `Channel::create` ya llama a la
//! API real (`SlotBusConfig::builder().name(..).build()` + `SlotBus::create`), que es
//! lo único que se ha podido comprobar de ella: que la firma es la que dice su
//! documentación.
//!
//! # Una pega conocida de la biblioteca, que hay que contar
//!
//! En Unix, una región con nombre solo desaparece con un cierre limpio: si el proceso
//! muere de golpe, la entrada se queda en `/dev/shm` y el siguiente arranque puede
//! adoptar un objeto del tamaño del anterior. En Windows `slotbus` la recupera. Por eso
//! el daemon cerraría sus canales al salir, y por eso esto se documenta: un
//! `rm /dev/shm/slotbus-*` es el remedio, y sin saberlo parece un fallo aleatorio.
use ultra_ai_config::{AppId, AppRegistry, SuiteConfig};

pub mod inferencia;
pub mod native;
pub mod respuesta;
pub mod servicio;
/// Nombre de una región de memoria compartida.
///
/// Se construye solo a partir de un [`AppId`] ya validado, así que no puede llegar
/// aquí un nombre que la biblioteca de IPC vaya a rechazar.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelName(String);
impl ChannelName {
    /// El canal de una aplicación.
    #[must_use]
    pub fn for_app(id: &AppId) -> Self {
        Self(AppRegistry::bus_name(id))
    }

    /// El nombre tal cual.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Display for ChannelName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
/// Qué canales hay que abrir para una configuración, en orden estable.
///
/// Pura y probada a propósito: es la decisión de topología escrita en código, y no
/// depende de que la biblioteca de memoria compartida funcione para poder revisarse.
#[must_use]
pub fn channel_plan(config: &SuiteConfig) -> Vec<ChannelName> {
    let mut canales: Vec<ChannelName> = config
        .apps
        .active()
        .map(|(id, _)| ChannelName::for_app(id))
        .collect();

    // El canal de la ventana de configuración se abre **siempre**, aunque no esté en el
    // catálogo de aplicaciones, y no por comodidad: esa ventana no consume capacidades, así
    // que no tiene ficha de aplicación, pero sí necesita hablar con el servicio —es la que le
    // pide que recargue la configuración—. Dejándolo a lo que hubiera en el catálogo, el
    // canal no existiría en una instalación normal y la recarga no tendría por dónde pedirse.
    if let Some(id) = AppId::new(ultra_ai_proto::APP_AJUSTES) {
        let canal = ChannelName::for_app(&id);
        if !canales.contains(&canal) {
            canales.push(canal);
        }
    }

    canales
}
/// Lo que puede fallar al abrir un canal.
#[derive(Debug, thiserror::Error)]
pub enum BusError {
    /// La región todavía no existe: la aplicación no ha arrancado.
    ///
    /// **No es un error de verdad**, y por eso es una variante propia: un daemon que
    /// empieza antes que las aplicaciones tiene que poder esperar sin gritar.
    #[error("el canal «{canal}» todavía no existe")]
    NotYetAvailable {
        /// Canal que falta.
        canal: String,
    },
    /// La biblioteca de memoria compartida falló al crear el canal.
    #[error("no se pudo abrir el canal «{canal}»: {origen}")]
    Open {
        /// Canal.
        canal: String,
        /// Motivo.
        origen: String,
    },
    /// El transporte no está compilado en este binario.
    #[error("este binario se compiló sin el transporte de memoria compartida")]
    TransportNotBuilt,
    /// El otro lado cortó o mandó algo que no se entiende.
    #[error("el canal falló: {detalle}")]
    Protocol {
        /// Qué pasó.
        detalle: String,
    },
}
/// Crea la región de un canal.
///
/// # Errors
///
/// Con la feature `slotbus` apagada devuelve [`BusError::TransportNotBuilt`], que
/// dice exactamente lo que pasa. Con la feature encendida, [`BusError::Open`] si la
/// biblioteca no puede crear la región.
#[cfg(feature = "slotbus")]
pub fn create_channel(name: ChannelName) -> Result<Channel, BusError> {
    let config = slotbus::SlotBusConfig::builder()
        .name(name.as_str())
        .build();

    let bus = slotbus::SlotBus::create(config).map_err(|origen| BusError::Open {
        canal: name.to_string(),
        origen: origen.to_string(),
    })?;

    // El vigilante de respuestas se arranca UNA vez, después de crear el bus: es quien
    // lee los huecos terminados y despierta a quien espera.
    bus.start_response_watcher();

    Ok(Channel { name, bus })
}

/// Crea la región de un canal.
///
/// # Errors
///
/// Siempre [`BusError::TransportNotBuilt`]: este binario se compiló sin el transporte.
#[cfg(not(feature = "slotbus"))]
pub fn create_channel(_name: ChannelName) -> Result<Channel, BusError> {
    Err(BusError::TransportNotBuilt)
}

/// Un canal ya creado.
///
/// Envuelve el bus de `slotbus` para que ni el daemon ni, mucho menos, las
/// aplicaciones dependan de su tipo.
#[derive(Debug)]
pub struct Channel {
    name: ChannelName,
    #[cfg(feature = "slotbus")]
    bus: slotbus::SlotBus,
}
impl Channel {
    /// Cómo se llama su región.
    #[must_use]
    pub fn name(&self) -> &ChannelName {
        &self.name
    }

    /// El nombre real de la región, tal como lo resolvió la biblioteca.
    ///
    /// Sin el transporte compilado devuelve el nombre lógico, que es lo que se puede
    /// decir sin la biblioteca.
    #[must_use]
    pub fn region_name(&self) -> String {
        #[cfg(feature = "slotbus")]
        {
            self.bus.region_name()
        }
        #[cfg(not(feature = "slotbus"))]
        {
            self.name.to_string()
        }
    }
}

/// Pide al servicio que abra su ventana de configuración.
///
/// Vive aquí, y no en cada interfaz, porque es exactamente lo mismo para las ocho
/// aplicaciones de la suite: resolver el canal, mandar el sobre y quedarse con la
/// respuesta. Lo único que cambia es el identificador de quien pregunta.
///
/// # Errors
///
/// Devuelve el motivo ya en palabras si el servicio no está levantado o no pudo abrir la
/// ventana. **Que no esté no es un fallo de la aplicación**: en un escritorio recién
/// encendido es lo normal, y quien llama debe contarlo y seguir.
pub fn abrir_configuracion(app_id: &str) -> Result<String, String> {
    let canal = canal_de(app_id)?;
    let mut cliente = native::Client::connect(&canal)
        .map_err(|error| format!("el servicio de IA no está disponible ({error})"))?;

    let respuesta = cliente
        .request(&ultra_ai_proto::Envelope::post(
            ultra_ai_proto::rutas::ABRIR_AJUSTES,
            Vec::new(),
        ))
        .map_err(|error| format!("el servicio no contestó: {error}"))?;

    let cuerpo = String::from_utf8_lossy(&respuesta.body).to_string();
    if respuesta.method == "200" {
        Ok(cuerpo)
    } else {
        Err(cuerpo)
    }
}

/// El canal de una aplicación, a partir de su identificador.
///
/// Se valida aquí y no se deja pasar como texto suelto: un identificador inválido daría un
/// nombre de canal que el sistema rechaza, y el fallo aparecería lejos de su causa.
fn canal_de(app_id: &str) -> Result<ChannelName, String> {
    let id = AppId::new(app_id).ok_or("el identificador de la aplicación no vale")?;
    Ok(ChannelName::for_app(&id))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ultra_ai_config::{AppId, AppRecord};
    fn id(valor: &str) -> AppId {
        AppId::new(valor).expect("identificador de prueba válido")
    }
    #[test]
    fn el_plan_tiene_un_canal_por_aplicacion_y_no_uno_compartido() {
        // Es la decisión de topología: si esto pasara a ser un canal único, dos
        // aplicaciones acabarían creyendo que poseen la misma región.
        let mut cfg = SuiteConfig::default();
        cfg.apps
            .register(id("ultra-captions"), AppRecord::new("Ultra Captions"));
        cfg.apps
            .register(id("ultra-doblaje"), AppRecord::new("Ultra Doblaje"));

        let plan = channel_plan(&cfg);
        // Dos aplicaciones más el canal de la ventana de configuración, que se abre siempre.
        assert_eq!(plan.len(), 3);
        let canales: std::collections::BTreeSet<&str> =
            plan.iter().map(ChannelName::as_str).collect();
        assert_eq!(canales.len(), 3, "ninguno se repite");
        assert!(
            canales.iter().all(|canal| canal.starts_with("ultra-ai.")),
            "todos llevan el prefijo del bus: {canales:?}"
        );
    }

    #[test]
    fn el_canal_de_la_ventana_de_configuracion_se_abre_siempre() {
        // La ventana de ajustes no está en el catálogo de aplicaciones —no consume
        // capacidades—, pero es la que le pide al servicio que recargue. Si su canal
        // dependiera del catálogo, en una instalación normal no existiría y la recarga no
        // tendría por dónde pedirse.
        let plan = channel_plan(&SuiteConfig::default());
        let esperado = ChannelName::for_app(&id(ultra_ai_proto::APP_AJUSTES));
        assert!(
            plan.contains(&esperado),
            "falta el canal de ajustes en {plan:?}"
        );
    }

    #[test]
    fn el_canal_de_ajustes_no_se_duplica_si_la_ventana_esta_en_el_catalogo() {
        // Un usuario podría tenerla dada de alta a mano. Dos veces el mismo canal sería un
        // error al abrirlo, así que se comprueba que no se repite.
        let mut cfg = SuiteConfig::default();
        cfg.apps
            .register(id(ultra_ai_proto::APP_AJUSTES), AppRecord::new("Ajustes"));
        let plan = channel_plan(&cfg);
        assert_eq!(plan.len(), 1);
    }

    #[test]
    fn el_plan_no_depende_del_orden_de_alta() {
        let mut uno = SuiteConfig::default();
        uno.apps.register(id("a"), AppRecord::new("A"));
        uno.apps.register(id("b"), AppRecord::new("B"));

        let mut otro = SuiteConfig::default();
        otro.apps.register(id("b"), AppRecord::new("B"));
        otro.apps.register(id("a"), AppRecord::new("A"));

        assert_eq!(channel_plan(&uno), channel_plan(&otro));
    }

    #[test]
    fn sin_aplicaciones_solo_queda_el_canal_de_la_ventana() {
        // Un daemon recién instalado no tiene aplicaciones en el catálogo, y eso no es un
        // error. Lo único que abre es el canal de la ventana de configuración, para poder
        // atenderla cuando alguien la abra.
        let plan = channel_plan(&SuiteConfig::default());
        assert_eq!(plan.len(), 1, "solo el de ajustes: {plan:?}");
        assert_eq!(
            plan[0],
            ChannelName::for_app(&id(ultra_ai_proto::APP_AJUSTES))
        );
    }

    #[test]
    fn una_aplicacion_desactivada_no_tiene_canal() {
        let mut cfg = SuiteConfig::default();
        let mut record = AppRecord::new("Ultra Captions");
        record.disabled = true;
        cfg.apps.register(id("ultra-captions"), record);
        // Desactivarla quita SU canal; el de la ventana de configuración no es suyo y sigue.
        let plan = channel_plan(&cfg);
        assert_eq!(plan.len(), 1, "{plan:?}");
        assert!(
            !plan.contains(&ChannelName::for_app(&id("ultra-captions"))),
            "una aplicación desactivada no puede tener canal"
        );
    }
}
