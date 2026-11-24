//! # ultra-ui-gtk
//!
//! Interfaz de Linux con GTK4.
//!
//! ## Por qué GTK4
//!
//! GTK4 es la opción madura en Linux y su accesibilidad va por AT-SPI, que es lo
//! que lee Orca. Se usa GTK4 y no GTK3 por dos motivos: la accesibilidad está
//! integrada en el propio juego de herramientas y el ciclo de vida de GTK3 está
//! terminado.
//!
//! Los controles son los de siempre —`Button`, `ListBox`, `Label`—, y GTK saca
//! el nombre accesible de la propia etiqueta visible, así que no hay que
//! inventarlo: solo se pone a mano donde no hay texto que leer.
//!
//! ## Lo que esta interfaz sí hace y la de Windows todavía no
//!
//! GTK expone `announce`, que es el anuncio por AT-SPI: decir algo al lector sin
//! mover el foco. Es el equivalente exacto de las notificaciones de UI Automation
//! y aquí **sí** se entrega, así que la política de `ultra-a11y` llega hasta el
//! final y se puede decir que está conectada, no solo declarada.
//!
//! ## Solo Linux
//!
//! Este crate compila vacío fuera de Linux.

#![cfg(target_os = "linux")]

use gtk::prelude::*;
use gtk::{
    AccessibleAnnouncementPriority, Application, ApplicationWindow, Button, Label, ListBox,
    Orientation, ScrolledWindow, accessible,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use ultra_a11y::{LiveRegion, Priority};
use ultra_core::CaptionEntry;
use ultra_i18n::{Arg, Translator, resolve_language};

/// Identificador de la aplicación, con la convención de nombre invertido.
const APP_ID: &str = "org.ultracreativesuite.UltraCaptions";

/// El estado de la ventana.
struct State {
    translator: Translator,
    captions: Vec<CaptionEntry>,
    selected: Option<usize>,
    /// La política de anuncios: decide qué llega de verdad al lector.
    live: LiveRegion,
}

impl State {
    fn new() -> Self {
        Self {
            translator: Translator::new(resolve_language(None)),
            captions: Vec::new(),
            selected: None,
            live: LiveRegion::new(),
        }
    }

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
    fn publish_status(&mut self, message: String) {
        self.live.publish(message, Priority::Polite);
    }

    /// Publica un aviso que interrumpe.
    fn publish_urgent(&mut self, message: String) {
        self.live.publish(message, Priority::Assertive);
    }

    /// Lo que la política ha decidido que hay que decir, si hay algo.
    fn take_announcement(&mut self) -> Option<(String, Priority)> {
        self.live
            .take()
            .map(|announcement| (announcement.text, announcement.priority))
    }
}

/// Lo que se comparte con los manejadores de eventos.
type Shared = Rc<RefCell<State>>;

/// Los controles de la ventana.
///
/// Es `Clone` porque los objetos de GTK son contadores de referencias: clonarlos
/// es copiar un puntero, que es justo lo que hace falta para moverlos dentro de
/// los manejadores de eventos.
#[derive(Clone)]
struct Widgets {
    header: Label,
    new_line: Button,
    delete_line: Button,
    language: Button,
    list: ListBox,
    status: Label,
}

/// Abre la ventana de la aplicación.
///
/// # Errors
///
/// Devuelve un mensaje si no se puede arrancar, que es lo que ocurre cuando no
/// hay ningún servidor gráfico al que conectarse.
pub fn run() -> Result<(), String> {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    // `run` devuelve el código de salida del bucle de la interfaz, que aquí no
    // es un error de la aplicación.
    app.run();
    Ok(())
}

fn build_ui(app: &Application) {
    let state: Shared = Rc::new(RefCell::new(State::new()));

    let widgets = Widgets {
        header: Label::new(None),
        new_line: Button::new(),
        delete_line: Button::new(),
        language: Button::new(),
        list: ListBox::new(),
        status: Label::new(None),
    };

    // La lista va dentro de un contenedor con barra, que es lo que permite
    // recorrerla con el teclado aunque tenga muchas líneas.
    let scroller = ScrolledWindow::builder()
        .child(&widgets.list)
        .vexpand(true)
        .build();

    let toolbar = gtk::Box::new(Orientation::Horizontal, 8);
    toolbar.append(&widgets.new_line);
    toolbar.append(&widgets.delete_line);
    toolbar.append(&widgets.language);

    let content = gtk::Box::new(Orientation::Vertical, 12);
    content.append(&widgets.header);
    content.append(&toolbar);
    content.append(&scroller);
    content.append(&widgets.status);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Ultra Captions")
        .default_width(720)
        .default_height(520)
        .child(&content)
        .build();

    refresh_texts(&state, &widgets);
    rebuild_rows(&state, &widgets.list);

    // ── Añadir una línea ────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.new_line.clone().connect_clicked(move |_| {
            {
                let mut state = state.borrow_mut();
                state
                    .captions
                    .push(CaptionEntry::new(Duration::ZERO, Duration::ZERO, ""));
                state.selected = Some(state.captions.len() - 1);
                let message = state.translator.plural(
                    "status-imported",
                    state.captions.len(),
                    &[("file", Arg::Text("—"))],
                );
                state.publish_status(message);
            }
            after_change(&state, &widgets);
        });
    }

    // ── Borrar la línea seleccionada ────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.delete_line.clone().connect_clicked(move |_| {
            let did_change = {
                let mut state = state.borrow_mut();
                match state.selected.filter(|i| *i < state.captions.len()) {
                    Some(index) => {
                        state.captions.remove(index);
                        state.selected = if state.captions.is_empty() {
                            None
                        } else {
                            Some(index.min(state.captions.len() - 1))
                        };
                        let message = state.translator.plural(
                            "status-exported",
                            state.captions.len(),
                            &[("file", Arg::Text("—"))],
                        );
                        state.publish_status(message);
                        true
                    }
                    None => false,
                }
            };

            if did_change {
                after_change(&state, &widgets);
            }
        });
    }

    // ── Cambiar de idioma ───────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.language.clone().connect_clicked(move |_| {
            {
                let mut state = state.borrow_mut();
                let next = state.translator.language().next();
                state.translator = Translator::new(next);
                let message = state.translator.format(
                    "language-announce",
                    &[("language", Arg::Text(next.native_name()))],
                );
                // El cambio de idioma sí interrumpe: el usuario acaba de pedirlo
                // y espera oírlo.
                state.publish_urgent(message);
            }
            refresh_texts(&state, &widgets);
            rebuild_rows(&state, &widgets.list);
            announce(&state, &widgets.status);
        });
    }

    // ── Elegir otra línea ───────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let status = widgets.status.clone();
        widgets.list.clone().connect_row_selected(move |_, row| {
            let index = row
                .map(gtk::ListBoxRow::index)
                .and_then(|index| usize::try_from(index).ok());
            {
                let mut state = state.borrow_mut();
                state.selected = index;
                if let Some(label) = index
                    .and_then(|index| state.captions.get(index))
                    .map(|caption| state.row_label(caption))
                {
                    state.publish_status(label);
                }
            }
            announce(&state, &status);
        });
    }

    window.present();
}

/// Refresca todo lo que depende del estado y anuncia lo que toque.
///
/// Se llama después de cualquier cambio, y en este orden: primero la pantalla,
/// luego el lector. Así lo que se oye siempre corresponde con lo que se ve.
fn after_change(state: &Shared, widgets: &Widgets) {
    rebuild_rows(state, &widgets.list);
    announce(state, &widgets.status);
}

/// Deja que el lector de pantalla diga lo que la política haya decidido.
///
/// `announce` es el anuncio por AT-SPI: habla sin mover el foco, que es
/// justamente lo que se quiere. La urgencia de `ultra-a11y` se traduce a la de
/// GTK, que son las mismas dos ideas con otros nombres.
fn announce(state: &Shared, widget: &Label) {
    let Some((text, priority)) = state.borrow_mut().take_announcement() else {
        return;
    };

    let priority = match priority {
        Priority::Polite => AccessibleAnnouncementPriority::Medium,
        Priority::Assertive => AccessibleAnnouncementPriority::High,
    };

    widget.announce(&text, priority);
}

/// Pone todos los textos en el idioma actual.
fn refresh_texts(state: &Shared, widgets: &Widgets) {
    let state = state.borrow();

    widgets.header.set_text(&state.text("app-name"));

    let label = state.text("toolbar-new-line");
    widgets.new_line.set_label(&label);
    let help = state.text("toolbar-new-line-help");
    widgets
        .new_line
        .update_property(&[accessible::Property::Label(&help)]);

    let label = state.text("toolbar-delete-line");
    widgets.delete_line.set_label(&label);
    let help = state.text("toolbar-delete-line-help");
    widgets
        .delete_line
        .update_property(&[accessible::Property::Label(&help)]);

    // El botón muestra el idioma al que cambiará, escrito en ese idioma.
    let next = state.translator.language().next();
    widgets.language.set_label(next.native_name());
    let switch = state.translator.format(
        "language-switch",
        &[("language", Arg::Text(next.native_name()))],
    );
    widgets
        .language
        .update_property(&[accessible::Property::Label(&switch)]);

    let captions = state.text("list-captions");
    widgets
        .list
        .update_property(&[accessible::Property::Label(&captions)]);

    let status = state.text("status-label");
    widgets
        .status
        .update_property(&[accessible::Property::Label(&status)]);
}

/// Vuelve a llenar la lista con las líneas actuales.
///
/// Cada fila es una etiqueta con la línea entera: principio, fin y texto. GTK
/// saca de ahí el nombre accesible, así que el lector lee la fila completa de una
/// vez en lugar de obligar a recorrer columnas.
fn rebuild_rows(state: &Shared, list: &ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    // Todo lo que hace falta se saca del estado **antes** de tocar la lista, y
    // el préstamo se suelta aquí: seleccionar una fila dispara el manejador de
    // selección, que vuelve a pedir el estado, y tenerlo prestado en ese momento
    // sería un bloqueo en tiempo de ejecución.
    let (rows, selected) = {
        let state = state.borrow();
        let rows: Vec<String> = state
            .captions
            .iter()
            .map(|caption| state.row_label(caption))
            .collect();
        (rows, state.selected)
    };

    for text in rows {
        let row = Label::new(Some(&text));
        row.set_halign(gtk::Align::Start);
        list.append(&row);
    }

    if let Some(index) = selected
        && let Ok(index) = i32::try_from(index)
        && let Some(row) = list.row_at_index(index)
    {
        list.select_row(Some(&row));
    }
}
