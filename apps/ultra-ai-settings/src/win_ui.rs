//! La ventana de configuración en Windows, sobre WinUI 3 (`windows-reactor`).
//!
//! Es un **renderizador** de la misma [`Vista`] que pinta la de Linux: no decide nada,
//! manda [`Accion`]es a [`aplicar`] y vuelve a pintar. Que las dos partan del mismo
//! sitio es lo que impide que Windows y Linux acaben comportándose distinto.
//!
//! # Un detalle de Reactor que costó una ventana a medias
//!
//! `StackPanel::children` **fija** los hijos, no los acumula: cada llamada sustituye lo
//! anterior. Construir el panel con llamadas sucesivas —como se haría con un contenedor
//! normal— deja en pantalla solo lo último que se añadió, y fue exactamente lo que hizo
//! desaparecer el desplegable de idioma. Por eso aquí se junta todo en un `Vec<View>` y se
//! llama a `children` **una sola vez**.
//!
//! # Accesibilidad
//!
//! Cada control lleva su `automation_name`, y **cada botón el suyo**: «Subir» repetido en
//! veinte filas no distingue nada al recorrer con el lector, así que el nombre dice qué
//! escalón y de qué capacidad. Los campos llevan su rótulo en `header`, que es como WinUI
//! asocia el rótulo con el campo. La línea de estado es la **región viva**, declarada con
//! `automation_live_setting`: Windows no entrega el anuncio con urgencia como `announce`
//! en GTK, sino que marca la región. Y el desplegable de idioma se anuncia con el **mismo
//! mensaje** que el de la ventana de subtítulos —«Idioma: X»—, no con el título de la
//! ventana, que no diría qué es ese control.

use std::path::PathBuf;
use std::rc::Rc;

use ultra_ai_config::{ApiFlavour, Capability, CredentialRef, TimestampNeed};
use ultra_i18n::Arg;
use windows_reactor::*;

use crate::i18n::{self, etiquetas, no_disponible};
use crate::model::Ajustes;
use crate::vista::{self, Accion};

/// Lo que la ventana se dice a sí misma.
#[derive(Debug, Clone)]
enum Message {
    /// El idioma elegido en el desplegable.
    ElegirIdioma(Option<usize>),
    /// Quitar un proveedor del catálogo.
    Quitar(String),
    /// Cargar un proveedor en el formulario para editarlo.
    Editar(String),
    /// El identificador escrito en el formulario.
    EditId(Rc<str>),
    /// El nombre escrito en el formulario.
    EditNombre(Rc<str>),
    /// La dirección de la API escrita en el formulario.
    EditUrl(Rc<str>),
    /// El nombre de la credencial escrita en el formulario.
    EditCredencial(Rc<str>),
    /// El tipo de credencial elegido.
    CambiarTipo(Option<usize>),
    /// El dialecto de API elegido.
    CambiarDialecto(Option<usize>),
    /// Marcar o desmarcar una capacidad, por su posición.
    AlternarCapacidad(usize),
    /// Dar de alta lo que hay en el formulario.
    Alta,
    /// Guardar la configuración.
    Guardar,
    /// Una acción del núcleo, con sus datos.
    Escalon(Accion),
}

/// Lo que hay escrito en el formulario, que todavía no es configuración.
#[derive(Debug, Clone)]
struct Formulario {
    id: String,
    nombre: String,
    url: String,
    credencial: String,
    tipo: usize,
    dialecto: usize,
    capacidades: Vec<bool>,
}

/// La ventana.
struct AjustesWindow {
    ajustes: Ajustes,
    ruta: PathBuf,
    formulario: Formulario,
    /// Lo que dice la región viva.
    mensaje: String,
}

/// Las capacidades que se pueden marcar en el formulario.
fn capacidades_ofrecidas() -> Vec<Capability> {
    vec![
        Capability::SpeechToText {
            timestamps: TimestampNeed::Word,
        },
        Capability::SpeechToText {
            timestamps: TimestampNeed::Segment,
        },
        Capability::TextToSpeech {
            voice_cloning: false,
        },
        Capability::TextToSpeech {
            voice_cloning: true,
        },
        Capability::ImageUnderstanding,
        Capability::VideoUnderstanding { max_minutes: None },
        Capability::TextGeneration,
        Capability::Embeddings,
    ]
}

/// Los dialectos de API que se ofrecen.
///
/// Son tres y no cinco: Groq y Mistral hablan el dialecto de OpenAI, así que elegirlos aparte
/// no cambiaba nada y hacía creer que sí.
const DIALECTOS: [(&str, ApiFlavour); 3] = [
    ("OpenAI compatible", ApiFlavour::OpenAiCompatible),
    ("Anthropic", ApiFlavour::Anthropic),
    ("Google", ApiFlavour::Google),
];

impl Component for AjustesWindow {
    type Input = (Ajustes, PathBuf);
    type Message = Message;

    fn create(input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            ajustes: input.0.clone(),
            ruta: input.1.clone(),
            formulario: Formulario {
                id: String::new(),
                nombre: String::new(),
                url: String::new(),
                credencial: String::new(),
                tipo: 0,
                dialecto: 0,
                capacidades: vec![false; capacidades_ofrecidas().len()],
            },
            mensaje: String::new(),
        }
    }

    fn update(&mut self, message: Message, _context: &ComponentContext<Self>) {
        match message {
            Message::EditId(texto) => self.formulario.id = texto.to_string(),
            Message::EditNombre(texto) => self.formulario.nombre = texto.to_string(),
            Message::EditUrl(texto) => self.formulario.url = texto.to_string(),
            Message::EditCredencial(texto) => self.formulario.credencial = texto.to_string(),
            Message::CambiarTipo(indice) => {
                // El tipo de credencial no es parte de la configuración hasta que se da de
                // alta el proveedor: aquí solo se recuerda lo elegido.
                if let Some(indice) = indice {
                    self.formulario.tipo = indice;
                }
            }
            Message::CambiarDialecto(indice) => {
                if let Some(indice) = indice {
                    self.formulario.dialecto = indice;
                }
            }
            Message::AlternarCapacidad(indice) => {
                if let Some(casilla) = self.formulario.capacidades.get_mut(indice) {
                    *casilla = !*casilla;
                }
            }
            Message::Editar(id) => self.cargar(&id),
            Message::Quitar(id) => {
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                if let Some(id) = ultra_ai_config::ProviderId::new(id) {
                    self.ajustes.quitar_proveedor(&id);
                    self.mensaje = e.proveedor_quitado.clone();
                }
            }
            Message::Alta => self.dar_de_alta(),
            Message::Guardar => self.guardar(),
            Message::ElegirIdioma(indice) => {
                if let Some(indice) = indice {
                    self.aplicar_accion(&Accion::ElegirIdioma(indice));
                }
            }
            Message::Escalon(accion) => self.aplicar_accion(&accion),
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let textos = i18n::textos(self.ajustes.idioma());
        // Todas las cadenas salen del catálogo: si solo saliera el título y el botón de
        // guardar, cambiar de idioma no cambiaría la ventana, que es justo lo que pasaba.
        let e = etiquetas(&textos);
        let vista = vista::componer(&self.ajustes);

        // Todo se junta en una lista y se pasa a `children` UNA vez: esa función fija los
        // hijos en lugar de acumularlos, así que llamarla varias veces deja en pantalla
        // solo lo último.
        let mut piezas: Vec<View> = Vec::new();

        // El idioma, con el nombre accesible que ya usa la ventana de subtítulos: dice qué
        // es el control y cuál está puesto. El título de la ventana no serviría para eso.
        let idioma_actual = self.ajustes.idioma().native_name().to_string();
        let nombre_del_idioma = textos.format(
            "language-announce",
            &[("language", Arg::Text(&idioma_actual))],
        );
        piezas.push(TextBlock::new().text(nombre_del_idioma.clone()).into());
        piezas.push(
            ComboBox::new()
                .automation_name(nombre_del_idioma)
                .items_source(vista.idiomas.clone())
                .selected_index(Some(vista.idioma))
                .on_selection_changed(context.callback(Message::ElegirIdioma))
                .into(),
        );

        // Los proveedores, con el estado en palabras.
        piezas.push(TextBlock::new().text(e.proveedores.clone()).into());
        for fila in &vista.proveedores {
            let estado = match (&fila.detalle, fila.listo) {
                (_, true) => e.listo.clone(),
                (Some(detalle), false) => no_disponible(&textos, detalle),
                // Sin motivo no se puede decir más, y decir menos sería mentir.
                (None, false) => no_disponible(&textos, &e.listo),
            };
            piezas.push(
                TextBlock::new()
                    .text(format!("{} — {} — {estado}", fila.nombre, fila.donde))
                    .into(),
            );
            piezas.push(
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        Button::new()
                            .automation_name(format!("editar el proveedor {}", fila.nombre))
                            .content(e.editar.clone())
                            .on_click(context.message(Message::Editar(fila.id.clone()))),
                        Button::new()
                            .automation_name(format!("quitar el proveedor {}", fila.nombre))
                            .content("Quitar")
                            .on_click(context.message(Message::Quitar(fila.id.clone()))),
                    ))
                    .into(),
            );
        }

        // Una sección por capacidad, incluidas las que no tienen cadena: es como se ve lo
        // que falta, en vez de solo lo que hay.
        for seccion in &vista.cadenas {
            piezas.push(TextBlock::new().text(seccion.capacidad.clone()).into());
            if !seccion.enrutable {
                piezas.push(TextBlock::new().text(e.sin_cadena.clone()).into());
            }
            for (posicion, proveedor) in seccion.escalones.iter().enumerate() {
                let capacidad = seccion.capacidad.clone();
                piezas.push(
                    TextBlock::new()
                        .text(format!("{}. {proveedor}", posicion + 1))
                        .into(),
                );
                piezas.push(
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(8.0)
                        .children((
                            Button::new()
                                .automation_name(format!("subir {proveedor} en {capacidad}"))
                                .content(e.subir.clone())
                                .on_click(context.message(Message::Escalon(
                                    Accion::SubirEscalon {
                                        capacidad: capacidad.clone(),
                                        posicion,
                                    },
                                ))),
                            Button::new()
                                .automation_name(format!("bajar {proveedor} en {capacidad}"))
                                .content(e.bajar.clone())
                                .on_click(context.message(Message::Escalon(
                                    Accion::BajarEscalon {
                                        capacidad: capacidad.clone(),
                                        posicion,
                                    },
                                ))),
                            Button::new()
                                .automation_name(format!("quitar {proveedor} de {capacidad}"))
                                .content("Quitar")
                                .on_click(context.message(Message::Escalon(
                                    Accion::QuitarEscalon {
                                        capacidad: capacidad.clone(),
                                        posicion,
                                    },
                                ))),
                        ))
                        .into(),
                );
            }

            // Añadir un escalón.
            let ids: Vec<String> = self
                .ajustes
                .config()
                .providers
                .keys()
                .map(ToString::to_string)
                .collect();
            if let Some(primero) = ids.first().cloned() {
                let capacidad = seccion.capacidad.clone();
                piezas.push(
                    Button::new()
                        .automation_name(format!(
                            "añadir el proveedor {primero} a la cadena de {capacidad}"
                        ))
                        .content(e.anadir_a_cadena.clone())
                        .on_click(context.message(Message::Escalon(Accion::AgregarEscalon {
                            capacidad: capacidad.clone(),
                            proveedor: primero,
                        })))
                        .into(),
                );
            }
        }

        // El formulario de alta y edición.
        let mut capacidades = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0);
        for (indice, capacidad) in capacidades_ofrecidas().iter().enumerate() {
            let marcada = self
                .formulario
                .capacidades
                .get(indice)
                .copied()
                .unwrap_or(false);
            capacidades = capacidades.children((CheckBox::new()
                .automation_name(format!("capacidad {}", capacidad.slug()))
                .content(capacidad.slug())
                .is_checked(marcada)
                .on_click(context.message(Message::AlternarCapacidad(indice))),));
        }

        piezas.push(
            StackPanel::new()
                .spacing(8.0)
                .children((
                    TextBlock::new().text(e.proveedor.clone()),
                    TextBox::new()
                        .header(e.identificador.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.identificador))
                        .text(self.formulario.id.clone())
                        .on_text_changed(context.callback(Message::EditId)),
                    TextBox::new()
                        .header(e.nombre.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.nombre))
                        .text(self.formulario.nombre.clone())
                        .on_text_changed(context.callback(Message::EditNombre)),
                    TextBox::new()
                        .header(e.direccion.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.direccion))
                        .text(self.formulario.url.clone())
                        .on_text_changed(context.callback(Message::EditUrl)),
                    ComboBox::new()
                        .automation_name(e.tipo_credencial.clone())
                        .items_source(e.tipos.to_vec())
                        .selected_index(Some(self.formulario.tipo))
                        .on_selection_changed(context.callback(Message::CambiarTipo)),
                    TextBox::new()
                        .header(e.nombre_credencial.clone())
                        .automation_name(e.nombre_credencial.clone())
                        .text(self.formulario.credencial.clone())
                        .on_text_changed(context.callback(Message::EditCredencial)),
                    ComboBox::new()
                        .automation_name(e.dialecto.clone())
                        .items_source(
                            DIALECTOS
                                .iter()
                                .map(|(nombre, _)| *nombre)
                                .collect::<Vec<_>>(),
                        )
                        .selected_index(Some(self.formulario.dialecto))
                        .on_selection_changed(context.callback(Message::CambiarDialecto)),
                    capacidades,
                    Button::new()
                        .automation_name(e.alta.clone())
                        .content(e.alta.clone())
                        .on_click(context.message(Message::Alta)),
                ))
                .into(),
        );

        // La línea de estado es la región viva: declararla educada es lo que hace que el
        // lector la lea cuando cambia.
        piezas.push(
            TextBlock::new()
                .automation_name(e.estado.clone())
                .text(self.mensaje.clone())
                .automation_live_setting(AutomationLiveSetting::Polite)
                .into(),
        );
        piezas.push(
            Button::new()
                .automation_name(e.guardar.clone())
                .content(e.guardar.clone())
                .on_click(context.message(Message::Guardar))
                .into(),
        );

        let cuerpo = StackPanel::new().spacing(12.0).children(piezas);
        context.window_frame(textos.text("settings-title"), cuerpo)
    }
}

impl AjustesWindow {
    /// Aplica una acción del núcleo y deja el resultado en la región viva.
    fn aplicar_accion(&mut self, accion: &Accion) {
        let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
        match vista::aplicar(&mut self.ajustes, accion) {
            Ok(()) => self.mensaje = e.hecho.clone(),
            Err(motivo) => self.mensaje = motivo,
        }
    }

    /// Carga un proveedor en el formulario para editarlo.
    fn cargar(&mut self, id: &str) {
        let Some(id) = ultra_ai_config::ProviderId::new(id) else {
            return;
        };
        let Some(proveedor) = self.ajustes.config().providers.get(&id) else {
            return;
        };

        self.formulario.id = id.to_string();
        self.formulario.nombre = proveedor.display_name.clone();
        self.formulario.url = match &proveedor.location {
            ultra_ai_config::ProviderLocation::RemoteApi { base_url, .. } => base_url.clone(),
            _ => String::new(),
        };
        match &proveedor.credential {
            CredentialRef::EnvVar { name } => {
                self.formulario.tipo = 0;
                self.formulario.credencial = name.clone();
            }
            CredentialRef::Keyring { entry } => {
                self.formulario.tipo = 1;
                self.formulario.credencial = entry.clone();
            }
            CredentialRef::None => {
                self.formulario.tipo = 2;
                self.formulario.credencial.clear();
            }
        }
        for (indice, capacidad) in capacidades_ofrecidas().iter().enumerate() {
            if let Some(casilla) = self.formulario.capacidades.get_mut(indice) {
                *casilla = proveedor.capabilities.contains(capacidad);
            }
        }
    }

    /// Da de alta lo que hay en el formulario.
    fn dar_de_alta(&mut self) {
        let referencia = match self.formulario.tipo {
            0 => CredentialRef::EnvVar {
                name: self.formulario.credencial.clone(),
            },
            1 => CredentialRef::Keyring {
                entry: self.formulario.credencial.clone(),
            },
            _ => CredentialRef::None,
        };

        // La credencial es una REFERENCIA: si el tipo la pide y el campo está vacío, se
        // avisa en vez de guardar una referencia a nada.
        if !matches!(referencia, CredentialRef::None)
            && self.formulario.credencial.trim().is_empty()
        {
            self.mensaje = etiquetas(&i18n::textos(self.ajustes.idioma()))
                .falta_credencial
                .clone();
            return;
        }

        let dialecto = DIALECTOS
            .get(self.formulario.dialecto)
            .map_or(ApiFlavour::OpenAiCompatible, |(_, dialecto)| *dialecto);

        let capacidades: Vec<Capability> = capacidades_ofrecidas()
            .into_iter()
            .enumerate()
            .filter(|(indice, _)| {
                self.formulario
                    .capacidades
                    .get(*indice)
                    .copied()
                    .unwrap_or(false)
            })
            .map(|(_, capacidad)| capacidad)
            .collect();

        let proveedor = Ajustes::proveedor_remoto(
            &self.formulario.nombre,
            &self.formulario.url,
            dialecto,
            referencia,
            capacidades,
        );

        let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
        match self
            .ajustes
            .guardar_proveedor(&self.formulario.id, proveedor)
        {
            Ok(_) => self.mensaje = e.proveedor_guardado.clone(),
            Err(error) => self.mensaje = error.to_string(),
        }
    }

    /// Guarda la configuración y lo cuenta.
    fn guardar(&mut self) {
        match self.ajustes.guardar(&self.ruta) {
            Ok(()) => {
                self.mensaje = etiquetas(&i18n::textos(self.ajustes.idioma()))
                    .guardada
                    .clone();
            }
            Err(motivo) => self.mensaje = motivo,
        }
    }
}

/// Abre la ventana.
///
/// # Errors
///
/// Devuelve el motivo si Windows no puede crear la ventana, que es lo que ocurre cuando
/// falta el entorno de ejecución de Windows App.
pub fn arrancar(ajustes: Ajustes, ruta: PathBuf) -> Result<(), String> {
    App::run_component::<AjustesWindow>((ajustes, ruta)).map_err(|error| error.to_string())
}
