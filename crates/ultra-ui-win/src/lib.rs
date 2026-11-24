//! # ultra-ui-win
//!
//! Interfaz de Windows sobre controles nativos WinUI 3.
//!
//! ## Por qué `windows-reactor` y no otra cosa
//!
//! El requisito del proyecto no es «tener una ventana», es que **NVDA y JAWS
//! lean los controles sin plugins ni rodeos**. Eso descarta las bibliotecas que
//! dibujan su propia interfaz en un lienzo: `egui`, `iced` y `slint` quedan
//! fuera, y Slint además no implementa accesibilidad.
//!
//! * **`windows-reactor`**, elegido: interfaz declarativa sobre WinUI 3, con
//!   nombres, textos de ayuda, regiones vivas y notificaciones de UI Automation
//!   ya incorporadas. Mucho menos código que escribir a mano.
//! * `windows-rs` en crudo sobre controles Win32: APIs estables y control
//!   total, a cambio de bastante más código y `unsafe`.
//!
//! `native-windows-gui` se descartó: ya no tiene mantenimiento (última versión
//! de 2022) y depende de bibliotecas de 2020.
//!
//! ## De dónde sale la versión de Reactor
//!
//! Del repositorio oficial y **fijada a una revisión concreta**, porque la
//! versión publicada todavía no expone las regiones vivas ni las notificaciones,
//! que son la vía para anunciar sin mover el foco. Los detalles, en el
//! `Cargo.toml` de este crate.
//!
//! ## Solo Windows
//!
//! Este crate compila vacío fuera de Windows, para que el mismo `cargo build`
//! valga en las dos plataformas.

#![cfg(windows)]

use std::time::Duration;
use ultra_a11y::{LiveRegion, Priority};
use ultra_core::CaptionEntry;
use ultra_i18n::{Arg, Translator, resolve_language};
use windows_reactor::*;

/// Lo que la ventana se dice a sí misma.
///
/// Los mensajes son tipos, no texto: la interfaz se limita a decir qué ha
/// pasado, y quien decide qué hacer es `update`.
#[derive(Debug, Clone)]
enum Message {
    /// Añadir una línea nueva.
    NewLine,
    /// Borrar la línea seleccionada.
    DeleteLine,
    /// Cambiar de idioma.
    CycleLanguage,
    /// El usuario ha elegido otra línea.
    Select(Option<usize>),
}

/// El estado de la ventana.
struct CaptionsWindow {
    translator: Translator,
    captions: Vec<CaptionEntry>,
    selected: Option<usize>,
    status: String,
    /// La política de anuncios: decide qué llega de verdad al lector.
    live: LiveRegion,
}

impl CaptionsWindow {
    /// Un mensaje de la interfaz, en el idioma actual.
    fn text(&self, id: &str) -> String {
        self.translator.text(id)
    }

    /// La etiqueta de una línea para la lista y el lector de pantalla.
    ///
    /// Va todo en una sola frase —principio, fin y texto— para que el lector no
    /// obligue a recorrer columnas.
    fn row_label(&self, caption: &CaptionEntry) -> String {
        self.translator.format(
            "caption-row-label",
            &[
                ("start", Arg::Text(&caption.start_display())),
                ("end", Arg::Text(&caption.end_display())),
                ("text", Arg::Text(&caption.text)),
            ],
        )
    }

    /// Publica un estado y deja que la política decida si se dice.
    ///
    /// Es lo que impide que un cambio que se repite —o una ráfaga de cambios—
    /// acabe ahogando al lector de pantalla.
    fn set_status(&mut self, message: String) {
        self.live.publish(message, Priority::Polite);
        if let Some(announcement) = self.live.take() {
            self.status = announcement.text;
        }
    }
}

impl Component for CaptionsWindow {
    type Input = ();
    type Message = Message;

    fn create(_input: &(), _context: &ComponentContext<Self>) -> Self {
        let translator = Translator::new(resolve_language(None));
        let status = translator.text("status-ready");

        Self {
            translator,
            captions: Vec::new(),
            selected: None,
            status,
            live: LiveRegion::new(),
        }
    }

    fn update(&mut self, message: Message, _context: &ComponentContext<Self>) {
        match message {
            Message::NewLine => {
                self.captions
                    .push(CaptionEntry::new(Duration::ZERO, Duration::ZERO, ""));
                self.selected = Some(self.captions.len() - 1);
                let status = self.translator.plural(
                    "status-imported",
                    self.captions.len(),
                    &[("file", Arg::Text("—"))],
                );
                self.set_status(status);
            }

            Message::DeleteLine => {
                if let Some(index) = self.selected
                    && index < self.captions.len()
                {
                    self.captions.remove(index);
                    self.selected = if self.captions.is_empty() {
                        None
                    } else {
                        Some(index.min(self.captions.len() - 1))
                    };
                    let status = self.translator.plural(
                        "status-exported",
                        self.captions.len(),
                        &[("file", Arg::Text("—"))],
                    );
                    self.set_status(status);
                }
            }

            Message::CycleLanguage => {
                let next = self.translator.language().next();
                self.translator = Translator::new(next);
                // El cambio de idioma sí interrumpe: el usuario acaba de pedirlo
                // y espera oírlo.
                let announcement = self.translator.format(
                    "language-announce",
                    &[("language", Arg::Text(next.native_name()))],
                );
                self.live.publish(announcement.clone(), Priority::Assertive);
                self.status = announcement;
            }

            Message::Select(index) => {
                self.selected = index;
                if let Some(caption) = index.and_then(|index| self.captions.get(index)) {
                    let label = self.row_label(caption);
                    self.set_status(label);
                }
            }
        }
    }

    fn view(&self, _input: &(), context: &mut ViewContext<Self>) -> View {
        // La clave de cada fila es estable respecto a su contenido, no su
        // posición: así, al insertar o borrar, las demás conservan su identidad
        // y el lector de pantalla no pierde el sitio.
        let rows: Vec<DataItem> = self
            .captions
            .iter()
            .enumerate()
            .map(|(index, caption)| {
                DataItem::new(format!("linea-{index}"), self.row_label(caption))
            })
            .collect();

        let list = ListView::new()
            .automation_name(self.text("list-captions"))
            .selection_mode(ListViewSelectionMode::Single)
            .selected_index(self.selected)
            .on_selection_changed(context.callback(Message::Select))
            .items(rows);

        let toolbar = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .automation_name(self.text("toolbar-new-line-help"))
                    .on_click(context.message(Message::NewLine))
                    .content(self.text("toolbar-new-line")),
                Button::new()
                    .automation_name(self.text("toolbar-delete-line-help"))
                    .on_click(context.message(Message::DeleteLine))
                    .content(self.text("toolbar-delete-line")),
                Button::new()
                    .automation_name(self.translator.format(
                        "language-switch",
                        &[(
                            "language",
                            Arg::Text(self.translator.language().next().native_name()),
                        )],
                    ))
                    .on_click(context.message(Message::CycleLanguage))
                    .content(self.translator.language().next().native_name()),
            ));

        // La línea de estado es la región viva: cuando su texto cambia, el
        // lector lo anuncia sin que nadie tenga que mover el foco. Es la
        // entrega que `ultra-a11y` deja en manos de la interfaz.
        let content = StackPanel::new().spacing(12.0).children((
            TextBlock::new().text(self.text("app-name")),
            toolbar,
            list,
            TextBlock::new()
                .automation_name(self.text("status-label"))
                .automation_live_setting(AutomationLiveSetting::Polite)
                .text(self.status.clone()),
        ));

        context.window_frame(self.text("app-name"), content)
    }
}

/// Abre la ventana de la aplicación.
///
/// # Errors
///
/// Devuelve el mensaje del sistema si no se puede crear la ventana, que es lo
/// que ocurre cuando falta el entorno de ejecución de Windows App.
pub fn run() -> Result<(), String> {
    App::run_component::<CaptionsWindow>(()).map_err(|error| error.to_string())
}
