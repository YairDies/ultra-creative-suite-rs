//! Lo que la interfaz edita, sin interfaz.
//!
//! Todo lo que hace la ventana de configuración está aquí como operaciones sobre la
//! configuración, y por eso se puede probar sin abrir una ventana: reordenar la cadena,
//! añadir o quitar un escalón, dar de alta un proveedor, cambiar de idioma y guardar.
//!
//! La regla que atraviesa todo el módulo: **la configuración nunca lleva secretos**, solo
//! referencias (variable de entorno o almacén del sistema). No es una convención de
//! estilo: ese fichero se comparte, se versiona y acaba en una captura de pantalla.
use std::path::{Path, PathBuf};
use ultra_ai_capabilities::{
    Capability as DiscoveryCapability, DiscoveryReport, Tri, model_capabilities_from_report,
};
use ultra_ai_config::{
    ApiFlavour, AppId, Capability, ChainStep, CredentialRef, FailureSet, FallbackChain, Provider,
    ProviderId, ProviderLocation, SuiteConfig, TimestampNeed, WeightsState, satisface,
};

use ultra_i18n::Language;

/// Donde van los modelos para una ruta de motor concreta.
///
/// Es libre, y no un método de Ajustes, porque la ventana tiene que poder preguntarlo por lo que
/// **hay escrito en el campo**, que todavía no es configuración: el usuario cambia la ruta del
/// motor y la lista de modelos tiene que cambiar con ella, sin esperar a guardar.
///
/// Junto al motor cuando se sabe cuál es —es donde whisper.cpp los busca— y en los datos de la
/// aplicación cuando todavía no se ha elegido ninguno. Si no se puede saber ni una cosa ni la
/// otra, devuelve una ruta vacía: no existe, todo saldrá «pendiente de descarga» y el botón dirá
/// por qué al intentarlo. Es mejor que entrar en pánico por algo que el usuario no puede
/// arreglar desde esta ventana.
#[must_use]
pub fn carpeta_de_modelos_para(motor: Option<&Path>) -> PathBuf {
    ultra_tools::ubicacion::carpeta_de_modelos(motor).unwrap_or_default()
}
/// Lo que puede salir mal al editar.
#[derive(Debug, thiserror::Error)]
pub enum ErrorDeEdicion {
    /// El proveedor no existe.
    #[error("no hay ningún proveedor «{0}»")]
    ProveedorDesconocido(String),
    /// El escalón que se quiere mover no está.
    #[error("la cadena de «{capacidad}» no tiene un escalón en la posición {posicion}")]
    EscalonFuera {
        /// Capacidad de la cadena.
        capacidad: String,
        /// Posición pedida.
        posicion: usize,
    },
    /// Un identificador que no vale como nombre.
    #[error("el identificador «{0}» no vale: usa letras, números, punto, guion o guion bajo")]
    IdentificadorInvalido(String),
    /// La configuración quedaría incoherente.
    #[error("la configuración quedaría mal: {0}")]
    Incoherente(String),
}
/// Qué habilidad está elegida en la sección de la cadena por habilidad.
///
/// Es estado de **vista**, no de configuración: no viaja a `SuiteConfig` porque no hay nada
/// que persistir. Al volver a abrir se elige la primera habilidad que tenga algo, y eso se
/// decide en [`Ajustes::nuevo`], que es quien ve la configuración.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoCadenas {
    /// La habilidad activa.
    pub habilidad: Capability,
}

impl Default for EstadoCadenas {
    fn default() -> Self {
        Self {
            habilidad: habilidad_por_defecto(),
        }
    }
}

/// La habilidad que se elige cuando no hay nada configurado.
#[must_use]
fn habilidad_por_defecto() -> Capability {
    Capability::SpeechToText {
        timestamps: TimestampNeed::None,
    }
}

/// Las habilidades que la ventana puede ofrecer, en orden de presentación.
///
/// Se enumeran a mano porque `Capability` lleva datos: un `SpeechToText` con marcas por
/// palabra y otro sin ellas son capacidades distintas, y no se pueden generar desde un
/// enumerado. El orden es el de menos a más exigente dentro de cada familia, que es el que
/// hace legible el desplegable.
#[must_use]
pub fn habilidades_candidatas() -> Vec<Capability> {
    vec![
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        },
        Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        },
        Capability::SpeechToText {
            timestamps: TimestampNeed::None,
        },
        Capability::TextGeneration,
        Capability::TextToSpeech {
            voice_cloning: false,
        },
        Capability::TextToSpeech {
            voice_cloning: true,
        },
        Capability::ImageUnderstanding,
        Capability::VideoUnderstanding { max_minutes: None },
        Capability::Embeddings,
        // Al final, despues de las de texto: traducir es un trabajo de texto con un formato y un
        // estilo, y se lee mejor junto a las demas de texto que al principio de la lista.
        Capability::Translation,
    ]
}

/// Si algún modelo descubierto puede atender esta habilidad.
///
/// Se pregunta **sin** descontar los que ya están en la cadena: si el único modelo que la
/// atiende ya está puesto, la habilidad tiene que seguir apareciendo en el desplegable. Es
/// la diferencia entre «no hay nada que ofrecer» y «ya está todo puesto».
#[must_use]
fn hay_modelos_para(config: &SuiteConfig, habilidad: &Capability) -> bool {
    config.model_capabilities.values().any(|por_modelo| {
        por_modelo
            .values()
            .any(|caps| caps.iter().any(|c| satisface(c, habilidad)))
    })
}

/// Las habilidades que tienen algo que enseñar: modelos, cadena, o las dos cosas.
///
/// Lo que no tenga ni una cosa ni la otra no se ofrece: un desplegable lleno de opciones
/// vacías obliga a recorrerlas todas para descubrir que ninguna sirve.
#[must_use]
pub fn habilidades_disponibles(config: &SuiteConfig) -> Vec<Capability> {
    let mut lista = habilidades_candidatas();
    // Una cadena para una habilidad que no está en la lista —por ejemplo, un
    // `video-understanding` con tope de minutos— también se ofrece: existe y hay que poder
    // editarla.
    for cadena in &config.chains {
        if !lista.contains(&cadena.capability) {
            lista.push(cadena.capability.clone());
        }
    }
    lista.retain(|habilidad| {
        config.chain_for(habilidad).is_some() || hay_modelos_para(config, habilidad)
    });
    lista
}

/// La habilidad que se enseña al abrir: la primera que tenga algo.
#[must_use]
pub fn primera_habilidad(config: &SuiteConfig) -> Capability {
    habilidades_disponibles(config)
        .into_iter()
        .next()
        .unwrap_or_else(habilidad_por_defecto)
}

/// El estado de la ventana de configuración.
///
/// `PartialEq` no es un capricho: el componente de la ventana de Windows compara la
/// entrada para decidir si hay que volver a pintar, y por eso el tipo tiene que poder
/// compararse.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajustes {
    config: SuiteConfig,
    idioma: Language,
    /// La sección de la cadena por habilidad: qué habilidad se está mirando.
    cadenas: EstadoCadenas,

    /// Modelos cuya traducción quedó **en duda** en el último descubrimiento.
    ///
    /// Va aparte de `model_capabilities` y no se guarda en el fichero: lo que se persiste son
    /// las capacidades **confirmadas**, y un «no se sabe» no lo es. Pero para ofrecer modelos de
    /// traducción sí cuenta, porque un catálogo mudo deja en duda a todos sus modelos y sin esto
    /// la lista de añadir se quedaría vacía en el caso más común: el de un proveedor que solo
    /// publica identificadores.
    traduccion_dudosa: std::collections::BTreeSet<(ProviderId, String)>,
}

impl Ajustes {
    /// Abre la configuración que ya existe.
    #[must_use]
    pub fn nuevo(config: SuiteConfig, idioma: Language) -> Self {
        let mut ajustes = Self {
            config,
            idioma,
            cadenas: EstadoCadenas::default(),
            traduccion_dudosa: std::collections::BTreeSet::new(),
        };
        // Los modelos de un motor local se dan por sabidos **al abrir**, leyéndolos del disco: son
        // los que hay, no los que se descubrieron, y sin esto la sección 3 sale vacía y el motor
        // local no se puede poner en ninguna cadena.
        let _ = ajustes.sembrar_modelos_locales();
        // La habilidad de arranque se elige **mirando la configuración**, y no con un valor fijo:
        // abrir la sección en una habilidad que no tiene nada obliga a cambiar de desplegable
        // antes de poder hacer nada. Y se elige **después** de sembrar, porque la siembra cambia
        // qué habilidades tienen algo que enseñar.
        ajustes.cadenas.habilidad = primera_habilidad(&ajustes.config);
        ajustes
    }

    /// Abre una configuración vacía.
    ///
    /// Es el caso real de la primera vez: no hay fichero, y la ventana tiene que abrirse
    /// igual para que el usuario pueda crear algo. Una interfaz que se niega a abrirse
    /// porque no hay configuración no deja salir del problema.
    #[must_use]
    pub fn en_blanco(idioma: Language) -> Self {
        let config = SuiteConfig::default();
        let cadenas = EstadoCadenas {
            habilidad: primera_habilidad(&config),
        };
        Self {
            config,
            idioma,
            cadenas,
            traduccion_dudosa: std::collections::BTreeSet::new(),
        }
    }

    /// La configuración que se está editando.
    #[must_use]
    pub fn config(&self) -> &SuiteConfig {
        &self.config
    }

    /// El idioma elegido en el desplegable.
    #[must_use]
    pub fn idioma(&self) -> Language {
        self.idioma
    }

    /// Cambia el idioma de la interfaz.
    pub fn elegir_idioma(&mut self, idioma: Language) {
        self.idioma = idioma;
    }

    /// El proveedor local de Whisper, si está en la configuración.
    ///
    /// Se busca **por el motor** y no por su identificador: el usuario puede llamarlo como
    /// quiera —«whisper-local», «mi-whisper»—, y atarse a un nombre haría que renombrarlo dejara
    /// la ruta del ejecutable sin sitio donde ir. Es justo el fallo que se está arreglando: una
    /// ruta que se escribe y se pierde.
    #[must_use]
    pub fn local_de_whisper(&self) -> Option<(&ProviderId, &Provider)> {
        self.config.providers.iter().find(|(_, proveedor)| {
            matches!(
                proveedor.location,
                ProviderLocation::Local {
                    runtime: ultra_ai_config::LocalRuntime::Whisper,
                    ..
                }
            )
        })
    }

    /// La ruta del motor de Whisper, tal y como la dice la configuración.
    #[must_use]
    pub fn ruta_del_motor(&self) -> Option<PathBuf> {
        self.local_de_whisper()?.1.location.programa_del_motor()
    }

    /// Donde van los modelos con la configuración tal como está ahora.
    #[must_use]
    pub fn carpeta_de_modelos(&self) -> PathBuf {
        carpeta_de_modelos_para(self.ruta_del_motor().as_deref())
    }

    /// El modelo que dice el motor local, si dice alguno.
    #[must_use]
    pub fn modelo_del_motor(&self) -> Option<&str> {
        self.local_de_whisper()?.1.default_model.as_deref()
    }

    /// El índice del modelo que debe salir elegido al abrir la ventana.
    ///
    /// En este orden, y el orden importa porque se aprendió midiendo:
    ///
    /// 1. **El que dice la configuración y está descargado**: es lo que el usuario eligió y lo
    ///    que se puede usar ya.
    /// 2. **El primero que esté descargado**: aprovechar lo que hay antes de ofrecer una
    ///    descarga de medio gigabyte.
    /// 3. **El que dice la configuración**, aunque falte: es su elección, y la lista dirá que
    ///    está pendiente de descarga.
    /// 4. El primero del catálogo: el más pequeño, el que funciona en cualquier equipo.
    ///
    /// Sin el paso 1 y el 2, abrir la ventana con el motor sin ruta y guardar dejaba apuntado
    /// **el primero de la lista** —que no está descargado— y el motor local no arrancaba. Pasó de
    /// verdad en la primera prueba con el motor real.
    #[must_use]
    pub fn indice_del_modelo_inicial(&self) -> usize {
        let catalogo = ultra_tools::modelos::catalogo();
        let carpeta = self.carpeta_de_modelos();
        let descargado = |id: &str| ultra_tools::modelos::esta_en_cache(&carpeta, id);
        let posicion = |id: &str, solo_descargados: bool| {
            catalogo
                .iter()
                .position(|modelo| modelo.id == id && (!solo_descargados || descargado(modelo.id)))
        };

        match self.modelo_del_motor() {
            Some(id) => posicion(id, true)
                .or_else(|| catalogo.iter().position(|modelo| descargado(modelo.id)))
                .or_else(|| posicion(id, false))
                .unwrap_or(0),
            None => catalogo
                .iter()
                .position(|modelo| descargado(modelo.id))
                .unwrap_or(0),
        }
    }

    /// Fija la ruta del motor de Whisper.
    ///
    /// # Errors
    ///
    /// Devuelve ErrorDeEdicion::ProveedorDesconocido si no hay ningún proveedor local de
    /// Whisper: sin él no hay dónde guardar la ruta, y callarlo haría que el botón de guardar
    /// pareciera funcionar sin hacer nada.
    pub fn fijar_ruta_del_motor(&mut self, ruta: Option<PathBuf>) -> Result<(), ErrorDeEdicion> {
        let Some(id) = self.local_de_whisper().map(|(id, _)| id.clone()) else {
            return Err(ErrorDeEdicion::ProveedorDesconocido(
                "whisper-local".to_string(),
            ));
        };

        let Some(proveedor) = self.config.providers.get_mut(&id) else {
            return Err(ErrorDeEdicion::ProveedorDesconocido(id.to_string()));
        };
        if let ProviderLocation::Local { program, .. } = &mut proveedor.location {
            *program = ruta;
        }
        // La carpeta de modelos cuelga del ejecutable: al cambiarlo cambia qué modelos hay a la
        // vista, y la sección 3 tiene que decir la verdad del motor nuevo.
        let _ = self.sembrar_modelos_locales();
        Ok(())
    }

    /// Fija el modelo del motor local de Whisper.
    ///
    /// Va al **modelo por defecto del proveedor** y no al escalón de la cadena porque es el
    /// desplegable de la sección de componentes el que lo elige, y esa sección habla del motor:
    /// no de la cadena, que puede tener escalones a varios proveedores. El escalón, cuando dice
    /// un modelo, sigue mandando sobre esto.
    ///
    /// Hace falta porque **el motor no adivina**: su valor por defecto es un fichero solo-inglés
    /// que no descargamos, así que sin esto la transcripción local falla con un mensaje que no
    /// dice que lo que falta es el modelo.
    ///
    /// # Errors
    ///
    /// Como en la ruta: sin proveedor local de Whisper no hay dónde ponerlo.
    pub fn fijar_modelo_del_motor(&mut self, modelo: Option<String>) -> Result<(), ErrorDeEdicion> {
        let Some(id) = self.local_de_whisper().map(|(id, _)| id.clone()) else {
            return Err(ErrorDeEdicion::ProveedorDesconocido(
                "whisper-local".to_string(),
            ));
        };

        let Some(proveedor) = self.config.providers.get_mut(&id) else {
            return Err(ErrorDeEdicion::ProveedorDesconocido(id.to_string()));
        };
        proveedor.default_model = modelo;
        Ok(())
    }

    /// Da de alta o reemplaza un proveedor.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::IdentificadorInvalido`] si el identificador no vale como nombre.
    pub fn guardar_proveedor(
        &mut self,
        id: &str,
        proveedor: Provider,
    ) -> Result<ProviderId, ErrorDeEdicion> {
        let id = ProviderId::new(id)
            .ok_or_else(|| ErrorDeEdicion::IdentificadorInvalido(id.to_string()))?;
        self.config.providers.insert(id.clone(), proveedor);
        // Al dar de alta o reemplazar un proveedor local hay que dejar sus modelos sembrados:
        // puede ser la primera vez que este motor aparece, y la sección 3 solo enseña lo que hay
        // en model_capabilities.
        let _ = self.sembrar_modelos_locales();
        Ok(id)
    }

    /// Aplica el resultado de un descubrimiento al proveedor indicado.
    ///
    /// Es **puro**: no habla con la red, no anuncia y no guarda. Solo deja la configuración
    /// en memoria preparada para que la interfaz decida qué decir y cuándo persistir. Por eso
    /// se puede probar sin ventana y sin servidor.
    ///
    /// Devuelve `false` sin tocar nada si el proveedor ya no está: el descubrimiento corre en
    /// segundo plano y al usuario le da tiempo a borrarlo mientras tanto. No es un error, es
    /// una carrera que se resuelve no escribiendo.
    ///
    /// Si el reporte no trae **ningún modelo con capacidad confirmada**, se borra la entrada
    /// anterior en vez de dejar una vacía: un descubrimiento que no confirmó nada no puede
    /// dejar datos viejos que parezcan de ahora.
    #[must_use]
    pub fn aplicar_descubrimiento(
        &mut self,
        proveedor: &ProviderId,
        reporte: &DiscoveryReport,
    ) -> bool {
        if !self.config.providers.contains_key(proveedor) {
            return false;
        }
        // Los modelos con la traducción en duda se recuerdan aparte, por proveedor: los de este
        // descubrimiento sustituyen a los del anterior, que ya no valen.
        self.traduccion_dudosa
            .retain(|(de_quien, _)| de_quien != proveedor);
        for modelo in &reporte.models {
            if modelo.value(DiscoveryCapability::Translation) == Tri::Unknown {
                self.traduccion_dudosa
                    .insert((proveedor.clone(), modelo.id.clone()));
            }
        }

        let mapa = model_capabilities_from_report(reporte);
        if mapa.is_empty() {
            self.config.model_capabilities.remove(proveedor);
        } else {
            self.config
                .model_capabilities
                .insert(proveedor.clone(), mapa);
        }
        // Lo que acaba de llegar cambia qué habilidades se pueden ofrecer: si la que estaba
        // elegida ya no es una de ellas, se pasa a la primera que sí. Sin esto, la ventana
        // podría estar enseñando una habilidad que ya no está en su propio desplegable.
        self.ajustar_habilidad_activa();
        true
    }

    /// Siembra en `model_capabilities` los modelos que cada proveedor local tiene **descargados**.
    ///
    /// # Por qué hace falta
    ///
    /// La sección 3 saca su lista de `config.model_capabilities`, y eso solo lo escribía el
    /// descubrimiento, que pregunta por la red. Un proveedor local **no tiene red a la que
    /// preguntar**, así que nunca escribía nada: la habilidad no salía en el desplegable y el
    /// motor local no se podía añadir a ninguna cadena. No era un fallo de pintado, era que nadie
    /// lo alimentaba.
    ///
    /// Lo que sí se puede saber de él está en el disco: los modelos del catálogo que están en la
    /// carpeta de modelos de su motor, que son exactamente los que va a encontrar cuando se le
    /// pida transcribir. Ni uno más —ofrecer un modelo sin descargar sería ofrecer algo que falla
    /// al usarlo, y la sección 3 tiene que enseñar solo lo que de verdad se puede usar—.
    ///
    /// La capacidad es **voz con marcas por palabra**, que es lo que da whisper.cpp; `satisface`
    /// deja que ese mismo modelo sirva para pedir líneas o nada, que es la regla de siempre.
    ///
    /// Se llama al abrir, al guardar un proveedor, al cambiar la ruta del motor y al terminar de
    /// descargar o borrar un modelo: los cuatro momentos en los que puede haber cambiado lo que
    /// hay en la carpeta.
    ///
    /// Devuelve si cambió algo, para que quien llama sepa si merece la pena volver a guardar.
    #[must_use]
    pub fn sembrar_modelos_locales(&mut self) -> bool {
        let locales: Vec<(ProviderId, Option<PathBuf>)> = self
            .config
            .providers
            .iter()
            .filter(|(_, proveedor)| {
                matches!(
                    proveedor.location,
                    ProviderLocation::Local {
                        runtime: ultra_ai_config::LocalRuntime::Whisper,
                        ..
                    }
                )
            })
            .map(|(id, proveedor)| (id.clone(), proveedor.location.programa_del_motor()))
            .collect();

        let mut cambio = false;
        for (id, motor) in locales {
            // La misma carpeta que usa la descarga y que va a mirar el motor: la que cuelga de su
            // ejecutable, y la de datos de la aplicación cuando todavía no hay motor.
            let carpeta = carpeta_de_modelos_para(motor.as_deref());
            let descargados = ultra_tools::modelos::descargados(&carpeta);
            if descargados.is_empty() {
                // Nada que ofrecer: se quita la entrada en vez de dejar una vacía. Es lo mismo
                // que hace un descubrimiento que no confirmó nada, y evita que la sección 3
                // ofrezca un modelo que ya no está en el disco.
                cambio |= self.config.model_capabilities.remove(&id).is_some();
                continue;
            }
            let mapa: std::collections::BTreeMap<String, std::collections::BTreeSet<Capability>> =
                descargados
                    .iter()
                    .map(|modelo| {
                        let capacidad = Capability::SpeechToText {
                            timestamps: TimestampNeed::Word,
                        };
                        (
                            (*modelo).to_string(),
                            std::collections::BTreeSet::from([capacidad]),
                        )
                    })
                    .collect();
            if self.config.model_capabilities.get(&id) != Some(&mapa) {
                self.config.model_capabilities.insert(id, mapa);
                cambio = true;
            }
        }
        if cambio {
            // Lo que acaba de aparecer cambia qué habilidades se pueden ofrecer: si la que estaba
            // elegida ya no está en el desplegable, se pasa a la primera que sí.
            self.ajustar_habilidad_activa();
        }
        cambio
    }

    /// Deja la habilidad activa en una que exista, si la que había dejó de tener sentido.
    fn ajustar_habilidad_activa(&mut self) {
        if !self
            .habilidades_disponibles()
            .contains(&self.cadenas.habilidad)
        {
            self.cadenas.habilidad = primera_habilidad(&self.config);
        }
    }

    /// Quita un proveedor y lo saca de todas las cadenas.
    ///
    /// Se quita de las cadenas a la vez porque dejar un escalón apuntando a un proveedor
    /// que ya no existe es exactamente la incoherencia que la validación rechaza.
    pub fn quitar_proveedor(&mut self, id: &ProviderId) {
        self.config.providers.remove(id);
        // Y lo que el descubrimiento dejara escrito de él: si el proveedor ya no está,
        // sus capacidades por modelo son datos huérfanos que nadie va a poder limpiar
        // desde la interfaz.
        self.config.model_capabilities.remove(id);
        for cadena in &mut self.config.chains {
            cadena.steps.retain(|paso| &paso.provider != id);
        }
        // Una cadena sin escalones no es una cadena: sobra.
        self.config.chains.retain(|cadena| !cadena.steps.is_empty());
    }

    /// Añade un escalón al final de la cadena de una capacidad.
    ///
    /// Si la capacidad no tenía cadena, se crea: es lo que el usuario espera al elegir un
    /// proveedor para una capacidad que no atendía nadie.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::ProveedorDesconocido`] si el proveedor no existe.
    pub fn agregar_escalon(
        &mut self,
        capacidad: Capability,
        proveedor: &ProviderId,
    ) -> Result<(), ErrorDeEdicion> {
        if !self.config.providers.contains_key(proveedor) {
            return Err(ErrorDeEdicion::ProveedorDesconocido(proveedor.to_string()));
        }

        let paso = ChainStep {
            provider: proveedor.clone(),
            model: None,
            on: FailureSet::default(),
        };

        if let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| cadena.capability == capacidad)
        {
            cadena.steps.push(paso);
            return Ok(());
        }

        let nueva = FallbackChain::new(capacidad, vec![paso])
            .ok_or_else(|| ErrorDeEdicion::Incoherente("la cadena nació vacía".to_string()))?;
        self.config.chains.push(nueva);
        Ok(())
    }

    /// Mueve un escalón dentro de su cadena: es cómo se ordena la preferencia.
    ///
    /// Va por índices y no por nombre porque un proveedor puede repetirse en la cadena y
    /// entonces el nombre no identifica el escalón.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::EscalonFuera`] si la posición no existe.
    pub fn mover_escalon(
        &mut self,
        capacidad: &Capability,
        desde: usize,
        hacia: usize,
    ) -> Result<(), ErrorDeEdicion> {
        let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| &cadena.capability == capacidad)
        else {
            return Err(ErrorDeEdicion::EscalonFuera {
                capacidad: capacidad.slug(),
                posicion: desde,
            });
        };

        let largo = cadena.steps.len();
        if desde >= largo || hacia >= largo {
            return Err(ErrorDeEdicion::EscalonFuera {
                capacidad: capacidad.slug(),
                posicion: desde.max(hacia),
            });
        }

        let paso = cadena.steps.remove(desde);
        cadena.steps.insert(hacia, paso);
        Ok(())
    }

    /// Quita un escalón de la cadena de una capacidad.
    ///
    /// Si la cadena se queda sin escalones, se quita entera: una cadena vacía no es una
    /// cadena.
    pub fn quitar_escalon(&mut self, capacidad: &Capability, posicion: usize) {
        if let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| &cadena.capability == capacidad)
            && posicion < cadena.steps.len()
        {
            cadena.steps.remove(posicion);
        }
        self.config.chains.retain(|cadena| !cadena.steps.is_empty());
    }

    /// La sección de la cadena por habilidad: qué habilidad se está mirando.
    #[must_use]
    pub fn cadenas(&self) -> &EstadoCadenas {
        &self.cadenas
    }

    /// Las habilidades que el desplegable ofrece, en orden.
    #[must_use]
    pub fn habilidades_disponibles(&self) -> Vec<Capability> {
        habilidades_disponibles(&self.config)
    }

    /// Elige la habilidad activa. No toca la configuración.
    pub fn cambiar_habilidad(&mut self, habilidad: Capability) {
        self.cadenas.habilidad = habilidad;
    }

    /// Los modelos que se pueden añadir a la cadena de una habilidad.
    ///
    /// Sale de lo que **consta del descubrimiento**, no de lo que el proveedor declara: para
    /// elegir un modelo hay que saber de cuál se sabe algo. Se descartan los que ya están en
    /// la cadena, que es lo que evita ofrecer un duplicado que la validación rechazaría.
    ///
    /// El orden es el de los proveedores y, dentro de cada uno, el de sus modelos: dos
    /// `BTreeMap` dan un orden estable sin tener que ordenar nada.
    /// Los modelos descubiertos que pueden atender una habilidad, **estén o no** en la cadena.
    ///
    /// Es lo que hace falta para distinguir dos situaciones que dejan la lista de disponibles
    /// igual de vacía pero significan lo contrario: que no haya nada descubierto para esa
    /// habilidad, o que ya esté todo puesto en la cadena.
    #[must_use]
    pub fn modelos_descubiertos_para(&self, habilidad: &Capability) -> Vec<(ProviderId, String)> {
        let mut salida = Vec::new();
        for (proveedor, por_modelo) in &self.config.model_capabilities {
            for (modelo, caps) in por_modelo {
                if caps.iter().any(|c| satisface(c, habilidad)) {
                    salida.push((proveedor.clone(), modelo.clone()));
                }
            }
        }
        salida
    }

    #[must_use]
    pub fn modelos_para_habilidad(&self, habilidad: &Capability) -> Vec<(ProviderId, String)> {
        let ya_puestos: Vec<(String, String)> = self
            .config
            .chain_for(habilidad)
            .map(|cadena| {
                cadena
                    .steps
                    .iter()
                    .map(|paso| {
                        (
                            paso.provider.to_string(),
                            paso.model.clone().unwrap_or_default(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut salida = Vec::new();
        let mut puestos: std::collections::BTreeSet<(String, String)> =
            std::collections::BTreeSet::new();
        for (proveedor, por_modelo) in &self.config.model_capabilities {
            for (modelo, caps) in por_modelo {
                if !caps.iter().any(|c| satisface(c, habilidad)) {
                    continue;
                }
                puestos.insert((proveedor.to_string(), modelo.clone()));
                if ya_puestos
                    .iter()
                    .any(|(p, m)| p == proveedor.as_str() && m == modelo)
                {
                    continue;
                }
                salida.push((proveedor.clone(), modelo.clone()));
            }
        }

        // La traduccion admite ademas lo que quedo **en duda**, y solo ella.
        //
        // No es una excepcion caprichosa: el descubrimiento deja en desconocido a proposito los
        // modelos de un catalogo mudo —no hay con que juzgarlos—, y sin esto la lista de anadir
        // se quedaria vacia justo en el caso mas comun. En las demas capacidades un desconocido
        // no se ofrece porque una sonda barata habria contestado; aqui no hay sonda barata.
        if *habilidad == Capability::Translation {
            for (proveedor, modelo) in &self.traduccion_dudosa {
                if !self.config.providers.contains_key(proveedor)
                    || puestos.contains(&(proveedor.to_string(), modelo.clone()))
                    || ya_puestos
                        .iter()
                        .any(|(p, m)| p == proveedor.as_str() && m == modelo)
                {
                    continue;
                }
                salida.push((proveedor.clone(), modelo.clone()));
            }
        }

        salida
    }

    /// Añade un modelo concreto al final de la cadena de una habilidad.
    ///
    /// Si la habilidad no tenía cadena, se crea: es lo que el usuario espera al elegir un
    /// modelo para algo que no atendía nadie.
    ///
    /// **No se guarda nada que no se sostenga**: el cambio se valida con las capacidades por
    /// modelo antes de aceptarlo, y si la validación se queja se deshace y se devuelve el
    /// motivo. Así la interfaz no puede dejar una cadena incoherente por el camino.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::Incoherente`] con el motivo de la validación.
    pub fn anadir_modelo_a_cadena(
        &mut self,
        habilidad: &Capability,
        proveedor: &ProviderId,
        modelo: &str,
    ) -> Result<(), ErrorDeEdicion> {
        let paso = ChainStep {
            provider: proveedor.clone(),
            model: Some(modelo.to_string()),
            on: FailureSet::default(),
        };

        // Un modelo cuya traduccion quedo **en duda** se puede poner igualmente: el
        // descubrimiento no pudo juzgarlo y lo dejo en desconocido, y quien lo elige esta
        // afirmando que sirve. Se guarda como lo que es —una afirmacion de la persona— y no como
        // un hallazgo del descubrimiento, que es la unica forma de que la cadena se sostenga sin
        // inventarle una capacidad a un modelo que no se comprobo.
        if *habilidad == Capability::Translation
            && self
                .traduccion_dudosa
                .contains(&(proveedor.clone(), modelo.to_string()))
        {
            self.config
                .model_capabilities
                .entry(proveedor.clone())
                .or_default()
                .entry(modelo.to_string())
                .or_default()
                .insert(Capability::Translation);
            self.traduccion_dudosa
                .remove(&(proveedor.clone(), modelo.to_string()));
        }

        let antes = self.config.chains.clone();
        if let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| &cadena.capability == habilidad)
        {
            cadena.steps.push(paso);
        } else {
            self.config.chains.push(FallbackChain {
                capability: habilidad.clone(),
                steps: vec![paso],
            });
        }
        self.exigir_validez(antes)
    }

    /// Mueve un modelo dentro de la cadena: es como se ordena la preferencia.
    ///
    /// Va por índices y no por nombre porque el mismo modelo de dos proveedores distintos son
    /// dos escalones, y el nombre no los distinguiría.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::Incoherente`] si la habilidad no tiene cadena, o
    /// [`ErrorDeEdicion::EscalonFuera`] si la posición no existe.
    pub fn mover_modelo_en_cadena(
        &mut self,
        habilidad: &Capability,
        desde: usize,
        hacia: usize,
    ) -> Result<(), ErrorDeEdicion> {
        let antes = self.config.chains.clone();
        let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| &cadena.capability == habilidad)
        else {
            return Err(ErrorDeEdicion::Incoherente(format!(
                "no hay ninguna cadena para «{}»",
                habilidad.slug()
            )));
        };
        if desde >= cadena.steps.len() || hacia >= cadena.steps.len() {
            return Err(ErrorDeEdicion::EscalonFuera {
                capacidad: habilidad.slug(),
                posicion: desde.max(hacia),
            });
        }
        let paso = cadena.steps.remove(desde);
        cadena.steps.insert(hacia, paso);
        self.exigir_validez(antes)
    }

    /// Quita un modelo de la cadena de una habilidad.
    ///
    /// **La cadena no se borra aunque se quede sin escalones**, y es distinto de lo que hace
    /// `quitar_escalon`: si desapareciera, la habilidad se caería del desplegable y el usuario
    /// no podría volver a añadirle nada sin irse a otra. Una cadena vacía dice «esta habilidad
    /// existe y ahora mismo no la atiende nadie», que es la verdad.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::Incoherente`] si la habilidad no tiene cadena, o
    /// [`ErrorDeEdicion::EscalonFuera`] si la posición no existe.
    pub fn quitar_modelo_de_cadena(
        &mut self,
        habilidad: &Capability,
        indice: usize,
    ) -> Result<(), ErrorDeEdicion> {
        let antes = self.config.chains.clone();
        let Some(cadena) = self
            .config
            .chains
            .iter_mut()
            .find(|cadena| &cadena.capability == habilidad)
        else {
            return Err(ErrorDeEdicion::Incoherente(format!(
                "no hay ninguna cadena para «{}»",
                habilidad.slug()
            )));
        };
        if indice >= cadena.steps.len() {
            return Err(ErrorDeEdicion::EscalonFuera {
                capacidad: habilidad.slug(),
                posicion: indice,
            });
        }
        cadena.steps.remove(indice);
        self.exigir_validez(antes)
    }

    /// Deja el cambio si la configuración sigue sosteniéndose, y lo deshace si no.
    ///
    /// Solo se mira los **errores**: un aviso no impide guardar, y rechazar un cambio por algo
    /// que la validación considera inocuo dejaría al usuario sin poder hacer algo legítimo.
    fn exigir_validez(&mut self, antes: Vec<FallbackChain>) -> Result<(), ErrorDeEdicion> {
        let motivo = self
            .config
            .validate_with_models()
            .errors
            .first()
            .map(std::string::ToString::to_string);
        if let Some(motivo) = motivo {
            self.config.chains = antes;
            return Err(ErrorDeEdicion::Incoherente(motivo));
        }
        Ok(())
    }

    /// Da de alta una aplicación en el catálogo.
    ///
    /// # Errors
    ///
    /// [`ErrorDeEdicion::IdentificadorInvalido`] si el identificador no vale.
    pub fn agregar_aplicacion(&mut self, id: &str, nombre: &str) -> Result<AppId, ErrorDeEdicion> {
        let id =
            AppId::new(id).ok_or_else(|| ErrorDeEdicion::IdentificadorInvalido(id.to_string()))?;
        self.config
            .apps
            .register(id.clone(), ultra_ai_config::AppRecord::new(nombre));
        Ok(id)
    }

    /// Si la configuración se sostiene tal como está.
    ///
    /// # Errors
    ///
    /// Devuelve el motivo, ya en palabras, para enseñarlo al pie de la ventana antes de
    /// guardar.
    pub fn validar(&self) -> Result<(), ErrorDeEdicion> {
        self.config
            .validate()
            .map_err(|error| ErrorDeEdicion::Incoherente(error.to_string()))
    }

    /// Guarda la configuración en TOML.
    ///
    /// Escribe a un temporal y renombra: así un corte a mitad de escritura no deja la
    /// configuración del usuario a medias, que es peor que no guardar.
    ///
    /// # Errors
    ///
    /// Devuelve el error de validación, o el del disco con el camino que falló.
    pub fn guardar(&self, ruta: &std::path::Path) -> Result<(), String> {
        self.validar().map_err(|error| error.to_string())?;

        let texto = toml::to_string_pretty(&self.config)
            .map_err(|error| format!("no se pudo serializar la configuración: {error}"))?;

        // La carpeta puede no existir todavía: es el caso de la primera vez. Se crea,
        // porque si no, guardar fallaría justo cuando el usuario acaba de configurarlo
        // todo y no sabría por qué.
        if let Some(carpeta) = ruta.parent()
            && !carpeta.as_os_str().is_empty()
        {
            std::fs::create_dir_all(carpeta)
                .map_err(|error| format!("no se pudo crear {}: {error}", carpeta.display()))?;
        }

        let temporal = ruta.with_extension("toml.nuevo");
        std::fs::write(&temporal, texto)
            .map_err(|error| format!("no se pudo escribir {}: {error}", temporal.display()))?;
        std::fs::rename(&temporal, ruta)
            .map_err(|error| format!("no se pudo reemplazar {}: {error}", ruta.display()))?;
        Ok(())
    }

    /// Un proveedor remoto nuevo, con la credencial como **referencia**.
    ///
    /// Nunca recibe la clave: recibe el nombre de la variable de entorno o de la entrada
    /// del almacén donde está. Es la diferencia entre una configuración que se puede
    /// compartir y una que no.
    #[must_use]
    pub fn proveedor_remoto(
        nombre: &str,
        base_url: &str,
        flavour: ApiFlavour,
        credencial: CredentialRef,
        capacidades: Vec<Capability>,
    ) -> Provider {
        Provider {
            display_name: nombre.to_string(),
            location: ProviderLocation::RemoteApi {
                base_url: base_url.to_string(),
                flavour,
            },
            capabilities: capacidades.into_iter().collect(),
            credential: credencial,
            default_model: None,
            timeout_seconds: ultra_ai_config::default_timeout_seconds(),
            disabled: false,
        }
    }

    /// Un proveedor local nuevo.
    ///
    /// El estado de los pesos se declara: un local sin pesos se ve en la lista y no se
    /// elige, en vez de desaparecer sin explicación.
    #[must_use]
    pub fn proveedor_local(
        nombre: &str,
        runtime: ultra_ai_config::LocalRuntime,
        pesos: WeightsState,
        capacidades: Vec<Capability>,
    ) -> Provider {
        Provider {
            display_name: nombre.to_string(),
            location: ProviderLocation::Local {
                runtime,
                weights: pesos,
                program: None,
            },
            capabilities: capacidades.into_iter().collect(),
            credential: CredentialRef::None,
            default_model: None,
            timeout_seconds: ultra_ai_config::default_timeout_seconds(),
            disabled: false,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ultra_ai_capabilities::{
        CapState, Capability as DiscoveryCapability, ModelCapabilities, Tri, Verdict,
    };
    use ultra_ai_config::TimestampNeed;

    fn stt() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        }
    }

    fn id(valor: &str) -> ProviderId {
        ProviderId::new(valor).expect("identificador válido")
    }

    fn con_dos_proveedores() -> Ajustes {
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        ajustes
            .guardar_proveedor(
                "groq",
                Ajustes::proveedor_remoto(
                    "Groq",
                    "https://api.groq.com/openai/v1",
                    ApiFlavour::OpenAiCompatible,
                    CredentialRef::EnvVar {
                        name: "GROQ_API_KEY".to_string(),
                    },
                    vec![stt()],
                ),
            )
            .expect("se da de alta");
        // Al local se le da un motor que **no existe** a propósito: sus modelos se siembran del
        // disco, y un fixture sin ruta miraría la carpeta de datos de quien ejecuta las pruebas.
        let mut local = Ajustes::proveedor_local(
            "Whisper local",
            ultra_ai_config::LocalRuntime::Whisper,
            WeightsState::Ready,
            vec![stt()],
        );
        if let ProviderLocation::Local { program, .. } = &mut local.location {
            *program = Some(motor_que_no_esta());
        }
        ajustes
            .guardar_proveedor("local", local)
            .expect("se da de alta");
        ajustes
    }

    /// La ruta de un motor que no existe, para que la siembra mire una carpeta propia.
    ///
    /// Los modelos de un proveedor local se siembran **desde el disco**, así que un fixture sin
    /// motor miraría la carpeta de datos de quien ejecuta las pruebas: con un Whisper descargado
    /// allí, la prueba diría una cosa en su equipo y otra en la integración continua.
    fn motor_que_no_esta() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/pruebas-modelos-locales/whisper-cli")
    }

    /// Un motor de mentira con un modelo de mentira del tamaño que el catálogo declara.
    ///
    /// El fichero se crea **disperso** con `set_len`: lo que se mira es el tamaño, que es lo que
    /// decide si un modelo está descargado, y llenar 57 MB de ceros en cada pasada no aporta nada.
    fn motor_con_modelo(nombre: &str) -> PathBuf {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/pruebas-modelos-locales")
            .join(nombre);
        let _ = std::fs::remove_dir_all(&base);
        let motor = base.join(if cfg!(windows) {
            "whisper-cli.exe"
        } else {
            "whisper-cli"
        });
        std::fs::create_dir_all(base.join("models")).expect("se puede crear");
        std::fs::write(&motor, b"motor de mentira").expect("se puede escribir");
        let fichero = std::fs::File::create(base.join("models").join("ggml-base-q5_1.bin"))
            .expect("se puede crear");
        fichero.set_len(59_707_625).expect("se puede dar tamaño");
        motor
    }

    #[test]
    fn la_primera_vez_se_abre_sin_configuracion() {
        // Una interfaz que no se abre porque no hay fichero deja al usuario sin salida.
        let ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        assert!(ajustes.config().providers.is_empty());
        assert!(ajustes.validar().is_ok());
    }

    #[test]
    fn elegir_un_proveedor_para_una_capacidad_crea_su_cadena() {
        let mut ajustes = con_dos_proveedores();
        ajustes
            .agregar_escalon(stt(), &id("groq"))
            .expect("el proveedor existe");

        let cadena = ajustes.config().chain_for(&stt()).expect("hay cadena");
        assert_eq!(cadena.steps.len(), 1);
        assert_eq!(cadena.steps[0].provider.as_str(), "groq");
        assert!(ajustes.validar().is_ok());
    }

    #[test]
    fn el_orden_de_la_cadena_se_cambia_y_es_la_preferencia() {
        // El orden es la política de respaldo: si mover no funciona, el usuario cree que
        // ha elegido un preferido y en realidad usa otro.
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");
        ajustes.agregar_escalon(stt(), &id("local")).expect("alta");

        let orden = |a: &Ajustes| {
            a.config()
                .chain_for(&stt())
                .expect("hay cadena")
                .steps
                .iter()
                .map(|p| p.provider.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(orden(&ajustes), vec!["groq", "local"]);

        ajustes.mover_escalon(&stt(), 1, 0).expect("se mueve");
        assert_eq!(orden(&ajustes), vec!["local", "groq"]);
    }

    #[test]
    fn mover_un_escalon_que_no_existe_no_rompe_nada() {
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");
        let error = ajustes.mover_escalon(&stt(), 7, 0).expect_err("no existe");
        assert!(matches!(error, ErrorDeEdicion::EscalonFuera { .. }));
        // Y la cadena sigue como estaba.
        assert_eq!(
            ajustes
                .config()
                .chain_for(&stt())
                .expect("hay cadena")
                .steps
                .len(),
            1
        );
    }

    #[test]
    fn quitar_un_proveedor_lo_quita_tambien_de_las_cadenas() {
        // Dejarlo en la cadena sería la incoherencia que la validación rechaza, y el
        // usuario vería un error al guardar sin saber por qué.
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");
        ajustes.agregar_escalon(stt(), &id("local")).expect("alta");

        ajustes.quitar_proveedor(&id("groq"));

        assert!(!ajustes.config().providers.contains_key(&id("groq")));
        let cadena = ajustes
            .config()
            .chain_for(&stt())
            .expect("sigue habiendo cadena");
        assert_eq!(cadena.steps.len(), 1);
        assert_eq!(cadena.steps[0].provider.as_str(), "local");
        assert!(ajustes.validar().is_ok());
    }

    #[test]
    fn al_quedarse_sin_escalones_la_cadena_desaparece() {
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");
        ajustes.quitar_escalon(&stt(), 0);
        assert!(ajustes.config().chain_for(&stt()).is_none());
        assert!(ajustes.validar().is_ok());
    }

    #[test]
    fn un_proveedor_que_no_existe_no_se_puede_poner_en_una_cadena() {
        let mut ajustes = con_dos_proveedores();
        let error = ajustes
            .agregar_escalon(stt(), &id("fantasma"))
            .expect_err("no existe");
        assert!(matches!(error, ErrorDeEdicion::ProveedorDesconocido(_)));
    }

    #[test]
    fn un_identificador_invalido_se_rechaza_antes_de_guardar() {
        let mut ajustes = con_dos_proveedores();
        let error = ajustes
            .guardar_proveedor(
                "con espacios",
                Ajustes::proveedor_local(
                    "x",
                    ultra_ai_config::LocalRuntime::Whisper,
                    WeightsState::Missing,
                    Vec::new(),
                ),
            )
            .expect_err("no vale");
        assert!(matches!(error, ErrorDeEdicion::IdentificadorInvalido(_)));
    }

    #[test]
    fn la_configuracion_guardada_no_lleva_ningun_secreto() {
        // Es la razón de que la credencial sea una referencia. Se comprueba sobre el
        // texto que se escribiría, no sobre el tipo, porque el fallo real sería que una
        // clave acabara dentro del fichero.
        let ajustes = con_dos_proveedores();
        let texto = toml::to_string_pretty(ajustes.config()).expect("se serializa");
        assert!(
            texto.contains("GROQ_API_KEY"),
            "debe llevar el NOMBRE de la variable"
        );
        assert!(texto.contains("env-var"));
        // Y el valor de la clave no está, porque nunca se le pasó.
        assert!(!texto.to_lowercase().contains("sk-"));
    }

    #[test]
    fn lo_guardado_se_puede_volver_a_leer() {
        // Si la ida y vuelta no cuadra, la interfaz guardaría algo que el daemon no
        // entiende, y el fallo aparecería al arrancar el servicio.
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");
        ajustes.agregar_escalon(stt(), &id("local")).expect("alta");

        let texto = toml::to_string_pretty(ajustes.config()).expect("se serializa");
        let vuelta = SuiteConfig::from_toml(&texto).expect("se vuelve a leer");
        assert_eq!(vuelta.providers.len(), 2);
        assert!(vuelta.validate().is_ok());
        assert_eq!(vuelta.chain_for(&stt()).expect("hay cadena").steps.len(), 2);
    }

    #[test]
    fn el_idioma_se_cambia_y_se_queda() {
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        ajustes.elegir_idioma(Language::from_locale("de").expect("hay alemán"));
        assert_eq!(ajustes.idioma().tag(), "de");
    }
    // ── El descubrimiento ─────────────────────────────────────────────────────

    fn estado(valor: Tri) -> CapState {
        let mut estado = CapState::default();
        match valor {
            Tri::Yes => estado.apply_verdict(Verdict::Yes, "prueba"),
            Tri::No => estado.apply_verdict(Verdict::No, "prueba"),
            Tri::Unknown => {}
        }
        estado
    }

    /// Un modelo con las capacidades que se le digan, y desconocidas las demás.
    fn modelo(nombre: &str, pares: &[(DiscoveryCapability, Tri)]) -> ModelCapabilities {
        let mut caps = std::collections::BTreeMap::new();
        for capacidad in ultra_ai_capabilities::ALL_CAPABILITIES {
            caps.insert(*capacidad, CapState::default());
        }
        for (capacidad, valor) in pares {
            caps.insert(*capacidad, estado(*valor));
        }
        ModelCapabilities {
            id: nombre.to_string(),
            name: None,
            context_window: None,
            extra: Vec::new(),
            caps,
        }
    }

    fn reporte(models: Vec<ModelCapabilities>) -> DiscoveryReport {
        DiscoveryReport {
            base_url: "https://ejemplo.invalido/v1".to_string(),
            models,
            warnings: Vec::new(),
            trace: Vec::new(),
            elapsed_ms: 0,
        }
    }

    #[test]
    fn el_descubrimiento_deja_las_capacidades_de_cada_modelo() {
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "llama-3.1",
            &[
                (DiscoveryCapability::Vision, Tri::Yes),
                (DiscoveryCapability::SpeechToText, Tri::Yes),
                (DiscoveryCapability::SpeechToTextWords, Tri::Yes),
            ],
        )]);

        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        let por_modelo = ajustes
            .config()
            .model_capabilities
            .get(&id("groq"))
            .expect("hay entrada para el proveedor");
        let del_modelo = por_modelo
            .get("llama-3.1")
            .expect("hay entrada para el modelo");
        assert!(del_modelo.contains(&Capability::ImageUnderstanding));
        assert!(del_modelo.contains(&Capability::SpeechToText {
            timestamps: TimestampNeed::Word
        }));
    }

    #[test]
    fn un_descubrimiento_posterior_sin_nada_confirmado_borra_lo_anterior() {
        let mut ajustes = con_dos_proveedores();
        let con_vision = reporte(vec![modelo(
            "llama-3.1",
            &[(DiscoveryCapability::Vision, Tri::Yes)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &con_vision));
        assert!(
            ajustes
                .config()
                .model_capabilities
                .contains_key(&id("groq"))
        );

        // Un segundo descubrimiento que no confirma nada no puede dejar los datos de antes:
        // parecerian de ahora y son de hace media hora.
        let sin_nada = reporte(Vec::new());
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &sin_nada));
        assert!(
            !ajustes
                .config()
                .model_capabilities
                .contains_key(&id("groq"))
        );
    }

    #[test]
    fn un_proveedor_que_ya_no_esta_no_se_toca() {
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "llama-3.1",
            &[(DiscoveryCapability::Vision, Tri::Yes)],
        )]);

        // Es la carrera real: el usuario borra el proveedor mientras se descubre.
        assert!(!ajustes.aplicar_descubrimiento(&id("fantasma"), &informe));
        assert!(ajustes.config().model_capabilities.is_empty());
    }

    #[test]
    fn un_descubrimiento_que_no_confirma_nada_no_cambia_el_fichero() {
        let mut ajustes = con_dos_proveedores();
        let antes = toml::to_string_pretty(ajustes.config()).expect("se serializa");

        // Todo desconocido, que es lo que devuelve un proveedor al que no se pudo preguntar.
        let informe = reporte(vec![modelo(
            "llama-3.1",
            &[(DiscoveryCapability::Vision, Tri::Unknown)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));
        assert!(ajustes.config().model_capabilities.is_empty());

        let despues = toml::to_string_pretty(ajustes.config()).expect("se serializa");
        assert_eq!(
            antes, despues,
            "sin nada confirmado el fichero tiene que quedar igual"
        );
        assert!(!despues.contains("model_capabilities"));
    }

    #[test]
    fn quitar_un_proveedor_se_lleva_sus_capacidades_descubiertas() {
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "llama-3.1",
            &[(DiscoveryCapability::Vision, Tri::Yes)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        ajustes.quitar_proveedor(&id("groq"));
        assert!(
            !ajustes
                .config()
                .model_capabilities
                .contains_key(&id("groq"))
        );
    }

    #[test]
    fn lo_descubierto_es_lo_que_la_validacion_por_modelo_mira() {
        // Cierra el circulo con la Fase 2 sin abrir una ventana: el dato que deja el
        // descubrimiento es el que la validacion usa para exigir por modelo.
        let mut ajustes = con_dos_proveedores();
        ajustes.agregar_escalon(stt(), &id("groq")).expect("alta");

        let informe = reporte(vec![modelo(
            "whisper-grande",
            &[
                (DiscoveryCapability::SpeechToText, Tri::Yes),
                (DiscoveryCapability::SpeechToTextWords, Tri::Yes),
            ],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        assert!(ajustes.config().validate_with_models().is_ok());
        assert!(ajustes.config().validate().is_ok());
    }
    // ── La cadena por habilidad ───────────────────────────────────────────────

    /// Unos ajustes con dos proveedores y lo que el descubrimiento habría dejado en uno.
    ///
    /// `groq` trae dos modelos: uno que transcribe **con marcas por palabra** y otro que solo
    /// transcribe. Es la diferencia que hace falta para probar la satisfacción, y `local` se
    /// queda sin descubrimiento a propósito, para comprobar que un proveedor del que no se sabe
    /// nada no aporta modelos.
    fn con_descubrimiento() -> Ajustes {
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![
            modelo(
                "con-palabras",
                &[
                    (DiscoveryCapability::SpeechToText, Tri::Yes),
                    (DiscoveryCapability::SpeechToTextWords, Tri::Yes),
                ],
            ),
            modelo(
                "sin-palabras",
                &[
                    (DiscoveryCapability::SpeechToText, Tri::Yes),
                    (DiscoveryCapability::SpeechToTextWords, Tri::No),
                ],
            ),
        ]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));
        ajustes
    }

    fn palabra() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        }
    }

    fn linea() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        }
    }

    fn sin_matiz() -> Capability {
        Capability::SpeechToText {
            timestamps: TimestampNeed::None,
        }
    }

    #[test]
    fn sin_nada_configurado_no_se_ofrece_ninguna_habilidad() {
        // Un desplegable lleno de opciones que no llevan a nada obliga a recorrerlas todas
        // para descubrir que ninguna sirve.
        let ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        assert!(ajustes.habilidades_disponibles().is_empty());
        // Y aun así hay una habilidad activa: la sección tiene que poder pintarse vacía.
        assert_eq!(ajustes.cadenas().habilidad, sin_matiz());
    }

    #[test]
    fn se_ofrecen_las_habilidades_que_tienen_modelos() {
        let ajustes = con_descubrimiento();
        assert_eq!(
            ajustes.habilidades_disponibles(),
            vec![palabra(), linea(), sin_matiz()],
            "las tres formas de transcribir, y solo esas"
        );
    }

    #[test]
    fn se_ofrece_una_habilidad_aunque_solo_tenga_cadena() {
        // Es el caso de la cadena que se queda vacía al quitar su último modelo: la habilidad
        // tiene que seguir en el desplegable para poder volver a llenarla.
        let mut ajustes = con_descubrimiento();
        ajustes
            .anadir_modelo_a_cadena(&palabra(), &id("groq"), "con-palabras")
            .expect("se anade");
        ajustes
            .quitar_modelo_de_cadena(&palabra(), 0)
            .expect("se quita");

        assert!(ajustes.habilidades_disponibles().contains(&palabra()));
    }

    #[test]
    fn quien_da_marcas_por_palabra_sirve_para_pedir_lineas_o_nada() {
        // La satisfacción es la de `disponibilidad`: quien puede más puede menos.
        let ajustes = con_descubrimiento();
        let con_palabras = || {
            ajustes
                .modelos_para_habilidad(&palabra())
                .iter()
                .any(|(_, modelo)| modelo == "con-palabras")
        };
        assert!(con_palabras(), "aparece para pedir marcas por palabra");
        assert!(
            ajustes
                .modelos_para_habilidad(&linea())
                .iter()
                .any(|(_, modelo)| modelo == "con-palabras"),
            "y tambien para pedir lineas"
        );
    }

    #[test]
    fn quien_solo_transcribe_sin_marcas_no_sirve_para_pedir_palabras() {
        let ajustes = con_descubrimiento();
        assert!(
            !ajustes
                .modelos_para_habilidad(&palabra())
                .iter()
                .any(|(_, modelo)| modelo == "sin-palabras"),
            "no puede estar entre los que dan marcas por palabra"
        );
        assert!(
            ajustes
                .modelos_para_habilidad(&sin_matiz())
                .iter()
                .any(|(_, modelo)| modelo == "sin-palabras"),
            "pero si entre los que solo transcriben"
        );
    }

    #[test]
    fn un_proveedor_sin_descubrimiento_no_aporta_modelos() {
        // De `local` no se sabe nada, asi que no se puede ofrecer ninguno de sus modelos.
        let ajustes = con_descubrimiento();
        assert!(
            ajustes
                .modelos_para_habilidad(&palabra())
                .iter()
                .all(|(proveedor, _)| proveedor == &id("groq")),
            "solo los del proveedor del que consta algo"
        );
    }

    // ── El proveedor local, que no tiene descubrimiento ─────────────────────

    #[test]
    fn un_proveedor_local_aporta_los_modelos_que_tiene_descargados() {
        // Es el punto entero: sin descubrimiento no había nada en model_capabilities, así que la
        // habilidad no salía y el motor local no se podía poner en ninguna cadena.
        let motor = motor_con_modelo("siembra");
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let mut proveedor = Ajustes::proveedor_local(
            "Whisper local",
            ultra_ai_config::LocalRuntime::Whisper,
            WeightsState::Ready,
            vec![stt()],
        );
        if let ProviderLocation::Local { program, .. } = &mut proveedor.location {
            *program = Some(motor.clone());
        }
        ajustes
            .guardar_proveedor("local", proveedor)
            .expect("se da de alta");

        // El modelo descargado se ofrece para las tres formas de transcribir: da marcas por
        // palabra, y quien puede más puede menos.
        for habilidad in [palabra(), linea(), sin_matiz()] {
            assert!(
                ajustes
                    .modelos_para_habilidad(&habilidad)
                    .contains(&(id("local"), "base-q5_1".to_string())),
                "no se ofrece para {habilidad:?}"
            );
        }
        assert!(ajustes.habilidades_disponibles().contains(&palabra()));
        let _ = std::fs::remove_dir_all(motor.parent().expect("tiene carpeta"));
    }

    #[test]
    fn un_proveedor_local_sin_modelos_descargados_no_ofrece_ninguno() {
        // La sección 3 tiene que enseñar solo lo que de verdad se puede usar: un modelo que no
        // está en el disco es un modelo que falla al transcribir.
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let mut proveedor = Ajustes::proveedor_local(
            "Whisper local",
            ultra_ai_config::LocalRuntime::Whisper,
            WeightsState::Ready,
            vec![stt()],
        );
        if let ProviderLocation::Local { program, .. } = &mut proveedor.location {
            *program = Some(motor_que_no_esta());
        }
        ajustes
            .guardar_proveedor("local", proveedor)
            .expect("se da de alta");

        assert!(ajustes.modelos_para_habilidad(&palabra()).is_empty());
        assert!(
            !ajustes
                .config()
                .model_capabilities
                .contains_key(&id("local")),
            "no se deja una entrada vacía"
        );
    }

    #[test]
    fn al_borrar_el_modelo_deja_de_ofrecerse() {
        // Y se mantiene al día: el fichero que ya no está no puede seguir en la lista.
        let motor = motor_con_modelo("siembra-borrada");
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let mut proveedor = Ajustes::proveedor_local(
            "Whisper local",
            ultra_ai_config::LocalRuntime::Whisper,
            WeightsState::Ready,
            vec![stt()],
        );
        if let ProviderLocation::Local { program, .. } = &mut proveedor.location {
            *program = Some(motor.clone());
        }
        ajustes
            .guardar_proveedor("local", proveedor)
            .expect("se da de alta");
        assert!(!ajustes.modelos_para_habilidad(&palabra()).is_empty());

        let carpeta = motor.parent().expect("tiene carpeta").join("models");
        std::fs::remove_file(carpeta.join("ggml-base-q5_1.bin")).expect("se puede borrar");
        assert!(ajustes.sembrar_modelos_locales(), "cambió, y lo dice");
        assert!(ajustes.modelos_para_habilidad(&palabra()).is_empty());
        let _ = std::fs::remove_dir_all(motor.parent().expect("tiene carpeta"));
    }

    #[test]
    fn un_modelo_ya_puesto_no_se_vuelve_a_ofrecer() {
        let mut ajustes = con_descubrimiento();
        ajustes
            .anadir_modelo_a_cadena(&palabra(), &id("groq"), "con-palabras")
            .expect("se anade");
        assert!(
            !ajustes
                .modelos_para_habilidad(&palabra())
                .iter()
                .any(|(_, modelo)| modelo == "con-palabras"),
            "ofrecer un duplicado seria ofrecer algo que la validacion rechaza"
        );
    }

    #[test]
    fn anadir_un_modelo_crea_la_cadena_y_la_deja_valida() {
        let mut ajustes = con_descubrimiento();
        assert!(ajustes.config().chain_for(&palabra()).is_none());

        ajustes
            .anadir_modelo_a_cadena(&palabra(), &id("groq"), "con-palabras")
            .expect("se anade");

        let cadena = ajustes.config().chain_for(&palabra()).expect("hay cadena");
        assert_eq!(cadena.steps.len(), 1);
        assert_eq!(cadena.steps[0].model.as_deref(), Some("con-palabras"));
        assert!(ajustes.config().validate_with_models().is_ok());
    }

    #[test]
    fn un_modelo_que_no_satisface_la_habilidad_no_se_anade() {
        // La validacion por modelo es la que impide que la interfaz deje una cadena
        // incoherente: se comprueba **antes** de aceptar el cambio.
        let mut ajustes = con_descubrimiento();
        let error = ajustes
            .anadir_modelo_a_cadena(&Capability::TextGeneration, &id("groq"), "con-palabras")
            .expect_err("no deberia aceptarse");
        assert!(error.to_string().contains("con-palabras"), "{error}");
        assert!(
            ajustes.config().chains.is_empty(),
            "el cambio tiene que haberse deshecho entero"
        );
    }

    #[test]
    fn mover_cambia_el_orden() {
        let mut ajustes = con_descubrimiento();
        ajustes
            .anadir_modelo_a_cadena(&sin_matiz(), &id("groq"), "con-palabras")
            .expect("se anade");
        ajustes
            .anadir_modelo_a_cadena(&sin_matiz(), &id("groq"), "sin-palabras")
            .expect("se anade");

        ajustes
            .mover_modelo_en_cadena(&sin_matiz(), 1, 0)
            .expect("se mueve");

        let cadena = ajustes
            .config()
            .chain_for(&sin_matiz())
            .expect("hay cadena");
        assert_eq!(cadena.steps[0].model.as_deref(), Some("sin-palabras"));
        assert!(ajustes.config().validate_with_models().is_ok());
    }

    #[test]
    fn mover_a_una_posicion_que_no_existe_no_rompe_nada() {
        let mut ajustes = con_descubrimiento();
        ajustes
            .anadir_modelo_a_cadena(&sin_matiz(), &id("groq"), "con-palabras")
            .expect("se anade");

        assert!(matches!(
            ajustes.mover_modelo_en_cadena(&sin_matiz(), 0, 9),
            Err(ErrorDeEdicion::EscalonFuera { .. })
        ));
        assert_eq!(
            ajustes
                .config()
                .chain_for(&sin_matiz())
                .expect("hay cadena")
                .steps
                .len(),
            1,
            "y el escalon sigue donde estaba"
        );
    }

    #[test]
    fn quitar_el_ultimo_deja_la_cadena_vacia_pero_existente() {
        // Es la diferencia con `quitar_escalon`: si la cadena desapareciera, la habilidad se
        // caeria del desplegable y no habria forma de volver a llenarla.
        let mut ajustes = con_descubrimiento();
        ajustes
            .anadir_modelo_a_cadena(&palabra(), &id("groq"), "con-palabras")
            .expect("se anade");
        ajustes
            .quitar_modelo_de_cadena(&palabra(), 0)
            .expect("se quita");

        let cadena = ajustes
            .config()
            .chain_for(&palabra())
            .expect("sigue habiendo cadena");
        assert!(cadena.steps.is_empty());
        assert!(ajustes.config().validate_with_models().is_ok());
    }

    #[test]
    fn quitar_de_una_habilidad_sin_cadena_lo_dice() {
        let mut ajustes = con_descubrimiento();
        assert!(ajustes.quitar_modelo_de_cadena(&palabra(), 0).is_err());
    }

    #[test]
    fn cambiar_habilidad_no_toca_la_configuracion() {
        // Es estado de vista: si tocara la configuracion, mirar otra habilidad guardaria algo.
        let mut ajustes = con_descubrimiento();
        let antes = ajustes.config().clone();
        ajustes.cambiar_habilidad(palabra());
        assert_eq!(ajustes.cadenas().habilidad, palabra());
        assert_eq!(ajustes.config(), &antes);
    }

    #[test]
    fn el_descubrimiento_deja_elegida_una_habilidad_que_existe() {
        // Nace en blanco, asi que arranca en la habilidad por defecto; cuando el
        // descubrimiento trae modelos, la activa tiene que pasar a ser una de las que se
        // ofrecen. Si no, la ventana ensenaria una habilidad que no esta en su desplegable.
        let mut ajustes = con_dos_proveedores();
        assert_eq!(
            ajustes.cadenas().habilidad,
            sin_matiz(),
            "arranca en la de por defecto"
        );

        let informe = reporte(vec![modelo(
            "solo-mira",
            &[(DiscoveryCapability::Vision, Tri::Yes)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        // Ese modelo no transcribe: la unica habilidad que se puede ofrecer es comprender
        // imagenes, asi que la activa tiene que pasar a ser esa.
        assert_eq!(
            ajustes.habilidades_disponibles(),
            vec![Capability::ImageUnderstanding]
        );
        assert_eq!(ajustes.cadenas().habilidad, Capability::ImageUnderstanding);
    }

    #[test]
    fn de_extremo_a_extremo_con_dos_proveedores() {
        // El recorrido de la fase 4 sin abrir una ventana: descubrir, elegir habilidad,
        // anadir los dos modelos, comprobar que se sostiene y quitar el primero.
        let mut ajustes = con_dos_proveedores();
        assert!(ajustes.aplicar_descubrimiento(
            &id("groq"),
            &reporte(vec![modelo(
                "con-palabras",
                &[
                    (DiscoveryCapability::SpeechToText, Tri::Yes),
                    (DiscoveryCapability::SpeechToTextWords, Tri::Yes),
                ],
            )]),
        ));
        assert!(ajustes.aplicar_descubrimiento(
            &id("local"),
            &reporte(vec![modelo(
                "sin-palabras",
                &[
                    (DiscoveryCapability::SpeechToText, Tri::Yes),
                    (DiscoveryCapability::SpeechToTextWords, Tri::No),
                ],
            )]),
        ));

        // La habilidad es «transcribir sin exigir tiempos», y no `Segment`: el modelo al que
        // el descubrimiento no le confirmó marcas **no satisface** una petición de marcas por
        // línea, que es justo lo que `satisface` distingue desde antes de esta fase. Con
        // `Segment` solo lo ofrecería uno, y eso es correcto, no un fallo.
        let habilidad = sin_matiz();
        assert_eq!(ajustes.modelos_para_habilidad(&habilidad).len(), 2);
        ajustes
            .anadir_modelo_a_cadena(&habilidad, &id("groq"), "con-palabras")
            .expect("se anade el primero");
        ajustes
            .anadir_modelo_a_cadena(&habilidad, &id("local"), "sin-palabras")
            .expect("se anade el segundo");
        assert!(ajustes.config().validate_with_models().is_ok());
        assert!(ajustes.validar().is_ok());

        ajustes
            .quitar_modelo_de_cadena(&habilidad, 0)
            .expect("se quita el primero");
        assert_eq!(
            ajustes
                .config()
                .chain_for(&habilidad)
                .expect("hay cadena")
                .steps
                .len(),
            1
        );
        assert!(ajustes.validar().is_ok());
    }

    // ── La traduccion ───────────────────────────────────────────────────────

    #[test]
    fn el_boton_de_anadir_solo_ofrece_los_modelos_que_traducen() {
        // El criterio de la fase: uno que la confirma y otro que la niega. El que la niega no
        // puede aparecer, o la cadena se llena de modelos que no traducen.
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![
            modelo("traduce", &[(DiscoveryCapability::Translation, Tri::Yes)]),
            modelo("no-traduce", &[(DiscoveryCapability::Translation, Tri::No)]),
        ]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        let ofrecidos = ajustes.modelos_para_habilidad(&Capability::Translation);
        assert!(
            ofrecidos.iter().any(|(_, m)| m == "traduce"),
            "el que la confirma tiene que ofrecerse: {ofrecidos:?}"
        );
        assert!(
            !ofrecidos.iter().any(|(_, m)| m == "no-traduce"),
            "el que la niega no: {ofrecidos:?}"
        );
    }

    #[test]
    fn un_modelo_con_la_traduccion_en_duda_se_ofrece() {
        // Un catalogo mudo deja a sus modelos en desconocido, y sin esto la lista de anadir se
        // quedaria vacia justo en el caso mas comun: el proveedor que solo publica identificadores.
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "en-duda",
            &[(DiscoveryCapability::Translation, Tri::Unknown)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        assert!(
            ajustes
                .modelos_para_habilidad(&Capability::Translation)
                .iter()
                .any(|(_, m)| m == "en-duda"),
            "la duda cuenta para ofrecerlo, no para descartarlo"
        );
        // Y no se escribe como capacidad confirmada: lo que no se sabe no se persiste, asi que el
        // proveedor no conserva entrada de capacidades y al reabrir la aplicacion los modelos
        // confirmados son los unicos que quedan en el mapa.
        assert!(
            !ajustes
                .config()
                .model_capabilities
                .contains_key(&id("groq")),
            "un desconocido no deja capacidad guardada"
        );
    }

    #[test]
    fn la_traduccion_aparece_en_el_desplegable_cuando_hay_un_modelo() {
        // El desplegable lee de `habilidades_candidatas`: si la traduccion no estuviera alli, un
        // modelo con la capacidad confirmada no tendria sitio donde ponerse.
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "traduce",
            &[(DiscoveryCapability::Translation, Tri::Yes)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        assert!(
            ajustes
                .habilidades_disponibles()
                .contains(&Capability::Translation),
            "la traduccion tiene que ofrecerse"
        );
    }

    #[test]
    fn la_traduccion_no_se_ofrece_si_ningun_modelo_la_confirma() {
        // El desplegable no se llena de opciones vacias: sin un modelo que la atienda y sin una
        // cadena, no hay nada que enseñar.
        let ajustes = con_descubrimiento();
        assert!(
            !ajustes
                .habilidades_disponibles()
                .contains(&Capability::Translation)
        );
    }

    #[test]
    fn un_modelo_en_duda_se_puede_poner_en_la_cadena_de_traduccion() {
        // Se ofrece, asi que tiene que poder añadirse: ofrecer algo y rechazarlo al pulsarlo es
        // peor que no ofrecerlo.
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "en-duda",
            &[(DiscoveryCapability::Translation, Tri::Unknown)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));

        ajustes
            .anadir_modelo_a_cadena(&Capability::Translation, &id("groq"), "en-duda")
            .expect("tiene que aceptarse, y la persona lo afirma");

        let cadena = ajustes
            .config()
            .chain_for(&Capability::Translation)
            .expect("hay cadena de traduccion");
        assert_eq!(cadena.steps.len(), 1);
        assert_eq!(cadena.steps[0].model.as_deref(), Some("en-duda"));
    }

    #[test]
    fn el_modelo_en_duda_puesto_a_mano_queda_como_capacidad_guardada() {
        // Lo elige una persona y se guarda como lo que ella afirma: al reabrir la aplicacion la
        // cadena sigue siendo valida, porque si no se quedaria sin poder validarse.
        let mut ajustes = con_dos_proveedores();
        let informe = reporte(vec![modelo(
            "en-duda",
            &[(DiscoveryCapability::Translation, Tri::Unknown)],
        )]);
        assert!(ajustes.aplicar_descubrimiento(&id("groq"), &informe));
        ajustes
            .anadir_modelo_a_cadena(&Capability::Translation, &id("groq"), "en-duda")
            .expect("se anade");

        let por_modelo = ajustes
            .config()
            .model_capabilities
            .get(&id("groq"))
            .expect("queda entrada");
        assert!(
            por_modelo
                .get("en-duda")
                .is_some_and(|caps| caps.contains(&Capability::Translation)),
            "la eleccion de la persona se guarda: {por_modelo:?}"
        );
        assert!(
            ajustes.validar().is_ok(),
            "la configuracion tiene que validarse"
        );
    }
}
