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
use ultra_ai::build;

use ultra_core::{CaptionEntry, Formato};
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
    ///
    /// **Abre el diálogo del idioma**, no transcribe: el idioma del audio hay que preguntarlo
    /// antes de gastar la extracción, y la transcripción empieza al confirmarlo.
    Transcribe,
    /// Se cerró el diálogo del idioma del audio.
    TranscribeDialogClosed(ContentDialogResult),
    /// Se eligió otro idioma del audio en el diálogo, por su índice.
    AudioLanguageChanged(Option<usize>),
    /// La transcripción ha terminado, bien o mal.
    Transcribed(Result<Vec<CaptionEntry>, String>),
    /// Abrir la ventana de configuración del servicio central.
    OpenSettings,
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
    /// Describir el fotograma que se está viendo.
    DescribeFrame,
    /// La descripción ha llegado, bien o mal.
    Described(Result<String, String>),
    /// Se ha movido el timeline.
    ///
    /// Lleva el valor de 0 a 1000, no un tiempo: es la escala del control, y traducirla a
    /// tiempo necesita la duración, que la tiene el estado.
    Timeline(f64),
    /// Ir al fotograma anterior o al siguiente.
    ///
    /// Lleva el sentido porque el mismo manejador sirve para los dos botones y para las dos
    /// flechas: `true` avanza.
    StepFrame(bool),
    /// Desplegar o plegar las palabras de una línea.
    ToggleWords(usize),
    /// Se ha elegido otro formato en el diálogo.
    FormatChanged(Option<usize>),
    /// Se ha cerrado el diálogo de formato, y con qué resultado.
    ///
    /// `Primary` es el botón de guardar; el resto es cerrar sin guardar.
    FormatClosed(ContentDialogResult),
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
    /// El usuario ha dado la edición por terminada: Enter o salir del campo.
    ///
    /// Va aparte de `EditText` porque no son lo mismo: escribir actualiza el modelo —y tiene
    /// que hacerlo en cada tecla, o se perdería lo escrito si la ventana se cierra a media
    /// edición—, mientras que confirmar es lo que **se dice** al lector, que no puede oír la
    /// fila en cada pulsación.
    ConfirmText,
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

    /// Si el diálogo «Acerca de» está abierto.
    ///
    /// La visibilidad se controla con estado, como todo lo demás en esta interfaz: el
    /// diálogo vive en el árbol siempre y esto es lo que lo abre y lo cierra.
    about_open: bool,

    /// La tarea de describir el fotograma, para poder dejarla en curso.
    describing: Option<ComponentTask>,

    /// El fotograma que se está enseñando, ya en PNG.
    ///
    /// Se guarda porque Reactor pide **bytes** y no un fichero: la imagen vive en memoria y se
    /// vuelve a declarar en cada vista. Vacío es «no hay fotograma», que es lo que pasa con un
    /// medio de solo audio.
    frame_bytes: Option<Vec<u8>>,

    /// Si el diálogo de formato está abierto.
    ///
    /// Igual que el «Acerca de»: el diálogo vive en el árbol y esto lo abre. El formato
    /// elegido se guarda aparte, porque el botón de guardar tiene que decir cuál es.
    format_open: bool,
    /// El formato elegido en el diálogo, por su índice en el catálogo.
    format_index: usize,

    /// Si el diálogo del idioma del audio está abierto.
    ///
    /// Como los otros: el diálogo vive en el árbol y esto lo abre. Existe porque el idioma
    /// del audio no tiene por qué ser el de la interfaz —la misma persona subtitula material
    /// en varios idiomas—, y preguntarlo cuesta menos que transcribir dos horas en el idioma
    /// equivocado.
    transcribe_open: bool,
    /// El idioma del audio elegido, por su índice en la lista de idiomas.
    audio_language: usize,

    /// Si se ha escrito en la caja de texto desde la última confirmación.
    ///
    /// Hace falta porque el modelo no publica nada al escribir: sin esta cuenta no se sabría si
    /// al salir del campo hay algo nuevo que anunciar o si se sale sin haber tocado nada.
    text_dirty: bool,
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

    /// Lanza la transcripción con el idioma que se eligió en el diálogo.
    ///
    /// Va aparte del manejador del mensaje porque el mensaje llega del cierre del diálogo y
    /// esto es el trabajo: separarlo deja el flujo de la ventana legible y permite probar la
    /// conversión del idioma sin abrir nada.
    fn lanzar_transcripcion(&mut self, path: &std::path::Path, context: &ComponentContext<Self>) {
        // El índice del desplegable es el de la lista de idiomas; lo que viaja al servicio es
        // el código de dos letras, que es lo que pide el contrato. La conversión es la misma
        // que usa el camino de la transcripción, no una copia.
        let idioma = Document::languages()
            .get(self.audio_language)
            .map(|idioma| idioma.tag().to_string())
            .and_then(|etiqueta| {
                ultra_ai_bus::inferencia::idioma_de_la_etiqueta(&etiqueta)
                    .ok()
                    .flatten()
            });

        // Se avisa **antes** de empezar, no después de hacer esperar: si la capacidad de
        // marcas por palabra tiene un solo proveedor, el usuario tiene que saberlo mientras
        // espera y no descubrirlo cuando falle.
        avisar_si_no_hay_respaldo(&mut self.document);
        self.document.announce_status("status-transcribing");
        self.sync_status();

        // Transcribir tarda: Whisper local puede estar minutos con un fichero largo, y un
        // servicio remoto depende de la red. Si se hiciera en el hilo de la interfaz, la
        // ventana se quedaría congelada y el lector de pantalla sin poder decir nada.
        let path = path.to_path_buf();
        self.task = Some(
            context.spawn_background(move |_| Message::Transcribed(transcribe(&path, idioma))),
        );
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
                // El primer fotograma, ya: abrir un vídeo y ver un hueco vacío obliga a pulsar
                // una flecha para saber si se ha abierto bien.
                self.show_frame();
            }
            Err(error) => {
                self.frame_bytes = None;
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
        match ultra_core::importar(&path) {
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

        let mut window = Self {
            document,
            status,
            status_priority: Priority::Polite,
            media: None,
            position: Duration::ZERO,
            playing: false,
            ticker: None,
            task: None,

            about_open: false,
            describing: None,
            frame_bytes: None,
            format_open: false,
            format_index: 0,
            transcribe_open: false,
            // Se pone al abrir el diálogo, con el idioma que tenga la interfaz: es la mejor
            // suposición y la que menos veces hay que cambiar.
            audio_language: 0,
            text_dirty: false,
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
                let filter = self.document.text("dialog-filter-subtitles");
                if let Some(path) = pick_file(&filter) {
                    self.import_from(path);
                    self.sync_status();
                }
            }

            // El formato se pregunta primero y el fichero después: se decide cómo se guarda
            // y luego dónde, y al revés el diálogo del sistema pediría un nombre para un
            // formato que todavía no se ha elegido.
            Message::ExportSrt => {
                self.format_open = true;
                self.format_index = 0;
            }

            Message::FormatChanged(indice) => {
                if let Some(indice) = indice {
                    self.format_index = indice;
                }
            }

            Message::FormatClosed(result) => {
                self.format_open = false;
                if result == ContentDialogResult::Primary {
                    self.save_with_format();
                    self.sync_status();
                }
            }

            Message::Transcribe => {
                if self.media.is_none() {
                    // Sin medio abierto no hay nada que transcribir, ni nada que preguntar.
                    // Antes se decía «listo», que es justo lo contrario de lo que pasa.
                    self.document.announce_urgent("error-no-media");
                    self.sync_status();
                    return;
                }

                // Se abre el diálogo del idioma **antes** de gastar nada: extraer y comprimir
                // el audio de un medio largo cuesta, y si el usuario cancela no hay por qué
                // haberlo hecho.
                self.audio_language = Document::languages()
                    .iter()
                    .position(|idioma| *idioma == self.document.language())
                    .unwrap_or(0);
                self.transcribe_open = true;
            }

            Message::AudioLanguageChanged(indice) => {
                if let Some(indice) = indice {
                    self.audio_language = indice;
                }
            }

            Message::TranscribeDialogClosed(resultado) => {
                self.transcribe_open = false;
                // Solo la acción primaria transcribe. `None` es el cierre con Esc y
                // `Secondary` el botón de cancelar: los dos quieren decir «no».
                if resultado == ContentDialogResult::Primary
                    && let Some(path) = self.media.as_ref().map(|media| media.path.clone())
                {
                    self.lanzar_transcripcion(&path, context);
                }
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
                // Lo que hubiera a medio editar era de **otra** línea: la marca se borra para
                // que salir del campo no anuncie la que ya no está elegida.
                self.text_dirty = false;
                self.sync_status();
            }

            Message::DescribeFrame => {
                let Some(media) = &self.media else {
                    self.document.announce_urgent("error-no-media");
                    self.sync_status();
                    return;
                };

                // Si la capacidad no tiene a nadie que la atienda, se dice y no se intenta:
                // gastar una llamada que se sabe que va a fallar con el mismo motivo es peor
                // que decir de antemano que no hay proveedor de visión.
                if ultra_ai_bus::inferencia::hay_vision("ultra-captions") == Some(false) {
                    self.document.announce_urgent("frame-no-vision");
                    self.sync_status();
                    return;
                }

                let path = media.path.clone();
                let posicion = self.position;
                // El idioma se lee **aquí**, fuera del hilo: dentro de la clausura `self`
                // ya no está, y la etiqueta que viaja es una cadena quieta.
                let idioma = self.document.language().tag().to_string();
                self.document.announce_status("status-describing");
                self.sync_status();

                // Las dos cosas tardan —extraer el fotograma y describirlo—, así que van en su
                // hilo, como la transcripción: en el de la interfaz la ventana se congelaría.
                self.describing = Some(context.spawn_background(move |_| {
                    let resultado = match ultra_media::extract_frame(&path, posicion) {
                        Ok(bytes) => ultra_ai_bus::inferencia::describir(
                            "ultra-captions",
                            &bytes,
                            "Describe what is happening in this video frame in one or two \
                             sentences, focusing on what a subtitle editor would need to know \
                             to caption it.",
                            // El idioma de la ventana: la descripción sale en el mismo
                            // idioma que la interfaz, que es lo que espera quien la lee.
                            Some(idioma.as_str()),
                        ),
                        Err(error) => Err(error.to_string()),
                    };
                    Message::Described(resultado)
                }));
            }

            Message::Described(resultado) => {
                self.describing = None;
                match resultado {
                    Ok(descripcion) => self
                        .document
                        .announce_frame_description(self.position, &descripcion),
                    Err(detail) => self
                        .document
                        .announce_failure("status-transcription-failed", &detail),
                }
                self.sync_status();
            }

            Message::Timeline(valor) => {
                // Se traduce de la escala del control a un tiempo. Sin duración conocida no hay
                // nada que traducir, y el control está deshabilitado en ese caso.
                let objetivo = self
                    .media
                    .as_ref()
                    .and_then(|media| media.source.info().duration)
                    .map(|duracion| {
                        Duration::from_secs_f64(duracion.as_secs_f64() * valor / 1000.0)
                    });
                let Some(objetivo) = objetivo else {
                    return;
                };

                self.position = objetivo;
                // Mover el timeline para el vídeo: se pide un instante concreto, y seguir
                // reproduciendo lo desharía en el mismo latido.
                if self.playing {
                    if let Some(media) = &mut self.media
                        && let Some(player) = &mut media.player
                    {
                        let _ = player.pause();
                    }
                    self.playing = false;
                    self.ticker = None;
                }

                // La lista se sincroniza, y el anuncio sale solo si de verdad cambió de línea.
                self.document.sincronizar_con(objetivo);
                self.show_frame();
                self.sync_status();
            }

            Message::StepFrame(adelante) => {
                self.position =
                    ultra_ui_model::Document::paso_de_fotograma(self.position, adelante);
                // Moverse de fotograma para el vídeo: se pide para mirar algo quieto, y dejar
                // el latido corriendo desharía el movimiento enseguida.
                if self.playing {
                    if let Some(media) = &mut self.media
                        && let Some(player) = &mut media.player
                    {
                        let _ = player.pause();
                    }
                    self.playing = false;
                    self.ticker = None;
                }
                self.show_frame();
                self.document
                    .announce_text(&self.document.fotograma_a_texto(self.position));
                self.sync_status();
            }

            Message::ToggleWords(indice) => {
                self.document.toggle_words(indice);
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
                // El modelo se actualiza en cada tecla, para que nada se pierda si la ventana
                // se cierra a media edición. Lo que no se hace aquí es anunciar: eso es al
                // confirmar, y esta marca es lo que le dice a la confirmación que hay algo que
                // contar.
                if self.document.set_text(&text) {
                    self.text_dirty = true;
                }
            }

            Message::ConfirmText => {
                // Sin edición no hay nada que decir: la línea ya se anunció al elegirla.
                if self.text_dirty {
                    self.text_dirty = false;
                    self.document.announce_selected_row();
                    self.sync_status();
                }
            }

            Message::OpenSettings => self.open_settings(),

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

        // La lista es un `ListBox` de `ListBoxItem`, y no un `ListView` de `DataItem`, y el
        // motivo está medido en la ventana de ajustes: `ListView::items` exige `DataItem`,
        // que sale de una plantilla de datos y **no tiene `automation_name`** —no hay
        // contrato para esa propiedad en un `DataItem`—, así que cada elemento se anunciaba
        // con lo que el lector deduce de la plantilla, y acaba diciendo «elemento de lista 1
        // de 3». `ListBoxItem` sí lo tiene, y además lleva `tag`, que es lo que devuelve el
        // evento de selección. En esta revisión de Reactor el `ListBox` no expone
        // `selected_index`: la selección se pone con `is_selected` en el elemento y se lee
        // por la etiqueta, que es el índice.
        //
        // Cada fila enseña su tiempo y el principio del texto —recortado para que la fila no
        // crezca sin fin— y **anuncia** la posición, el tiempo y el texto entero. Son dos
        // cadenas distintas y no pueden ser la misma: lo que cabe en una fila no es lo que
        // hay que oír.
        let elegida = self.document.selected();
        let rows: Vec<View> = self
            .document
            .rows()
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                let mut piezas: Vec<View> = vec![TextBlock::new().text(row.visible).into()];

                // El botón de desplegar solo existe si la línea tiene palabras: el motor
                // local no las da nunca, y un botón que no hace nada es peor que no tenerlo.
                if row.words > 0 {
                    let texto = if row.expanded {
                        &texts.hide_words
                    } else {
                        &texts.show_words
                    };
                    piezas.push(
                        Button::new()
                            // El nombre accesible lo trae la fila **ya compuesto**: el recuento lo
                            // sustituye el traductor, que es el único que sabe hacerlo. Componerlo
                            // aquí con un replace fue el fallo: Fluent normaliza los huecos, así
                            // que buscar la forma con espacios no encontraba nada y el lector
                            // anunciaba el nombre de la variable en vez del número.
                            .automation_name(row.words_button.clone())
                            .on_click(context.message(Message::ToggleWords(index)))
                            .content(texto.clone())
                            .into(),
                    );
                }

                // Y las palabras, si está desplegada, dentro de la misma fila: así el lector
                // las lee como parte de la línea que se abrió.
                for palabra in &row.word_lines {
                    piezas.push(TextBlock::new().text(palabra.clone()).into());
                }

                ListBoxItem::new()
                    .automation_name(row.label)
                    .tag(index.to_string())
                    .is_selected(elegida == Some(index))
                    .content(StackPanel::new().spacing(2.0).children(piezas))
                    .into()
            })
            .collect();

        let list = ListBox::new()
            .automation_name(texts.list_captions.clone())
            .on_selected_tag_changed(context.callback(|etiqueta: Option<std::rc::Rc<str>>| {
                Message::Select(etiqueta.and_then(|etiqueta| etiqueta.parse().ok()))
            }))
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
                    // Las flechas mueven de fotograma. Al rodear **solo la lista**, las teclas
                    // actúan donde se trabaja: dentro de la caja de texto las flechas siguen
                    // moviendo el cursor, que es lo que tienen que hacer ahí.
                    VirtualKey::LEFT => sender.send(Message::StepFrame(false)),
                    VirtualKey::D if info.modifiers.contains(InputModifiers::CONTROL) => {
                        sender.send(Message::DescribeFrame)
                    }
                    VirtualKey::RIGHT => sender.send(Message::StepFrame(true)),
                    VirtualKey::N if info.modifiers.contains(InputModifiers::CONTROL) => {
                        sender.send(Message::NewLine)
                    }
                    _ => false,
                }
            }))
            .content(list);

        // El control del fotograma: la imagen con su nombre accesible y los dos botones que la
        // mueven. Se declara `Image` y no un control de vídeo porque esta revisión de Reactor no
        // tiene ninguno; ver `docs/ultra-captions-ui.md`, fase 4C.0.
        let frame_label = self
            .document
            .frame_control_label(self.playing, self.position);
        // Las dos ramas son `View`: `Image` cuando hay fotograma y un `TextBlock` con el nombre
        // del control cuando no, para que el lector siga encontrando algo que decir en vez de un
        // hueco mudo. Un medio de solo audio no da fotograma, y no es un error.
        let imagen: View = match &self.frame_bytes {
            Some(bytes) => Image::new()
                .source_data(EncodedImage::new(bytes.clone()))
                .stretch(Stretch::Uniform)
                .automation_name(frame_label.clone())
                .height(240.0)
                .into(),
            None => TextBlock::new()
                .automation_name(frame_label.clone())
                .text(String::new())
                .into(),
        };

        // El timeline: un `Slider` de 0 a 1000 y no de 0 a la duración en milisegundos. Una
        // película de dos horas pasa de siete cifras en milisegundos, y con mil pasos cada uno es
        // una milésima de la duración, que a dos horas es dos segundos y medio de resolución.
        let duracion = self
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration);
        let timeline_valor = duracion.map_or(0.0, |duracion| {
            if duracion.is_zero() {
                0.0
            } else {
                self.position.as_secs_f64() * 1000.0 / duracion.as_secs_f64()
            }
        });
        let timeline_texto = self.document.timeline_text(self.position, duracion);
        let timeline = Slider::new()
            .minimum(0.0)
            .maximum(1000.0)
            .value(timeline_valor)
            .is_enabled(duracion.is_some())
            // El nombre accesible lleva el valor dentro —«Posición de reproducción: 00:00:05 de
            // 00:03:20»—, que es lo que se oye al enfocarlo y lo que dice dónde está.
            .automation_name(format!("{}: {timeline_texto}", texts.timeline_label))
            .on_value_changed(context.callback(Message::Timeline));

        let frame_row = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                Button::new()
                    .automation_name(texts.frame_previous.clone())
                    .on_click(context.message(Message::StepFrame(false)))
                    .content(texts.frame_previous.clone()),
                imagen,
                Button::new()
                    .automation_name(texts.frame_next.clone())
                    .on_click(context.message(Message::StepFrame(true)))
                    .content(texts.frame_next.clone()),
                Button::new()
                    .automation_name(texts.describe_frame.clone())
                    .on_click(context.message(Message::DescribeFrame))
                    .content(texts.describe_frame.clone()),
            ));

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
                    .automation_name(texts.import_subtitles_help)
                    .on_click(context.message(Message::ImportSrt))
                    .content(texts.import_subtitles),
                Button::new()
                    .automation_name(texts.export_subtitles_help)
                    .on_click(context.message(Message::ExportSrt))
                    .content(texts.export_subtitles.clone()),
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

        // La configuración de proveedores ya no se edita aquí: es del servicio central,
        // que la comparte con toda la suite. Lo que queda es el botón que abre **su**
        // ventana, con un nombre accesible propio para que el lector diga qué abre y no
        // solo «botón».
        let settings = Button::new()
            .automation_name(texts.settings_title.clone())
            .on_click(context.message(Message::OpenSettings))
            .content(texts.settings_title.clone());

        // La caja de detalle permite corregir la línea sin soltar el teclado. Los
        // atajos cuelgan de la lista y no de la ventana, así que escribir aquí no
        // dispara ninguno: no hace falta seguir el foco para silenciarlos.
        //
        // El nombre lleva dentro el número de la línea elegida, y se compone en el modelo:
        // es lo único que dice cuál se está editando sin volver a la lista a mirarlo.
        let line_text = self.document.text_of_selected();
        let nombre_del_campo = self.document.detail_field_label();

        // Y va dentro de un `Border` por el mismo motivo que la lista: en esta revisión de
        // Reactor la tecla y el foco los expone `Border`, no el `TextBox`. Enter confirma, y
        // salir del campo también: son las dos formas de dar la edición por terminada.
        let enviar = context.sender();

        let confirmar = Border::new()
            .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                if info.key == VirtualKey::ENTER {
                    // El `true` que devuelve `send` es «encolado», y el `true` de abajo es
                    // «atendida»: la tecla se para aquí aunque el mensaje no llegue, porque
                    // dejarla pasar no haría nada bueno. Por eso se descarta el primero.
                    let _ = enviar.send(Message::ConfirmText);
                    true
                } else {
                    false
                }
            }))
            .on_lost_focus(context.callback(|_: FocusEventInfo| Message::ConfirmText))
            .content(
                TextBox::new()
                    .automation_name(nombre_del_campo)
                    .text(line_text)
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditText(text.to_string())),
                    ),
            );

        let detail = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((TextBlock::new().text(texts.detail_label.clone()), confirmar));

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
        // El armazón se monta más abajo, después de los diálogos: cada fila lleva colgado el suyo.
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

        // El diálogo de formato: se declara y se abre con estado, como el «Acerca de». El
        // desplegable lleva los nombres del catálogo y su nombre accesible dice qué es, no
        // solo el valor. El botón de guardar dice el formato que se va a escribir.
        let formato = Formato::TODOS
            .get(self.format_index)
            .copied()
            .unwrap_or_else(Formato::por_defecto);
        let selector_formato = ComboBox::new()
            .automation_name(texts.format_label.clone())
            .items_source(texts.formats.clone())
            .selected_index(Some(self.format_index))
            .on_selection_changed(context.callback(Message::FormatChanged));

        let dialogo_formato = ContentDialog::new()
            .title(texts.export_subtitles.clone())
            .content(StackPanel::new().spacing(8.0).children((
                TextBlock::new().text(texts.format_label.clone()),
                selector_formato,
            )))
            .is_open(self.format_open)
            .primary_button_text(self.document.save_as(formato))
            .close_button_text(texts.close.clone())
            .default_button(ContentDialogButton::Primary)
            .on_closed(context.callback(Message::FormatClosed));

        // El diálogo del idioma del audio. Como los otros dos: vive en el árbol y se abre con
        // estado, así que la transcripción **no empieza** hasta que se confirma.
        //
        // El desplegable lleva los mismos idiomas que el de la interfaz, con sus nombres
        // nativos: la lista ya está traducida por el proyecto y añadir otra obligaría a
        // mantener dos. Lo que viaja al servicio es el código de dos letras, no el nombre.
        //
        // No se ofrece «detectar automáticamente»: el diálogo existe justo para que el
        // usuario decida, y un «auto» ahí sería una forma de no preguntar. Quien no lo sepa
        // elige el idioma más probable y el modelo igualmente acierta casi siempre.
        let idioma_audio = ComboBox::new()
            .automation_name(texts.transcribe_dialog_language.clone())
            .items_source(
                Document::languages()
                    .iter()
                    .map(|idioma| idioma.native_name().to_string())
                    .collect::<Vec<String>>(),
            )
            .selected_index(Some(self.audio_language))
            .on_selection_changed(context.callback(Message::AudioLanguageChanged));

        let dialogo_idioma = ContentDialog::new()
            .title(texts.transcribe_dialog_title.clone())
            .content(StackPanel::new().spacing(8.0).children((
                TextBlock::new().text(texts.transcribe_dialog_language.clone()),
                idioma_audio,
            )))
            .is_open(self.transcribe_open)
            .primary_button_text(texts.transcribe_action.clone())
            .close_button_text(texts.cancel.clone())
            .default_button(ContentDialogButton::Primary)
            .on_closed(context.callback(Message::TranscribeDialogClosed));

        // El armazón de la ventana, ya con los diálogos repartidos entre sus filas.
        //
        // **Esto no es cosmético y no se puede «simplificar» volviendo a colgarlos de la
        // rejilla.** content_dialog es una sola ranura por dueño: cada llamada sobre el mismo
        // contenedor sobrescribe la anterior, así que encadenar los tres en la rejilla dejaba
        // **solo el último** —el del idioma— y los de «Acerca de» y el formato no abrían
        // nunca, sin error y sin nada que lo dijera. Es el mismo motivo por el que
        // ultra-ai-settings reparte los suyos.
        //
        // El dueño es solo el ancla del diálogo —de él saca el Reactor la raíz de XAML y el
        // tema—, y no decide cuándo se abre: eso lo decide su propio is_open. Por eso vale con
        // que cada uno cuelgue de una fila distinta, y por eso importa que sean **distintas**.
        //
        // El del formato cuelga de la fila de edición, que es donde vive el botón que lo abre;
        // el del idioma, de la fila del medio, que es donde está el de transcribir. Los dos
        // botones que abren «Acerca de» y la ventana de proveedores caen los dos fuera de esas
        // filas, así que el tercero cuelga del de proveedores: es el que está más cerca y el
        // ancla da igual mientras sea única.
        let arriba = StackPanel::new().spacing(12.0).children((
            TextBlock::new().text(texts.app_name.clone()),
            media_row.content_dialog(dialogo_idioma),
            timeline,
            frame_row,
            edit_row.content_dialog(dialogo_formato),
            settings.content_dialog(about),
            detail,
        ));

        let content = Grid::new()
            .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .row_spacing(12.0)
            .children((arriba.grid_row(0), keys.grid_row(1), abajo.grid_row(2)));

        context.window_frame(texts.app_name.clone(), content)
    }
}

impl CaptionsWindow {
    /// Pide dónde guardar y escribe, en el formato elegido en el diálogo.
    ///
    /// El nombre sugerido lleva la extensión del formato: si se guarda en VTT y el nombre dice
    /// `.srt`, el fichero se abre como SubRip y sale con la cabecera de WebVTT dentro.
    fn save_with_format(&mut self) {
        let formato = Formato::TODOS
            .get(self.format_index)
            .copied()
            .unwrap_or_else(Formato::por_defecto);
        let filter = self.document.text("dialog-filter-subtitles");
        let extension = formato.extension();
        let sugerido = format!("captions.{extension}");
        let Some(path) = save_file(&filter, extension, &sugerido) else {
            return;
        };

        let name = file_name(&path);
        let count = self.document.captions().len();
        match self.document.export(&path, formato) {
            Ok(()) => self.document.announce_export(count, &name, formato),
            Err(error) => {
                let detail = error.to_string();
                self.document.announce_failure("error-settings", &detail);
            }
        }
    }

    /// Extrae el fotograma de la posición actual y lo deja para pintarlo.
    ///
    /// La extracción es síncrona y tarda decenas de milisegundos: hacerla en el hilo de la
    /// interfaz deja la ventana parada un instante, y es aceptable porque solo ocurre al
    /// pulsar una flecha. Si algún día molesta, el camino es el mismo que la transcripción:
    /// `spawn_background` con un mensaje de vuelta.
    fn show_frame(&mut self) {
        let Some(media) = &self.media else {
            self.frame_bytes = None;
            return;
        };

        // Un medio de solo audio no tiene fotograma, y no es un error que haya que contar: se
        // quita la imagen y se sigue. Contarlo en cada flecha sería ruido, y por eso se descarta
        // el motivo en vez de anunciarlo.
        self.frame_bytes = ultra_media::extract_frame(&media.path, self.position).ok();
    }

    /// Pide al servicio central que abra su ventana de configuración.
    ///
    /// La aplicación ya no configura proveedores: eso es del servicio, y así hay una sola
    /// configuración para toda la suite en vez de ocho copias que se desincronizan.
    ///
    /// Si el servicio no está levantado se dice **sin alarmar**: en un escritorio recién
    /// encendido es lo normal. Por eso el aviso es educado y no urgente.
    fn open_settings(&mut self) {
        // Al abrirse bien no se anuncia nada: la ventana que aparece es la respuesta.
        // El anuncio es para lo que el usuario NO puede ver, que es el fallo.
        if let Err(detalle) = ultra_ai_bus::servicio::abrir_ventana_de_ajustes() {
            self.document.announce_failure("error-settings", &detalle);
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

/// Avisa, si procede, de que las marcas por palabra no tienen respaldo.
///
/// No es un error y no interrumpe nada: si el servicio no está, o no contesta, se calla. Un
/// aviso que aparece cuando no se puede saber nada sería peor que no darlo, y bloquear la
/// transcripción por una consulta informativa sería peor todavía.
fn avisar_si_no_hay_respaldo(document: &mut Document) {
    let Ok(pasos) = ultra_ai_bus::inferencia::pasos_de(
        "ultra-captions",
        &ultra_ai_bus::inferencia::capacidad(true),
    ) else {
        return;
    };
    if !pasos.is_empty() && !ultra_ai_bus::inferencia::hay_respaldo(&pasos) {
        document.announce_status("status-word-no-fallback");
    }
}

/// La fecha hasta la que se sigue usando el camino antiguo.
///
/// Un modo de compatibilidad sin caducidad es un segundo camino que nadie retira, y este lo
/// es de verdad: el día que pase, deja de intentarse y el mensaje dice qué hacer.
const COMPATIBILIDAD_HASTA: (i32, u32, u32) = (2027, 3, 31);

/// Si el camino antiguo sigue vigente hoy.
///
/// La fecha se compara con la del reloj del equipo, no con ninguna de red: si el reloj está
/// mal, lo peor que pasa es que el camino antiguo dure un poco más o un poco menos, y ninguna
/// de las dos cosas rompe nada.
fn compatibilidad_vigente() -> bool {
    let Ok(ahora) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return false;
    };
    // Días desde 1970 a la fecha límite, en aritmética entera y sin dependencias de fechas:
    // el cálculo de días de un año civil no requiere una biblioteca.
    let (mut anio, mut dias) = (1970_i64, 0_i64);
    let (limite_anio, limite_mes, limite_dia) = COMPATIBILIDAD_HASTA;
    while anio < i64::from(limite_anio) {
        dias += if bisiesto(anio) { 366 } else { 365 };
        anio += 1;
    }
    let meses = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for (indice, dias_del_mes) in meses.iter().enumerate() {
        if indice + 1 < limite_mes as usize {
            dias += i64::from(*dias_del_mes);
        }
    }
    if bisiesto(i64::from(limite_anio)) && limite_mes > 2 {
        dias += 1;
    }
    dias += i64::from(limite_dia);
    let hoy = i64::try_from(ahora.as_secs() / 86_400).unwrap_or(i64::MAX);
    hoy <= dias
}

/// Si un año es bisiesto.
fn bisiesto(anio: i64) -> bool {
    (anio % 4 == 0 && anio % 100 != 0) || anio % 400 == 0
}

/// Transcribe un medio por el servicio central, que es el camino nuevo.
///
/// El medio **no se manda tal cual**: se extrae su audio, comprimido y a 16 kHz mono. Mandar el
/// fichero entero no funcionaba nunca, y por dos motivos a la vez: los servicios de transcripción
/// no aceptan más de 25 MB, y el sobre del transporte multiplicaba cada byte por 45 hasta
/// reventar el límite de 64 MiB. Ver `ultra_media::audio_para_transcribir`.
fn transcribir_por_el_servicio(
    path: &std::path::Path,
    idioma: Option<&str>,
) -> Result<Vec<CaptionEntry>, String> {
    let audio = ultra_media::audio_para_transcribir(path)
        .map_err(|error| format!("no se pudo preparar el audio para transcribir: {error}"))?;
    ultra_ai_bus::inferencia::transcribir(
        "ultra-captions",
        &audio.bytes,
        &audio.nombre,
        idioma,
        true,
    )
}

/// Transcribe un medio, por el servicio y —mientras dure— por el camino antiguo.
///
/// Primero el servicio, que es el camino nuevo y el único que da marcas por palabra. Si no está
/// o no puede, se usa el camino antiguo **solo si su fecha no ha pasado**, y el mensaje lo dice:
/// no es lo mismo una transcripción del servicio que una del camino que se retira.
fn transcribe(path: &std::path::Path, idioma: Option<String>) -> Result<Vec<CaptionEntry>, String> {
    match transcribir_por_el_servicio(path, idioma.as_deref()) {
        Ok(entradas) => Ok(entradas),
        Err(motivo_servicio) => {
            if !compatibilidad_vigente() {
                return Err(format!(
                    "{motivo_servicio}. El camino antiguo se retiró el 31 de marzo de 2027: \
                     revisa la configuración del servicio"
                ));
            }
            // El camino antiguo se conserva durante la transición; lee su propio fichero y
            // no sabe nada del servicio.
            let config = ultra_ai::load().map_err(|error| {
                format!("{motivo_servicio}. Y el camino antiguo tampoco: {error}")
            })?;
            let provider = build(config, Arc::new(ultra_ai::SystemStore))
                .map_err(|error| format!("{motivo_servicio}. Y el camino antiguo: {error}"))?;
            // El camino antiguo también sabe de idiomas: se le pasa el mismo, para que
            // caer en él no cambie en qué idioma se transcribe.
            provider
                .transcribe(path, idioma.as_deref())
                .map_err(|error| format!("{motivo_servicio}. Y el camino antiguo: {error}"))
        }
    }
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
fn pick_file(filter_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_name, &extensiones_de_subtitulos())
        .pick_file()
}

/// Pide dónde guardar.
fn save_file(filter_name: &str, extension: &str, suggested: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_name, &[extension])
        .set_file_name(suggested)
        .save_file()
}

/// Las extensiones que el diálogo de importar ofrece.
///
/// Sale del catálogo de formatos del núcleo y **no** de una lista escrita aquí: antes era
/// \`["srt"]\`, así que el selector solo dejaba elegir SubRip y los otros tres formatos que el
/// núcleo sabe leer no se podían ni seleccionar. Añadir un formato tiene que ser tocar el
/// catálogo, y solo el catálogo: la interfaz de Linux ya lo hacía así y esta se había quedado
/// atrás, que es justo el desajuste que se ve como «este formato no se puede abrir».
fn extensiones_de_subtitulos() -> Vec<&'static str> {
    Formato::TODOS
        .iter()
        .map(|formato| formato.extension())
        .collect()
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
