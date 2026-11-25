//! # ultra-ui-gtk
//!
//! Interfaz de Linux con GTK4.
//!
//! GTK4 es la opción madura en Linux y su accesibilidad va por AT-SPI, que es lo
//! que lee Orca. Se usa GTK4 y no GTK3 porque la accesibilidad está integrada en el
//! propio juego de herramientas y el ciclo de vida de GTK3 está terminado.
//!
//! ## Qué hace este crate y qué no
//!
//! Aquí solo se **crean controles, se les pone el texto que dice el modelo y se
//! entrega lo que el modelo pide anunciar**. El estado, las operaciones y los
//! anuncios viven en `ultra-ui-model`, que no depende de GTK y por eso se puede
//! probar en cualquier plataforma.
//!
//! Esa separación no es purismo: GTK no compila donde se escribe este código, así
//! que todo lo que se pueda sacar de aquí se verifica en segundos en vez de costar
//! un ciclo de integración continua. Lo que queda es el cableado, y el cableado
//! tiene pocas ramas donde esconderse.
//!
//! ## La entrega de anuncios
//!
//! GTK expone `announce`, el anuncio por AT-SPI: decir algo al lector sin mover el
//! foco. Es el equivalente de las notificaciones de UI Automation y aquí **sí** se
//! entrega, así que la política de `ultra-a11y` llega hasta el final.
//!
//! Este crate compila vacío fuera de Linux.

#![cfg(target_os = "linux")]

use gtk::prelude::*;
use gtk::{
    AccessibleAnnouncementPriority, Application, ApplicationWindow, Button, CallbackAction, Entry,
    KeyvalTrigger, Label, ListBox, ListBoxRow, Orientation, Popover, ScrolledWindow, Shortcut,
    ShortcutController, TextView, accessible, gdk, glib,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ultra_a11y::Priority;
use ultra_ai::{SecretStore, build};
use ultra_core::CaptionEntry;
use ultra_i18n::resolve_language;
use ultra_media::{Ffmpeg, MediaSource, Player};
use ultra_ui_model::{Document, Edge, Texts, support};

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

/// La reproducción, que no forma parte del documento.
struct Playback {
    media: Option<LoadedMedia>,
    position: Duration,
    playing: bool,
    /// El latido que refresca la posición. Al quitarlo, se detiene.
    ticker: Option<glib::SourceId>,
}

/// Lo que se comparte con los manejadores de eventos.
struct Ui {
    document: Document,
    playback: Playback,
}

type Shared = Rc<RefCell<Ui>>;

/// El resultado de una transcripción, tal como viaja del hilo de trabajo al de la
/// interfaz.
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
    about: Button,
    list: ListBox,
    detail_label: Label,
    line_text: Entry,
    settings_title: Label,
    settings_url_label: Label,
    settings_url: Entry,
    settings_model_label: Label,
    settings_model: Entry,
    settings_key_label: Label,
    settings_key: gtk::PasswordEntry,
    settings_save: Button,
    settings_hint: Label,
    position: Label,
    status: Label,
}

/// Abre la ventana de la aplicación.
///
/// # Errors
///
/// Devuelve un mensaje si no se puede arrancar, que es lo que ocurre cuando no hay
/// ningún servidor gráfico al que conectarse.
pub fn run(initial: Option<std::path::PathBuf>) -> Result<(), String> {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| build_ui(app, initial.clone()));

    // `run_with_args` con una lista **vacía**, y esto no es un detalle.
    //
    // GTK lee los argumentos de la línea de órdenes él mismo, y si le llega un
    // fichero lo interpreta como una petición de «abrir» a la aplicación. Como este
    // programa no registra ese manejador, GTK se queja y **se cierra**:
    //
    //   GLib-GIO-CRITICAL **: This application can not open files.
    //
    // Se descubrió ejecutándola desde Windows con un fichero. En Linux pasaba lo
    // mismo, y afecta justo al caso que hace falta para la asociación de ficheros:
    // abrir un `.srt` desde el gestor de archivos con el `%f` del menú.
    //
    // La ruta ya la hemos leído nosotros, así que GTK no necesita verla: se le pasa
    // una lista vacía y se abre la que venga en `initial`.
    app.run_with_args::<&str>(&[]);
    Ok(())
}

/// Abre lo que venga en la línea de órdenes, decidiendo por la extensión.
///
/// Un `.srt` se **importa** y cualquier otra cosa se abre como medio. Es lo que
/// hace falta para que abrir un subtítulo desde el gestor de archivos funcione: el
/// sistema no distingue, y la aplicación sí tiene que hacerlo.
fn open_initial(ui: &Shared, widgets: &Widgets, path: std::path::PathBuf) {
    let is_subtitles = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("srt"));

    if is_subtitles {
        import_from(ui, widgets, path);
    } else {
        open_media_from(ui, widgets, path);
    }
}

/// Abre un medio y lo deja listo para reproducir.
fn open_media_from(ui: &Shared, widgets: &Widgets, path: std::path::PathBuf) {
    let name = file_name(&path);

    match Ffmpeg::open(&path) {
        Ok(source) => {
            let mut borrowed = ui.borrow_mut();
            borrowed.playback.media = Some(LoadedMedia {
                path,
                source,
                player: None,
            });
            borrowed.playback.position = Duration::ZERO;
            borrowed.playback.playing = false;
            borrowed.document.announce_loaded(&name);
        }
        Err(error) => {
            let detail = error.to_string();
            ui.borrow_mut()
                .document
                .announce_failure("error-open-media", &detail);
        }
    }

    after_change(ui, widgets);
}

/// Lee un `.srt` y sustituye las líneas por las suyas.
fn import_from(ui: &Shared, widgets: &Widgets, path: std::path::PathBuf) {
    let name = file_name(&path);

    match ultra_core::import(&path) {
        Ok(captions) => {
            ui.borrow_mut().document.adopt_import(captions, &name);
        }
        Err(error) => {
            let detail = error.to_string();
            ui.borrow_mut()
                .document
                .announce_failure("error-open-media", &detail);
        }
    }

    after_change(ui, widgets);
}

fn build_ui(app: &Application, initial: Option<std::path::PathBuf>) {
    let ui: Shared = Rc::new(RefCell::new(Ui {
        document: Document::new(resolve_language(None)),
        playback: Playback {
            media: None,
            position: Duration::ZERO,
            playing: false,
            ticker: None,
        },
    }));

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
        about: Button::new(),
        list: ListBox::new(),
        detail_label: Label::new(None),
        line_text: Entry::new(),
        settings_title: Label::new(None),
        settings_url_label: Label::new(None),
        settings_url: Entry::new(),
        settings_model_label: Label::new(None),
        settings_model: Entry::new(),
        settings_key_label: Label::new(None),
        // La clave va en un campo de clave de verdad: GTK lo expone con el papel
        // accesible que le corresponde, y así el lector lo anuncia como tal.
        settings_key: gtk::PasswordEntry::new(),
        settings_save: Button::new(),
        settings_hint: Label::new(None),
        position: Label::new(None),
        status: Label::new(None),
    };

    // Los ajustes se muestran tal como están guardados, para que se vea lo que hay
    // antes de cambiarlo. El fichero solo lleva lo público: la clave no está ahí.
    {
        let saved = ultra_ai::load().unwrap_or_else(|_| {
            ultra_ai::ProviderConfig::for_kind(ultra_ai::ProviderKind::LocalWhisper)
        });
        widgets.settings_url.set_text(&saved.base_url);
        widgets.settings_model.set_text(&saved.transcription_model);
    }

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
    edit_row.append(&widgets.about);

    let detail_row = gtk::Box::new(Orientation::Horizontal, 8);
    detail_row.append(&widgets.detail_label);
    widgets.line_text.set_hexpand(true);
    detail_row.append(&widgets.line_text);

    // Cada campo lleva su rótulo **visible**, con el mismo texto que su nombre
    // accesible.
    //
    // Antes había un único «Proveedores de IA» delante de tres cajas vacías: el
    // nombre accesible estaba puesto —el lector de pantalla lo leía—, pero en la
    // pantalla no había nada que dijera qué iba en cada caja. Se descubrió
    // ejecutando la interfaz de GTK desde Windows y mirando la ventana.
    let url_con_rotulo = campo_con_rotulo(&widgets.settings_url_label, &widgets.settings_url);
    url_con_rotulo.set_hexpand(true);
    let settings_row = gtk::Box::new(Orientation::Horizontal, 8);
    settings_row.append(&url_con_rotulo);
    settings_row.append(&campo_con_rotulo(
        &widgets.settings_model_label,
        &widgets.settings_model,
    ));
    settings_row.append(&campo_con_rotulo(
        &widgets.settings_key_label,
        &widgets.settings_key,
    ));
    // El botón se alinea con los campos, y no con sus rótulos.
    widgets.settings_save.set_valign(gtk::Align::End);
    settings_row.append(&widgets.settings_save);

    // El título de la sección va en su propia línea: al lado de los rótulos de los
    // campos quedaba descolocado.
    let settings_title_row = gtk::Box::new(Orientation::Horizontal, 8);
    widgets.settings_title.set_xalign(0.0);
    settings_title_row.append(&widgets.settings_title);

    // El aviso va en su propia línea. En la misma fila que los campos, el texto se
    // salía por el borde derecho y se leía a medias: se vio al mirar la ventana.
    let settings_hint_row = gtk::Box::new(Orientation::Horizontal, 8);
    widgets.settings_hint.set_xalign(0.0);
    widgets.settings_hint.set_wrap(true);
    settings_hint_row.append(&widgets.settings_hint);

    let content = gtk::Box::new(Orientation::Vertical, 12);
    content.append(&widgets.header);
    content.append(&media_row);
    content.append(&edit_row);
    content.append(&detail_row);
    content.append(&settings_title_row);
    content.append(&settings_row);
    content.append(&settings_hint_row);
    content.append(&scroller);
    content.append(&widgets.position);
    content.append(&widgets.status);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Ultra Captions")
        .default_width(820)
        .default_height(600)
        .child(&content)
        .build();

    refresh_texts(&ui, &widgets);

    // «Acerca de» abre un diálogo que necesita la ventana como padre, así que se conecta
    // aquí y no con los otros botones. La referencia a la ventana se guarda **débil**:
    // fuerte quedaría un ciclo (ventana → contenido → botón → cierre → ventana) y ni la
    // ventana ni nada de lo que cuelga se liberaría nunca.
    {
        let ui = Rc::clone(&ui);
        let debil = window.downgrade();
        widgets.about.clone().connect_clicked(move |_| {
            if let Some(ventana) = debil.upgrade() {
                show_about(&ui, &ventana);
            }
        });
    }

    // La línea de estado se rellena al arrancar. Sin esto la ventana abría con el
    // hueco vacío, mientras la de Windows decía «Listo»: se vio al mirar la ventana.
    ui.borrow_mut().document.announce_status("status-ready");
    after_change(&ui, &widgets);

    // Lo que venga de la línea de órdenes se abre antes de mostrar la ventana, para
    // que nadie vea una ventana vacía que se llena un instante después.
    if let Some(path) = initial {
        open_initial(&ui, &widgets, path);
    }

    // ── Abrir un medio ──────────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.open.clone().connect_clicked(move |_| {
            let filter = { ui.borrow().document.text("dialog-filter-media") };
            const MEDIA: [&str; 6] = ["mp4", "mkv", "mov", "mp3", "wav", "m4a"];
            let elegido = rfd::FileDialog::new()
                .add_filter(&filter, &MEDIA)
                .pick_file();

            if let Some(path) = elegido {
                open_media_from(&ui, &widgets, path);
            }
        });
    }

    // ── Reproducir o pausar ─────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.play.clone().connect_clicked(move |_| {
            toggle_play(&ui);
            after_change(&ui, &widgets);
            start_tick(&ui, &widgets);
        });
    }

    // ── Marcar tiempos ──────────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.mark_start.clone().connect_clicked(move |_| {
            let position = { ui.borrow().playback.position };
            ui.borrow_mut().document.mark(Edge::Start, position);
            after_change(&ui, &widgets);
        });
    }
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.mark_end.clone().connect_clicked(move |_| {
            let position = { ui.borrow().playback.position };
            ui.borrow_mut().document.mark(Edge::End, position);
            after_change(&ui, &widgets);
        });
    }

    // ── Añadir y borrar líneas ──────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.new_line.clone().connect_clicked(move |_| {
            let position = { ui.borrow().playback.position };
            ui.borrow_mut().document.add_line(position);
            after_change(&ui, &widgets);
        });
    }
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.delete_line.clone().connect_clicked(move |_| {
            // Solo se refresca si de verdad se borró algo: si no, la lista se
            // reconstruiría para nada y el foco daría un salto.
            if ui.borrow_mut().document.delete_selected() {
                after_change(&ui, &widgets);
            }
        });
    }

    // ── Importar ────────────────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.import.clone().connect_clicked(move |_| {
            let filter = { ui.borrow().document.text("dialog-filter-srt") };
            let elegido = rfd::FileDialog::new()
                .add_filter(&filter, &["srt"])
                .pick_file();

            let Some(path) = elegido else {
                return;
            };
            import_from(&ui, &widgets, path);
        });
    }

    // ── Exportar ────────────────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.export.clone().connect_clicked(move |_| {
            let filter = { ui.borrow().document.text("dialog-filter-srt") };
            let destino = rfd::FileDialog::new()
                .add_filter(&filter, &["srt"])
                .set_file_name("captions.srt")
                .save_file();

            let Some(path) = destino else {
                return;
            };

            let name = file_name(&path);
            let written = {
                let ui = ui.borrow();
                ui.document.export(&path)
            };

            {
                let mut ui = ui.borrow_mut();
                match written {
                    Ok(()) => {
                        let count = ui.document.captions().len();
                        ui.document.announce_export(count, &name);
                    }
                    Err(error) => {
                        let detail = error.to_string();
                        ui.document.announce_failure("error-settings", &detail);
                    }
                }
            }

            after_change(&ui, &widgets);
        });
    }

    // ── Editar el texto de la línea seleccionada ────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.line_text.clone().connect_changed(move |entry| {
            let text = entry.text().to_string();

            // El modelo dice si cambió algo. Al refrescar la vista se pone el texto
            // en el campo, y eso dispara este mismo manejador: si no se preguntara,
            // habría un ir y venir que no terminaría.
            if !ui.borrow_mut().document.set_text(&text) {
                return;
            }

            // Se cambia solo la etiqueta de esa fila, y no se reconstruye la lista:
            // reconstruirla dispararía el manejador de selección en cada tecla y el
            // lector anunciaría la fila una y otra vez mientras se escribe.
            let (label, selected) = {
                let ui = ui.borrow();
                let selected = ui.document.selected();
                let label = selected.and_then(|index| ui.document.rows().into_iter().nth(index));
                (label, selected)
            };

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

    // ── Elegir idioma ───────────────────────────────────────────────────────
    //
    // Un botón con su popover y una lista, y no un `DropDown`: el desplegable de GTK4
    // declara el papel de combo, pero su interfaz de selección para AT-SPI está sin
    // terminar y el foco no aterriza en el elemento activo, así que con el teclado no se
    // llegaba a él. Con un botón y una lista de verdad, el lector anuncia un botón, el
    // tabulador llega, y las flechas y el Intro funcionan porque la lista es una lista.
    {
        // La lista lleva los idiomas que hablan **hoy**, cada uno con su nombre en su
        // idioma: es lo que se busca al oírlo.
        let lista = ListBox::new();
        lista.set_selection_mode(gtk::SelectionMode::Single);

        for idioma in Document::languages() {
            let etiqueta = Label::new(Some(idioma.native_name()));
            etiqueta.set_xalign(0.0);
            let fila = ListBoxRow::new();
            fila.set_child(Some(&etiqueta));
            lista.append(&fila);
        }

        // Con scroller y una altura máxima: con 76 idiomas una lista suelta se saldría
        // de la pantalla.
        let lista_con_marco = ScrolledWindow::builder()
            .child(&lista)
            .propagate_natural_height(true)
            .max_content_height(320)
            .build();

        let popover = Popover::new();
        popover.set_child(Some(&lista_con_marco));

        // El popover se cuelga del botón a mano: `GtkButton` no trae el atajo de
        // `MenuButton`, y el atajo no vale aquí —su accesible sale como *toggle-button* y
        // pierde el nombre, que es justo lo que hay que oír—. Con el botón normal, el
        // volcado lo anuncia como `button` con su nombre.
        popover.set_parent(&widgets.language);
        {
            let popover = popover.clone();
            widgets.language.clone().connect_clicked(move |_| {
                popover.popup();
            });
        }
        // Y se desengancha al cerrar la ventana: un popover con padre y sin desenganchar
        // deja avisos al salir.
        {
            let popover = popover.clone();
            window.connect_close_request(move |_| {
                popover.unparent();
                glib::Propagation::Proceed
            });
        }

        // Al abrirse, el foco entra en la lista y queda marcada la fila del idioma
        // actual: las flechas mueven desde ahí y el Intro elige, sin tocar el ratón.
        {
            let ui = Rc::clone(&ui);
            let lista = lista.clone();
            popover.connect_show(move |_| {
                let actual = ui.borrow().document.language();
                if let Some(indice) = Document::languages()
                    .iter()
                    .position(|idioma| *idioma == actual)
                    && let Ok(indice) = i32::try_from(indice)
                    && let Some(fila) = lista.row_at_index(indice)
                {
                    lista.select_row(Some(&fila));
                }
                lista.grab_focus();
            });
        }

        // Y al elegir una fila, el cambio de idioma de verdad.
        {
            let ui = Rc::clone(&ui);
            let widgets = widgets.clone();
            let popover = popover.clone();
            lista.connect_row_activated(move |_, fila| {
                let Ok(indice) = usize::try_from(fila.index()) else {
                    return;
                };
                let Some(idioma) = Document::languages().get(indice).copied() else {
                    return;
                };

                // Si es el que ya está, no hay nada que cambiar ni que anunciar.
                if ui.borrow().document.language() != idioma {
                    ui.borrow_mut().document.set_language(idioma);
                    // Se recuerda la elección; si no se pudiera escribir, el idioma
                    // queda puesto igualmente en esta sesión.
                    let _ = ultra_i18n::save_language(idioma);
                    refresh_texts(&ui, &widgets);
                    after_change(&ui, &widgets);
                }
                popover.popdown();
            });
        }
    }

    // ── Guardar los ajustes ─────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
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
                ui.borrow_mut()
                    .document
                    .announce_urgent("error-missing-key");
                announce(&ui, &widgets.status);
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
                let mut ui = ui.borrow_mut();
                match problem {
                    Some(detail) => ui.document.announce_failure("error-settings", &detail),
                    None => ui.document.announce_settings_saved(),
                }
            }

            if saved {
                // La clave no se queda en el campo: ya está donde tiene que estar.
                widgets.settings_key.set_text("");
            }
            announce(&ui, &widgets.status);
        });
    }

    // ── Transcribir ─────────────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.transcribe.clone().connect_clicked(move |_| {
            let path = {
                ui.borrow()
                    .playback
                    .media
                    .as_ref()
                    .map(|media| media.path.clone())
            };

            let Some(path) = path else {
                // Sin medio no hay nada que transcribir, y decirlo es mejor que un
                // botón que no hace nada visible.
                ui.borrow_mut().document.announce_urgent("error-no-media");
                announce(&ui, &widgets.status);
                return;
            };

            ui.borrow_mut()
                .document
                .announce_status("status-transcribing");
            announce(&ui, &widgets.status);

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

            let ui_for_wait = Rc::clone(&ui);
            let widgets_for_wait = widgets.clone();
            glib::timeout_add_local(TICK, move || {
                let outcome = match pending.lock() {
                    Ok(mut slot) => slot.take(),
                    Err(_) => None,
                };

                let Some(outcome) = outcome else {
                    return glib::ControlFlow::Continue;
                };

                {
                    let mut ui = ui_for_wait.borrow_mut();
                    match outcome {
                        Ok(captions) => ui.document.adopt_transcription(captions),
                        Err(detail) => ui
                            .document
                            .announce_failure("status-transcription-failed", &detail),
                    }
                }

                after_change(&ui_for_wait, &widgets_for_wait);
                glib::ControlFlow::Break
            });
        });
    }

    // ── Elegir otra línea ───────────────────────────────────────────────────
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.list.clone().connect_row_selected(move |_, row| {
            let index = row
                .map(gtk::ListBoxRow::index)
                .and_then(|index| usize::try_from(index).ok());

            ui.borrow_mut().document.select(index);

            // La caja de texto sigue a la selección, pero solo su texto: no se
            // reconstruye la lista, que es lo que se está tocando.
            let text = { ui.borrow().document.text_of_selected() };
            if widgets.line_text.text() != text.as_str() {
                widgets.line_text.set_text(&text);
            }

            announce(&ui, &widgets.status);
        });
    }

    // Los atajos van en el contenedor de la lista, no en la ventana: así no actúan
    // mientras se escribe en la caja de texto, donde un espacio separa palabras.
    add_shortcuts(&ui, &widgets, scroller.upcast_ref());

    window.present();
}

/// Abre una dirección en el navegador del sistema.
///
/// La dirección tiene que ser `'static` porque el lanzador es asíncrono: se queda con
/// el cierre y con lo que el cierre captura. Las dos direcciones son constantes, así que
/// no cuesta nada.
fn open_url(parent: &gtk::Window, url: &'static str) {
    gtk::UriLauncher::new(url).launch(
        Some(parent),
        None::<&gtk::gio::Cancellable>,
        move |result| {
            if let Err(error) = result {
                // Sin ventana propia para decirlo: queda en la salida de errores, que es
                // donde se mira cuando algo no se abre.
                eprintln!("no se pudo abrir {url}: {error}");
            }
        },
    );
}

/// Abre el diálogo «Acerca de», con la guía de apoyo dentro.
///
/// La guía va en un `TextView` de solo lectura, y no en un `Label`, por la misma razón
/// por la que en la interfaz de Windows es una caja de texto: el lector la recorre línea
/// a línea con las flechas y se puede seleccionar y copiar, que es lo que hace falta para
/// una transferencia bancaria. Un `Label` largo se lee peor y no se puede copiar.
fn show_about(ui: &Shared, parent: &ApplicationWindow) {
    let (texts, guide) = {
        let ui = ui.borrow();
        (ui.document.texts(), ui.document.support_guide())
    };

    let window = gtk::Window::builder()
        .title(&texts.about_window_title)
        .transient_for(parent)
        .modal(true)
        .default_width(680)
        .default_height(600)
        .build();
    window.update_property(&[accessible::Property::Label(&texts.about_window_title)]);

    let content = gtk::Box::new(Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);

    let name = Label::new(Some(&texts.app_name));
    name.set_xalign(0.0);
    name.add_css_class("title-3");
    content.append(&name);

    // Los datos de la aplicación, uno por línea, en el orden en que se leen.
    for linea in [
        texts.about_version.as_str(),
        texts.about_description.as_str(),
        texts.about_created_by.as_str(),
        texts.about_copyright.as_str(),
        texts.about_license.as_str(),
    ] {
        let label = Label::new(Some(linea));
        label.set_xalign(0.0);
        label.set_wrap(true);
        content.append(&label);
    }

    let text_view = TextView::new();
    text_view.set_editable(false);
    text_view.set_cursor_visible(true);
    text_view.set_wrap_mode(gtk::WrapMode::Word);
    text_view.set_left_margin(8);
    text_view.set_right_margin(8);
    text_view.set_top_margin(8);
    text_view.set_bottom_margin(8);
    text_view.buffer().set_text(&guide);
    text_view.update_property(&[accessible::Property::Label(&texts.support_title)]);

    let scroller = ScrolledWindow::builder()
        .child(&text_view)
        .vexpand(true)
        .build();
    scroller.set_has_frame(true);
    content.append(&scroller);

    let buttons = gtk::Box::new(Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    let kofi = Button::with_label(&texts.support_open_kofi);
    let sponsors = Button::with_label(&texts.support_open_sponsors);
    let copy = Button::with_label(&texts.support_copy_account);
    let close = Button::with_label(&texts.close);
    // Se ve «Cerrar» y se anuncia «Cerrar el diálogo Acerca de».
    close.update_property(&[accessible::Property::Label(&texts.about_close)]);
    buttons.append(&kofi);
    buttons.append(&sponsors);
    buttons.append(&copy);
    buttons.append(&close);
    content.append(&buttons);

    // Aquí se dice qué pasó al copiar, y se dice sin mover el foco. Se anuncia como el
    // resto de la interfaz: `announce()` es lo que habla, y no hace falta marcar la
    // etiqueta como región viva —la crate no expone esa propiedad, y la interfaz entera
    // va por el mismo camino—.
    let status = Label::new(None);
    status.set_xalign(0.0);
    status.set_wrap(true);
    content.append(&status);

    window.set_child(Some(&content));

    {
        let window = window.clone();
        kofi.clone()
            .connect_clicked(move |_| open_url(&window, support::KOFI_URL));
    }
    {
        let window = window.clone();
        sponsors
            .clone()
            .connect_clicked(move |_| open_url(&window, support::SPONSORS_URL));
    }
    {
        let ui = Rc::clone(ui);
        let status = status.clone();
        let boton = copy.clone();
        copy.clone().connect_clicked(move |_| {
            // Sin guiones: es lo que se pega en una aplicación bancaria sin que se queje.
            boton.clipboard().set_text(support::BANK_ACCOUNT_DIGITS);
            ui.borrow_mut().document.announce_account_copied();
            announce(&ui, &status);
        });
    }
    {
        let window = window.clone();
        close.clone().connect_clicked(move |_| window.close());
    }

    // Escape cierra, como en cualquier diálogo: el controlador va en la ventana para que
    // valga esté donde esté el foco.
    let controller = ShortcutController::new();
    controller.add_shortcut(shortcut(gdk::Key::Escape, gdk::ModifierType::empty(), {
        let window = window.clone();
        move || window.close()
    }));
    window.add_controller(controller);

    window.present();

    // El foco empieza en la guía, que es lo que se viene a leer.
    text_view.grab_focus();
}

/// Un atajo: una tecla, sus modificadores y lo que hace.
fn shortcut<F>(key: gdk::Key, modifiers: gdk::ModifierType, action: F) -> Shortcut
where
    F: Fn() + 'static,
{
    let trigger = KeyvalTrigger::new(key, modifiers);
    let callback = CallbackAction::new(move |_, _| {
        action();
        // Se para aquí: un atajo atendido no debe seguir hacia el control, o el
        // espacio acabaría haciendo dos cosas.
        glib::Propagation::Stop
    });

    Shortcut::builder()
        .trigger(&trigger)
        .action(&callback)
        .build()
}

/// Pone los atajos en el contenedor de la lista.
///
/// Van ahí y no en la ventana por lo mismo que en Windows: mientras se escribe en
/// la caja de texto, un espacio tiene que separar palabras y no poner en marcha la
/// reproducción. Con el ámbito `Managed` los atajos solo actúan cuando el foco está
/// dentro de este contenedor, que es donde se trabaja.
fn add_shortcuts(ui: &Shared, widgets: &Widgets, container: &gtk::Widget) {
    let controller = ShortcutController::new();
    controller.set_scope(gtk::ShortcutScope::Managed);

    // Espacio: reproducir o pausar.
    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        controller.add_shortcut(shortcut(
            gdk::Key::space,
            gdk::ModifierType::empty(),
            move || {
                toggle_play(&ui);
                after_change(&ui, &widgets);
                start_tick(&ui, &widgets);
            },
        ));
    }

    // Corchetes: marcar el principio y el final en la posición actual.
    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        controller.add_shortcut(shortcut(
            gdk::Key::bracketleft,
            gdk::ModifierType::empty(),
            move || {
                let position = { ui.borrow().playback.position };
                ui.borrow_mut().document.mark(Edge::Start, position);
                after_change(&ui, &widgets);
            },
        ));
    }
    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        controller.add_shortcut(shortcut(
            gdk::Key::bracketright,
            gdk::ModifierType::empty(),
            move || {
                let position = { ui.borrow().playback.position };
                ui.borrow_mut().document.mark(Edge::End, position);
                after_change(&ui, &widgets);
            },
        ));
    }

    // Suprimir: borrar la línea elegida.
    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        controller.add_shortcut(shortcut(
            gdk::Key::Delete,
            gdk::ModifierType::empty(),
            move || {
                if ui.borrow_mut().document.delete_selected() {
                    after_change(&ui, &widgets);
                }
            },
        ));
    }

    // Control+N: una línea nueva.
    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        controller.add_shortcut(shortcut(
            gdk::Key::n,
            gdk::ModifierType::CONTROL_MASK,
            move || {
                let position = { ui.borrow().playback.position };
                ui.borrow_mut().document.add_line(position);
                after_change(&ui, &widgets);
            },
        ));
    }

    container.add_controller(controller);
}

/// El nombre del fichero, para los mensajes de estado.
fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Arranca o detiene la reproducción.
fn toggle_play(ui: &Shared) {
    let mut ui = ui.borrow_mut();

    if ui.playback.playing {
        if let Some(media) = &mut ui.playback.media
            && let Some(player) = &mut media.player
        {
            let _ = player.pause();
        }
        ui.playback.playing = false;
        return;
    }

    if ui.playback.media.is_none() {
        return;
    }

    // El préstamo del medio vive solo dentro de este bloque, y el motivo del fallo
    // se saca como dato: componer el mensaje aquí dentro pediría el documento
    // mientras el medio sigue prestado.
    let failure = {
        let media = ui
            .playback
            .media
            .as_mut()
            .expect("ya se comprobó que hay medio");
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
        ui.document.announce_failure("error-open-media", &detail);
        return;
    }

    if let Some(media) = &mut ui.playback.media
        && let Some(player) = &mut media.player
    {
        let _ = player.resume();
    }
    ui.playback.playing = true;
}

/// Refresca la posición mientras suena.
///
/// Se arma un latido y no un bucle: al no quedar ninguno pendiente cuando se pausa,
/// no hay nada que pueda quedar corriendo de más.
fn start_tick(ui: &Shared, widgets: &Widgets) {
    {
        let ui = ui.borrow();
        if !ui.playback.playing || ui.playback.ticker.is_some() {
            return;
        }
    }

    let ui_for_tick = Rc::clone(ui);
    let widgets_for_tick = widgets.clone();
    let id = glib::timeout_add_local(TICK, move || {
        // Se lee y se escribe en dos pasos, con el préstamo cerrado entre uno y
        // otro: leer la posición pide el estado prestado y escribirla lo pide
        // prestado para cambiarlo.
        let (position, finished) = {
            let ui = ui_for_tick.borrow();
            match ui
                .playback
                .media
                .as_ref()
                .and_then(|media| media.player.as_ref())
            {
                Some(player) => (player.position(), player.is_finished()),
                None => (ui.playback.position, false),
            }
        };

        {
            let mut ui = ui_for_tick.borrow_mut();
            ui.playback.position = position;
            if finished {
                ui.playback.playing = false;
                ui.playback.ticker = None;
                if let Some(media) = &mut ui.playback.media {
                    media.player = None;
                }
            }
        }

        let text = position_text(&ui_for_tick);
        widgets_for_tick.position.set_text(&text);

        if finished {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });

    ui.borrow_mut().playback.ticker = Some(id);
}

/// La posición y la duración, tal como las compone el modelo.
fn position_text(ui: &Shared) -> String {
    let ui = ui.borrow();
    let duration = ui
        .playback
        .media
        .as_ref()
        .and_then(|media| media.source.info().duration);
    ui.document.position_text(ui.playback.position, duration)
}

/// Refresca todo lo que depende del estado y anuncia lo que toque.
fn after_change(ui: &Shared, widgets: &Widgets) {
    // Todo se lee en un préstamo que se cierra enseguida, y los controles se tocan
    // después: tocar un control puede disparar su manejador, y ese manejador vuelve
    // a pedir el estado.
    let (rows, selected, position, line_text) = {
        let ui = ui.borrow();
        let duration = ui
            .playback
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration);
        (
            ui.document.rows(),
            ui.document.selected(),
            ui.document.position_text(ui.playback.position, duration),
            ui.document.text_of_selected(),
        )
    };

    set_rows(&rows, selected, &widgets.list);
    widgets.position.set_text(&position);

    // Solo se escribe si cambia: poner el mismo texto dispararía el manejador de
    // escritura sin que nadie haya escrito nada.
    if widgets.line_text.text() != line_text.as_str() {
        widgets.line_text.set_text(&line_text);
    }

    announce(ui, &widgets.status);
}

/// Deja que el lector de pantalla diga lo que la política haya decidido.
///
/// Y además lo deja **escrito** en la etiqueta. Sin eso, el estado solo lo oía el
/// lector y en la ventana no aparecía nada: la de Windows sí lo mostraba, así que las
/// dos interfaces no decían lo mismo. Se vio al mirar la ventana, no leyendo el código.
fn announce(ui: &Shared, widget: &Label) {
    let announcement = { ui.borrow_mut().document.take_announcement() };
    let Some((text, priority)) = announcement else {
        return;
    };

    widget.set_text(&text);

    let priority = match priority {
        Priority::Polite => AccessibleAnnouncementPriority::Medium,
        Priority::Assertive => AccessibleAnnouncementPriority::High,
    };

    widget.announce(&text, priority);
}

/// Pone todos los textos en el idioma actual.
///
/// El modelo entrega los textos juntos, así que esto es un recorrido y no sesenta
/// líneas de ida y vuelta: por eso el texto que falta se ve en un sitio.
fn refresh_texts(ui: &Shared, widgets: &Widgets) {
    let texts: Texts = { ui.borrow().document.texts() };

    widgets.header.set_text(&texts.app_name);

    let pairs = [
        (&widgets.open, &texts.open_media, &texts.open_media_help),
        (
            &widgets.transcribe,
            &texts.transcribe,
            &texts.transcribe_help,
        ),
        (&widgets.play, &texts.play_pause, &texts.play_pause_help),
        (
            &widgets.mark_start,
            &texts.mark_start,
            &texts.mark_start_help,
        ),
        (&widgets.mark_end, &texts.mark_end, &texts.mark_end_help),
        (&widgets.new_line, &texts.new_line, &texts.new_line_help),
        (
            &widgets.delete_line,
            &texts.delete_line,
            &texts.delete_line_help,
        ),
        (&widgets.import, &texts.import_srt, &texts.import_srt_help),
        (&widgets.export, &texts.export_srt, &texts.export_srt_help),
    ];

    for (button, label, help) in pairs {
        button.set_label(label);
        button.update_property(&[accessible::Property::Label(help)]);
    }

    // El botón enseña el idioma **actual**, en su idioma, y se anuncia con la palabra
    // delante: quien llega con el tabulador oye «Idioma: Español» y sabe dónde está, que
    // es lo que un control de idioma tiene que decir al enfocarse.
    widgets.language.set_label(&texts.language_current);
    widgets
        .language
        .update_property(&[accessible::Property::Label(&texts.language_announce)]);

    // «Acerca de» se ve corto y se anuncia entero: el nombre accesible dice de qué
    // aplicación es, que es lo que hace falta oír al llegar con el tabulador.
    widgets.about.set_label(&texts.about);
    widgets
        .about
        .update_property(&[accessible::Property::Label(&texts.about_window_title)]);

    widgets
        .list
        .update_property(&[accessible::Property::Label(&texts.list_captions)]);
    widgets
        .position
        .update_property(&[accessible::Property::Label(&texts.playback_position)]);
    widgets
        .status
        .update_property(&[accessible::Property::Label(&texts.status_label)]);

    widgets.detail_label.set_text(&texts.detail_label);
    widgets
        .line_text
        .update_property(&[accessible::Property::Label(&texts.detail_help)]);

    widgets.settings_title.set_text(&texts.settings_title);
    widgets.settings_save.set_label(&texts.settings_save);
    // Con nombre explícito, igual que el resto de los botones: si dependiera solo de
    // la relación con su rótulo, la auditoría no tendría nada que comprobar.
    widgets
        .settings_save
        .update_property(&[accessible::Property::Label(&texts.settings_save)]);

    // El rótulo visible y el nombre accesible de cada campo llevan **la misma**
    // cadena: es lo que pide WCAG 2.5.3 («label in name») y evita que quien mira la
    // pantalla y quien usa un lector oigan cosas distintas.
    widgets
        .settings_url_label
        .set_text(&texts.settings_base_url);
    widgets
        .settings_url
        .update_property(&[accessible::Property::Label(&texts.settings_base_url)]);
    widgets.settings_model_label.set_text(&texts.settings_model);
    widgets
        .settings_model
        .update_property(&[accessible::Property::Label(&texts.settings_model)]);
    widgets.settings_key_label.set_text(&texts.settings_api_key);
    widgets
        .settings_key
        .update_property(&[accessible::Property::Label(&texts.settings_api_key)]);
    widgets.settings_hint.set_text(&texts.settings_hint);
}

/// Un campo con su rótulo visible encima.
///
/// El rótulo es un widget de verdad —no solo el nombre accesible— porque quien mira
/// la pantalla también tiene que saber qué va en cada caja. Se une al campo con
/// `mnemonic_widget`, que es como GTK asocia un rótulo con su campo.
fn campo_con_rotulo<W: IsA<gtk::Widget>>(rotulo: &Label, campo: &W) -> gtk::Box {
    rotulo.set_xalign(0.0);
    rotulo.set_mnemonic_widget(Some(campo));
    let caja = gtk::Box::new(Orientation::Vertical, 2);
    caja.append(rotulo);
    caja.append(campo);
    caja
}

/// Vuelve a llenar la lista con las filas indicadas.
///
/// La selección se aplica con el préstamo del estado ya cerrado: seleccionar una
/// fila dispara el manejador de selección, que vuelve a pedir el estado, y tenerlo
/// prestado en ese momento sería un bloqueo en tiempo de ejecución.
fn set_rows(rows: &[String], selected: Option<usize>, list: &ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    for text in rows {
        let etiqueta = Label::new(Some(text));
        etiqueta.set_halign(gtk::Align::Start);

        // La fila lleva el texto como nombre accesible: GTK no lo deduce del rótulo
        // que tiene dentro —solo lo hace con los botones—, así que sin esto el lector
        // anuncia «elemento de lista» y se queda ahí. Se vio en la auditoría del
        // tabulador, que sacó ocho filas sin nombre.
        let fila = ListBoxRow::new();
        fila.set_child(Some(&etiqueta));
        fila.update_property(&[accessible::Property::Label(text)]);
        list.append(&fila);
    }

    if let Some(index) = selected
        && let Ok(index) = i32::try_from(index)
        && let Some(row) = list.row_at_index(index)
    {
        list.select_row(Some(&row));
    }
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
