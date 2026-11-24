//! # ultra-ui-gtk
//!
//! Interfaz de Linux con GTK4.
//!
//! GTK4 es la opción madura en Linux y su accesibilidad va por AT-SPI, que es lo
//! que lee Orca. Se usa GTK4 y no GTK3 porque la accesibilidad está integrada en el
//! propio juego de herramientas y el ciclo de vida de GTK3 está terminado.
//!
//! GTK saca el nombre accesible de la propia etiqueta visible, así que no hay que
//! inventarlo: solo se pone a mano donde no hay texto que leer.
//!
//! Y expone `announce`, el anuncio por AT-SPI: decir algo al lector sin mover el
//! foco. Es el equivalente de las notificaciones de UI Automation y aquí **sí** se
//! entrega, así que la política de `ultra-a11y` llega hasta el final.
//!
//! Este crate compila vacío fuera de Linux.

#![cfg(target_os = "linux")]

use gtk::prelude::*;
use gtk::{
    AccessibleAnnouncementPriority, Application, ApplicationWindow, Button, Entry, Label, ListBox,
    Orientation, ScrolledWindow, accessible, glib,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ultra_a11y::{LiveRegion, Priority};
use ultra_ai::{SecretStore, build};
use ultra_core::CaptionEntry;
use ultra_i18n::{Arg, Translator, resolve_language};
use ultra_media::{Ffmpeg, MediaSource, Player};

/// Identificador de la aplicación, con la convención de nombre invertido.
const APP_ID: &str = "org.ultracreativesuite.UltraCaptions";

/// Cada cuánto se refresca la posición mientras suena.
const TICK: Duration = Duration::from_millis(200);

/// El medio que está abierto.
struct LoadedMedia {
    path: std::path::PathBuf,
    source: Ffmpeg,
    player: Option<Player>,
}

/// El estado de la ventana.
struct State {
    translator: Translator,
    captions: Vec<CaptionEntry>,
    selected: Option<usize>,
    /// La política de anuncios: decide qué llega de verdad al lector.
    live: LiveRegion,
    media: Option<LoadedMedia>,
    position: Duration,
    playing: bool,
    /// El latido que refresca la posición. Al quitarlo, se detiene.
    ticker: Option<glib::SourceId>,
}

impl State {
    fn new() -> Self {
        Self {
            translator: Translator::new(resolve_language(None)),
            captions: Vec::new(),
            selected: None,
            live: LiveRegion::new(),
            media: None,
            position: Duration::ZERO,
            playing: false,
            ticker: None,
        }
    }

    fn text(&self, id: &str) -> String {
        self.translator.text(id)
    }

    /// La etiqueta de una línea para la lista y el lector de pantalla.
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

    fn publish_status(&mut self, message: String) {
        self.live.publish(message, Priority::Polite);
    }

    fn publish_urgent(&mut self, message: String) {
        self.live.publish(message, Priority::Assertive);
    }

    fn take_announcement(&mut self) -> Option<(String, Priority)> {
        self.live
            .take()
            .map(|announcement| (announcement.text, announcement.priority))
    }

    fn position_text(&self) -> String {
        let position = ultra_core::format_timestamp(self.position);
        let duration = self
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration)
            .map_or_else(|| "--:--:--,---".to_string(), ultra_core::format_timestamp);
        format!("{position} / {duration}")
    }

    /// Abre un medio y deja lista la reproducción.
    fn open_media(&mut self, path: std::path::PathBuf) {
        self.media = None;
        self.position = Duration::ZERO;
        self.playing = false;

        match Ffmpeg::open(&path) {
            Ok(source) => {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |name| name.to_string_lossy().into_owned(),
                );
                let message = self
                    .translator
                    .format("status-loaded", &[("file", Arg::Text(&name))]);
                self.publish_status(message);
                self.media = Some(LoadedMedia {
                    path,
                    source,
                    player: None,
                });
            }
            Err(error) => {
                let message = self.translator.format(
                    "error-open-media",
                    &[("error", Arg::Text(&error.to_string()))],
                );
                self.publish_urgent(message);
            }
        }
    }
}

/// Lo que se comparte con los manejadores de eventos.
type Shared = Rc<RefCell<State>>;

/// El resultado de una transcripción, tal como viaja del hilo de trabajo al de la
/// interfaz. Se le da nombre porque escrito entero, entre el `Arc`, el `Mutex` y el
/// `Option`, el tipo se vuelve difícil de leer y de comprobar.
type Transcription = Result<Vec<CaptionEntry>, String>;

/// Los controles de la ventana.
#[derive(Clone)]
struct Widgets {
    header: Label,
    open: Button,
    transcribe: Button,
    play: Button,
    mark_start: Button,
    mark_end: Button,
    new_line: Button,
    delete_line: Button,
    import: Button,
    export: Button,
    language: Button,
    list: ListBox,
    detail_label: Label,
    line_text: Entry,
    settings_title: Label,
    settings_url: Entry,
    settings_model: Entry,
    settings_key: gtk::PasswordEntry,
    settings_save: Button,
    position: Label,
    status: Label,
}

/// Abre la ventana de la aplicación.
///
/// # Errors
///
/// Devuelve un mensaje si no se puede arrancar, que es lo que ocurre cuando no hay
/// ningún servidor gráfico al que conectarse.
pub fn run() -> Result<(), String> {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
    Ok(())
}

fn build_ui(app: &Application) {
    let state: Shared = Rc::new(RefCell::new(State::new()));

    let widgets = Widgets {
        header: Label::new(None),
        open: Button::new(),
        transcribe: Button::new(),
        play: Button::new(),
        mark_start: Button::new(),
        mark_end: Button::new(),
        new_line: Button::new(),
        delete_line: Button::new(),
        import: Button::new(),
        export: Button::new(),
        language: Button::new(),
        list: ListBox::new(),
        detail_label: Label::new(None),
        line_text: Entry::new(),
        settings_title: Label::new(None),
        settings_url: Entry::new(),
        settings_model: Entry::new(),
        // La clave va en un campo de clave de verdad: GTK lo expone con el papel
        // accesible que le corresponde, y así el lector lo anuncia como tal.
        settings_key: gtk::PasswordEntry::new(),
        settings_save: Button::new(),
        position: Label::new(None),
        status: Label::new(None),
    };

    let scroller = ScrolledWindow::builder()
        .child(&widgets.list)
        .vexpand(true)
        .build();

    let media_row = gtk::Box::new(Orientation::Horizontal, 8);
    media_row.append(&widgets.open);
    media_row.append(&widgets.transcribe);
    media_row.append(&widgets.play);
    media_row.append(&widgets.mark_start);
    media_row.append(&widgets.mark_end);

    let edit_row = gtk::Box::new(Orientation::Horizontal, 8);
    edit_row.append(&widgets.new_line);
    edit_row.append(&widgets.delete_line);
    edit_row.append(&widgets.import);
    edit_row.append(&widgets.export);
    edit_row.append(&widgets.language);

    let detail_row = gtk::Box::new(Orientation::Horizontal, 8);
    detail_row.append(&widgets.detail_label);
    widgets.line_text.set_hexpand(true);
    detail_row.append(&widgets.line_text);

    // Los ajustes se muestran tal como están guardados, para que se vea lo que hay
    // antes de cambiarlo. El fichero solo lleva lo público: la clave no está ahí.
    {
        let saved = ultra_ai::load().unwrap_or_else(|_| {
            ultra_ai::ProviderConfig::for_kind(ultra_ai::ProviderKind::LocalWhisper)
        });
        widgets.settings_url.set_text(&saved.base_url);
        widgets.settings_model.set_text(&saved.transcription_model);
    }

    let settings_row = gtk::Box::new(Orientation::Horizontal, 8);
    settings_row.append(&widgets.settings_title);
    widgets.settings_url.set_hexpand(true);
    settings_row.append(&widgets.settings_url);
    settings_row.append(&widgets.settings_model);
    settings_row.append(&widgets.settings_key);
    settings_row.append(&widgets.settings_save);

    let content = gtk::Box::new(Orientation::Vertical, 12);
    content.append(&widgets.header);
    content.append(&media_row);
    content.append(&edit_row);
    content.append(&detail_row);
    content.append(&settings_row);
    content.append(&scroller);
    content.append(&widgets.position);
    content.append(&widgets.status);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Ultra Captions")
        .default_width(760)
        .default_height(560)
        .child(&content)
        .build();

    refresh_texts(&state, &widgets);
    rebuild_rows(&state, &widgets.list);

    // ── Abrir un medio ──────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.open.clone().connect_clicked(move |_| {
            let filter = state.borrow().text("dialog-filter-media");
            const MEDIA: [&str; 6] = ["mp4", "mkv", "mov", "mp3", "wav", "m4a"];
            let elegido = rfd::FileDialog::new()
                .add_filter(&filter, &MEDIA)
                .pick_file();

            if let Some(path) = elegido {
                state.borrow_mut().open_media(path);
                after_change(&state, &widgets);
            }
        });
    }

    // ── Reproducir o pausar ─────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.play.clone().connect_clicked(move |_| {
            toggle_play(&state);
            after_change(&state, &widgets);
            start_tick(&state, &widgets);
        });
    }

    // ── Marcar tiempos ──────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.mark_start.clone().connect_clicked(move |_| {
            mark(&state, true);
            after_change(&state, &widgets);
        });
    }
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.mark_end.clone().connect_clicked(move |_| {
            mark(&state, false);
            after_change(&state, &widgets);
        });
    }

    // ── Añadir y borrar líneas ──────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.new_line.clone().connect_clicked(move |_| {
            {
                let mut state = state.borrow_mut();
                let position = state.position;
                state
                    .captions
                    .push(CaptionEntry::new(position, position, ""));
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

    // ── Exportar ────────────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.export.clone().connect_clicked(move |_| {
            let filter = state.borrow().text("dialog-filter-srt");
            let destino = rfd::FileDialog::new()
                .add_filter(&filter, &["srt"])
                .set_file_name("captions.srt")
                .save_file();

            if let Some(path) = destino {
                let (captions, name) = {
                    let state = state.borrow();
                    let name = path.file_name().map_or_else(
                        || path.display().to_string(),
                        |name| name.to_string_lossy().into_owned(),
                    );
                    (state.captions.clone(), name)
                };

                let outcome = ultra_core::export(&path, &captions);
                {
                    let mut state = state.borrow_mut();
                    match outcome {
                        Ok(()) => {
                            let count = captions.len();
                            let message = state.translator.plural(
                                "status-exported",
                                count,
                                &[("file", Arg::Text(&name))],
                            );
                            state.publish_status(message);
                        }
                        Err(error) => {
                            let message = state.translator.format(
                                "error-open-media",
                                &[("error", Arg::Text(&error.to_string()))],
                            );
                            state.publish_urgent(message);
                        }
                    }
                }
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
                state.publish_urgent(message);
            }
            refresh_texts(&state, &widgets);
            rebuild_rows(&state, &widgets.list);
            announce(&state, &widgets.status);
        });
    }

    // ── Importar ────────────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.import.clone().connect_clicked(move |_| {
            let filter = { state.borrow().text("dialog-filter-srt") };
            let elegido = rfd::FileDialog::new()
                .add_filter(&filter, &["srt"])
                .pick_file();

            let Some(path) = elegido else {
                return;
            };

            let outcome = ultra_core::import(&path);
            let name = path.file_name().map_or_else(
                || path.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            );

            {
                let mut state = state.borrow_mut();
                match outcome {
                    Ok(captions) => {
                        let count = captions.len();
                        state.captions = captions;
                        state.selected = None;
                        let message = state.translator.plural(
                            "status-imported",
                            count,
                            &[("file", Arg::Text(&name))],
                        );
                        state.publish_status(message);
                    }
                    Err(error) => {
                        let message = state.translator.format(
                            "error-open-media",
                            &[("error", Arg::Text(&error.to_string()))],
                        );
                        state.publish_urgent(message);
                    }
                }
            }
            after_change(&state, &widgets);
        });
    }

    // ── Editar el texto de la línea seleccionada ────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.line_text.clone().connect_changed(move |entry| {
            let text = entry.text().to_string();

            // Solo se escribe si de verdad cambia. Al refrescar la vista se pone el
            // texto en el campo, y eso dispara este mismo manejador: comparar antes
            // evita un ir y venir que no terminaría nunca.
            let changed = {
                let mut state = state.borrow_mut();
                match state.selected.filter(|index| *index < state.captions.len()) {
                    Some(index) if state.captions[index].text != text => {
                        state.captions[index].text = text;
                        true
                    }
                    _ => false,
                }
            };

            if !changed {
                return;
            }

            let (label, selected) = {
                let state = state.borrow();
                let label = state
                    .selected
                    .and_then(|index| state.captions.get(index))
                    .map(|caption| state.row_label(caption));
                (label, state.selected)
            };

            // Se cambia solo la etiqueta de esa fila, y no se reconstruye la lista
            // entera: reconstruirla mientras se escribe movería el foco del campo.
            if let (Some(label), Some(index)) = (label, selected)
                && let Ok(index) = i32::try_from(index)
                && let Some(row) = widgets.list.row_at_index(index)
                && let Some(child) = row.child()
                && let Some(label_widget) = child.downcast_ref::<Label>()
            {
                label_widget.set_text(&label);
            }
        });
    }

    // ── Transcribir ─────────────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.transcribe.clone().connect_clicked(move |_| {
            let path = {
                state
                    .borrow()
                    .media
                    .as_ref()
                    .map(|media| media.path.clone())
            };

            let Some(path) = path else {
                let message = { state.borrow().text("status-ready") };
                state.borrow_mut().publish_urgent(message);
                announce(&state, &widgets.status);
                return;
            };

            let transcribing = { state.borrow().text("status-transcribing") };
            state.borrow_mut().publish_status(transcribing);
            announce(&state, &widgets.status);

            // Transcribir bloquea, así que va en su propio hilo. El resultado se
            // deja en una caja compartida y un latido lo recoge ya en el hilo de la
            // interfaz, que es el único que puede tocar los controles. La caja es
            // `Arc` y no `Rc` porque cruza de un hilo a otro.
            let pending: Arc<Mutex<Option<Transcription>>> = Arc::new(Mutex::new(None));
            let slot = Arc::clone(&pending);
            std::thread::spawn(move || {
                let outcome = transcribe(&path);
                if let Ok(mut slot) = slot.lock() {
                    *slot = Some(outcome);
                }
            });

            let state_for_wait = Rc::clone(&state);
            let widgets_for_wait = widgets.clone();
            glib::timeout_add_local(Duration::from_millis(200), move || {
                let outcome = match pending.lock() {
                    Ok(mut slot) => slot.take(),
                    Err(_) => None,
                };

                let Some(outcome) = outcome else {
                    return glib::ControlFlow::Continue;
                };

                {
                    let mut state = state_for_wait.borrow_mut();
                    match outcome {
                        Ok(captions) => {
                            let count = captions.len();
                            state.captions = captions;
                            state.selected = None;
                            let message =
                                state
                                    .translator
                                    .plural("status-transcription-done", count, &[]);
                            state.publish_status(message);
                        }
                        Err(detail) => {
                            let message = state.translator.format(
                                "status-transcription-failed",
                                &[("error", Arg::Text(&detail))],
                            );
                            state.publish_urgent(message);
                        }
                    }
                }

                after_change(&state_for_wait, &widgets_for_wait);
                glib::ControlFlow::Break
            });
        });
    }

    // ── Guardar los ajustes ─────────────────────────────────────────────────
    {
        let state = Rc::clone(&state);
        let widgets = widgets.clone();
        widgets.settings_save.clone().connect_clicked(move |_| {
            // Los valores se leen de los campos y no del estado: así no queda ningún
            // préstamo abierto mientras se decide y se guarda.
            let url = widgets.settings_url.text().to_string();
            let model = widgets.settings_model.text().to_string();
            let key = widgets.settings_key.text().to_string();
            let config = ultra_ai::ProviderConfig::from_fields(&url, &model);
            let remote = config.kind != ultra_ai::ProviderKind::LocalWhisper;

            if remote && key.trim().is_empty() {
                let message = { state.borrow().text("error-missing-key") };
                state.borrow_mut().publish_urgent(message);
                announce(&state, &widgets.status);
                return;
            }

            // Primero la clave, al almacén del sistema; después lo público, al
            // fichero. La clave no se escribe nunca en el fichero.
            let problem = if remote {
                ultra_ai::SystemStore
                    .set(&config.account, key.trim())
                    .err()
                    .map(|error| error.to_string())
            } else {
                None
            }
            .or_else(|| ultra_ai::save(&config).err().map(|error| error.to_string()));

            // Se mira antes de consumirlo: el `match` de abajo se queda con el
            // detalle, así que después ya no se puede preguntar si había problema.
            let saved = problem.is_none();

            {
                let mut state = state.borrow_mut();
                match problem {
                    Some(detail) => {
                        let message = state
                            .translator
                            .format("error-settings", &[("error", Arg::Text(&detail))]);
                        state.publish_urgent(message);
                    }
                    None => {
                        let message = state.text("status-settings-saved");
                        state.publish_status(message);
                    }
                }
            }

            if saved {
                // La clave no se queda en el campo: ya está donde tiene que estar.
                widgets.settings_key.set_text("");
            }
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

/// Arranca o detiene la reproducción.
fn toggle_play(state: &Shared) {
    let mut state = state.borrow_mut();

    if state.playing {
        if let Some(media) = &mut state.media
            && let Some(player) = &mut media.player
        {
            let _ = player.pause();
        }
        state.playing = false;
        return;
    }

    if state.media.is_none() {
        return;
    }

    // El préstamo del medio vive solo dentro de este bloque, y el motivo del fallo
    // se saca como dato. Componer el mensaje ahí dentro pediría el traductor del
    // estado mientras el medio sigue prestado, y el compilador no lo permite.
    let failure = {
        let media = state.media.as_mut().expect("ya se comprobó que hay medio");
        if media.player.is_none() {
            match Player::start_on_speaker(&media.source, Duration::ZERO) {
                Ok(player) => {
                    media.player = Some(player);
                    None
                }
                Err(error) => Some(error.to_string()),
            }
        } else {
            None
        }
    };

    if let Some(detail) = failure {
        let message = state
            .translator
            .format("error-open-media", &[("error", Arg::Text(&detail))]);
        state.publish_urgent(message);
        return;
    }

    if let Some(media) = &mut state.media
        && let Some(player) = &mut media.player
    {
        let _ = player.resume();
    }
    state.playing = true;
}

/// Refresca la posición mientras suena.
///
/// Se arma un latido y no un bucle: al no quedar ninguno pendiente cuando se pausa,
/// no hay nada que pueda quedar corriendo de más.
fn start_tick(state: &Shared, widgets: &Widgets) {
    {
        let state = state.borrow();
        if !state.playing || state.ticker.is_some() {
            return;
        }
    }

    let state_for_tick = Rc::clone(state);
    let widgets_for_tick = widgets.clone();
    let id = glib::timeout_add_local(TICK, move || {
        // Se lee y se escribe en dos pasos, con el préstamo cerrado entre uno y
        // otro: leer la posición pide el estado prestado y escribirla lo pide
        // prestado para cambiarlo, así que no pueden estar a la vez.
        let (position, finished) = {
            let state = state_for_tick.borrow();
            match &state.media {
                Some(media) => match &media.player {
                    Some(player) => (player.position(), player.is_finished()),
                    None => (state.position, false),
                },
                None => (state.position, false),
            }
        };

        {
            let mut state = state_for_tick.borrow_mut();
            state.position = position;
            if finished {
                state.playing = false;
                state.ticker = None;
                if let Some(media) = &mut state.media {
                    media.player = None;
                }
            }
        }

        let text = state_for_tick.borrow().position_text();
        widgets_for_tick.position.set_text(&text);

        if finished {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });

    state.borrow_mut().ticker = Some(id);
}

/// Marca un extremo de la línea seleccionada en la posición actual.
fn mark(state: &Shared, start: bool) {
    let mut state = state.borrow_mut();

    if state.captions.is_empty() {
        let position = state.position;
        state
            .captions
            .push(CaptionEntry::new(position, position, ""));
        state.selected = Some(0);
    }

    let Some(index) = state.selected.filter(|index| *index < state.captions.len()) else {
        return;
    };

    let position = state.position;
    if start {
        state.captions[index].start = position;
    } else {
        state.captions[index].end = position;
    }

    let time = ultra_core::format_timestamp(position);
    let id = if start {
        "status-mark-start"
    } else {
        "status-mark-end"
    };
    let message = state.translator.format(id, &[("time", Arg::Text(&time))]);
    state.publish_status(message);
}

/// Refresca todo lo que depende del estado y anuncia lo que toque.
fn after_change(state: &Shared, widgets: &Widgets) {
    rebuild_rows(state, &widgets.list);

    // Todo se lee en un préstamo que se cierra enseguida, y los controles se tocan
    // después: tocar un control puede disparar su manejador, y ese manejador vuelve
    // a pedir el estado.
    let (position, line_text) = {
        let state = state.borrow();
        let text = state
            .selected
            .and_then(|index| state.captions.get(index))
            .map(|caption| caption.text.clone())
            .unwrap_or_default();
        (state.position_text(), text)
    };

    widgets.position.set_text(&position);

    // Solo se escribe si cambia: poner el mismo texto dispararía el manejador de
    // escritura sin que nadie haya escrito nada.
    if widgets.line_text.text() != line_text.as_str() {
        widgets.line_text.set_text(&line_text);
    }

    announce(state, &widgets.status);
}

/// Transcribe un medio con el proveedor configurado.
///
/// La configuración se lee del disco en cada intento, y no se guarda en memoria al
/// arrancar: así, cambiarla surte efecto sin reiniciar. La clave la pone el almacén
/// del sistema; el fichero solo lleva la dirección, los modelos y la cuenta.
fn transcribe(path: &std::path::Path) -> Result<Vec<CaptionEntry>, String> {
    let config = ultra_ai::load().map_err(|error| error.to_string())?;
    let provider =
        build(config, Arc::new(ultra_ai::SystemStore)).map_err(|error| error.to_string())?;

    provider
        .transcribe(path, None)
        .map_err(|error| error.to_string())
}

/// Deja que el lector de pantalla diga lo que la política haya decidido.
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

    let pairs = [
        (
            &widgets.open,
            "toolbar-open-media",
            "toolbar-open-media-help",
        ),
        (
            &widgets.transcribe,
            "toolbar-transcribe",
            "toolbar-transcribe-help",
        ),
        (&widgets.play, "play-pause", "play-pause-help"),
        (&widgets.mark_start, "mark-start", "mark-start-help"),
        (&widgets.mark_end, "mark-end", "mark-end-help"),
        (
            &widgets.new_line,
            "toolbar-new-line",
            "toolbar-new-line-help",
        ),
        (
            &widgets.delete_line,
            "toolbar-delete-line",
            "toolbar-delete-line-help",
        ),
        (
            &widgets.import,
            "toolbar-import-srt",
            "toolbar-import-srt-help",
        ),
        (
            &widgets.export,
            "toolbar-export-srt",
            "toolbar-export-srt-help",
        ),
    ];

    for (button, label_id, help_id) in pairs {
        let label = state.text(label_id);
        button.set_label(&label);
        let help = state.text(help_id);
        button.update_property(&[accessible::Property::Label(&help)]);
    }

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

    let detail = state.text("detail-text-help");
    widgets
        .line_text
        .update_property(&[accessible::Property::Label(&detail)]);
    widgets
        .detail_label
        .set_text(&state.text("detail-text-label"));

    // Los ajustes: el título, el nombre de cada campo y el aviso de que dejar la
    // dirección vacía usa Whisper local. Sin ese aviso, la regla no se adivina.
    widgets
        .settings_title
        .set_text(&state.text("settings-title"));
    widgets
        .settings_save
        .set_label(&state.text("settings-save"));
    let url_label = state.text("settings-base-url");
    widgets
        .settings_url
        .update_property(&[accessible::Property::Label(&url_label)]);
    let model_label = state.text("settings-model");
    widgets
        .settings_model
        .update_property(&[accessible::Property::Label(&model_label)]);
    let key_label = state.text("settings-api-key");
    widgets
        .settings_key
        .update_property(&[accessible::Property::Label(&key_label)]);
    let hint = state.text("settings-hint");
    widgets.settings_url.set_tooltip_text(Some(&hint));

    let captions = state.text("list-captions");
    widgets
        .list
        .update_property(&[accessible::Property::Label(&captions)]);

    let position = state.text("playback-position");
    widgets
        .position
        .update_property(&[accessible::Property::Label(&position)]);

    let status = state.text("status-label");
    widgets
        .status
        .update_property(&[accessible::Property::Label(&status)]);
}

/// Vuelve a llenar la lista con las líneas actuales.
///
/// Todo lo que hace falta se saca del estado **antes** de tocar la lista, y el
/// préstamo se suelta ahí: seleccionar una fila dispara el manejador de selección,
/// que vuelve a pedir el estado, y tenerlo prestado en ese momento sería un bloqueo
/// en tiempo de ejecución.
fn rebuild_rows(state: &Shared, list: &ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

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
