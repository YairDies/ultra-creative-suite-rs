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
use ultra_ai_config::{Capability, CredentialRef, ProviderLocation, SuiteConfig, TimestampNeed};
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
    /// Poner un proveedor al final de la cadena de una capacidad.
    AgregarEscalon {
        /// Capacidad, por su nombre estable.
        capacidad: String,
        /// Proveedor que se añade.
        proveedor: String,
    },
    /// Subir un escalón dentro de su cadena.
    SubirEscalon {
        /// Capacidad, por su nombre estable.
        capacidad: String,
        /// Posición actual.
        posicion: usize,
    },
    /// Bajar un escalón dentro de su cadena.
    BajarEscalon {
        /// Capacidad, por su nombre estable.
        capacidad: String,
        /// Posición actual.
        posicion: usize,
    },
    /// Quitar un escalón de su cadena.
    QuitarEscalon {
        /// Capacidad, por su nombre estable.
        capacidad: String,
        /// Posición actual.
        posicion: usize,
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
/// La cadena de una capacidad, con sus escalones en orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeccionCadena {
    /// Capacidad, por su nombre estable.
    pub capacidad: String,
    /// Los escalones, del preferido al último recurso.
    pub escalones: Vec<String>,
    /// Si tiene al menos un escalón.
    pub enrutable: bool,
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
    /// Las cadenas de respaldo.
    pub cadenas: Vec<SeccionCadena>,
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
        cadenas: cadenas(ajustes.config()),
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

/// Las cadenas de las capacidades que la suite usa, aunque no tengan cadena todavía.
///
/// Se enseñan también las vacías a propósito: es la forma de que el usuario vea **lo que
/// falta** en vez de solo lo que hay.
fn cadenas(config: &SuiteConfig) -> Vec<SeccionCadena> {
    let mut capacidades: Vec<Capability> = config
        .chains
        .iter()
        .map(|cadena| cadena.capability.clone())
        .collect();

    for habitual in [
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        },
        Capability::TextGeneration,
        Capability::TextToSpeech {
            voice_cloning: false,
        },
    ] {
        if !capacidades.contains(&habitual) {
            capacidades.push(habitual);
        }
    }

    capacidades
        .into_iter()
        .map(|capacidad| {
            let escalones = config
                .chain_for(&capacidad)
                .map(|cadena| {
                    cadena
                        .steps
                        .iter()
                        .map(|paso| paso.provider.to_string())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            SeccionCadena {
                capacidad: capacidad.slug(),
                enrutable: !escalones.is_empty(),
                escalones,
            }
        })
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
        Accion::AgregarEscalon {
            capacidad,
            proveedor,
        } => {
            let Some(capacidad) = Capability::from_slug(capacidad) else {
                return Err(format!("no conozco la capacidad {capacidad}"));
            };
            let Some(proveedor) = ultra_ai_config::ProviderId::new(proveedor.clone()) else {
                return Err(format!("el identificador {proveedor} no vale"));
            };
            ajustes
                .agregar_escalon(capacidad, &proveedor)
                .map_err(|error| error.to_string())
        }
        Accion::SubirEscalon {
            capacidad,
            posicion,
        } => mover(ajustes, capacidad, *posicion, true),
        Accion::BajarEscalon {
            capacidad,
            posicion,
        } => mover(ajustes, capacidad, *posicion, false),
        Accion::QuitarEscalon {
            capacidad,
            posicion,
        } => {
            let Some(capacidad) = Capability::from_slug(capacidad) else {
                return Err("no conozco esa capacidad".to_string());
            };
            ajustes.quitar_escalon(&capacidad, *posicion);
            Ok(())
        }
    }
}

/// Mueve un escalón una posición arriba o abajo.
fn mover(
    ajustes: &mut Ajustes,
    capacidad: &str,
    posicion: usize,
    arriba: bool,
) -> Result<(), String> {
    let Some(capacidad) = Capability::from_slug(capacidad) else {
        return Err("no conozco esa capacidad".to_string());
    };
    // En los extremos no hay nada que hacer, y no es un error: es que el botón no aplica.
    let destino = if arriba {
        posicion.checked_sub(1)
    } else {
        Some(posicion + 1)
    };
    let Some(destino) = destino else {
        return Ok(());
    };
    match ajustes.mover_escalon(&capacidad, posicion, destino) {
        Ok(()) => Ok(()),
        // Mover más allá del final tampoco es un fallo del usuario: la lista es la que es.
        Err(ErrorDeEdicion::EscalonFuera { .. }) => Ok(()),
        Err(otro) => Err(otro.to_string()),
    }
}

#[cfg(test)]
mod pruebas {
    use ultra_ai_config::{ApiFlavour, WeightsState};
    use ultra_i18n::Language;

    use super::*;
    use crate::model::Ajustes;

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
        ajustes
            .guardar_proveedor(
                "local",
                Ajustes::proveedor_local(
                    "Whisper local",
                    ultra_ai_config::LocalRuntime::Whisper,
                    WeightsState::Ready,
                    vec![Capability::SpeechToText {
                        timestamps: TimestampNeed::Word,
                    }],
                ),
            )
            .expect("alta");
        ajustes
    }

    #[test]
    fn la_vista_ensena_lo_que_falta_aunque_no_haya_cadena() {
        // Si solo se enseñara lo que hay, la interfaz no diría qué le falta al usuario.
        let vista = componer(&ajustes_con_dos());
        assert!(
            vista
                .cadenas
                .iter()
                .any(|s| s.capacidad == "speech-to-text+word")
        );
        assert!(
            vista
                .cadenas
                .iter()
                .any(|s| s.capacidad == "text-generation")
        );
        assert!(!vista.titulo.is_empty());
        assert!(!vista.idiomas.is_empty());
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

    #[test]
    fn subir_y_bajar_el_escalon_cambia_el_orden_de_la_vista() {
        let mut ajustes = ajustes_con_dos();
        aplicar(
            &mut ajustes,
            &Accion::AgregarEscalon {
                capacidad: "speech-to-text+word".to_string(),
                proveedor: "groq".to_string(),
            },
        )
        .expect("se añade");
        aplicar(
            &mut ajustes,
            &Accion::AgregarEscalon {
                capacidad: "speech-to-text+word".to_string(),
                proveedor: "local".to_string(),
            },
        )
        .expect("se añade");
        let orden = |a: &Ajustes| {
            componer(a)
                .cadenas
                .into_iter()
                .find(|s| s.capacidad == "speech-to-text+word")
                .expect("hay cadena")
                .escalones
        };
        assert_eq!(orden(&ajustes), vec!["groq", "local"]);
        aplicar(
            &mut ajustes,
            &Accion::SubirEscalon {
                capacidad: "speech-to-text+word".to_string(),
                posicion: 1,
            },
        )
        .expect("se mueve");
        assert_eq!(orden(&ajustes), vec!["local", "groq"]);
        aplicar(
            &mut ajustes,
            &Accion::BajarEscalon {
                capacidad: "speech-to-text+word".to_string(),
                posicion: 0,
            },
        )
        .expect("se mueve");
        assert_eq!(orden(&ajustes), vec!["groq", "local"]);
    }

    #[test]
    fn mover_en_los_extremos_no_hace_nada_y_no_es_error() {
        // El botón de subir en el primero no debe dar un error: no hay nada que hacer.
        let mut ajustes = ajustes_con_dos();
        aplicar(
            &mut ajustes,
            &Accion::AgregarEscalon {
                capacidad: "speech-to-text+word".to_string(),
                proveedor: "groq".to_string(),
            },
        )
        .expect("se añade");
        assert!(
            aplicar(
                &mut ajustes,
                &Accion::SubirEscalon {
                    capacidad: "speech-to-text+word".to_string(),
                    posicion: 0,
                }
            )
            .is_ok()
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
}
