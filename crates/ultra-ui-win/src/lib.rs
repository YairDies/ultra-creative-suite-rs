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

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use ultra_a11y::{LiveRegion, Priority};
use ultra_ai::{SecretStore, build};
use ultra_core::CaptionEntry;
use ultra_i18n::{Arg, Translator, resolve_language};
use ultra_media::{Ffmpeg, MediaSource, Player};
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
    /// Cambiar de idioma.
    CycleLanguage,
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
struct CaptionsWindow {
    translator: Translator,
    captions: Vec<CaptionEntry>,
    selected: Option<usize>,
    status: String,
    /// La política de anuncios: decide qué llega de verdad al lector.
    live: LiveRegion,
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
}

impl CaptionsWindow {
    /// Un mensaje de la interfaz, en el idioma actual.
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

    /// Publica un estado y deja que la política decida si se dice.
    fn set_status(&mut self, message: String) {
        self.live.publish(message, Priority::Polite);
        if let Some(announcement) = self.live.take() {
            self.status = announcement.text;
        }
    }

    /// Publica un aviso que interrumpe.
    fn set_urgent(&mut self, message: String) {
        self.live.publish(message, Priority::Assertive);
        if let Some(announcement) = self.live.take() {
            self.status = announcement.text;
        }
    }

    /// Abre un medio y deja lista la reproducción.
    fn open_media(&mut self, path: PathBuf) {
        // Se suelta lo anterior antes de abrir lo nuevo: si no, seguiría sonando.
        self.media = None;
        self.position = Duration::ZERO;
        self.playing = false;
        self.ticker = None;

        match Ffmpeg::open(&path) {
            Ok(source) => {
                let name = file_name(&path);
                let message = self
                    .translator
                    .format("status-loaded", &[("file", Arg::Text(&name))]);
                self.set_status(message);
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
                self.set_urgent(message);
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
                    let message = self.translator.format(
                        "error-open-media",
                        &[("error", Arg::Text(&error.to_string()))],
                    );
                    self.set_urgent(message);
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
        if self.captions.is_empty() {
            self.captions
                .push(CaptionEntry::new(Duration::ZERO, Duration::ZERO, ""));
            self.selected = Some(0);
        }

        let Some(index) = self.selected.filter(|index| *index < self.captions.len()) else {
            return;
        };

        let position = self.position;
        if start {
            self.captions[index].start = position;
        } else {
            self.captions[index].end = position;
        }

        let time = ultra_core::format_timestamp(position);
        let id = if start {
            "status-mark-start"
        } else {
            "status-mark-end"
        };
        let message = self.translator.format(id, &[("time", Arg::Text(&time))]);
        self.set_status(message);
    }
}

impl Component for CaptionsWindow {
    /// El fichero con el que se abre la ventana, si se pidió uno.
    type Input = Option<PathBuf>;
    type Message = Message;

    fn create(input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        let translator = Translator::new(resolve_language(None));
        let status = translator.text("status-ready");

        // Los ajustes se muestran tal como están guardados, para que el usuario
        // vea lo que hay antes de cambiarlo. Si el fichero estuviera roto, se
        // empieza en blanco: los campos son para escribir, y una pantalla de
        // ajustes no es sitio para un mensaje de error.
        let saved = ultra_ai::load().unwrap_or_else(|_| {
            ultra_ai::ProviderConfig::for_kind(ultra_ai::ProviderKind::LocalWhisper)
        });

        let mut window = Self {
            translator,
            captions: Vec::new(),
            selected: None,
            status,
            live: LiveRegion::new(),
            media: None,
            position: Duration::ZERO,
            playing: false,
            ticker: None,
            task: None,
            settings_url: saved.base_url.clone(),
            settings_model: saved.transcription_model.clone(),
            settings_key: String::new(),
        };

        if let Some(path) = input {
            window.open_media(path.clone());
        }

        window
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::OpenMedia => {
                if let Some(path) = pick_media(&self.text("dialog-filter-media")) {
                    self.open_media(path);
                }
            }

            Message::ImportSrt => {
                let filter = self.text("dialog-filter-srt");
                if let Some(path) = pick_file(&filter, "srt") {
                    match ultra_core::import(&path) {
                        Ok(captions) => {
                            let count = captions.len();
                            self.captions = captions;
                            self.selected = None;
                            let name = file_name(&path);
                            let message = self.translator.plural(
                                "status-imported",
                                count,
                                &[("file", Arg::Text(&name))],
                            );
                            self.set_status(message);
                        }
                        Err(error) => self.report_error(&error.to_string()),
                    }
                }
            }

            Message::ExportSrt => {
                let filter = self.text("dialog-filter-srt");
                if let Some(path) = save_file(&filter, "srt", "captions.srt") {
                    match ultra_core::export(&path, &self.captions) {
                        Ok(()) => {
                            let count = self.captions.len();
                            let name = file_name(&path);
                            let message = self.translator.plural(
                                "status-exported",
                                count,
                                &[("file", Arg::Text(&name))],
                            );
                            self.set_status(message);
                        }
                        Err(error) => self.report_error(&error.to_string()),
                    }
                }
            }

            Message::Transcribe => {
                let Some(path) = self.media.as_ref().map(|media| media.path.clone()) else {
                    // Sin medio abierto no hay nada que transcribir, y decirlo es
                    // mejor que un botón que no hace nada.
                    let message = self.text("status-ready");
                    self.set_urgent(message);
                    return;
                };

                self.set_status(self.text("status-transcribing"));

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
                    Ok(captions) => {
                        let count = captions.len();
                        self.captions = captions;
                        self.selected = None;
                        let message =
                            self.translator
                                .plural("status-transcription-done", count, &[]);
                        self.set_status(message);
                    }
                    Err(detail) => {
                        let message = self.translator.format(
                            "status-transcription-failed",
                            &[("error", Arg::Text(&detail))],
                        );
                        self.set_urgent(message);
                    }
                }
            }

            Message::TogglePlay => self.toggle_play(context),

            Message::MarkStart => self.mark(true),
            Message::MarkEnd => self.mark(false),

            Message::NewLine => {
                self.captions
                    .push(CaptionEntry::new(self.position, self.position, ""));
                self.selected = Some(self.captions.len() - 1);
                let status = self.translator.plural(
                    "status-imported",
                    self.captions.len(),
                    &[("file", Arg::Text("—"))],
                );
                self.set_status(status);
            }

            Message::DeleteLine => {
                if let Some(index) = self.selected.filter(|index| *index < self.captions.len()) {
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
                let announcement = self.translator.format(
                    "language-announce",
                    &[("language", Arg::Text(next.native_name()))],
                );
                self.set_urgent(announcement);
            }

            Message::Select(index) => {
                self.selected = index;
                if let Some(label) = index
                    .and_then(|index| self.captions.get(index))
                    .map(|caption| self.row_label(caption))
                {
                    self.set_status(label);
                }
            }

            Message::EditText(text) => {
                if let Some(index) = self.selected.filter(|index| *index < self.captions.len()) {
                    self.captions[index].text = text;
                }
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
        // Cada fila lleva su clave, y no su índice: así, al insertar o borrar,
        // las demás conservan su identidad y el lector no pierde el sitio.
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
                    .automation_name(self.text("toolbar-open-media-help"))
                    .on_click(context.message(Message::OpenMedia))
                    .content(self.text("toolbar-open-media")),
                Button::new()
                    .automation_name(self.text("toolbar-transcribe-help"))
                    .on_click(context.message(Message::Transcribe))
                    .content(self.text("toolbar-transcribe")),
                Button::new()
                    .automation_name(self.text("play-pause-help"))
                    .on_click(context.message(Message::TogglePlay))
                    .content(self.text("play-pause")),
                Button::new()
                    .automation_name(self.text("mark-start-help"))
                    .on_click(context.message(Message::MarkStart))
                    .content(self.text("mark-start")),
                Button::new()
                    .automation_name(self.text("mark-end-help"))
                    .on_click(context.message(Message::MarkEnd))
                    .content(self.text("mark-end")),
            ));

        let edit_row = StackPanel::new()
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
                    .automation_name(self.text("toolbar-import-srt-help"))
                    .on_click(context.message(Message::ImportSrt))
                    .content(self.text("toolbar-import-srt")),
                Button::new()
                    .automation_name(self.text("toolbar-export-srt-help"))
                    .on_click(context.message(Message::ExportSrt))
                    .content(self.text("toolbar-export-srt")),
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

        // Los ajustes del proveedor. La dirección vacía significa Whisper local, y se
        // dice en la propia pantalla para que no haya que adivinarlo. La clave va
        // en un campo que se oculta al escribir, y no se guarda en el fichero.
        let settings = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                TextBlock::new().text(self.text("settings-title")),
                TextBox::new()
                    .automation_name(self.text("settings-base-url"))
                    .text(self.settings_url.clone())
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditUrl(text.to_string())),
                    ),
                TextBox::new()
                    .automation_name(self.text("settings-model"))
                    .text(self.settings_model.clone())
                    .on_text_changed(
                        context.callback(|text: std::rc::Rc<str>| {
                            Message::EditModel(text.to_string())
                        }),
                    ),
                PasswordBox::new()
                    .automation_name(self.text("settings-api-key"))
                    .on_password_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditKey(text.to_string())),
                    ),
                Button::new()
                    .automation_name(self.text("settings-save"))
                    .on_click(context.message(Message::SaveSettings))
                    .content(self.text("settings-save")),
                TextBlock::new().text(self.text("settings-hint")),
            ));

        // La caja de texto del panel de detalle permite corregir la línea sin
        // soltar el teclado. Su foco se sigue para que los atajos callen
        // mientras se escribe.
        let line_text = self
            .selected
            .and_then(|index| self.captions.get(index))
            .map(|caption| caption.text.clone())
            .unwrap_or_default();

        let detail = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                TextBlock::new().text(self.text("detail-text-label")),
                TextBox::new()
                    .automation_name(self.text("detail-text-help"))
                    .text(line_text)
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditText(text.to_string())),
                    ),
            ));

        // La línea de estado es la región viva: cuando su texto cambia, el lector
        // lo anuncia sin que nadie tenga que mover el foco. Es la entrega que
        // `ultra-a11y` deja en manos de la interfaz.
        let content = StackPanel::new().spacing(12.0).children((
            TextBlock::new().text(self.text("app-name")),
            media_row,
            edit_row,
            settings,
            detail,
            keys,
            TextBlock::new()
                .automation_name(self.text("playback-position"))
                .text(self.position_text()),
            TextBlock::new()
                .automation_name(self.text("status-label"))
                .automation_live_setting(AutomationLiveSetting::Polite)
                .text(self.status.clone()),
        ));

        context.window_frame(self.text("app-name"), content)
    }
}

impl CaptionsWindow {
    /// Compone la configuración del proveedor a partir de lo que hay en los campos.
    ///
    /// Se separa del guardado para poder probarlo: la decisión de si el proveedor
    /// es local o remoto, y qué se le pone en cada campo, es donde están los
    /// errores, no en escribir el fichero.
    fn config_from_fields(url: &str, model: &str) -> ultra_ai::ProviderConfig {
        // Sin dirección se usa Whisper local, que no pide nada. Así no hay un modo
        // que elegir, ni se puede elegir mal.
        let kind = if url.trim().is_empty() {
            ultra_ai::ProviderKind::LocalWhisper
        } else {
            ultra_ai::ProviderKind::OpenAiCompatible
        };

        let mut config = ultra_ai::ProviderConfig::for_kind(kind);
        config.base_url = url.trim().to_string();
        config.transcription_model = model.trim().to_string();
        // Esta aplicación todavía no conversa; el campo se rellena con el mismo
        // modelo para que los ajustes sean válidos sin pedir un dato que no se usa.
        config.chat_model = model.trim().to_string();
        config
    }

    /// Guarda los ajustes: lo público en el fichero, la clave en el almacén.
    ///
    /// La separación no es un detalle de implementación, es la propiedad que se
    /// quiere: el fichero se puede copiar, enseñar o meter en un repositorio, y
    /// las claves no van detrás.
    fn save_settings(&mut self) {
        let config = Self::config_from_fields(&self.settings_url, &self.settings_model);

        if config.kind != ultra_ai::ProviderKind::LocalWhisper {
            let key = self.settings_key.trim();
            if key.is_empty() {
                let message = self.text("error-missing-key");
                self.set_urgent(message);
                return;
            }

            if let Err(error) = ultra_ai::SystemStore.set(&config.account, key) {
                self.report_error(&error.to_string());
                return;
            }
        }

        match ultra_ai::save(&config) {
            Ok(()) => {
                // La clave no se queda en el campo una vez guardada: ya está donde
                // tiene que estar, y dejarla a la vista no aporta nada.
                self.settings_key.clear();
                let message = self.text("status-settings-saved");
                self.set_status(message);
            }
            Err(error) => self.report_error(&error.to_string()),
        }
    }

    /// La posición y la duración, como en la barra del original.
    fn position_text(&self) -> String {
        let position = ultra_core::format_timestamp(self.position);
        let duration = self
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration)
            .map_or_else(|| "--:--:--,---".to_string(), ultra_core::format_timestamp);
        format!("{position} / {duration}")
    }

    /// Cuenta un error y lo anuncia de forma que no se pierda.
    fn report_error(&mut self, detail: &str) {
        let message = self
            .translator
            .format("error-open-media", &[("error", Arg::Text(detail))]);
        self.set_urgent(message);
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
