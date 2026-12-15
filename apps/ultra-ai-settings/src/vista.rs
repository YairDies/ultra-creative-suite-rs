//! Lo que la ventana enseña, sin ventana.
//!
//! Este módulo es el que hace que las dos interfaces —WinUI en Windows, GTK4 en Linux— no
//! tengan que decidir nada: reciben una lista de lo que hay que pintar y devuelven una
//! [`Accion`] cuando el usuario hace algo. Toda la lógica de qué se puede hacer y qué
//! significa cada botón vive aquí, y por eso se prueba sin abrir una ventana.
//!
//! Es el mismo reparto que ya usa la ventana de subtítulos: un documento que manda y dos
//! interfaces que obedecen.
use crate::i18n;
use crate::model::{Ajustes, ErrorDeEdicion};
use ultra_ai_config::{Capability, CredentialRef, ProviderLocation, SuiteConfig};
use ultra_ai_secrets::resolve;
/// Lo que el usuario puede pedir desde la ventana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accion {
    /// Elegir un idioma, por su posición en la lista.
    ElegirIdioma(usize),
    /// Guardar la configuración.
    Guardar,
    /// Quitar un proveedor del catálogo.
    QuitarProveedor(String),
    /// Cambiar la habilidad que se mira en la sección de la cadena, por su nombre estable.
    CambiarHabilidad(String),
    /// Añadir un modelo a la cadena de la habilidad activa.
    ///
    /// La habilidad no viaja: es la que está elegida en el estado, y mandarla otra vez sería
    /// una segunda fuente de verdad que podría no coincidir con el desplegable.
    AnadirModeloACadena {
        /// Proveedor del modelo.
        proveedor: String,
        /// El modelo, tal como lo llama el proveedor.
        modelo: String,
    },
    /// Mover un modelo de la cadena activa a otra posición, por índices.
    MoverModeloEnCadena {
        /// Posición actual, empezando en 0.
        desde: usize,
        /// Posición de destino, empezando en 0.
        hacia: usize,
    },
    /// Quitar de la cadena activa el modelo que está en esa posición.
    QuitarModeloDeCadena {
        /// Posición, empezando en 0.
        indice: usize,
    },
}
/// Un proveedor tal como se enseña en la lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaProveedor {
    /// Identificador, que es lo que se manda en las acciones.
    pub id: String,
    /// Nombre para leer.
    pub nombre: String,
    /// Dónde se ejecuta, en una línea.
    pub donde: String,
    /// Si puede atender ahora mismo.
    pub listo: bool,
    /// Qué le pasa, si le pasa algo. Es lo que hace falta para arreglarlo.
    pub detalle: Option<String>,
}
/// Un modelo que se puede añadir a la cadena de la habilidad activa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeloOfrecido {
    /// Proveedor del que es. Es lo que se manda en la acción.
    pub proveedor: String,
    /// Nombre del proveedor, para leer.
    pub proveedor_nombre: String,
    /// El modelo, tal como lo llama el proveedor.
    pub modelo: String,
}

/// Una fila de la cadena: un modelo puesto, con su prioridad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaModelo {
    /// Proveedor del que es.
    pub proveedor: String,
    /// Nombre del proveedor, para leer.
    pub proveedor_nombre: String,
    /// El modelo.
    pub modelo: String,
    /// Prioridad, empezando en 1, que es lo que el usuario cuenta.
    pub posicion: usize,
}

/// La sección de la cadena por habilidad: qué habilidad se mira y qué tiene dentro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeccionCadena {
    /// La habilidad activa, por su nombre estable.
    pub habilidad: String,
    /// Las habilidades ofrecidas, por su nombre estable.
    pub habilidades: Vec<String>,
    /// Posición de la activa dentro de `habilidades`.
    pub elegida: usize,
    /// Los modelos que se pueden añadir, sin los que ya están.
    pub disponibles: Vec<ModeloOfrecido>,
    /// Si no queda nada que ofrecer **porque ya está todo puesto**.
    ///
    /// Es la diferencia entre «no hay nada descubierto para esto» y «ya tienes todos los
    /// modelos que pueden atenderlo». Las dos dejan la lista vacía, pero significan lo
    /// contrario, y decirle a quien ya lo tiene todo montado que configure un proveedor es
    /// mandarlo a arreglar lo que no está roto. Se vio de verdad: alguien dio de alta sus
    /// proveedores, los borró y volvió a darlos porque el aviso le decía que no había nada.
    pub completo: bool,
    /// Las filas de la cadena, en orden de prioridad.
    pub filas: Vec<FilaModelo>,
}
/// Todo lo que la ventana tiene que enseñar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vista {
    /// Título de la ventana.
    pub titulo: String,
    /// Los idiomas ofrecidos, por su nombre nativo y su etiqueta.
    pub idiomas: Vec<String>,
    /// Posición del idioma elegido.
    pub idioma: usize,
    /// Los proveedores.
    pub proveedores: Vec<FilaProveedor>,
    /// La cadena por habilidad.
    pub cadena: SeccionCadena,
    /// La línea de estado: el problema si lo hay.
    pub estado: String,
    /// Si el botón de guardar está disponible.
    pub puede_guardar: bool,
}
/// Compone la vista a partir del estado.
#[must_use]
pub fn componer(ajustes: &Ajustes) -> Vista {
    let textos = i18n::textos(ajustes.idioma());
    let idiomas = i18n::idiomas_disponibles();
    let lista_idiomas: Vec<String> = idiomas
        .iter()
        .map(|idioma| format!("{} ({})", idioma.native_name(), idioma.tag()))
        .collect();
    let posicion = idiomas
        .iter()
        .position(|idioma| *idioma == ajustes.idioma())
        .unwrap_or(0);

    Vista {
        titulo: textos.text("settings-title"),
        idiomas: lista_idiomas,
        idioma: posicion,
        proveedores: proveedores(ajustes.config()),
        cadena: cadena(ajustes),
        estado: estado(ajustes),
        puede_guardar: ajustes.validar().is_ok(),
    }
}

/// Los proveedores con su estado, que es lo que el usuario necesita ver primero.
fn proveedores(config: &SuiteConfig) -> Vec<FilaProveedor> {
    config
        .providers
        .iter()
        .map(|(id, proveedor)| {
            // La credencial se prueba de verdad: un proveedor remoto cuya variable de
            // entorno no existe no sirve, y decirlo aquí evita que el fallo aparezca a
            // mitad de una transcripción.
            let credencial_ok = match &proveedor.credential {
                CredentialRef::None => true,
                referencia => resolve(referencia).is_ok(),
            };
            let listo = proveedor.location.is_ready() && !proveedor.disabled && credencial_ok;
            let mut detalle = None;
            if proveedor.disabled {
                detalle = Some("desactivado a mano".to_string());
            } else if !proveedor.location.is_ready() {
                detalle = Some("le faltan los pesos locales".to_string());
            } else if !credencial_ok {
                detalle = Some("su credencial no se encuentra".to_string());
            }
            FilaProveedor {
                id: id.to_string(),
                nombre: proveedor.display_name.clone(),
                donde: donde(&proveedor.location),
                listo,
                detalle,
            }
        })
        .collect()
}
/// Dónde se ejecuta un proveedor, en una línea legible.
fn donde(location: &ProviderLocation) -> String {
    match location {
        ProviderLocation::RemoteApi { base_url, .. } => format!("API remota: {base_url}"),
        ProviderLocation::Local { runtime, .. } => format!("local: {runtime:?}"),
        ProviderLocation::RemoteGpu { endpoint, .. } => format!("GPU remota: {endpoint}"),
    }
}

/// La sección de la cadena por habilidad, tal como se pinta.
///
/// Las habilidades que se ofrecen salen de `model.rs`, que es quien sabe qué tiene modelos
/// descubiertos y qué tiene cadena. Aquí solo se compone lo que hay que enseñar.
fn cadena(ajustes: &Ajustes) -> SeccionCadena {
    let habilidades = ajustes.habilidades_disponibles();
    let activa = ajustes.cadenas().habilidad.clone();
    // La activa puede no estar en la lista solo si la lista está vacía, y entonces la
    // posición es la primera por convenio: la ventana enseña que no hay nada que elegir.
    let elegida = habilidades
        .iter()
        .position(|habilidad| habilidad == &activa)
        .unwrap_or(0);

    let nombres = nombres_de_proveedor(ajustes.config());
    // Un escalón puede no nombrar modelo: entonces se usa el del proveedor, que es el que
    // se va a llamar de verdad. Si tampoco lo hay, se dice «modelo por defecto»: un hueco
    // en el nombre accesible se oiría como «Subir de Groq» y no diría qué se mueve.
    let sin_modelo = i18n::etiquetas(&i18n::textos(ajustes.idioma())).cadena_modelo_por_defecto;
    let modelo_de = |paso_modelo: &Option<String>, proveedor: &str| -> String {
        if let Some(modelo) = paso_modelo {
            return modelo.clone();
        }
        ajustes
            .config()
            .providers
            .iter()
            .find(|(id, _)| id.as_str() == proveedor)
            .and_then(|(_, datos)| datos.default_model.clone())
            .unwrap_or_else(|| sin_modelo.clone())
    };
    let filas = ajustes
        .config()
        .chain_for(&activa)
        .map(|cadena| {
            cadena
                .steps
                .iter()
                .enumerate()
                .map(|(indice, paso)| {
                    let proveedor = paso.provider.to_string();
                    FilaModelo {
                        proveedor_nombre: nombres
                            .get(&proveedor)
                            .cloned()
                            .unwrap_or_else(|| proveedor.clone()),
                        proveedor: proveedor.clone(),
                        modelo: modelo_de(&paso.model, &proveedor),
                        posicion: indice + 1,
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let disponibles: Vec<ModeloOfrecido> = ajustes
        .modelos_para_habilidad(&activa)
        .into_iter()
        .map(|(proveedor, modelo)| {
            let id = proveedor.to_string();
            ModeloOfrecido {
                proveedor_nombre: nombres.get(&id).cloned().unwrap_or_else(|| id.clone()),
                proveedor: id,
                modelo,
            }
        })
        .collect();

    // «Completo» solo tiene sentido si no hay nada que ofrecer: si hay algo, el botón está
    // vivo y el aviso no se enseña.
    let completo = disponibles.is_empty() && !ajustes.modelos_descubiertos_para(&activa).is_empty();

    SeccionCadena {
        habilidad: activa.slug(),
        habilidades: habilidades
            .iter()
            .map(ultra_ai_config::Capability::slug)
            .collect(),
        elegida,
        disponibles,
        completo,
        filas,
    }
}

/// El nombre de cada proveedor, por identificador.
///
/// Se recoge una vez para que las filas y la lista de modelos de una misma sección no puedan
/// discrepar sobre cómo se llama un proveedor.
fn nombres_de_proveedor(config: &SuiteConfig) -> std::collections::BTreeMap<String, String> {
    config
        .providers
        .iter()
        .map(|(id, proveedor)| (id.to_string(), proveedor.display_name.clone()))
        .collect()
}

/// La línea de estado: el problema si lo hay, y vacía si no.
fn estado(ajustes: &Ajustes) -> String {
    match ajustes.validar() {
        Ok(()) => String::new(),
        Err(ErrorDeEdicion::Incoherente(motivo)) => motivo,
        Err(otro) => otro.to_string(),
    }
}
/// Aplica una acción al estado.
///
/// Es el único sitio que traduce «el usuario pulsó esto» a un cambio en la configuración, y
/// por eso las dos interfaces no tienen lógica propia: mandan la acción y vuelven a pintar
/// la vista que salga.
///
/// # Errors
///
/// Devuelve el motivo en palabras si la acción no se puede aplicar, para enseñarlo en la
/// línea de estado en vez de dejar el botón sin efecto aparente.
pub fn aplicar(ajustes: &mut Ajustes, accion: &Accion) -> Result<(), String> {
    match accion {
        Accion::ElegirIdioma(posicion) => {
            let idiomas = i18n::idiomas_disponibles();
            let Some(idioma) = idiomas.get(*posicion) else {
                return Err("ese idioma no está en la lista".to_string());
            };
            ajustes.elegir_idioma(*idioma);
            Ok(())
        }
        // Guardar lo hace quien conoce la ruta del fichero, que es el binario: aquí solo
        // se comprueba que se pueda.
        Accion::Guardar => ajustes.validar().map_err(|error| error.to_string()),
        Accion::QuitarProveedor(id) => {
            let Some(id) = ultra_ai_config::ProviderId::new(id.clone()) else {
                return Err(format!("el identificador {id} no vale"));
            };
            ajustes.quitar_proveedor(&id);
            Ok(())
        }
        Accion::CambiarHabilidad(nombre) => {
            let Some(habilidad) = Capability::from_slug(nombre) else {
                return Err(format!("no conozco la habilidad {nombre}"));
            };
            ajustes.cambiar_habilidad(habilidad);
            Ok(())
        }
        Accion::AnadirModeloACadena { proveedor, modelo } => {
            let Some(proveedor) = ultra_ai_config::ProviderId::new(proveedor.clone()) else {
                return Err(format!("el identificador {proveedor} no vale"));
            };
            let habilidad = ajustes.cadenas().habilidad.clone();
            ajustes
                .anadir_modelo_a_cadena(&habilidad, &proveedor, modelo)
                .map_err(|error| error.to_string())
        }
        Accion::MoverModeloEnCadena { desde, hacia } => {
            let habilidad = ajustes.cadenas().habilidad.clone();
            // En los extremos no hay nada que hacer, y no es un error: es que el botón no
            // aplica. Mover más allá del final tampoco es un fallo del usuario.
            if desde == hacia {
                return Ok(());
            }
            match ajustes.mover_modelo_en_cadena(&habilidad, *desde, *hacia) {
                Ok(()) => Ok(()),
                Err(ErrorDeEdicion::EscalonFuera { .. }) => Ok(()),
                Err(otro) => Err(otro.to_string()),
            }
        }
        Accion::QuitarModeloDeCadena { indice } => {
            let habilidad = ajustes.cadenas().habilidad.clone();
            ajustes
                .quitar_modelo_de_cadena(&habilidad, *indice)
                .map_err(|error| error.to_string())
        }
    }
}

/// Lo que se dice tras guardar, según lo que el servicio hiciera con lo guardado.
///
/// Vive aquí y no en cada ventana porque las dos tienen que decir exactamente lo mismo: la de
/// Windows y la de Linux son la misma aplicación contada dos veces, y una que dijera «guardado
/// y en marcha» mientras la otra dice «guardado y sin servicio» sería dos productos distintos.
///
/// Son tres respuestas porque son tres situaciones, y las tres importan: el servicio puede
/// estar y haber recargado, puede no estar —entonces lo leerá al arrancar—, o puede estar y
/// haber dicho que no. Decir «guardado» a secas en los tres casos dejaría al usuario creyendo
/// que el cambio ya está en marcha cuando puede no estarlo.
#[must_use]
pub fn anuncio_de_guardado(ajustes: &Ajustes, resultado: &crate::servicio::Resultado) -> String {
    let e = i18n::etiquetas(&i18n::textos(ajustes.idioma()));
    match resultado {
        crate::servicio::Resultado::Aplicada(recarga) => i18n::textos_con(
            &e.guardada_recargada,
            "{ $revision }",
            &recarga.revision.to_string(),
        ),
        crate::servicio::Resultado::SinServicio => e.guardada_sin_servicio.clone(),
        crate::servicio::Resultado::Rechazada(motivo) => {
            i18n::textos_con(&e.guardada_no_aplicada, "{ $reason }", motivo)
        }
    }
}

#[cfg(test)]
mod pruebas {
    use ultra_ai_config::{ApiFlavour, WeightsState};
    use ultra_i18n::Language;

    use super::*;
    use crate::model::Ajustes;
    use ultra_ai_capabilities::{
        CapState, Capability as DiscoveryCapability, DiscoveryReport, ModelCapabilities, Tri,
        Verdict,
    };
    use ultra_ai_config::{ProviderId, TimestampNeed};

    fn ajustes_con_dos() -> Ajustes {
        let mut ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        ajustes
            .guardar_proveedor(
                "groq",
                Ajustes::proveedor_remoto(
                    "Groq",
                    "https://api.groq.com/openai/v1",
                    ApiFlavour::OpenAiCompatible,
                    CredentialRef::None,
                    vec![Capability::SpeechToText {
                        timestamps: TimestampNeed::Word,
                    }],
                ),
            )
            .expect("alta");
        // El local apunta a un motor que no existe: sus modelos se siembran del disco, y un
        // fixture sin ruta miraría la carpeta de datos de quien ejecuta las pruebas.
        let mut local = Ajustes::proveedor_local(
            "Whisper local",
            ultra_ai_config::LocalRuntime::Whisper,
            WeightsState::Ready,
            vec![Capability::SpeechToText {
                timestamps: TimestampNeed::Word,
            }],
        );
        if let ultra_ai_config::ProviderLocation::Local { program, .. } = &mut local.location {
            *program = Some(
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../target/pruebas-modelos-locales/vista/whisper-cli"),
            );
        }
        ajustes.guardar_proveedor("local", local).expect("alta");
        ajustes
    }

    /// Un modelo con las capacidades que se le digan, desconocidas las demás.
    fn con_capacidad(nombre: &str, pares: &[(DiscoveryCapability, Tri)]) -> ModelCapabilities {
        let mut caps = std::collections::BTreeMap::new();
        for capacidad in ultra_ai_capabilities::ALL_CAPABILITIES {
            caps.insert(*capacidad, CapState::default());
        }
        for (capacidad, valor) in pares {
            let mut estado = CapState::default();
            match valor {
                Tri::Yes => estado.apply_verdict(Verdict::Yes, "prueba"),
                Tri::No => estado.apply_verdict(Verdict::No, "prueba"),
                Tri::Unknown => {}
            }
            caps.insert(*capacidad, estado);
        }
        ModelCapabilities {
            id: nombre.to_string(),
            name: None,
            context_window: None,
            extra: Vec::new(),
            caps,
        }
    }

    /// Los dos proveedores, con dos modelos descubiertos en `groq`.
    fn con_modelos() -> Ajustes {
        let mut ajustes = ajustes_con_dos();
        let transcripcion = [
            (DiscoveryCapability::SpeechToText, Tri::Yes),
            (DiscoveryCapability::SpeechToTextWords, Tri::Yes),
        ];
        let informe = DiscoveryReport {
            base_url: "https://ejemplo.invalido/v1".to_string(),
            models: vec![
                con_capacidad("grande", &transcripcion),
                con_capacidad("pequeno", &transcripcion),
            ],
            warnings: Vec::new(),
            trace: Vec::new(),
            elapsed_ms: 0,
        };
        let groq = ProviderId::new("groq").expect("identificador válido");
        assert!(ajustes.aplicar_descubrimiento(&groq, &informe));
        ajustes
    }

    #[test]
    fn sin_nada_descubierto_la_vista_no_ofrece_ninguna_habilidad() {
        // Un desplegable con opciones que no llevan a nada obliga a recorrerlas todas para
        // descubrir que ninguna sirve. Y la ventana tiene que poder pintarse igual.
        let vista = componer(&ajustes_con_dos());
        assert!(vista.cadena.habilidades.is_empty());
        assert!(vista.cadena.filas.is_empty());
        assert!(vista.cadena.disponibles.is_empty());
        assert!(!vista.titulo.is_empty());
        assert!(!vista.idiomas.is_empty());
    }

    #[test]
    fn con_modelos_descubiertos_la_vista_ofrece_sus_habilidades() {
        let vista = componer(&con_modelos());
        // Un modelo que da marcas por palabra **satisface las tres** formas de transcribir:
        // quien puede más puede menos. Por eso se ofrecen las tres, y no solo la primera.
        assert_eq!(
            vista.cadena.habilidades,
            vec![
                "speech-to-text+word",
                "speech-to-text+segment",
                "speech-to-text"
            ]
        );
        // La activa es la de por defecto —transcribir sin exigir tiempos—, que sigue siendo
        // una de las disponibles: el descubrimiento no la cambia si no hace falta.
        assert_eq!(vista.cadena.habilidad, "speech-to-text");
        assert_eq!(vista.cadena.elegida, 2);
        assert!(
            vista.cadena.filas.is_empty(),
            "todavía no hay ninguno puesto"
        );
        assert_eq!(vista.cadena.disponibles.len(), 2);
        // El nombre del proveedor, para leer, no su identificador.
        assert_eq!(vista.cadena.disponibles[0].proveedor_nombre, "Groq");
    }

    #[test]
    fn la_vista_marca_a_los_proveedores_que_pueden_atender() {
        let vista = componer(&ajustes_con_dos());
        assert_eq!(vista.proveedores.len(), 2);
        assert!(vista.proveedores.iter().all(|p| p.listo));
        assert!(vista.proveedores.iter().all(|p| p.detalle.is_none()));
    }

    #[test]
    fn un_proveedor_sin_credencial_se_ve_y_se_explica() {
        // Es el caso que más tiempo hace perder: el proveedor existe, responde y no sirve.
        let mut ajustes = ajustes_con_dos();
        ajustes
            .guardar_proveedor(
                "sin-clave",
                Ajustes::proveedor_remoto(
                    "Sin clave",
                    "https://x/v1",
                    ApiFlavour::OpenAiCompatible,
                    CredentialRef::EnvVar {
                        name: "ULTRA_AI_AJUSTES_VARIABLE_QUE_NO_EXISTE".to_string(),
                    },
                    Vec::new(),
                ),
            )
            .expect("alta");

        let vista = componer(&ajustes);
        let fila = vista
            .proveedores
            .iter()
            .find(|p| p.id == "sin-clave")
            .expect("está");
        assert!(!fila.listo);
        assert!(fila.detalle.is_some());
    }

    #[test]
    fn elegir_idioma_cambia_la_vista_de_idioma() {
        let mut ajustes = ajustes_con_dos();
        let antes = componer(&ajustes).idioma;
        let otro = if antes == 0 { 1 } else { 0 };
        aplicar(&mut ajustes, &Accion::ElegirIdioma(otro)).expect("se aplica");
        assert_eq!(componer(&ajustes).idioma, otro);
    }

    #[test]
    fn un_idioma_fuera_de_la_lista_se_rechaza_con_motivo() {
        let mut ajustes = ajustes_con_dos();
        let error = aplicar(&mut ajustes, &Accion::ElegirIdioma(9_999)).expect_err("no está");
        assert!(error.contains("no está en la lista"), "salio: {error}");
    }

    /// Añade los dos modelos descubiertos a la cadena de la habilidad activa.
    fn con_dos_en_la_cadena() -> Ajustes {
        let mut ajustes = con_modelos();
        for modelo in ["grande", "pequeno"] {
            aplicar(
                &mut ajustes,
                &Accion::AnadirModeloACadena {
                    proveedor: "groq".to_string(),
                    modelo: modelo.to_string(),
                },
            )
            .expect("se añade");
        }
        ajustes
    }

    /// Los modelos de la cadena, en orden.
    fn orden(ajustes: &Ajustes) -> Vec<String> {
        componer(ajustes)
            .cadena
            .filas
            .into_iter()
            .map(|fila| fila.modelo)
            .collect()
    }

    #[test]
    fn anadir_un_modelo_lo_deja_en_la_cadena_y_fuera_de_los_ofrecidos() {
        let mut ajustes = con_modelos();
        aplicar(
            &mut ajustes,
            &Accion::AnadirModeloACadena {
                proveedor: "groq".to_string(),
                modelo: "grande".to_string(),
            },
        )
        .expect("se añade");

        let vista = componer(&ajustes);
        assert_eq!(vista.cadena.filas.len(), 1);
        assert_eq!(vista.cadena.filas[0].modelo, "grande");
        assert_eq!(
            vista.cadena.filas[0].posicion, 1,
            "la prioridad empieza en 1"
        );
        assert_eq!(vista.cadena.filas[0].proveedor_nombre, "Groq");
        // Y deja de ofrecerse: ya está puesto.
        assert_eq!(vista.cadena.disponibles.len(), 1);
    }

    #[test]
    fn subir_y_bajar_cambia_el_orden_de_la_vista() {
        let mut ajustes = con_dos_en_la_cadena();
        assert_eq!(orden(&ajustes), vec!["grande", "pequeno"]);

        aplicar(
            &mut ajustes,
            &Accion::MoverModeloEnCadena { desde: 1, hacia: 0 },
        )
        .expect("se mueve");
        assert_eq!(orden(&ajustes), vec!["pequeno", "grande"]);

        aplicar(
            &mut ajustes,
            &Accion::MoverModeloEnCadena { desde: 0, hacia: 1 },
        )
        .expect("se mueve");
        assert_eq!(orden(&ajustes), vec!["grande", "pequeno"]);
    }

    #[test]
    fn quitar_un_modelo_lo_saca_de_la_cadena_y_lo_vuelve_a_ofrecer() {
        let mut ajustes = con_dos_en_la_cadena();
        aplicar(&mut ajustes, &Accion::QuitarModeloDeCadena { indice: 0 }).expect("se quita");

        let vista = componer(&ajustes);
        assert_eq!(vista.cadena.filas.len(), 1);
        assert_eq!(vista.cadena.filas[0].modelo, "pequeno");
        assert_eq!(
            vista.cadena.filas[0].posicion, 1,
            "la prioridad se recuenta despues de quitar"
        );
        assert_eq!(
            vista.cadena.disponibles.len(),
            1,
            "el que se quito vuelve a ofrecerse"
        );
    }

    #[test]
    fn mover_en_los_extremos_no_hace_nada_y_no_es_error() {
        // El botón de subir en el primero está apagado, pero si llegara la acción no puede
        // dar un error: no hay nada que hacer, que es distinto de estar mal.
        let mut ajustes = con_dos_en_la_cadena();
        assert_eq!(orden(&ajustes), vec!["grande", "pequeno"]);
        assert!(
            aplicar(
                &mut ajustes,
                &Accion::MoverModeloEnCadena { desde: 0, hacia: 0 },
            )
            .is_ok()
        );
        assert_eq!(orden(&ajustes), vec!["grande", "pequeno"]);
    }

    #[test]
    fn cambiar_de_habilidad_cambia_lo_que_la_vista_ensena() {
        let mut ajustes = con_dos_en_la_cadena();

        // Se cambia a otra habilidad que existe pero no tiene nada puesto: la lista de filas
        // se vacía, que es justo lo que el usuario tiene que ver al cambiar.
        aplicar(
            &mut ajustes,
            &Accion::CambiarHabilidad("speech-to-text+word".to_string()),
        )
        .expect("se cambia");
        let vista = componer(&ajustes);
        assert_eq!(vista.cadena.habilidad, "speech-to-text+word");
        assert!(vista.cadena.filas.is_empty());
        assert_eq!(
            vista.cadena.elegida, 0,
            "la primera de las tres de transcripcion"
        );
    }

    #[test]
    fn una_habilidad_que_no_existe_se_rechaza_con_motivo() {
        let mut ajustes = con_modelos();
        assert!(
            aplicar(
                &mut ajustes,
                &Accion::CambiarHabilidad("traducir-a-marte".to_string())
            )
            .is_err()
        );
    }

    #[test]
    fn quitar_un_proveedor_desde_la_vista_lo_quita_del_catalogo() {
        let mut ajustes = ajustes_con_dos();
        aplicar(&mut ajustes, &Accion::QuitarProveedor("groq".to_string())).expect("se quita");
        assert!(
            !componer(&ajustes)
                .proveedores
                .iter()
                .any(|p| p.id == "groq")
        );
    }
    // ── Lo que se dice tras guardar ───────────────────────────────────────────

    fn recarga_con_revision(revision: u64) -> crate::servicio::Recarga {
        crate::servicio::Recarga {
            revision,
            proveedores: 2,
            cadenas: 1,
        }
    }

    #[test]
    fn al_recargar_se_dice_la_revision_nueva() {
        // La revisión no es un adorno: es lo que le permite al usuario comprobar que el
        // servicio cogió lo que acaba de guardar.
        let ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let anuncio = anuncio_de_guardado(
            &ajustes,
            &crate::servicio::Resultado::Aplicada(recarga_con_revision(7)),
        );
        assert!(anuncio.contains("7"), "{anuncio}");
        assert!(anuncio.contains("Guardado"), "{anuncio}");
    }

    #[test]
    fn sin_servicio_se_dice_que_se_usara_al_arrancar() {
        // No es un fallo, y no puede sonar a fallo: lo guardado está bien, y el servicio lo
        // leerá cuando arranque. Decir «error» aquí mandaría al usuario a buscar un problema
        // que no existe.
        let ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let anuncio = anuncio_de_guardado(&ajustes, &crate::servicio::Resultado::SinServicio);
        assert!(anuncio.contains("Guardado"), "{anuncio}");
        assert!(anuncio.contains("arranque"), "{anuncio}");
        assert!(!anuncio.contains("error"), "{anuncio}");
    }

    #[test]
    fn un_rechazo_del_servicio_cuenta_el_motivo() {
        // El caso que más importa: se guardó, pero el servicio sigue con lo de antes. Callarlo
        // dejaría al usuario creyendo que su cambio está en marcha.
        let ajustes = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let anuncio = anuncio_de_guardado(
            &ajustes,
            &crate::servicio::Resultado::Rechazada("falta la cadena de voz".to_string()),
        );
        assert!(anuncio.contains("falta la cadena de voz"), "{anuncio}");
        assert!(anuncio.contains("Guardado"), "{anuncio}");
        assert!(!anuncio.contains("$"), "sin huecos a la vista: {anuncio}");
    }

    #[test]
    fn el_anuncio_esta_en_el_idioma_de_la_ventana() {
        // Los tres mensajes son enteros y traducidos: si alguno se armara pegando trozos, se
        // vería aquí como el español en una ventana inglesa.
        let en_es = Ajustes::en_blanco(Language::from_locale("es").expect("hay español"));
        let en_ingles = Ajustes::en_blanco(Language::from_locale("en-US").expect("hay inglés"));
        let resultado = crate::servicio::Resultado::Aplicada(recarga_con_revision(3));
        let es = anuncio_de_guardado(&en_es, &resultado);
        let ingles = anuncio_de_guardado(&en_ingles, &resultado);
        assert_ne!(es, ingles);
        assert!(ingles.contains("Saved"), "{ingles}");
    }

    // ── Cuando no queda nada que ofrecer ──────────────────────────────────────

    #[test]
    fn con_todo_puesto_la_seccion_se_sabe_completa() {
        // Es el caso que confundía: la lista de disponibles se queda vacía porque los dos
        // modelos que pueden atender la habilidad ya están en la cadena, no porque no haya
        // nada descubierto. El aviso tiene que decir lo segundo, no lo primero.
        let mut ajustes = con_modelos();
        // La habilidad, a mano: sin cadenas previas no hay una que copiar, y la vista enseña
        // la que esté activa, así que hay que decir cuál es.
        let habilidad = Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        };
        let groq = ProviderId::new("groq").expect("identificador válido");
        for modelo in ["grande", "pequeno"] {
            ajustes
                .anadir_modelo_a_cadena(&habilidad, &groq, modelo)
                .expect("el modelo está descubierto");
        }
        ajustes.cambiar_habilidad(habilidad.clone());

        let vista = componer(&ajustes);
        assert!(
            vista.cadena.disponibles.is_empty(),
            "no debería quedar nada: {:?}",
            vista.cadena.disponibles
        );
        assert!(
            vista.cadena.completo,
            "y tiene que saberse que es porque ya está todo puesto"
        );
    }

    #[test]
    fn sin_nada_descubierto_la_seccion_no_se_da_por_completa() {
        // El otro caso, que es el que sí pide configurar un proveedor: aquí no es que esté
        // todo puesto, es que no hay nada. Distinguirlos es el arreglo entero.
        let vista = componer(&ajustes_con_dos());
        assert!(vista.cadena.disponibles.is_empty());
        assert!(
            !vista.cadena.completo,
            "sin descubrimiento no puede darse por completo"
        );
    }

    #[test]
    fn si_queda_algo_por_ofrecer_no_se_da_por_completa() {
        // Con algo que añadir, el botón está vivo y el aviso no se enseña. Marcarlo como
        // completo apagaría el botón por la puerta de atrás.
        let mut ajustes = con_modelos();
        let habilidad = Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        };
        let groq = ProviderId::new("groq").expect("identificador válido");
        ajustes
            .anadir_modelo_a_cadena(&habilidad, &groq, "grande")
            .expect("está descubierto");
        ajustes.cambiar_habilidad(habilidad);

        // Queda «pequeno» por ofrecer, así que no está completo.
        let vista = componer(&ajustes);
        assert_eq!(vista.cadena.disponibles.len(), 1);
        assert!(!vista.cadena.completo);
    }
}
