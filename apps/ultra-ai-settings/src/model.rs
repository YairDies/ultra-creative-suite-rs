//! Lo que la interfaz edita, sin interfaz.
//!
//! Todo lo que hace la ventana de configuración está aquí como operaciones sobre la
//! configuración, y por eso se puede probar sin abrir una ventana: reordenar la cadena,
//! añadir o quitar un escalón, dar de alta un proveedor, cambiar de idioma y guardar.
//!
//! La regla que atraviesa todo el módulo: **la configuración nunca lleva secretos**, solo
//! referencias (variable de entorno o almacén del sistema). No es una convención de
//! estilo: ese fichero se comparte, se versiona y acaba en una captura de pantalla.
use ultra_ai_capabilities::{DiscoveryReport, model_capabilities_from_report};
use ultra_ai_config::{
    ApiFlavour, AppId, Capability, ChainStep, CredentialRef, FailureSet, FallbackChain, Provider,
    ProviderId, ProviderLocation, SuiteConfig, WeightsState,
};
use ultra_i18n::Language;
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
/// El estado de la ventana de configuración.
///
/// `PartialEq` no es un capricho: el componente de la ventana de Windows compara la
/// entrada para decidir si hay que volver a pintar, y por eso el tipo tiene que poder
/// compararse.
#[derive(Debug, Clone, PartialEq)]
pub struct Ajustes {
    config: SuiteConfig,
    idioma: Language,
}

impl Ajustes {
    /// Abre la configuración que ya existe.
    #[must_use]
    pub fn nuevo(config: SuiteConfig, idioma: Language) -> Self {
        Self { config, idioma }
    }

    /// Abre una configuración vacía.
    ///
    /// Es el caso real de la primera vez: no hay fichero, y la ventana tiene que abrirse
    /// igual para que el usuario pueda crear algo. Una interfaz que se niega a abrirse
    /// porque no hay configuración no deja salir del problema.
    #[must_use]
    pub fn en_blanco(idioma: Language) -> Self {
        Self {
            config: SuiteConfig::default(),
            idioma,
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
        let mapa = model_capabilities_from_report(reporte);
        if mapa.is_empty() {
            self.config.model_capabilities.remove(proveedor);
        } else {
            self.config
                .model_capabilities
                .insert(proveedor.clone(), mapa);
        }
        true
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
        ajustes
            .guardar_proveedor(
                "local",
                Ajustes::proveedor_local(
                    "Whisper local",
                    ultra_ai_config::LocalRuntime::Whisper,
                    WeightsState::Ready,
                    vec![stt()],
                ),
            )
            .expect("se da de alta");
        ajustes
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
}
