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
//! `native-windows-gui` se descartó por no tener mantenimiento. Queda
//! `windows-rs` en crudo sobre Win32, con APIs más estables a cambio de bastante
//! más código y `unsafe`; se eligió Reactor para no reescribir a mano lo que ya
//! está hecho, aceptando que es una versión preliminar.
//!
//! ## De dónde sale la versión de Reactor
//!
//! Del repositorio oficial y **fijada a una revisión concreta**, porque la
//! versión publicada todavía no expone las regiones vivas ni las notificaciones.
//! Los detalles, en el `Cargo.toml` de este crate.
//!
//! ## Solo Windows
//!
//! Este crate compila vacío fuera de Windows, para que el mismo `cargo build`
//! valga en las dos plataformas.

#![cfg(windows)]

mod clipboard;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use ultra_a11y::Priority;
use ultra_ai::{SecretStore, build};
use ultra_core::CaptionEntry;
use ultra_i18n::resolve_language;
use ultra_media::{Ffmpeg, MediaSource, Player};
use ultra_ui_model::{Document, Edge, support};
use windows_reactor::*;

/// Cada cuánto se refresca la posición mientras suena.
///
/// Es el mismo ritmo que usa la aplicación original, y está elegido para que la
/// línea de tiempo parezca continua sin que el refresco se note en el consumo.
const TICK: Duration = Duration::from_millis(200);

/// Lo que la ventana se dice a sí misma.
#[derive(Debug, Clone)]
enum Message {
    /// Elegir y abrir un medio.
    OpenMedia,
    /// Leer un `.srt`.
    ImportSrt,
    /// Escribir un `.srt`.
    ExportSrt,
    /// Transcribir el medio con el proveedor configurado.
    Transcribe,
    /// La transcripción ha terminado, bien o mal.
    Transcribed(Result<Vec<CaptionEntry>, String>),
    /// Ha cambiado la dirección base en los ajustes.
    EditUrl(String),
    /// Ha cambiado el modelo en los ajustes.
    EditModel(String),
    /// Ha cambiado la clave en los ajustes.
    EditKey(String),
    /// Guardar los ajustes y dejar el proveedor listo.
    SaveSettings,
    /// Reproducir o pausar.
    TogglePlay,
    /// Marcar el principio de la línea en la posición actual.
    MarkStart,
    /// Marcar el final de la línea en la posición actual.
    MarkEnd,
    /// Añadir una línea nueva.
    NewLine,
    /// Borrar la línea seleccionada.
    DeleteLine,
    /// Se ha elegido otro idioma en el desplegable.
    ///
    /// Trae el índice elegido, o `None` si el desplegable se queda sin selección.
    LanguageChanged(Option<usize>),
    /// Abrir el diálogo «Acerca de».
    OpenAbout,
    /// Se ha cerrado el diálogo «Acerca de», y con qué resultado.
    ///
    /// `Primary` es el botón de copiar el número de cuenta; el resto —el botón de cerrar,
    /// `None` y el clic fuera— es cerrar sin más.
    AboutClosed(ContentDialogResult),
    /// Abrir una dirección de la guía de apoyo en el navegador.
    ///
    /// Lleva la dirección en el mensaje porque son constantes: así hay un solo manejador
    /// para las dos y no hace falta distinguirlas.
    OpenUrl(&'static str),
    /// El usuario ha elegido otra línea.
    Select(Option<usize>),
    /// Ha cambiado el texto de la línea seleccionada.
    ///
    /// Lleva `String` y no `Rc<str>` porque los mensajes tienen que poder viajar
    /// entre hilos: el temporizador de la posición los envía, y eso exige `Send`.
    EditText(String),
    /// Refresco de la posición mientras suena.
    Tick,
}

/// El medio que está abierto.
struct LoadedMedia {
    path: PathBuf,
    source: Ffmpeg,
    /// Existe mientras haya algo que reanudar; al soltarlo se deja de reproducir.
    player: Option<Player>,
}

/// El estado de la ventana.
///
/// El documento —las líneas, cuál está elegida, los anuncios y los textos— vive en
/// `ultra-ui-model`, que no depende de ninguna interfaz y por eso se prueba en las
/// dos plataformas. Aquí queda lo que sí es de esta ventana: la reproducción, lo
/// que muestra la línea de estado y los campos de los ajustes.
///
/// Antes esta lógica estaba escrita aquí y en la interfaz de Linux, y tenerla dos
/// veces ya dejó pasar un error: transcribir sin medio abierto decía «Listo» en las
/// dos, y solo se vio al escribir el caso en el otro sitio.
struct CaptionsWindow {
    document: Document,
    /// Lo que muestra la línea de estado, que es la región viva.
    status: String,
    /// Con qué urgencia hay que decirla.
    ///
    /// Windows no entrega el anuncio con su urgencia, como hace `announce` en Linux:
    /// lo que hace es **declarar** la región viva como educada o como urgente. Por
    /// eso se guarda aquí y se pone en el control al publicar la vista.
    status_priority: Priority,
    media: Option<LoadedMedia>,
    position: Duration,
    playing: bool,
    /// El latido que refresca la posición. Al soltarlo, se detiene.
    ticker: Option<ComponentTimer>,
    /// La transcripción en curso, si la hay. Al soltarla, se cancela.
    task: Option<ComponentTask>,
    /// Los ajustes del proveedor, tal como están en los campos.
    ///
    /// Se editan aquí y solo se aplican al guardar: escribir en un campo no debe
    /// cambiar el proveedor que se está usando a mitad de una transcripción.
    settings_url: String,
    settings_model: String,
    settings_key: String,
    /// Si el diálogo «Acerca de» está abierto.
    ///
    /// La visibilidad se controla con estado, como todo lo demás en esta interfaz: el
    /// diálogo vive en el árbol siempre y esto es lo que lo abre y lo cierra.
    about_open: bool,
}

impl CaptionsWindow {
    /// Recoge lo que el documento quiera decir y lo pone en la línea de estado.
    ///
    /// La política —cuándo callar, cuándo no y con qué urgencia— vive en el
    /// documento; aquí solo se guarda el resultado para que la vista lo muestre.
    fn sync_status(&mut self) {
        if let Some((text, priority)) = self.document.take_announcement() {
            self.status = text;
            self.status_priority = priority;
        }
    }

    /// Abre un medio y deja lista la reproducción.
    fn open_media(&mut self, path: PathBuf) {
        // Se suelta lo anterior antes de abrir lo nuevo: si no, seguiría sonando.
        self.media = None;
        self.position = Duration::ZERO;
        self.playing = false;
        self.ticker = None;

        let name = file_name(&path);

        match Ffmpeg::open(&path) {
            Ok(source) => {
                self.media = Some(LoadedMedia {
                    path,
                    source,
                    player: None,
                });
                self.document.announce_loaded(&name);
            }
            Err(error) => {
                let detail = error.to_string();
                self.document.announce_failure("error-open-media", &detail);
            }
        }
    }

    /// Abre lo que venga en la línea de órdenes, decidiendo por la extensión.
    ///
    /// Un `.srt` se **importa** y cualquier otra cosa se abre como medio. Antes todo
    /// pasaba por `open_media`, así que abrir un subtítulo desde el gestor de archivos
    /// lo trataba como si fuera un vídeo: el estado decía «Cargado» y la lista se
    /// quedaba vacía. La interfaz de GTK ya lo distinguía, y se vio comparando las dos.
    fn open_initial(&mut self, path: PathBuf) {
        let is_subtitles = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("srt"));

        if is_subtitles {
            self.import_from(path);
        } else {
            self.open_media(path);
        }
    }

    /// Lee un `.srt` y deja que el modelo cuente lo que entró.
    fn import_from(&mut self, path: PathBuf) {
        let name = file_name(&path);
        match ultra_core::import(&path) {
            Ok(captions) => self.document.adopt_import(captions, &name),
            Err(error) => {
                let detail = error.to_string();
                self.document.announce_failure("error-open-media", &detail);
            }
        }
    }

    /// Arranca o detiene la reproducción.
    fn toggle_play(&mut self, context: &ComponentContext<Self>) {
        let Some(media) = &mut self.media else {
            return;
        };

        if self.playing {
            if let Some(player) = &mut media.player {
                // Pausar no tira lo que queda en la cola: al reanudar se sigue
                // donde estaba, que es lo que espera quien escucha.
                let _ = player.pause();
            }
            self.playing = false;
            self.ticker = None;
            return;
        }

        if media.player.is_none() {
            match Player::start_on_speaker(&media.source, Duration::ZERO) {
                Ok(player) => media.player = Some(player),
                Err(error) => {
                    let detail = error.to_string();
                    self.document.announce_failure("error-open-media", &detail);
                    return;
                }
            }
        }

        if let Some(player) = &mut media.player {
            let _ = player.resume();
        }
        self.playing = true;
        self.ticker = Some(context.set_timeout(TICK, Message::Tick));
    }

    /// Marca un extremo de la línea seleccionada en la posición actual.
    fn mark(&mut self, start: bool) {
        let edge = if start { Edge::Start } else { Edge::End };
        self.document.mark(edge, self.position);
    }
}

impl Component for CaptionsWindow {
    /// El fichero con el que se abre la ventana, si se pidió uno.
    type Input = Option<PathBuf>;
    type Message = Message;

    fn create(input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        let document = Document::new(resolve_language(None));
        let status = document.text("status-ready");

        // Los ajustes se muestran tal como están guardados, para que el usuario
        // vea lo que hay antes de cambiarlo. Si el fichero estuviera roto, se
        // empieza en blanco: los campos son para escribir, y una pantalla de
        // ajustes no es sitio para un mensaje de error.
        let saved = ultra_ai::load().unwrap_or_else(|_| {
            ultra_ai::ProviderConfig::for_kind(ultra_ai::ProviderKind::LocalWhisper)
        });

        let mut window = Self {
            document,
            status,
            status_priority: Priority::Polite,
            media: None,
            position: Duration::ZERO,
            playing: false,
            ticker: None,
            task: None,
            settings_url: saved.base_url.clone(),
            settings_model: saved.transcription_model.clone(),
            settings_key: String::new(),
            about_open: false,
        };

        if let Some(path) = input {
            window.open_initial(path.to_path_buf());
            window.sync_status();
        }

        window
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::OpenMedia => {
                let filter = self.document.text("dialog-filter-media");
                if let Some(path) = pick_media(&filter) {
                    self.open_media(path);
                    self.sync_status();
                }
            }

            Message::ImportSrt => {
                let filter = self.document.text("dialog-filter-srt");
                if let Some(path) = pick_file(&filter, "srt") {
                    self.import_from(path);
                    self.sync_status();
                }
            }

            Message::ExportSrt => {
                let filter = self.document.text("dialog-filter-srt");
                if let Some(path) = save_file(&filter, "srt", "captions.srt") {
                    let name = file_name(&path);
                    let count = self.document.captions().len();
                    match self.document.export(&path) {
                        Ok(()) => self.document.announce_export(count, &name),
                        Err(error) => {
                            let detail = error.to_string();
                            self.document.announce_failure("error-settings", &detail);
                        }
                    }
                    self.sync_status();
                }
            }

            Message::Transcribe => {
                let Some(path) = self.media.as_ref().map(|media| media.path.clone()) else {
                    // Sin medio abierto no hay nada que transcribir. Antes se decía
                    // «listo», que es justo lo contrario de lo que pasa.
                    self.document.announce_urgent("error-no-media");
                    self.sync_status();
                    return;
                };

                self.document.announce_status("status-transcribing");
                self.sync_status();

                // Transcribir tarda: Whisper local puede estar minutos con un
                // fichero largo, y un servicio remoto depende de la red. Si se
                // hiciera en el hilo de la interfaz, la ventana se quedaría
                // congelada y el lector de pantalla sin poder decir nada.
                self.task = Some(
                    context.spawn_background(move |_| Message::Transcribed(transcribe(&path))),
                );
            }

            Message::Transcribed(outcome) => {
                self.task = None;

                match outcome {
                    Ok(captions) => self.document.adopt_transcription(captions),
                    Err(detail) => self
                        .document
                        .announce_failure("status-transcription-failed", &detail),
                }
                self.sync_status();
            }

            Message::TogglePlay => self.toggle_play(context),

            Message::MarkStart => {
                self.mark(true);
                self.sync_status();
            }
            Message::MarkEnd => {
                self.mark(false);
                self.sync_status();
            }

            Message::NewLine => {
                self.document.add_line(self.position);
                self.sync_status();
            }

            Message::DeleteLine => {
                self.document.delete_selected();
                self.sync_status();
            }

            Message::LanguageChanged(indice) => {
                let elegido = indice
                    .and_then(|indice| Document::languages().get(indice).copied())
                    .filter(|idioma| *idioma != self.document.language());

                if let Some(idioma) = elegido {
                    self.document.set_language(idioma);
                    // Se recuerda la elección; si no se pudiera escribir, el idioma
                    // queda puesto igualmente en esta sesión.
                    let _ = ultra_i18n::save_language(idioma);
                    self.sync_status();
                }
            }

            Message::Select(index) => {
                self.document.select(index);
                self.sync_status();
            }

            Message::OpenAbout => self.about_open = true,
            Message::AboutClosed(result) => {
                self.about_open = false;
                // El botón de copiar del diálogo. Se copia **sin guiones**, que es lo que
                // una aplicación bancaria acepta al pegar; lo que se anuncia lleva los
                // guiones, porque es el número tal como se enseña.
                if result == ContentDialogResult::Primary
                    && clipboard::copy_to_clipboard(support::BANK_ACCOUNT_DIGITS)
                {
                    self.document.announce_account_copied();
                    self.sync_status();
                }
            }
            // Con `explorer.exe` y no con `ShellExecute`, y no es un capricho: es lo que
            // hace la aplicación original, porque `explorer` entrega el enlace al
            // navegador a nivel de usuario y eso sigue funcionando cuando el programa
            // corre como administrador, donde un `ShellExecute` directo puede fallar en
            // silencio.
            Message::OpenUrl(url) => {
                if let Err(error) = std::process::Command::new("explorer").arg(url).spawn() {
                    eprintln!("no se pudo abrir {url}: {error}");
                }
            }

            Message::EditText(text) => {
                self.document.set_text(&text);
            }

            Message::EditUrl(text) => self.settings_url = text,
            Message::EditModel(text) => self.settings_model = text,
            Message::EditKey(text) => self.settings_key = text,
            Message::SaveSettings => self.save_settings(),

            Message::Tick => {
                let finished = if let Some(media) = &self.media {
                    if let Some(player) = &media.player {
                        self.position = player.position();
                        player.is_finished()
                    } else {
                        false
                    }
                } else {
                    false
                };

                if finished {
                    self.playing = false;
                    self.ticker = None;
                    if let Some(media) = &mut self.media {
                        media.player = None;
                    }
                } else {
                    // Se vuelve a armar: el latido es de uno en uno y no se
                    // queda ninguno suelto por ahí.
                    self.ticker = Some(context.set_timeout(TICK, Message::Tick));
                }
            }
        }
    }

    fn view(&self, _input: &Self::Input, context: &mut ViewContext<Self>) -> View {
        // El título se declara una sola vez, y `window_frame` ya se ocupa de él:
        // declararlo también por separado aborta la publicación de la vista.
        // Los textos salen juntos del modelo, en vez de pedirlos de uno en uno: así
        // el que falte se ve en un sitio, y no en una pantalla a la que nadie miró.
        let texts = self.document.texts();

        // Cada fila lleva su clave, y no su índice: así, al insertar o borrar,
        // las demás conservan su identidad y el lector no pierde el sitio.
        let rows: Vec<DataItem> = self
            .document
            .rows()
            .into_iter()
            .enumerate()
            .map(|(index, label)| DataItem::new(format!("linea-{index}"), label))
            .collect();

        // Cada elemento lleva el texto de la línea como **contenido**, y es lo que el
        // lector lee: el contenedor de la lista no toma nombre propio —eso es cosa de
        // WinUI—, pero el texto está expuesto dentro, comprobado con UI Automation. En
        // GTK hubo que ponerlo a mano porque no se exponía.
        let list = ListView::new()
            .automation_name(texts.list_captions.clone())
            .selection_mode(ListViewSelectionMode::Single)
            .selected_index(self.document.selected())
            .on_selection_changed(context.callback(Message::Select))
            .items(rows);

        // Los atajos cuelgan de un `Border` que envuelve la lista, y el porqué tiene
        // dos partes. La técnica: en esta versión de Reactor los eventos de teclado
        // solo los expone `Border`, que es el tipo que invoca el macro que los
        // genera. La de uso: al rodear **solo la lista**, las teclas actúan donde
        // se trabaja y no mientras se escribe en la caja de texto, que era el otro
        // problema que había que evitar. Con el manejador en toda la ventana,
        // escribir un espacio en un subtítulo pondría en marcha la reproducción.
        let sender = context.sender();

        let keys = Border::new()
            .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                match info.key {
                    VirtualKey::SPACE => sender.send(Message::TogglePlay),
                    // Los corchetes no tienen constante en la crate; son las
                    // teclas OEM de la fila de arriba.
                    VirtualKey(0xDB) => sender.send(Message::MarkStart),
                    VirtualKey(0xDD) => sender.send(Message::MarkEnd),
                    VirtualKey::DELETE => sender.send(Message::DeleteLine),
                    VirtualKey::N if info.modifiers.contains(InputModifiers::CONTROL) => {
                        sender.send(Message::NewLine)
                    }
                    _ => false,
                }
            }))
            .content(list);

        let media_row = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .automation_name(texts.open_media_help)
                    .on_click(context.message(Message::OpenMedia))
                    .content(texts.open_media),
                Button::new()
                    .automation_name(texts.transcribe_help)
                    .on_click(context.message(Message::Transcribe))
                    .content(texts.transcribe),
                Button::new()
                    .automation_name(texts.play_pause_help)
                    .on_click(context.message(Message::TogglePlay))
                    .content(texts.play_pause),
                Button::new()
                    .automation_name(texts.mark_start_help)
                    .on_click(context.message(Message::MarkStart))
                    .content(texts.mark_start),
                Button::new()
                    .automation_name(texts.mark_end_help)
                    .on_click(context.message(Message::MarkEnd))
                    .content(texts.mark_end),
            ));

        let edit_row = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .automation_name(texts.new_line_help)
                    .on_click(context.message(Message::NewLine))
                    .content(texts.new_line),
                Button::new()
                    .automation_name(texts.delete_line_help)
                    .on_click(context.message(Message::DeleteLine))
                    .content(texts.delete_line),
                Button::new()
                    .automation_name(texts.import_srt_help)
                    .on_click(context.message(Message::ImportSrt))
                    .content(texts.import_srt),
                Button::new()
                    .automation_name(texts.export_srt_help)
                    .on_click(context.message(Message::ExportSrt))
                    .content(texts.export_srt),
                // El idioma: un desplegable con los que ya tienen traducción y el actual
                // puesto. Su nombre accesible dice cuál está —«Idioma: Español»— y su
                // **valor** es el nombre del idioma, que es lo que el lector dice al
                // llegar; el nombre solo no bastaría.
                //
                // La búsqueda por teclado de WinUI se queda como está: encuentra los
                // nombres escritos en alfabeto latino y no los demás, así que la vía
                // principal son las flechas y el lector de pantalla.
                ComboBox::new()
                    .automation_name(texts.language_announce.clone())
                    .items_source(
                        Document::languages()
                            .iter()
                            .map(|idioma| idioma.native_name().to_string())
                            .collect::<Vec<String>>(),
                    )
                    .selected_index(
                        Document::languages()
                            .iter()
                            .position(|idioma| *idioma == self.document.language()),
                    )
                    .on_selection_changed(context.callback(Message::LanguageChanged)),
                // «Acerca de» va detrás del idioma, como en la aplicación original. Se ve
                // corto y se anuncia entero: el nombre accesible dice de qué aplicación
                // es, aunque el botón diga solo «Acerca de».
                Button::new()
                    .automation_name(texts.about_window_title.clone())
                    .on_click(context.message(Message::OpenAbout))
                    .content(texts.about.clone()),
            ));

        // Los ajustes del proveedor. La dirección vacía significa Whisper local, y se
        // dice en la propia pantalla para que no haya que adivinarlo. La clave va
        // en un campo que se oculta al escribir, y no se guarda en el fichero.
        let settings = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                TextBlock::new().text(texts.settings_title),
                TextBox::new()
                    .header(texts.settings_base_url.clone())
                    .automation_name(texts.settings_base_url)
                    .text(self.settings_url.clone())
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditUrl(text.to_string())),
                    ),
                TextBox::new()
                    .header(texts.settings_model.clone())
                    .automation_name(texts.settings_model)
                    .text(self.settings_model.clone())
                    .on_text_changed(
                        context.callback(|text: std::rc::Rc<str>| {
                            Message::EditModel(text.to_string())
                        }),
                    ),
                PasswordBox::new()
                    .header(texts.settings_api_key.clone())
                    .automation_name(texts.settings_api_key)
                    .on_password_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditKey(text.to_string())),
                    ),
                Button::new()
                    .automation_name(texts.settings_save.clone())
                    .on_click(context.message(Message::SaveSettings))
                    .content(texts.settings_save.clone()),
                TextBlock::new().text(texts.settings_hint),
            ));

        // La caja de detalle permite corregir la línea sin soltar el teclado. Los
        // atajos cuelgan de la lista y no de la ventana, así que escribir aquí no
        // dispara ninguno: no hace falta seguir el foco para silenciarlos.
        let line_text = self.document.text_of_selected();

        let detail = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                TextBlock::new().text(texts.detail_label.clone()),
                TextBox::new()
                    .automation_name(texts.detail_help.clone())
                    .text(line_text)
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditText(text.to_string())),
                    ),
            ));

        // La línea de estado es la región viva: cuando su texto cambia, el lector lo
        // anuncia sin que nadie tenga que mover el foco. Windows no entrega el
        // anuncio con su urgencia —eso hace `announce` en Linux—, sino que **declara**
        // la región como educada o como urgente: por eso la urgencia se pone aquí.
        let live = match self.status_priority {
            Priority::Polite => AutomationLiveSetting::Polite,
            Priority::Assertive => AutomationLiveSetting::Assertive,
        };

        // La lista va en una rejilla con fila elástica, y no en la pila con el resto.
        //
        // Dentro de un `StackPanel` vertical un hijo se mide con altura infinita, y una
        // `ListView` virtualizada en esa situación se queda en cero: no se dibuja ni
        // expone sus elementos. Se comprobó con UI Automation antes de tocar nada
        // —rectángulo vacío y cero hijos— con tres líneas cargadas y el estado
        // diciendo «Cargado». Los ejemplos de Reactor le ponen una altura fija; con la
        // fila elástica ocupa lo que sobra, igual que en la interfaz de GTK, que la mete
        // en un `ScrolledWindow` con `vexpand`.
        let arriba = StackPanel::new().spacing(12.0).children((
            TextBlock::new().text(texts.app_name.clone()),
            media_row,
            edit_row,
            settings,
            detail,
        ));
        let abajo = StackPanel::new().spacing(12.0).children((
            TextBlock::new()
                .automation_name(texts.playback_position.clone())
                .text(self.position_text()),
            // **Sin** `automation_name`, y esto es lo importante de toda la línea: en
            // WinUI el nombre automático de un `TextBlock` es su propio texto, y ponerle
            // uno lo **sustituye**. Con «Estado» puesto, la región viva anunciaba el
            // nombre en cada cambio, así que NVDA decía «Estado» y nunca el mensaje: en
            // la prueba de la fase 7, pulsar «Nueva línea» o «Borrar línea» decía
            // «Estado» y nada más, pasara lo que pasara.
            TextBlock::new()
                .automation_live_setting(live)
                .text(self.status.clone()),
        ));

        // El diálogo «Acerca de», con la guía de apoyo. Vive en el árbol siempre y se abre con
        // estado, que es como funciona `ContentDialog` en Reactor: no se llama para
        // abrirlo, se declara.
        //
        // La guía va en una caja de texto de **solo lectura**, y no en un `TextBlock`:
        // así se recorre línea a línea con las flechas y se puede seleccionar y copiar,
        // que es lo que hace falta para una transferencia. Es lo que hace el original, por
        // ese mismo motivo.
        //
        // `accepts_return` y `text_wrapping` van **antes** de `text`: declarado al revés,
        // una caja de varias líneas se queda con la primera y pierde el resto
        // (windows-rs #5358).
        let guia = TextBox::new()
            .accepts_return(true)
            .text_wrapping(TextWrapping::Wrap)
            .is_read_only(true)
            // Con altura acotada: sin ella la caja se come el alto del diálogo y los dos
            // botones de enlace quedan por debajo, fuera de la vista. Se vio al abrirlo.
            .height(300.0)
            .text(self.document.support_guide());

        let enlaces = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .automation_name(texts.support_open_kofi.clone())
                    .on_click(context.message(Message::OpenUrl(support::KOFI_URL)))
                    .content(texts.support_open_kofi.clone()),
                Button::new()
                    .automation_name(texts.support_open_sponsors.clone())
                    .on_click(context.message(Message::OpenUrl(support::SPONSORS_URL)))
                    .content(texts.support_open_sponsors.clone()),
            ));

        let about = ContentDialog::new()
            .title(texts.about_window_title.clone())
            .content(StackPanel::new().spacing(12.0).children((
                TextBlock::new().text(texts.about_version.clone()),
                TextBlock::new().text(texts.about_description.clone()),
                TextBlock::new().text(texts.about_created_by.clone()),
                TextBlock::new().text(texts.about_copyright.clone()),
                TextBlock::new().text(texts.about_license.clone()),
                guia,
                enlaces,
            )))
            .is_open(self.about_open)
            .primary_button_text(texts.support_copy_account.clone())
            .close_button_text(texts.close.clone())
            .default_button(ContentDialogButton::Close)
            .on_closed(context.callback(Message::AboutClosed));

        let content = Grid::new()
            .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .row_spacing(12.0)
            .children((arriba.grid_row(0), keys.grid_row(1), abajo.grid_row(2)))
            .content_dialog(about);

        context.window_frame(texts.app_name.clone(), content)
    }
}

impl CaptionsWindow {
    /// Compone la configuración del proveedor a partir de lo que hay en los campos.
    ///
    /// La lógica vive en `ultra-ai` para que las dos interfaces hagan exactamente lo
    /// mismo y se pruebe una sola vez, en las dos plataformas. Aquí solo se deja el
    /// nombre porque las pruebas de esta interfaz lo llaman así.
    fn config_from_fields(url: &str, model: &str) -> ultra_ai::ProviderConfig {
        ultra_ai::ProviderConfig::from_fields(url, model)
    }

    /// Guarda los ajustes: lo público en el fichero, la clave en el almacén.
    ///
    /// La separación no es un detalle de implementación, es la propiedad que se
    /// quiere: el fichero se puede copiar, enseñar o meter en un repositorio, y
    /// las claves no van detrás.
    fn save_settings(&mut self) {
        let config = Self::config_from_fields(&self.settings_url, &self.settings_model);
        let remote = config.kind != ultra_ai::ProviderKind::LocalWhisper;

        if remote && self.settings_key.trim().is_empty() {
            self.document.announce_urgent("error-missing-key");
        } else {
            // Primero la clave, al almacén del sistema; después lo público, al
            // fichero. La clave no se escribe nunca en el fichero.
            let problem = if remote {
                ultra_ai::SystemStore
                    .set(&config.account, self.settings_key.trim())
                    .err()
                    .map(|error| error.to_string())
            } else {
                None
            }
            .or_else(|| ultra_ai::save(&config).err().map(|error| error.to_string()));

            match problem {
                Some(detail) => self.document.announce_failure("error-settings", &detail),
                None => {
                    // La clave no se queda en el campo: ya está donde tiene que estar.
                    self.settings_key.clear();
                    self.document.announce_settings_saved();
                }
            }
        }

        self.sync_status();
    }

    /// La posición y la duración, tal como las compone el modelo.
    fn position_text(&self) -> String {
        let duration = self
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration);
        self.document.position_text(self.position, duration)
    }
}

/// Transcribe un medio con el proveedor configurado.
///
/// La configuración se lee del disco en cada transcripción, y no se guarda en
/// memoria al arrancar: así, cambiarla surte efecto sin reiniciar, que es lo que
/// espera quien acaba de escribirla. La clave la pone el almacén del sistema; el
/// fichero solo lleva la dirección, los modelos y la cuenta.
fn transcribe(path: &std::path::Path) -> Result<Vec<CaptionEntry>, String> {
    let config = ultra_ai::load().map_err(|error| error.to_string())?;
    let provider =
        build(config, Arc::new(ultra_ai::SystemStore)).map_err(|error| error.to_string())?;

    provider
        .transcribe(path, None)
        .map_err(|error| error.to_string())
}

/// El nombre del fichero, para los mensajes de estado.
fn file_name(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Pide un fichero para abrir.
///
/// Se usa el diálogo del sistema y no uno propio: es el que el usuario conoce, el
/// que su lector de pantalla ya sabe leer, y el que respeta sus marcadores.
fn pick_file(filter_name: &str, extension: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_name, &[extension])
        .pick_file()
}

/// Pide dónde guardar.
fn save_file(filter_name: &str, extension: &str, suggested: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_name, &[extension])
        .set_file_name(suggested)
        .save_file()
}

/// Pide un medio para abrir, con las extensiones que sabe leer la aplicación.
fn pick_media(filter_name: &str) -> Option<PathBuf> {
    const MEDIA: [&str; 6] = ["mp4", "mkv", "mov", "mp3", "wav", "m4a"];
    rfd::FileDialog::new()
        .add_filter(filter_name, &MEDIA)
        .pick_file()
}

/// Abre la ventana de la aplicación.
///
/// `initial` es el fichero con el que se abre, si se pidió uno desde la línea de
/// órdenes.
///
/// # Errors
///
/// Devuelve el mensaje del sistema si no se puede crear la ventana, que es lo que
/// ocurre cuando falta el entorno de ejecución de Windows App.
pub fn run(initial: Option<PathBuf>) -> Result<(), String> {
    App::run_component::<CaptionsWindow>(initial).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sin dirección se usa Whisper local, y no hace falta rellenar nada más.
    #[test]
    fn sin_direccion_se_usa_whisper_local() {
        let config = CaptionsWindow::config_from_fields("", "");

        assert_eq!(config.kind, ultra_ai::ProviderKind::LocalWhisper);
        assert!(config.base_url.is_empty());
        // Y los ajustes son válidos sin modelos, que es lo que permite guardar sin
        // haber escrito nada: el estado de la primera vez.
        assert!(
            config.problems().is_empty(),
            "unos ajustes locales no deberían tener avisos: {:?}",
            config.problems()
        );
    }

    /// Con dirección se usa un proveedor compatible con OpenAI.
    #[test]
    fn con_direccion_se_usa_un_proveedor_remoto() {
        let config =
            CaptionsWindow::config_from_fields("https://api.mistral.ai/v1", "voxtral-mini-latest");

        assert_eq!(config.kind, ultra_ai::ProviderKind::OpenAiCompatible);
        assert_eq!(config.base_url, "https://api.mistral.ai/v1");
        assert_eq!(config.transcription_model, "voxtral-mini-latest");
        // El modelo de conversación se rellena con el mismo, porque esta
        // aplicación todavía no conversa pero los ajustes tienen que ser válidos.
        assert_eq!(config.chat_model, "voxtral-mini-latest");
        assert!(
            config.problems().is_empty(),
            "unos ajustes remotos completos no deberían tener avisos: {:?}",
            config.problems()
        );
    }

    /// Los espacios de más no cuentan como dirección: pegar una cadena con un
    /// espacio delante no debe convertir en remoto un proveedor local.
    #[test]
    fn los_espacios_sobran() {
        let config = CaptionsWindow::config_from_fields("   ", "  ");
        assert_eq!(config.kind, ultra_ai::ProviderKind::LocalWhisper);
        assert!(config.base_url.is_empty());

        let config = CaptionsWindow::config_from_fields("  https://x/v1  ", "  modelo  ");
        assert_eq!(config.base_url, "https://x/v1");
        assert_eq!(config.transcription_model, "modelo");
    }

    /// Una dirección sin modelo no vale, y la validación tiene que decirlo: si no,
    /// se guardaría una configuración que falla después, al transcribir.
    #[test]
    fn una_direccion_sin_modelo_no_vale() {
        let config = CaptionsWindow::config_from_fields("https://x/v1", "");
        assert!(
            !config.problems().is_empty(),
            "sin modelo, los ajustes remotos deberían avisar"
        );
    }
}
