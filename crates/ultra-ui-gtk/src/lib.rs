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
    AccessibleAnnouncementPriority, Application, ApplicationWindow, Button, CallbackAction,
    DropDown, Entry, EventControllerFocus, EventControllerKey, KeyvalTrigger, Label, ListBox,
    ListBoxRow, Orientation, ProgressBar, ScrolledWindow, Shortcut, ShortcutController, TextView,
    accessible, gdk, glib,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ultra_a11y::Priority;

use ultra_ai::build;
use ultra_core::{CaptionEntry, Formato};
use ultra_i18n::resolve_language;
use ultra_media::{Ffmpeg, MediaSource, Player};
use ultra_ui_model::{Document, Edge, Row, Texts, destino_de_exportacion};

/// Identificador de la aplicación, con la convención de nombre invertido.
const APP_ID: &str = "org.ultracreativesuite.UltraCaptions";

/// Cada cuánto se refresca la posición mientras suena.
const TICK: Duration = Duration::from_millis(200);

/// Las extensiones que el diálogo de subtítulos ofrece.
///
/// Sale del catálogo de formatos del núcleo, y no de una lista escrita aquí: así importar y
/// exportar ofrecen **siempre lo mismo**, y añadir un formato es tocarlo en un solo sitio.
fn extensiones_de_subtitulos() -> Vec<&'static str> {
    ultra_core::Formato::TODOS
        .iter()
        .map(|formato| formato.extension())
        .collect()
}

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
    /// Si se ha escrito en la caja de texto desde la última confirmación.
    ///
    /// Hace falta porque el modelo no publica nada mientras se escribe: sin esta cuenta no
    /// habría forma de saber si al salir del campo hay algo nuevo que anunciar o si se sale
    /// sin haber tocado nada.
    texto_editado: bool,

    /// La traducción en curso, si la hay.
    ///
    /// Es la caja que comparten el hilo que traduce y el latido que la lee: dentro van los lotes
    /// hechos y, cuando termina, el resultado. Se guarda aquí para poder decir «no hay dos a la
    /// vez» y para que el latido sepa que sigue viva.
    traduciendo: Option<Arc<Mutex<AvanceDeTraduccion>>>,
}

type Shared = Rc<RefCell<Ui>>;

/// Lo que el hilo de traducción deja para el de la interfaz.
///
/// El hilo **no toca ni un control**: traduce una copia del documento y deja aquí lo que salió.
/// El latido lo recoge ya en el hilo de la interfaz, que es el único que puede escribir en los
/// controles, y aplica solo las líneas que cambiaron.
#[derive(Default)]
struct AvanceDeTraduccion {
    /// Lotes terminados, para la barra.
    hechos: usize,
    /// El resultado, cuando lo hay. `None` mientras siga traduciendo.
    resultado: Option<ultra_ai_bus::inferencia::CambiosDeTraduccion>,
}

/// El resultado de una transcripción, tal como viaja del hilo de trabajo al de la
/// interfaz.
type Transcription = Result<Vec<CaptionEntry>, String>;

/// El resultado de extraer un fotograma, tal como viaja del hilo de trabajo al de la
/// interfaz. Tiene alias por el mismo motivo que `Transcription`: sin él, el tipo de la caja
/// compartida es un `Arc<Mutex<Option<Result<…>>>>` de tres niveles que clippy rechaza, y con
/// razón —no se lee—.
type Frame = Result<Vec<u8>, ultra_media::MediaError>;

/// El resultado de describir un fotograma, con el mismo motivo.
type Description = Result<String, String>;

/// Los controles de la ventana.
#[derive(Clone)]
struct Widgets {
    open: Button,
    transcribe: Button,
    play: Button,
    mark_start: Button,
    mark_end: Button,
    new_line: Button,
    delete_line: Button,
    import: Button,
    export: Button,
    /// El botón de la barra de menús, que abre el popover de «Configuración».
    ///
    /// **No es una parada de tabulación**: al menú se llega con `Alt+C`, como a cualquier barra
    /// de menús. Un botón más en el recorrido del tabulador sería una parada de más para lo que
    /// se usa casi nunca.
    menu_button: Button,
    /// La caja de la barra: el botón y, debajo, el panel del menú cuando está abierto.
    menu_area: gtk::Box,
    /// El panel del menú: los dos elementos de «Configuración».
    ///
    /// Es un panel **dentro de la ventana** y no un desplegable emergente, y no por gusto: en
    /// GTK 4.22 los contenidos de un `GtkPopover` no llegan al árbol de accesibilidad cuando el
    /// popover toma el foco —se midió con el volcado de AT-SPI y con una aplicación mínima—, así
    /// que Orca no leería los elementos. Un panel normal es parte de la ventana y se lee entero.
    menu_panel: gtk::Box,
    /// El primer elemento del menú, que es donde entra el foco al abrirlo con `Alt+C`.
    menu_idioma: Button,
    /// El segundo: abre la ventana de los proveedores.
    menu_proveedores: Button,
    /// El panel con los idiomas, dentro del menú y oculto hasta que se pide.
    menu_idiomas_panel: gtk::Box,
    list: ListBox,
    detail_label: Label,
    line_text: Entry,
    /// El control que enseña el fotograma, con su nombre accesible y el foco.
    ///
    /// Es un `Picture` y no un `Video`: la reproducción de vídeo continuo necesita GStreamer,
    /// que en la máquina de pruebas está sin cabeceras de desarrollo, y esto es lo que se puede
    /// hacer hoy sin dependencias nuevas. Ver `docs/ultra-captions-ui.md`, fase 4C.
    ///
    /// Es **enfocable**, y ahí está el cambio de la fase 11: antes los fotogramas se movían con
    /// tres botones —anterior, siguiente y describir—, que eran tres paradas de tabulación para
    /// tres cosas que pertenecen a la imagen. Ahora se llega con `Ctrl+2`, las flechas la mueven
    /// y `Ctrl+D` la describe.
    frame: gtk::Picture,
    /// Los encabezados de las cuatro secciones.
    ///
    /// No son controles: no se enfocan ni están en el orden de tabulación. Se declaran como
    /// encabezados de nivel 2 para que el lector los anuncie como tales y se pueda saltar de
    /// encabezado en encabezado, que es lo que evita recorrer una lista plana de botones.
    heading_media: Label,
    heading_frame: Label,
    heading_edit: Label,
    heading_translation: Label,

    /// Los rótulos visibles de los cuatro campos de la sección de traducción.
    ///
    /// Van aparte y no dentro del nombre accesible: quien mira la pantalla necesita ver qué
    /// pide cada campo, y quien usa el lector necesita oír lo mismo. Es la regla de «label in
    /// name» de WCAG 2.5.3, y por eso el rótulo y el nombre accesible llevan la misma cadena.
    label_idioma: Label,
    label_tono: Label,
    label_glosario: Label,
    label_requisitos: Label,
    /// El selector del idioma al que se traduce, con los nombres nativos de la lista de idiomas.
    ///
    /// Es también la primera parada de la sección: `Ctrl+4` lleva aquí, y por eso es lo que
    /// recibe el foco al salir de la lista de líneas con `Tab`.
    selector_idioma: DropDown,
    /// El selector del tono: formal, informal, neutro, técnico o literario.
    selector_tono: DropDown,
    /// El glosario: una línea por término, `término: traducción`.
    glosario: TextView,
    /// Los requisitos libres del encargo, tal como los escribe la persona.
    requisitos: TextView,
    /// El botón que traduce todo el documento.
    traducir: Button,
    /// La barra de progreso de la traducción, para quien mira.
    progreso: ProgressBar,
    /// El texto del progreso, para quien escucha. No es región viva: anunciar cada lote sería
    /// una locución por lote, y se lee al llegar.
    texto_progreso: Label,

    /// El timeline: una barra enfocable que se mueve con las flechas.
    timeline: gtk::Scale,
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
            {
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
            // El primer fotograma, ya: abrir un vídeo y ver un hueco vacío obliga a pulsar una
            // flecha para saber si se ha abierto bien. Va **fuera** del préstamo porque la
            // extracción monta su propio latido y volvería a pedirlo.
            mostrar_fotograma(ui, widgets, Duration::ZERO);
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

/// Lee un fichero de subtítulos y sustituye las líneas por las suyas.
///
/// El formato lo adivina `ultra_core::importar` por la extensión, así que el mismo botón trae
/// SubRip, WebVTT o SubStation Alpha sin preguntar nada: la extensión ya lo dice, y preguntar
/// lo que se puede saber es un paso de más.
fn import_from(ui: &Shared, widgets: &Widgets, path: std::path::PathBuf) {
    let name = file_name(&path);

    match ultra_core::importar(&path) {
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

/// Un bloque de la ventana: su encabezado y lo que va dentro.
///
/// El encabezado **no es un control**: no se enfoca y no está en el orden de tabulación. Se
/// declara encabezado de nivel 2 —el papel de encabezado es lo que hace que Orca lo anuncie como
/// tal y permita saltar de uno a otro— y el texto lo pone `refresh_texts`, porque depende del
/// idioma.
fn seccion(titulo: &Label) -> gtk::Box {
    let caja = gtk::Box::new(Orientation::Vertical, 8);
    titulo.add_css_class("heading");
    titulo.set_xalign(0.0);
    titulo.update_property(&[accessible::Property::Level(2)]);
    caja.append(titulo);
    caja
}

/// Monta la lista de idiomas dentro del menú: una casilla de radio por idioma.
///
/// Se usa `CheckButton` en grupo y no una lista de botones: lo que hay que decir no es solo
/// «Español», sino **cuál está puesto**, y una casilla marcada lo dice sin adornos. El grupo hace
/// que marcar una desmarque la anterior, y el lector anuncia «seleccionado» en la que toca.
fn montar_lista_de_idiomas(ui: &Shared, widgets: &Widgets) {
    let actual = ui.borrow().document.language();
    let caja = gtk::Box::new(Orientation::Vertical, 2);
    let mut primera: Option<gtk::CheckButton> = None;
    let mut la_de_ahora: Option<gtk::CheckButton> = None;

    for idioma in Document::languages() {
        let casilla = gtk::CheckButton::with_label(idioma.native_name());
        casilla.set_halign(gtk::Align::Fill);
        if let Some(primera) = &primera {
            casilla.set_group(Some(primera));
        } else {
            primera = Some(casilla.clone());
        }
        casilla.set_active(idioma == actual);
        if idioma == actual {
            la_de_ahora = Some(casilla.clone());
        }

        let ui_idioma = Rc::clone(ui);
        let widgets_idioma = widgets.clone();
        casilla.connect_toggled(move |casilla| {
            // Solo se atiende el marcado: el desmarcado de la anterior es cosa del grupo y no
            // pide cambiar nada.
            if !casilla.is_active() {
                return;
            }
            if ui_idioma.borrow().document.language() == idioma {
                return;
            }
            ui_idioma.borrow_mut().document.set_language(idioma);
            // Se recuerda la elección; si no se pudiera escribir, el idioma queda puesto
            // igualmente en esta sesión.
            let _ = ultra_i18n::save_language(idioma);
            refresh_texts(&ui_idioma, &widgets_idioma);
            after_change(&ui_idioma, &widgets_idioma);
            // Elegir cierra el menú: ya se hizo lo que se venía a hacer.
            widgets_idioma.menu_idiomas_panel.set_visible(false);
            widgets_idioma.menu_panel.set_visible(false);
        });

        caja.append(&casilla);
    }

    // Con setenta y seis idiomas hace falta poder desplazarse.
    let marco = ScrolledWindow::builder()
        .child(&caja)
        .propagate_natural_height(true)
        .max_content_height(260)
        .build();
    widgets.menu_idiomas_panel.append(&marco);
    widgets.menu_idiomas_panel.set_margin_start(18);
    widgets.menu_idiomas_panel.set_visible(false);

    // Al pulsar «Idioma de la interfaz», su lista: se despliega en el mismo panel y el foco entra
    // en el idioma que está puesto, que es el que se quiere oír.
    {
        let panel = widgets.menu_idiomas_panel.clone();
        let ahora = la_de_ahora.clone();
        widgets.menu_idioma.clone().connect_clicked(move |_| {
            let abrir = !panel.is_visible();
            panel.set_visible(abrir);
            if abrir && let Some(ahora) = &ahora {
                ahora.grab_focus();
            }
        });
    }
}

/// Monta el menú de configuración: el botón de la barra y su panel.
///
/// # Por qué un panel dentro de la ventana y no un desplegable
///
/// En GTK 4.22 los contenidos de un `GtkPopover` **no llegan al árbol de accesibilidad** cuando
/// el popover toma el foco: el volcado de AT-SPI devuelve el popover con dos paneles vacíos y sin
/// los botones, con lo que Orca no leería los elementos del menú. Se comprobó también con una
/// aplicación mínima, así que no es de esta ventana.
///
/// # La forma
///
/// «Configuración» lleva dos elementos: el idioma de la interfaz —que despliega su lista, con una
/// casilla de radio por idioma— y los proveedores de IA. El panel es parte de la ventana, así que
/// se lee y se recorre con el tabulador como cualquier otro control, y `Esc` lo cierra y devuelve
/// el foco a la ventana.
fn montar_menu(ui: &Shared, widgets: &Widgets, ventana: &ApplicationWindow) {
    let textos = ui.borrow().document.texts();

    // El botón del menú: se ve como el rótulo de una barra de menús y **no es una parada de
    // tabulación**. Al menú se llega con `Alt+C`; para el ratón, el botón sigue respondiendo.
    widgets.menu_button.set_has_frame(false);
    widgets.menu_button.set_focusable(false);
    widgets.menu_button.set_can_focus(false);
    widgets.menu_button.set_label(&textos.menu_settings);

    widgets
        .menu_idioma
        .set_label(&textos.menu_interface_language);
    widgets.menu_idioma.set_halign(gtk::Align::Fill);
    widgets.menu_proveedores.set_label(&textos.settings_title);
    widgets.menu_proveedores.set_halign(gtk::Align::Fill);

    widgets.menu_panel.add_css_class("menu");
    widgets.menu_panel.set_margin_start(12);
    widgets.menu_panel.set_margin_end(12);
    widgets.menu_panel.set_visible(false);
    widgets.menu_panel.append(&widgets.menu_idioma);
    widgets.menu_panel.append(&widgets.menu_proveedores);
    montar_lista_de_idiomas(ui, widgets);
    widgets.menu_panel.append(&widgets.menu_idiomas_panel);

    // La barra: el botón arriba y el panel debajo, en la misma caja.
    widgets.menu_area.append(&widgets.menu_button);
    widgets.menu_area.append(&widgets.menu_panel);

    // Abrir y cerrar. El botón alterna; al abrir, el foco entra en el primer elemento.
    {
        let panel = widgets.menu_panel.clone();
        let primero = widgets.menu_idioma.clone();
        let area = widgets.menu_area.clone();
        widgets.menu_button.clone().connect_clicked(move |_| {
            let abrir = !panel.is_visible();
            panel.set_visible(abrir);
            if abrir {
                primero.grab_focus();
            }
            // El panel cambia de tamaño: se le dice a la ventana para que se reacomode.
            area.queue_resize();
        });
    }

    // `Esc` cierra el menú y devuelve el foco a la ventana: quien lo abrió con el teclado tiene
    // que poder seguir sin el ratón.
    {
        let panel = widgets.menu_panel.clone();
        let idiomas = widgets.menu_idiomas_panel.clone();
        let primero = widgets.open.clone();
        let controlador = EventControllerKey::new();
        controlador.connect_key_pressed(move |_, tecla, _, _| {
            if tecla != gdk::Key::Escape {
                return glib::Propagation::Proceed;
            }
            idiomas.set_visible(false);
            panel.set_visible(false);
            primero.grab_focus();
            glib::Propagation::Stop
        });
        widgets.menu_panel.add_controller(controlador);
    }

    // La ventana no guarda nada del menú: el panel vive en el árbol y no hay popovers que
    // desenganchar al cerrar.
    let _ = ventana;
}

/// Un campo con su rótulo visible encima.
///
/// El rótulo va visible **y** repetido en el nombre accesible del control: quien mira la
/// pantalla tiene que ver qué pide, y quien usa el lector oír lo mismo. Es la regla de «label in
/// name» de WCAG 2.5.3, y aquí se cumple dándole a los dos la misma cadena.
fn campo(rotulo: &Label, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let caja = gtk::Box::new(Orientation::Vertical, 4);
    caja.set_hexpand(true);
    caja.append(rotulo);
    caja.append(control);
    caja
}

/// Un campo de varias líneas, con su desplazamiento y su altura.
///
/// `set_accepts_tab(false)` es lo que hace que `Tab` salga del campo en vez de meter una
/// tabulación dentro: un campo que se queda la tecla deja el teclado atrapado en el primero.
fn campo_multilinea(vista: &TextView) -> ScrolledWindow {
    vista.set_wrap_mode(gtk::WrapMode::Word);
    vista.set_accepts_tab(false);
    ScrolledWindow::builder()
        .child(vista)
        .min_content_height(72)
        .hexpand(true)
        .build()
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
        texto_editado: false,
        traduciendo: None,
    }));

    // Los nombres de los idiomas y de los tonos se piden al modelo **antes** de crear los
    // desplegables: un `DropDown` recibe sus elementos al construirse. La lista de idiomas es la
    // misma que usa el botón de idioma, con sus nombres nativos, para no mantener dos listas que
    // un día digan cosas distintas.
    let textos_iniciales = ui.borrow().document.texts();
    let idioma_destino = ui.borrow().document.idioma_destino();
    let idiomas = Document::languages();
    let posicion_del_idioma = idiomas
        .iter()
        .position(|idioma| idioma.tag() == idioma_destino);
    let posicion_del_tono = {
        let tono = ui.borrow().document.traduccion().tono;
        ultra_core::Tono::TODOS
            .iter()
            .position(|suyo| *suyo == tono)
    };

    let nombres_de_idiomas: Vec<&str> = idiomas.iter().map(|idioma| idioma.native_name()).collect();
    let selector_idioma = DropDown::from_strings(&nombres_de_idiomas);
    if let Some(posicion) = posicion_del_idioma {
        selector_idioma.set_selected(u32::try_from(posicion).unwrap_or(0));
    }

    let tonos_iniciales: Vec<&str> = textos_iniciales
        .translation_tones
        .iter()
        .map(String::as_str)
        .collect();
    let selector_tono = DropDown::from_strings(&tonos_iniciales);
    if let Some(posicion) = posicion_del_tono {
        selector_tono.set_selected(u32::try_from(posicion).unwrap_or(0));
    }

    let widgets = Widgets {
        open: Button::new(),
        transcribe: Button::new(),
        play: Button::new(),
        mark_start: Button::new(),
        mark_end: Button::new(),
        new_line: Button::new(),
        delete_line: Button::new(),
        import: Button::new(),
        export: Button::new(),
        menu_button: Button::new(),
        menu_area: gtk::Box::new(Orientation::Vertical, 2),
        menu_panel: gtk::Box::new(Orientation::Vertical, 2),
        menu_idioma: Button::new(),
        menu_proveedores: Button::new(),
        menu_idiomas_panel: gtk::Box::new(Orientation::Vertical, 2),
        list: ListBox::new(),
        detail_label: Label::new(None),
        line_text: Entry::new(),
        frame: gtk::Picture::new(),
        heading_media: Label::new(None),
        heading_frame: Label::new(None),
        heading_edit: Label::new(None),
        heading_translation: Label::new(None),
        label_idioma: Label::new(None),
        label_tono: Label::new(None),
        label_glosario: Label::new(None),
        label_requisitos: Label::new(None),
        selector_idioma,
        selector_tono,
        glosario: TextView::new(),
        requisitos: TextView::new(),
        traducir: Button::new(),
        progreso: ProgressBar::new(),
        texto_progreso: Label::new(None),
        timeline: gtk::Scale::builder().build(),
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

    // El control del fotograma va en su propia sección: es lo que se mira mientras se marca un
    // corte, y una imagen de vídeo es ancha. Y es **enfocable**, que es lo que sustituye a los
    // tres botones que había: con el foco en la imagen, las flechas mueven un fotograma y
    // `Ctrl+D` la describe.
    let frame_row = gtk::Box::new(Orientation::Horizontal, 8);
    widgets.frame.set_content_fit(gtk::ContentFit::Contain);
    widgets.frame.set_can_shrink(true);
    widgets.frame.set_hexpand(true);
    widgets.frame.set_focusable(true);
    frame_row.append(&widgets.frame);

    // Las flechas y `Ctrl+D` se atienden **en la imagen** y no en el atajo global de la ventana.
    //
    // El atajo global existe desde antes y no llega: GTK usa las flechas para moverse de un
    // control a otro, y esa navegación se queda la tecla antes que ningún atajo nuestro. Con el
    // controlador en el propio control enfocado —que es quien primero ve la tecla— la flecha
    // mueve un fotograma y `Stop` evita que además salte de control.
    {
        let ui = Rc::clone(&ui);
        let widgets_cierre = widgets.clone();
        let controller = EventControllerKey::new();
        controller.connect_key_pressed(move |_, tecla, _, estado| {
            match tecla {
                gdk::Key::Left => mover_fotograma(&ui, &widgets_cierre, false),
                gdk::Key::Right => mover_fotograma(&ui, &widgets_cierre, true),
                // Con Control, que es como está anunciado: sin la comprobación, una `d` suelta
                // describiría el fotograma, y el nombre accesible diría una tecla que no es.
                gdk::Key::d if estado.contains(gdk::ModifierType::CONTROL_MASK) => {
                    describir_fotograma(&ui, &widgets_cierre);
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        widgets.frame.add_controller(controller);
    }

    let edit_row = gtk::Box::new(Orientation::Horizontal, 8);
    edit_row.append(&widgets.new_line);
    edit_row.append(&widgets.delete_line);
    edit_row.append(&widgets.import);
    edit_row.append(&widgets.export);

    let detail_row = gtk::Box::new(Orientation::Horizontal, 8);
    detail_row.append(&widgets.detail_label);
    widgets.line_text.set_hexpand(true);
    detail_row.append(&widgets.line_text);

    // ── La sección de traducción: los controles ─────────────────────────────────
    //
    // Seis controles en el orden del trabajo —primero a dónde va, luego cómo, y por último el
    // botón—, que es también el orden de tabulación. Cada uno con su rótulo **visible**: quien
    // mira la pantalla tiene que ver qué pide, y quien escucha tiene que oír lo mismo.
    for rotulo in [
        &widgets.label_idioma,
        &widgets.label_tono,
        &widgets.label_glosario,
        &widgets.label_requisitos,
    ] {
        rotulo.set_xalign(0.0);
    }

    // Los dos campos de texto libre son de varias líneas: el glosario se pega como una lista y
    // los requisitos se escriben en dos frases.
    let campo_glosario = campo_multilinea(&widgets.glosario);
    let campo_requisitos = campo_multilinea(&widgets.requisitos);
    {
        let ui = ui.borrow();
        widgets
            .glosario
            .buffer()
            .set_text(ui.document.traduccion().glosario.as_str());
        widgets
            .requisitos
            .buffer()
            .set_text(ui.document.traduccion().requisitos.as_str());
    }

    widgets.progreso.set_show_text(false);
    widgets.progreso.set_width_request(240);
    widgets.progreso.set_hexpand(false);
    widgets.progreso.set_valign(gtk::Align::Center);
    widgets.texto_progreso.set_xalign(0.0);

    // El botón solo se puede pulsar si hay algo que traducir; la sensibilidad la pone
    // `after_change`, que es donde cambia el número de líneas.
    widgets.traducir.set_sensitive(false);

    // ── Las secciones ───────────────────────────────────────────────────────────
    //
    // Cuatro bloques con su encabezado, y no una lista plana de diecisiete paradas de
    // tabulación: era lo que había, y por eso para llegar a las líneas —que es donde se
    // trabaja— había que pasar antes por trece botones. Cada bloque se alcanza con su atajo.
    let medio = seccion(&widgets.heading_media);
    medio.append(&media_row);
    medio.append(&widgets.timeline);

    let fotograma = seccion(&widgets.heading_frame);
    fotograma.append(&frame_row);

    let edicion = seccion(&widgets.heading_edit);
    edicion.append(&detail_row);
    edicion.append(&edit_row);
    edicion.append(&scroller);

    // Dos columnas y no una lista de campos: con seis controles en vertical la sección no cabe
    // en la ventana. Emparejados —idioma con tono, glosario con requisitos— cabe, y el orden de
    // tabulación sigue siendo el mismo de izquierda a derecha y de arriba abajo.
    let fila_idioma = gtk::Box::new(Orientation::Horizontal, 8);
    fila_idioma.append(&campo(&widgets.label_idioma, &widgets.selector_idioma));
    fila_idioma.append(&campo(&widgets.label_tono, &widgets.selector_tono));

    let fila_textos = gtk::Box::new(Orientation::Horizontal, 8);
    fila_textos.append(&campo(&widgets.label_glosario, &campo_glosario));
    fila_textos.append(&campo(&widgets.label_requisitos, &campo_requisitos));

    let fila_accion = gtk::Box::new(Orientation::Horizontal, 8);
    fila_accion.append(&widgets.traducir);
    fila_accion.append(&widgets.progreso);

    // El nombre accesible de los desplegables se da con la relación `LabelledBy` a su rótulo
    // visible, y **no** con `update_property(Label)`: medido en GTK 4.22, el desplegable sigue
    // anunciándose con el elemento elegido —«Español», sin decir de qué es— y la relación sí
    // llega al árbol. Es la misma vía que usa la ventana de ajustes para los botones.
    for (control, rotulo) in [
        (
            widgets.selector_idioma.clone().upcast::<gtk::Widget>(),
            &widgets.label_idioma,
        ),
        (
            widgets.selector_tono.clone().upcast::<gtk::Widget>(),
            &widgets.label_tono,
        ),
    ] {
        control.update_relation(&[accessible::Relation::LabelledBy(&[rotulo.upcast_ref()])]);
    }

    let traduccion = seccion(&widgets.heading_translation);
    traduccion.append(&fila_idioma);
    traduccion.append(&fila_textos);
    traduccion.append(&fila_accion);
    traduccion.append(&widgets.texto_progreso);

    // ── La sección de traducción: lo que se elige y lo que se escribe ──────────
    //
    // Los desplegables cambian el modelo y reponen **solo** los textos que llevan su valor
    // dentro. No se vuelve a refrescar la ventana entera desde aquí: eso volvería a llenar el
    // desplegable, y llenarlo dispara esta misma señal.
    {
        let ui_idioma = Rc::clone(&ui);
        let widgets_idioma = widgets.clone();
        widgets
            .selector_idioma
            .clone()
            .connect_selected_notify(move |selector| {
                let indice = usize::try_from(selector.selected()).unwrap_or(usize::MAX);
                let Some(idioma) = Document::languages().get(indice).cloned() else {
                    return;
                };
                // Se compara con el guardado y no con el resuelto: elegir el mismo idioma que
                // el de la interfaz es una elección explícita y tiene que quedar guardada.
                if ui_idioma.borrow().document.traduccion().idioma_destino == idioma.tag() {
                    return;
                }
                ui_idioma
                    .borrow_mut()
                    .document
                    .set_idioma_destino(idioma.tag());
                let textos = ui_idioma.borrow().document.texts();
                widgets_idioma
                    .label_idioma
                    .set_text(&textos.translation_language);
                widgets_idioma
                    .selector_idioma
                    .update_property(&[accessible::Property::Label(&textos.translation_language)]);
                widgets_idioma
                    .traducir
                    .set_label(&textos.translation_button);
                widgets_idioma
                    .traducir
                    .update_property(&[accessible::Property::Label(&textos.translation_button)]);
            });
    }
    {
        let ui_tono = Rc::clone(&ui);
        let widgets_tono = widgets.clone();
        widgets
            .selector_tono
            .clone()
            .connect_selected_notify(move |selector| {
                let indice = usize::try_from(selector.selected()).unwrap_or(usize::MAX);
                let Some(tono) = ultra_core::Tono::TODOS.get(indice).copied() else {
                    return;
                };
                if ui_tono.borrow().document.traduccion().tono == tono {
                    return;
                }
                ui_tono.borrow_mut().document.set_tono(tono);
                let textos = ui_tono.borrow().document.texts();
                widgets_tono.label_tono.set_text(&textos.translation_tone);
                widgets_tono
                    .selector_tono
                    .update_property(&[accessible::Property::Label(&textos.translation_tone)]);
            });
    }
    // Los dos campos de texto libre escriben en el modelo en cada cambio, y el modelo guarda el
    // texto tal cual: analizarlo en cada tecla para volver a escribirlo sería trabajo perdido.
    {
        let ui_glosario = Rc::clone(&ui);
        widgets.glosario.buffer().connect_changed(move |buffer| {
            let texto = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string();
            ui_glosario.borrow_mut().document.set_glosario(&texto);
        });
    }
    {
        let ui_requisitos = Rc::clone(&ui);
        widgets.requisitos.buffer().connect_changed(move |buffer| {
            let texto = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string();
            ui_requisitos.borrow_mut().document.set_requisitos(&texto);
        });
    }
    {
        let ui_traducir = Rc::clone(&ui);
        let widgets_traducir = widgets.clone();
        widgets.traducir.clone().connect_clicked(move |_| {
            lanzar_traduccion(&ui_traducir, &widgets_traducir);
        });
    }

    // La barra de menús va arriba del todo, como en cualquier ventana: es la puerta de la
    // ventana, no un control de una sección. Debajo, las cuatro secciones de siempre.
    let content = gtk::Box::new(Orientation::Vertical, 12);
    content.append(&widgets.menu_area);
    content.append(&medio);
    content.append(&fotograma);
    content.append(&edicion);
    content.append(&traduccion);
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
            // Al arrancar o parar se enseña el fotograma de donde está: parado en un punto
            // concreto, la imagen que se ve es la de ese punto y no la de donde se quedó.
            let posicion = { ui.borrow().playback.position };
            mostrar_fotograma(&ui, &widgets, posicion);
        });
    }

    // ── El timeline ─────────────────────────────────────────────────────────
    //
    // Una `Scale` de 0 a 1000 y no de 0 a la duración en milisegundos: el rango de un `Scale`
    // es `f64` y una película de dos horas en milisegundos pasa de siete cifras, con lo que los
    // saltos que da al enfocar dejan de ser finos. Con mil pasos, cada uno es una milésima de
    // la duración, que a dos horas es dos segundos y medio de resolución de arrastre.
    {
        let timeline = widgets.timeline.clone();
        timeline.set_range(0.0, 1000.0);
        timeline.set_draw_value(false);
        timeline.set_hexpand(true);
        timeline.set_sensitive(false);

        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        timeline.connect_change_value(move |_, _, valor| {
            let (duracion, posicion) = {
                let ui = ui.borrow();
                let duracion = ui
                    .playback
                    .media
                    .as_ref()
                    .and_then(|media| media.source.info().duration);
                (duracion, valor)
            };
            let Some(duracion) = duracion else {
                return glib::Propagation::Proceed;
            };

            let objetivo = Duration::from_secs_f64(duracion.as_secs_f64() * posicion / 1000.0);
            {
                let mut ui = ui.borrow_mut();
                ui.playback.position = objetivo;
            }
            // Parar al arrastrar: mover el timeline es pedir un instante concreto, y seguir
            // reproduciendo lo desharía en el mismo latido.
            if ui.borrow().playback.playing {
                detener_reproduccion(&ui);
            }
            // La lista se sincroniza, y solo se anuncia si de verdad cambió de línea.
            {
                let mut ui = ui.borrow_mut();
                ui.document.sincronizar_con(objetivo);
            }
            mostrar_fotograma(&ui, &widgets, objetivo);
            after_change(&ui, &widgets);
            glib::Propagation::Proceed
        });
    }

    // ── Saltar un 5 % con arriba y abajo ────────────────────────────────────
    //
    // El controlador va en el propio deslizador y **no** en la ventana: arriba y abajo son las
    // teclas del control cuando lo tiene enfocado, y al atenderlas aquí se para la propagación,
    // así que una pulsación no hace dos cosas —el paso nativo del control y el salto nuestro—.
    // Las flechas laterales se quedan como estaban, que es el paso fino de una barra.
    {
        let ui = Rc::clone(&ui);
        // El cierre se lleva su propia copia: la que queda fuera sigue haciendo falta para
        // colgarle el controlador al deslizador.
        let widgets_cierre = widgets.clone();
        let controller = EventControllerKey::new();
        controller.connect_key_pressed(move |_, tecla, _, _| {
            let fraccion = match tecla {
                gdk::Key::Up => 0.05,
                gdk::Key::Down => -0.05,
                _ => return glib::Propagation::Proceed,
            };
            saltar_porcentaje(&ui, &widgets_cierre, fraccion);
            glib::Propagation::Stop
        });
        widgets.timeline.add_controller(controller);
    }

    // Los atajos de las flechas cuelgan de la **ventana** y no del control de la imagen: una
    // `Picture` no recibe el teclado. Se comprueba antes si el foco está en una caja de texto,
    // porque ahí las flechas mueven el cursor y robárselas rompería la edición.
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        let controller = ShortcutController::new();
        controller.set_scope(gtk::ShortcutScope::Global);
        for (tecla, adelante) in [(gdk::Key::Left, false), (gdk::Key::Right, true)] {
            let ui = Rc::clone(&ui);
            let widgets = widgets.clone();
            let atajo = Shortcut::builder()
                .trigger(&KeyvalTrigger::new(tecla, gdk::ModifierType::empty()))
                .action(&CallbackAction::new(move |_, _| {
                    // Con el foco en la caja de texto, la flecha es suya: mueve el cursor.
                    let en_texto = widgets.line_text.has_focus();
                    if !en_texto {
                        mover_fotograma(&ui, &widgets, adelante);
                    }
                    glib::Propagation::Proceed
                }))
                .build();
            controller.add_shortcut(atajo);
        }
        // `Ctrl+D` describe el fotograma. Va en el mismo controlador que las flechas.
        let ui_d = Rc::clone(&ui);
        let widgets_d = widgets.clone();
        let atajo = Shortcut::builder()
            .trigger(&KeyvalTrigger::new(
                gdk::Key::d,
                gdk::ModifierType::CONTROL_MASK,
            ))
            .action(&CallbackAction::new(move |_, _| {
                describir_fotograma(&ui_d, &widgets_d);
                glib::Propagation::Proceed
            }))
            .build();
        controller.add_shortcut(atajo);
        window.add_controller(controller);
    }

    // ── Ir a una sección ─────────────────────────────────────────────────────
    //
    // `Ctrl+1` a `Ctrl+4` llevan a la primera parada de cada sección, y `Ctrl+Alt+L` a la lista
    // de líneas: el mismo atajo que en la ventana de ajustes lleva al árbol de secciones.
    //
    // Van en el **ámbito global** de la ventana, al revés que los atajos de la lista: estos
    // tienen que funcionar esté donde esté el foco —para eso son—, mientras que el espacio y los
    // corchetes solo valen dentro de la lista, para que escribir un subtítulo no ponga en marcha
    // la reproducción.
    {
        let controller = ShortcutController::new();
        controller.set_scope(gtk::ShortcutScope::Global);

        let destinos: Vec<(gdk::Key, gdk::ModifierType, gtk::Widget)> = vec![
            (
                gdk::Key::_1,
                gdk::ModifierType::CONTROL_MASK,
                widgets.open.clone().upcast(),
            ),
            (
                gdk::Key::_2,
                gdk::ModifierType::CONTROL_MASK,
                widgets.frame.clone().upcast(),
            ),
            (
                gdk::Key::_3,
                gdk::ModifierType::CONTROL_MASK,
                widgets.line_text.clone().upcast(),
            ),
            (
                gdk::Key::_4,
                gdk::ModifierType::CONTROL_MASK,
                widgets.selector_idioma.clone().upcast(),
            ),
        ];

        // Alt+C: el menú de configuración. Es el sustituto de lo que en Windows es la tecla de
        // acceso del menú: GTK no la deduce del rótulo de un botón, así que se registra a mano.
        // El foco entra en el primer elemento, que es el idioma.
        {
            let widgets = widgets.clone();
            let atajo = Shortcut::builder()
                .trigger(&KeyvalTrigger::new(
                    gdk::Key::c,
                    gdk::ModifierType::ALT_MASK,
                ))
                .action(&CallbackAction::new(move |_, _| {
                    // Alt+C abre el menú (o lo cierra si ya estaba abierto) y deja el foco en su
                    // primer elemento.
                    let abrir = !widgets.menu_panel.is_visible();
                    widgets.menu_panel.set_visible(abrir);
                    if abrir {
                        widgets.menu_idioma.grab_focus();
                    }
                    glib::Propagation::Stop
                }))
                .build();
            controller.add_shortcut(atajo);
        }

        // Ctrl+Alt+L: la lista, y si no hay ninguna línea elegida, la primera. Una lista sin
        // fila elegida deja al lector sin nada que leer, que es justo lo que pasaba.
        {
            let ui = Rc::clone(&ui);
            let widgets = widgets.clone();
            let atajo = Shortcut::builder()
                .trigger(&KeyvalTrigger::new(
                    gdk::Key::l,
                    gdk::ModifierType::CONTROL_MASK | gdk::ModifierType::ALT_MASK,
                ))
                .action(&CallbackAction::new(move |_, _| {
                    let habia_que_elegir = {
                        let mut ui = ui.borrow_mut();
                        let ninguna = ui.document.selected().is_none();
                        if ninguna && !ui.document.captions().is_empty() {
                            ui.document.select(Some(0));
                            ui.texto_editado = false;
                            true
                        } else {
                            false
                        }
                    };
                    if habia_que_elegir {
                        // Se repinta para que la fila quede elegida en la lista y no solo en el
                        // modelo: si no, el foco entraría en una lista que no marca nada.
                        after_change(&ui, &widgets);
                    }
                    // El foco va a la **casilla** de la fila elegida, que es la que dice su
                    // nombre y su estado: en la lista a secas, el lector solo diría «lista».
                    let elegida = ui.borrow().document.selected().unwrap_or(0);
                    enfocar_casilla(&widgets.list, elegida);
                    glib::Propagation::Stop
                }))
                .build();
            controller.add_shortcut(atajo);
        }

        for (tecla, modificadores, destino) in destinos {
            let atajo = Shortcut::builder()
                .trigger(&KeyvalTrigger::new(tecla, modificadores))
                .action(&CallbackAction::new(move |_, _| {
                    destino.grab_focus();
                    // Se para aquí: un atajo atendido no sigue hacia el control, que si no
                    // haría además lo suyo con la misma tecla.
                    glib::Propagation::Stop
                }))
                .build();
            controller.add_shortcut(atajo);
        }
        window.add_controller(controller);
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
            let filter = { ui.borrow().document.text("dialog-filter-subtitles") };
            let extensiones = extensiones_de_subtitulos();
            let elegido = rfd::FileDialog::new()
                .add_filter(&filter, &extensiones)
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
        // La ventana se clona FUERA del cierre: dentro, un `.clone()` sobre una variable
        // capturada por `move` se lleva la original, y `build_ui` la sigue usando despues.
        widgets.export.clone().connect_clicked(move |_| {
            guardar_como(&ui, &widgets);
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
            {
                let mut ui = ui.borrow_mut();
                if !ui.document.set_text(&text) {
                    return;
                }
                // Se apunta que se editó algo. El anuncio **no** va aquí: hacerlo en cada
                // tecla haría que el lector repitiera la fila mientras se escribe. Va al
                // confirmar, y esta marca es lo que le dice que hay algo que contar.
                ui.texto_editado = true;
            }

            // Se cambia solo la etiqueta de esa fila, y no se reconstruye la lista:
            // reconstruirla dispararía el manejador de selección en cada tecla y el
            // lector anunciaría la fila una y otra vez mientras se escribe.
            // Las dos caras de la fila se rehacen: el rótulo visible porque el texto ha
            // cambiado, y el nombre accesible porque lleva la posición y el tiempo, que aquí
            // no cambian pero se componen en la misma cadena.
            let (fila, selected) = {
                let ui = ui.borrow();
                let selected = ui.document.selected();
                let fila = selected.and_then(|index| ui.document.rows().into_iter().nth(index));
                (fila, selected)
            };

            if let (Some(fila), Some(index)) = (fila, selected)
                && let Ok(index) = i32::try_from(index)
                && let Some(row) = widgets.list.row_at_index(index)
            {
                if let Some(label_widget) = row.child().and_downcast_ref::<Label>() {
                    label_widget.set_text(&fila.visible);
                }
                row.update_property(&[accessible::Property::Label(&fila.label)]);
            }
        });
    }

    // ── Confirmar la edición ────────────────────────────────────────────────
    //
    // La caja de texto ya escribe en el modelo mientras se teclea, así que aquí no se
    // guarda nada: lo que se hace al confirmar es **decirlo**, que es lo que no se puede
    // hacer en cada tecla sin volver loco a quien escucha.
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        widgets.line_text.clone().connect_activate(move |_| {
            confirmar_la_edicion(&ui, &widgets);
        });
    }
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        // GTK4 no da señal de pérdida de foco en un `Entry`: la da un controlador de foco,
        // que además se le puede poner sin envolverlo en nada.
        // El controlador se cuelga de una copia del campo, porque el cierre se queda con
        // `widgets` y después ya no se podría pedir.
        let campo = widgets.line_text.clone();
        let foco = EventControllerFocus::new();
        foco.connect_leave(move |_| {
            confirmar_la_edicion(&ui, &widgets);
        });
        campo.add_controller(foco);
    }

    // ── El menú de configuración ─────────────────────────────────────────────
    //
    // Con botones de verdad y no con un `GMenuModel`: los elementos de un menú de GTK se dibujan
    // con `GtkModelButton`, que no publica su etiqueta en AT-SPI, y el lector los leería como
    // «elemento de menú» sin nombre. Los botones sí dicen el suyo, que es lo que hace falta.
    montar_menu(&ui, &widgets, &window);

    {
        let ui_ajustes = Rc::clone(&ui);
        let widgets_ajustes = widgets.clone();
        widgets.menu_proveedores.clone().connect_clicked(move |_| {
            // Pide al servicio central que abra su ventana de configuración. Al abrirse bien no
            // se anuncia nada: la ventana es la respuesta. El anuncio es para lo que el usuario
            // NO puede ver, que es el fallo.
            if let Err(detalle) = ultra_ai_bus::servicio::abrir_ventana_de_ajustes() {
                ui_ajustes
                    .borrow_mut()
                    .document
                    .announce_failure("error-settings", &detalle);
            }
            widgets_ajustes.menu_panel.set_visible(false);
            announce(&ui_ajustes, &widgets_ajustes.status);
        });
    }

    // ── Transcribir ─────────────────────────────────────────────────────────
    //
    // El diálogo del idioma necesita la ventana como padre para ser modal de verdad, así
    // que la referencia se guarda **débil**: fuerte quedaría un ciclo (ventana → contenido →
    // botón → cierre → ventana) y no se liberaría nunca.
    {
        let ui = Rc::clone(&ui);
        let widgets = widgets.clone();
        let debil = window.downgrade();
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

            let Some(ventana) = debil.upgrade() else {
                return;
            };

            // Se pregunta el idioma **antes** de gastar nada: extraer y comprimir el
            // audio de un medio largo cuesta, y si el usuario cancela no hay por qué
            // haberlo hecho. La transcripción empieza al confirmar, no aquí.
            preguntar_idioma_del_audio(&ui, &widgets, &ventana, path);
        });
    }

    // ── Entrar en la lista cae en la fila elegida ───────────────────────────
    //
    // Al llegar a la lista desde abajo con `Mayús+Tab`, GTK enfoca su último hijo enfocable
    // —la última fila—, y la fila elegida puede ser otra. El atajo y el tabulador tienen que
    // dejar el foco donde está el trabajo, así que al entrar en la lista se corrige: el foco va
    // a la casilla de la fila elegida.
    {
        let ui = Rc::clone(&ui);
        // El cierre se lleva su propia copia de la lista: la de fuera sigue haciendo falta para
        // colgarle el controlador.
        let lista = widgets.list.clone();
        let controlador = EventControllerFocus::new();
        controlador.connect_enter(move |_| {
            let elegida = ui.borrow().document.selected();
            if let Some(elegida) = elegida {
                enfocar_casilla(&lista, elegida);
            }
        });
        widgets.list.add_controller(controlador);
    }

    // ── La selección visual de la lista ─────────────────────────────────────
    //
    // La fila elegida la marca la casilla de la fila, con su estado y su nombre accesible; el
    // resaltado de la lista es el de siempre y lo pone `set_rows` al repintar. Aquí no hay
    // manejador de selección: la elección la mandan las flechas, Espacio y el ratón sobre la
    // casilla, y todos pasan por el documento.
    //
    // Antes había uno, y además distinguía si la selección venía del ratón para llevar el foco al
    // texto. Ya no hace falta: con las flechas el foco lo mueve `mover` y con Espacio lo mueve
    // `activar`, los dos desde el documento y no desde lo que se haya pulsado.

    // Los atajos van en el contenedor de la lista, no en la ventana: así no actúan
    // mientras se escribe en la caja de texto, donde un espacio separa palabras.
    add_shortcuts(&ui, &widgets, scroller.upcast_ref());

    window.present();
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

/// Describe el fotograma que se esta viendo, por el mismo canal que la transcripcion.
///
/// Antes de llamar se pregunta si **hay** quien atienda la capacidad: si no, se anuncia «no hay
/// proveedor de vision configurado» y no se gasta una llamada que se sabe que va a fallar. Eso es
/// lo que se pidio: un aviso, no un fallo silencioso.
///
/// La extraccion y la descripcion van en un hilo aparte, con el mismo patron que la transcripcion:
/// las dos tardan, y hacerlas en el hilo de la interfaz dejaria la ventana parada.
fn describir_fotograma(ui: &Shared, widgets: &Widgets) {
    let (path, posicion) = {
        let estado = ui.borrow();
        match estado.playback.media.as_ref() {
            Some(media) => (media.path.clone(), estado.playback.position),
            None => {
                drop(estado);
                ui.borrow_mut().document.announce_urgent("error-no-media");
                announce(ui, &widgets.status);
                return;
            }
        }
    };

    // Si la capacidad no tiene a nadie que la atienda, se dice y no se intenta. La consulta es
    // informativa: si el servicio no esta o no contesta, se sigue y se intenta igual, porque
    // callar por no poder preguntar seria peor que probar.
    if ultra_ai_bus::inferencia::hay_vision("ultra-captions") == Some(false) {
        ui.borrow_mut().document.announce_urgent("frame-no-vision");
        announce(ui, &widgets.status);
        return;
    }

    // Se avisa de que se esta trabajando, y luego se hace: sin esto la ventana pareceria no
    // responder a la pulsacion.
    ui.borrow_mut()
        .document
        .announce_status("status-describing");
    announce(ui, &widgets.status);

    // El idioma se lee **aquí**, antes del hilo: dentro de la clausura el documento ya no
    // está, y lo que viaja es una cadena quieta. Es el de la interfaz, que es el que espera
    // quien lee la descripción.
    let idioma = ui.borrow().document.language().tag().to_string();

    let pendiente: Arc<Mutex<Option<Description>>> = Arc::new(Mutex::new(None));
    let caja = Arc::clone(&pendiente);
    std::thread::spawn(move || {
        let resultado = match ultra_media::extract_frame(&path, posicion) {
            Ok(bytes) => ultra_ai_bus::inferencia::describir(
                "ultra-captions",
                &bytes,
                &pregunta_de_descripcion(),
                Some(idioma.as_str()),
            ),
            Err(error) => Err(error.to_string()),
        };
        if let Ok(mut caja) = caja.lock() {
            *caja = Some(resultado);
        }
    });

    let ui_for_wait = Rc::clone(ui);
    let widgets_for_wait = widgets.clone();
    glib::timeout_add_local(TICK, move || {
        let resultado = match pendiente.lock() {
            Ok(mut caja) => caja.take(),
            Err(_) => None,
        };
        let Some(resultado) = resultado else {
            return glib::ControlFlow::Continue;
        };

        {
            let mut ui = ui_for_wait.borrow_mut();
            match resultado {
                Ok(descripcion) => {
                    ui.document
                        .announce_frame_description(posicion, &descripcion);
                }
                Err(detail) => {
                    ui.document
                        .announce_failure("status-transcription-failed", &detail);
                }
            }
        }
        after_change(&ui_for_wait, &widgets_for_wait);
        glib::ControlFlow::Break
    });
}

/// La pregunta que se le hace al modelo sobre el fotograma.
///
/// En ingles y no traducida: es una instruccion para un modelo, no un texto de la interfaz, y
/// traducirla haria que la misma imagen se describiera distinto en cada idioma sin motivo. Lo que
/// se traduce es lo que se **oye**, no lo que se pregunta.
fn pregunta_de_descripcion() -> String {
    concat!(
        "Describe what is happening in this video frame in one or two sentences, ",
        "focusing on what a subtitle editor would need to know to caption it."
    )
    .to_string()
}

/// Para la reproducción, si estaba andando.
///
/// Existe porque hay acciones que la paran sin alternarla: moverse de fotograma, por ejemplo,
/// pide mirar algo quieto. Alternar con `toggle_play` en ese caso la pondría en marcha si estaba
/// parada, que es lo contrario de lo que se pide.
fn detener_reproduccion(ui: &Shared) {
    let mut ui = ui.borrow_mut();
    if let Some(media) = &mut ui.playback.media
        && let Some(player) = &mut media.player
    {
        let _ = player.pause();
    }
    ui.playback.playing = false;
    ui.playback.ticker = None;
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

/// Pide dónde guardar y escribe, en el formato que diga el nombre elegido.
///
/// El formato **no se pregunta en la ventana**: el diálogo del sistema lleva un filtro por
/// formato en su propio desplegable de tipos —el de siempre, el que el lector ya sabe leer— y
/// devuelve la ruta con su extensión dentro. De ahí sale el formato, que es lo que la persona
/// eligió de verdad.
fn guardar_como(ui: &Shared, widgets: &Widgets) {
    let sugerido = format!("captions.{}", Formato::por_defecto().extension());
    let mut dialogo = rfd::FileDialog::new().set_file_name(&sugerido);
    for formato in Formato::TODOS {
        dialogo = dialogo.add_filter(formato.nombre(), &[formato.extension()]);
    }

    let Some(elegida) = dialogo.save_file() else {
        return;
    };
    // El formato sale de la extensión, y si el nombre no trae una se le pone la del formato por
    // defecto: `rfd` no la añade, y un fichero sin extensión no lo vuelve a abrir ni el diálogo.
    let (formato, path) = destino_de_exportacion(&elegida);

    let name = file_name(&path);
    let written = {
        let ui = ui.borrow();
        ui.document.export(&path, formato)
    };

    {
        let mut ui = ui.borrow_mut();
        match written {
            Ok(()) => {
                let count = ui.document.captions().len();
                ui.document.announce_export(count, &name, formato);
            }
            Err(error) => {
                let detail = error.to_string();
                ui.document.announce_failure("error-settings", &detail);
            }
        }
    }

    after_change(ui, widgets);
}

/// Mueve la posición un fotograma y enseña el nuevo.
///
/// El paso es el que el modelo tiene definido, y hacia atrás se satura en cero. Tras moverse se
/// **refresca la imagen**, que es lo que hace que el botón sirva para algo, y se anuncia el
/// fotograma con su número y su tiempo.
fn mover_fotograma(ui: &Shared, widgets: &Widgets, adelante: bool) {
    let nueva = {
        let mut ui = ui.borrow_mut();
        ui.playback.position = Document::paso_de_fotograma(ui.playback.position, adelante);
        ui.playback.position
    };

    // Con el vídeo andando, moverse de fotograma lo para: se pide para mirar algo, no para
    // seguir reproduciendo, y dejar el latido corriendo desharía el movimiento enseguida.
    if ui.borrow().playback.playing {
        detener_reproduccion(ui);
    }

    mostrar_fotograma(ui, widgets, nueva);
    after_change(ui, widgets);
}

/// Salta una fracción de la duración: 0,05 es un 5 %.
///
/// Es el eje que el deslizador no usa —las flechas laterales siguen siendo suyas, para el paso
/// fino—, y el mismo reparto que en la ventana de Windows: arriba y abajo para avanzar a
/// trozos, los lados para afinar.
///
/// Sin duración conocida no hay porcentaje que calcular, y el deslizador está insensible en ese
/// caso: se calla en vez de inventarse un salto.
fn saltar_porcentaje(ui: &Shared, widgets: &Widgets, fraccion: f64) {
    let objetivo = {
        let mut ui = ui.borrow_mut();
        let Some(duracion) = ui
            .playback
            .media
            .as_ref()
            .and_then(|media| media.source.info().duration)
        else {
            return;
        };
        let total = duracion.as_secs_f64();
        let destino = (ui.playback.position.as_secs_f64() + total * fraccion).clamp(0.0, total);
        let destino = Duration::from_secs_f64(destino);
        ui.playback.position = destino;
        // La lista se sincroniza igual que al arrastrar el deslizador: el fotograma al que se
        // salta tiene su línea, y el anuncio sale solo si de verdad cambió de una.
        ui.document.sincronizar_con(destino);
        let dicho = ui.document.fotograma_a_texto(destino);
        ui.document.announce_text(&dicho);
        destino
    };

    // Saltar para el vídeo, como moverse de fotograma: se pide un instante concreto.
    if ui.borrow().playback.playing {
        detener_reproduccion(ui);
    }

    mostrar_fotograma(ui, widgets, objetivo);
    after_change(ui, widgets);
}

/// Enseña el fotograma de una posición, o lo quita si el medio no tiene vídeo.
///
/// La extracción la hace FFmpeg en un hilo aparte: decodificar un fotograma tarda decenas de
/// milisegundos, y hacerlo en el hilo de la interfaz dejaría la ventana congelada en cada
/// pulsación de flecha.
fn mostrar_fotograma(ui: &Shared, widgets: &Widgets, posicion: Duration) {
    let Some(path) = ui.borrow().playback.media.as_ref().map(|m| m.path.clone()) else {
        widgets.frame.set_paintable(None::<&gdk::Texture>);
        return;
    };

    // El mismo patrón que la transcripción: el trabajo va en su hilo, el resultado se deja en
    // una caja compartida y un latido lo recoge ya en el hilo de la interfaz, que es el único
    // que puede tocar los controles. La caja es `Arc` porque cruza de un hilo a otro.
    let pendiente: Arc<Mutex<Option<Frame>>> = Arc::new(Mutex::new(None));
    let caja = Arc::clone(&pendiente);
    std::thread::spawn(move || {
        let resultado = ultra_media::extract_frame(&path, posicion);
        if let Ok(mut caja) = caja.lock() {
            *caja = Some(resultado);
        }
    });

    let frame = widgets.frame.clone();
    glib::timeout_add_local(Duration::from_millis(50), move || {
        let resultado = match pendiente.lock() {
            Ok(mut caja) => caja.take(),
            Err(_) => None,
        };
        let Some(resultado) = resultado else {
            return glib::ControlFlow::Continue;
        };

        match resultado {
            Ok(bytes) => match gdk::Texture::from_bytes(&glib::Bytes::from(&bytes)) {
                Ok(textura) => frame.set_paintable(Some(&textura)),
                Err(error) => eprintln!("no se pudo leer el fotograma: {error}"),
            },
            // Sin vídeo no hay nada que enseñar, y se quita la imagen: dejar la anterior sería
            // mentir sobre dónde está la posición.
            Err(_) => frame.set_paintable(None::<&gdk::Texture>),
        }
        glib::ControlFlow::Break
    });
}
/// Refresca todo lo que depende del estado y anuncia lo que toque.
fn after_change(ui: &Shared, widgets: &Widgets) {
    // Todo se lee en un préstamo que se cierra enseguida, y los controles se tocan
    // después: tocar un control puede disparar su manejador, y ese manejador vuelve
    // a pedir el estado.
    let (rows, selected, position, line_text, texts) = {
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
            ui.document.texts(),
        )
    };

    // Lo que cada fila puede hacer. Vive aquí y no dentro de `set_rows` para que esa función
    // siga sin tocar el documento.
    {
        let ui_cierre = Rc::clone(ui);
        let widgets_cierre = widgets.clone();
        let al_desplegar: Rc<dyn Fn(usize)> = Rc::new(move |indice: usize| {
            ui_cierre.borrow_mut().document.toggle_words(indice);
            after_change(&ui_cierre, &widgets_cierre);
        });

        // Elegir la fila **y** llevar el foco al campo de texto: es lo que hacen Espacio y
        // Enter sobre una casilla, y es lo que se quiere hacer justo después.
        let ui_activar = Rc::clone(ui);
        let widgets_activar = widgets.clone();
        let activar: Rc<dyn Fn(usize)> = Rc::new(move |indice: usize| {
            // Si esa fila ya es la elegida, no hay nada que cambiar: se sale sin repintar.
            //
            // No es una optimización: al repintar se pone el estado de la casilla, eso dispara
            // su señal, la señal vuelve a llamar aquí y se queda en un ir y venir sin fin. La
            // condición lo corta en el único sitio donde puede cortarse.
            if ui_activar.borrow().document.selected() != Some(indice) {
                {
                    let mut ui = ui_activar.borrow_mut();
                    ui.document.select(Some(indice));
                    ui.texto_editado = false;
                }
                after_change(&ui_activar, &widgets_activar);
            }
            // El foco va siempre, también cuando la fila ya era la elegida: pulsar Espacio sobre
            // ella es pedir el texto, y no hacer nada sería no responder.
            widgets_activar.line_text.grab_focus();
        });

        // Y salir de la lista con `Tab`: cada casilla es una parada, así que sin esto se
        // recorrerían las filas una por una en vez de moverse por la ventana.
        let widgets_salir = widgets.clone();
        let salir: Rc<dyn Fn(bool)> = Rc::new(move |adelante: bool| {
            if adelante {
                // La primera parada de la sección de traducción, que es el idioma de destino.
                widgets_salir.selector_idioma.grab_focus();
            } else {
                widgets_salir.export.grab_focus();
            }
        });

        // Las flechas recorren las filas. Se atienden aquí y no se dejan a la lista: con el foco
        // en una casilla, la navegación de `ListBox` cambia la fila elegida pero **no mueve el
        // foco**, así que se quedaría en la casilla anterior.
        let ui_mover = Rc::clone(ui);
        let widgets_mover = widgets.clone();
        let mover: Rc<dyn Fn(i32)> = Rc::new(move |paso: i32| {
            let destino = {
                let ui = ui_mover.borrow();
                let total = ui.document.captions().len();
                if total == 0 {
                    return;
                }
                let actual = i64::try_from(ui.document.selected().unwrap_or(0)).unwrap_or(0);
                let ultimo = i64::try_from(total).unwrap_or(1) - 1;
                usize::try_from((actual + i64::from(paso)).clamp(0, ultimo)).unwrap_or(0)
            };
            {
                let mut ui = ui_mover.borrow_mut();
                ui.document.select(Some(destino));
                ui.texto_editado = false;
            }
            after_change(&ui_mover, &widgets_mover);
            enfocar_casilla(&widgets_mover.list, destino);
        });

        let acciones = Acciones {
            desplegar: al_desplegar,
            activar,
            salir,
            mover,
        };
        set_rows(&rows, selected, &texts, &acciones, &widgets.list);
    }
    // El nombre accesible del fotograma dice dónde está y si corre. Se recompone en cada
    // refresco porque las dos cosas cambian: la posición con las flechas y con el latido, y el
    // estado al reproducir y al parar.
    {
        let etiqueta = {
            let ui = ui.borrow();
            ui.document
                .frame_control_label(ui.playback.playing, ui.playback.position)
        };
        widgets
            .frame
            .update_property(&[accessible::Property::Label(&etiqueta)]);
    }

    // El timeline sigue a la posición, y su valor accesible dice dónde está y cuánto dura. Se
    // escribe solo si cambia: poner el mismo valor dispararía el manejador de cambio y volvería
    // a mover la posición que se acaba de leer.
    {
        let (duracion, posicion_actual, valor_acc) = {
            let ui = ui.borrow();
            let duracion = ui
                .playback
                .media
                .as_ref()
                .and_then(|media| media.source.info().duration);
            let actual = ui.playback.position;
            let valor = duracion.map(|d| {
                if d.is_zero() {
                    0.0
                } else {
                    actual.as_secs_f64() * 1000.0 / d.as_secs_f64()
                }
            });
            let acc = ui.document.timeline_text(actual, duracion);
            (duracion, valor, acc)
        };

        widgets.timeline.set_sensitive(duracion.is_some());
        if let Some(valor) = posicion_actual
            && (widgets.timeline.value() - valor).abs() > 0.5
        {
            widgets.timeline.set_value(valor);
        }
        widgets.timeline.update_property(&[
            accessible::Property::Label(&texts.timeline_label),
            // `ValueText` y no `ValueNow`: lo que se anuncia tiene que ser «00:00:05 de
            // 00:03:20» y no «5 de 200», que no dice nada sin saber la unidad.
            accessible::Property::ValueText(&valor_acc),
            accessible::Property::ValueMin(0.0),
            accessible::Property::ValueMax(1000.0),
            accessible::Property::ValueNow(widgets.timeline.value()),
        ]);
    }

    widgets.position.set_text(&position);

    // Solo se escribe si cambia: poner el mismo texto dispararía el manejador de
    // escritura sin que nadie haya escrito nada.
    if widgets.line_text.text() != line_text.as_str() {
        widgets.line_text.set_text(&line_text);
    }

    // El botón de traducir solo se puede pulsar si hay líneas. El aviso de que no hay nada que
    // traducir lo da el modelo si alguien llega igualmente.
    widgets.traducir.set_sensitive(!rows.is_empty());

    announce(ui, &widgets.status);
}

/// Anuncia la línea editada, y solo si se editó algo desde la última vez.
///
/// El modelo se actualiza al escribir —así nada se pierde si la ventana se cierra a media
/// edición—, pero el anuncio no puede ir en cada tecla: el lector repetiría la fila mientras
/// se escribe y no se podría trabajar. Esto es lo que se dice al confirmar: Enter o salir
/// del campo.
fn confirmar_la_edicion(ui: &Shared, widgets: &Widgets) {
    let editado = {
        let mut ui = ui.borrow_mut();
        let editado = ui.texto_editado;
        ui.texto_editado = false;
        if editado {
            ui.document.announce_selected_row();
        }
        editado
    };

    // Sin edición no hay nada que decir: la línea ya se anunció al elegirla.
    if editado {
        announce(ui, &widgets.status);
    }
}

/// Lanza la traducción de todo el documento y deja su latido armado.
///
/// Traduce en un hilo aparte: son tantas peticiones como lotes, y en el de la interfaz la
/// ventana se quedaría congelada hasta la última. El hilo **no toca ni un control**: deja lo que
/// salió en la caja compartida y el latido lo aplica ya en el hilo de la interfaz.
fn lanzar_traduccion(ui: &Shared, widgets: &Widgets) {
    if ui.borrow().traduciendo.is_some() {
        // Dos a la vez escribirían el mismo documento con dos respuestas distintas: la segunda
        // en llegar ganaría, sin que nadie sepa por qué.
        return;
    }
    if ui.borrow().document.captions().is_empty() {
        ui.borrow_mut()
            .document
            .announce_status("translation-empty");
        after_change(ui, widgets);
        return;
    }

    // Antes de gastar nada: si no hay cadena de traducción, se dice y no se intenta. Es el
    // mismo criterio que la visión y la transcripción, y evita doce peticiones que van a
    // contestar lo mismo.
    if ultra_ai_bus::inferencia::hay_traduccion("ultra-captions") == Some(false) {
        ui.borrow_mut()
            .document
            .announce_urgent("status-no-translation-route");
        after_change(ui, widgets);
        return;
    }

    let (encargo, mut lineas, total) = {
        let ui = ui.borrow();
        let estado = ui.document.traduccion().clone();
        let encargo = ultra_core::EncargoDeTraduccion {
            idioma_destino: ui.document.idioma_destino(),
            tono: estado.tono,
            glosario: ultra_core::Glosario::parsear(&estado.glosario),
            requisitos: estado.requisitos.clone(),
            ..ultra_core::EncargoDeTraduccion::default()
        };
        let total =
            ultra_core::agrupar_lotes(ui.document.captions(), ultra_core::LOTE_POR_DEFECTO).len();
        (encargo, ui.document.captions().to_vec(), total)
    };

    {
        let mut ui = ui.borrow_mut();
        ui.document.empezar_traduccion(total);
        ui.document.announce_status("status-translating");
        ui.traduciendo = Some(Arc::new(Mutex::new(AvanceDeTraduccion::default())));
    }
    after_change(ui, widgets);
    mostrar_progreso(ui, widgets);

    let Some(caja) = ui.borrow().traduciendo.clone() else {
        return;
    };
    let compartida = Arc::clone(&caja);
    std::thread::spawn(move || {
        let resultado = ultra_ai_bus::inferencia::traducir_documento_a_cambios(
            "ultra-captions",
            &mut lineas,
            &encargo,
            |numero, _| {
                if let Ok(mut avance) = compartida.lock() {
                    avance.hechos = numero;
                }
            },
        );
        if let Ok(mut avance) = compartida.lock() {
            avance.resultado = Some(resultado);
        }
    });

    let ui_latido = Rc::clone(ui);
    let widgets_latido = widgets.clone();
    glib::timeout_add_local(TICK, move || {
        let Some(caja) = ui_latido.borrow().traduciendo.clone() else {
            return glib::ControlFlow::Break;
        };
        let (hechos, resultado) = {
            let Ok(mut avance) = caja.lock() else {
                return glib::ControlFlow::Break;
            };
            (avance.hechos, avance.resultado.take())
        };

        // El contador puede haberse saltado varios lotes entre dos latidos: se avanza hasta
        // donde diga, y no un paso por latido.
        {
            let mut ui = ui_latido.borrow_mut();
            while ui.document.traduccion().progreso.0 < hechos {
                ui.document.avanzar_traduccion();
            }
        }

        let Some(resultado) = resultado else {
            mostrar_progreso(&ui_latido, &widgets_latido);
            return glib::ControlFlow::Continue;
        };

        // Lo que el hilo tradujo se escribe aquí, en el hilo de la interfaz, y solo en las
        // líneas que de verdad cambiaron: una línea borrada mientras tanto se descarta sola.
        {
            let mut ui = ui_latido.borrow_mut();
            for (indice, texto) in &resultado.cambios {
                ui.document.escribir_texto(*indice, texto);
            }
            match &resultado.motivo {
                Some(motivo) => ui.document.fallar_traduccion(&resultado.resumen, motivo),
                None => ui.document.terminar_traduccion(&resultado.resumen),
            }
            ui.traduciendo = None;
        }
        after_change(&ui_latido, &widgets_latido);
        mostrar_progreso(&ui_latido, &widgets_latido);
        glib::ControlFlow::Break
    });
}

/// Pone la barra y su texto, que es lo que ve quien no puede escuchar el anuncio.
///
/// El progreso no se anuncia en cada lote: un lector que dijera «lote 3 de 12» doce veces
/// mientras traduce es peor que no decir nada. Se anuncia al empezar y al terminar, y este
/// texto se lee al llegar a él.
fn mostrar_progreso(ui: &Shared, widgets: &Widgets) {
    let (hechos, total, texto) = {
        let ui = ui.borrow();
        let progreso = ui.document.traduccion().progreso;
        let texto = if ui.document.traduccion().traduciendo {
            ui.document.texts().translation_progress_text
        } else {
            String::new()
        };
        (progreso.0, progreso.1, texto)
    };

    let total = total.max(1);
    let hechos = hechos.min(total);
    let fraccion = f64::from(u32::try_from(hechos).unwrap_or(0))
        / f64::from(u32::try_from(total).unwrap_or(1));
    widgets.progreso.set_fraction(fraccion);
    widgets.texto_progreso.set_text(&texto);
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

    widgets.heading_media.set_text(&texts.section_media);
    widgets.heading_frame.set_text(&texts.section_frame);
    widgets.heading_edit.set_text(&texts.section_edit);
    widgets
        .heading_translation
        .set_text(&texts.section_translation);

    // La sección de traducción: el rótulo visible y el nombre accesible llevan la **misma**
    // cadena, igual que los botones y el campo de la línea. Los dos que llevan su valor dentro
    // —idioma y tono— se rehacen solos al cambiarlos, para no refrescar la ventana entera desde
    // su propia señal.
    widgets.label_idioma.set_text(&texts.translation_language);
    widgets
        .selector_idioma
        .update_property(&[accessible::Property::Label(&texts.translation_language)]);
    widgets.label_tono.set_text(&texts.translation_tone);
    widgets
        .selector_tono
        .update_property(&[accessible::Property::Label(&texts.translation_tone)]);
    widgets.label_glosario.set_text(&texts.translation_glossary);
    widgets
        .glosario
        .update_property(&[accessible::Property::Label(&texts.translation_glossary)]);
    widgets
        .label_requisitos
        .set_text(&texts.translation_requirements);
    widgets
        .requisitos
        .update_property(&[accessible::Property::Label(&texts.translation_requirements)]);
    widgets.traducir.set_label(&texts.translation_button);
    widgets
        .traducir
        .update_property(&[accessible::Property::Label(&texts.translation_button)]);
    widgets
        .progreso
        .update_property(&[accessible::Property::Label(&texts.translation_progress)]);
    widgets
        .texto_progreso
        .update_property(&[accessible::Property::Label(&texts.translation_progress)]);

    // Los nombres de los tonos dependen del idioma de la interfaz, así que el desplegable se
    // vuelve a llenar; se conserva el índice elegido para que cambiar de idioma no cambie el
    // tono sin que nadie lo haya tocado. La señal lo repone si el índice quedara fuera.
    let elegido = widgets.selector_tono.selected();
    let tonos: Vec<&str> = texts.translation_tones.iter().map(String::as_str).collect();
    widgets
        .selector_tono
        .set_model(Some(&gtk::StringList::new(&tonos)));
    widgets.selector_tono.set_selected(elegido);

    // Y el destino sigue al de la interfaz mientras nadie haya elegido otro: si el idioma de la
    // interfaz cambia, el desplegable no puede quedarse enseñando el viejo.
    let destino = ui.borrow().document.idioma_destino();
    if let Some(indice) = Document::languages()
        .iter()
        .position(|idioma| idioma.tag() == destino)
        && let Ok(indice) = u32::try_from(indice)
        && widgets.selector_idioma.selected() != indice
    {
        widgets.selector_idioma.set_selected(indice);
    }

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
        (
            &widgets.import,
            &texts.import_subtitles,
            &texts.import_subtitles_help,
        ),
        (
            &widgets.export,
            &texts.export_subtitles,
            &texts.export_subtitles_help,
        ),
    ];

    for (button, label, help) in pairs {
        button.set_label(label);
        button.update_property(&[accessible::Property::Label(help)]);
    }

    // El control del fotograma y el timeline: nombre accesible y valor. El del fotograma lo
    // recompone `after_change` con su estado dentro —«pausado, en 00:00:05»—, que es lo único
    // que dice si el vídeo corre a quien no ve la imagen.
    widgets
        .frame
        .update_property(&[accessible::Property::Label(&texts.frame_label)]);
    widgets
        .timeline
        .update_property(&[accessible::Property::Label(&texts.timeline_label)]);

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
    let nombre_del_campo = { ui.borrow().document.detail_field_label() };
    widgets
        .line_text
        .update_property(&[accessible::Property::Label(&nombre_del_campo)]);

    // El nombre del fotograma lo recompone «after_change» con el número, el tiempo y su
    // estado, que es lo único que dice dónde está y si el vídeo corre a quien no ve la imagen.

    // El menú: el rótulo del idioma lleva dentro el que está puesto, y los demás rótulos son de
    // este idioma. No se vuelve a montar la lista de idiomas —cambiar el idioma desde el propio
    // menú volvería a entrar aquí—: sus casillas se marcan solas al elegirlas.
    widgets.menu_button.set_label(&texts.menu_settings);
    widgets
        .menu_button
        .update_property(&[accessible::Property::Label(&texts.menu_settings)]);
    widgets
        .menu_idioma
        .set_label(&texts.menu_interface_language);
    widgets.menu_proveedores.set_label(&texts.settings_title);
    widgets
        .menu_proveedores
        .update_property(&[accessible::Property::Label(&texts.settings_title)]);
}

/// Vuelve a llenar la lista con las filas indicadas.
///
/// La selección se aplica con el préstamo del estado ya cerrado: seleccionar una
/// fila dispara el manejador de selección, que vuelve a pedir el estado, y tenerlo
/// prestado en ese momento sería un bloqueo en tiempo de ejecución.
/// Lo que una fila de la lista puede hacer, en las tres direcciones que importan.
///
/// Se pasan juntas para que `set_rows` siga sin tocar el documento ni el resto de la ventana:
/// construye controles y les cuelga estas llamadas.
struct Acciones {
    /// Desplegar o plegar las palabras de la línea.
    desplegar: Rc<dyn Fn(usize)>,
    /// Elegir la línea y llevar el foco al campo de texto.
    activar: Rc<dyn Fn(usize)>,
    /// Salir de la lista: `true` hacia delante, `false` hacia atrás.
    salir: Rc<dyn Fn(bool)>,
    /// Mover la línea elegida con las flechas: `-1` arriba, `1` abajo.
    mover: Rc<dyn Fn(i32)>,
}

/// Lleva el foco a la casilla de una fila.
///
/// El foco no se le puede pedir a la fila: es un `ListBoxRow` sin foco propio, y la casilla de
/// dentro es la que lleva el estado que el lector anuncia. Se busca su posición por la estructura
/// que arma `set_rows` —casilla primero, texto después—.
fn enfocar_casilla(list: &ListBox, indice: usize) {
    let Ok(indice) = i32::try_from(indice) else {
        return;
    };
    let Some(fila) = list.row_at_index(indice) else {
        return;
    };
    let Some(contenido) = fila.child() else {
        return;
    };
    let Some(primero) = contenido.first_child() else {
        return;
    };
    if let Some(casilla) = primero.downcast_ref::<gtk::CheckButton>() {
        casilla.grab_focus();
    }
}

fn set_rows(
    rows: &[Row],
    selected: Option<usize>,
    texts: &Texts,
    acciones: &Acciones,
    list: &ListBox,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    for (indice, row) in rows.iter().enumerate() {
        let etiqueta = Label::new(Some(&row.visible));
        etiqueta.set_halign(gtk::Align::Start);
        etiqueta.set_xalign(0.0);

        // La casilla es **el control de la fila**: dice si es la que se está editando, y el
        // lector lo anuncia como «casilla de verificación marcada». El estado `SELECTED` de un
        // `ListBoxRow` no se anuncia de forma fiable —el usuario comprobó que solo oye el texto—,
        // y un carácter delante del texto no lo lee ningún lector como «seleccionada».
        //
        // Su nombre accesible es el nombre completo de la fila —posición, tiempos y texto entero—,
        // compuesto en el modelo: el de al lado, el que se ve, va recortado.
        let marca = gtk::CheckButton::new();
        marca.set_active(selected == Some(indice));
        marca.update_property(&[accessible::Property::Label(&row.label)]);
        {
            let al_activar = Rc::clone(&acciones.activar);
            // `toggled` es lo único que hay: en GTK 4.22 un `CheckButton` ya no es un `Button` y
            // no tiene `clicked`. Con el teclado no llega a dispararse —Espacio se atiende más
            // abajo y se para—, así que esto es para el ratón.
            //
            // Desmarcar la fila elegida no la deselecciona: se vuelve a marcar. El estado lo manda
            // el modelo, y una casilla desmarcada en la fila activa diría lo contrario que el
            // campo de texto, que sigue editando esa línea.
            let ya_era = selected == Some(indice);
            marca.connect_toggled(move |marca| {
                if marca.is_active() {
                    if !ya_era {
                        al_activar(indice);
                    }
                } else if ya_era {
                    marca.set_active(true);
                }
            });
        }
        {
            // Enter elige la fila y se lleva el foco al texto; `Tab` y `Mayús+Tab` salen de la
            // lista en vez de saltar de casilla en casilla.
            let al_activar = Rc::clone(&acciones.activar);
            let al_salir = Rc::clone(&acciones.salir);
            let al_mover = Rc::clone(&acciones.mover);
            let controlador = EventControllerKey::new();
            controlador.connect_key_pressed(move |_, tecla, _, estado| match tecla {
                // Espacio y Enter eligen la fila y llevan al texto. Espacio se **para** aquí
                // para que la casilla no se marque por su cuenta: el estado lo manda el modelo,
                // y así pulsar Espacio sobre la fila ya elegida también lleva al texto en vez de
                // limitarse a desmarcarla.
                gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space => {
                    al_activar(indice);
                    glib::Propagation::Stop
                }
                gdk::Key::Tab => {
                    al_salir(!estado.contains(gdk::ModifierType::SHIFT_MASK));
                    glib::Propagation::Stop
                }
                gdk::Key::Down | gdk::Key::Right => {
                    al_mover(1);
                    glib::Propagation::Stop
                }
                gdk::Key::Up | gdk::Key::Left => {
                    al_mover(-1);
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            });
            marca.add_controller(controlador);
        }

        let contenido = gtk::Box::new(Orientation::Horizontal, 8);
        contenido.append(&marca);

        let textos_de_la_fila = gtk::Box::new(Orientation::Vertical, 2);
        textos_de_la_fila.append(&etiqueta);

        // El botón de desplegar solo existe si la línea **tiene** palabras: un botón que no
        // hace nada es peor que uno que no está, y el motor local no las da nunca.
        if row.words > 0 {
            let alternar = Button::with_label(if row.expanded {
                &texts.hide_words
            } else {
                &texts.show_words
            });
            alternar.set_halign(gtk::Align::Start);
            alternar.add_css_class("flat");
            // El nombre accesible lleva cuántas palabras, que es lo único que dice, antes de
            // pulsarlo, que esa línea **tiene** palabras. Lo trae la fila ya compuesto: el
            // recuento lo sustituye el traductor, que es el único que sabe hacerlo.
            alternar.update_property(&[accessible::Property::Label(&row.words_button)]);
            {
                let al_desplegar = Rc::clone(&acciones.desplegar);
                alternar.connect_clicked(move |_| al_desplegar(indice));
            }
            textos_de_la_fila.append(&alternar);
        }

        // Y las palabras, si está desplegada. Van dentro de la misma fila y no en una lista
        // aparte: así el lector las lee como parte de la línea que se abrió.
        if row.expanded {
            for palabra in &row.word_lines {
                let detalle = Label::new(Some(palabra));
                detalle.set_xalign(0.0);
                detalle.set_margin_start(24);
                detalle.add_css_class("dim-label");
                textos_de_la_fila.append(&detalle);
            }
        }

        contenido.append(&textos_de_la_fila);

        let fila = ListBoxRow::new();
        fila.set_child(Some(&contenido));
        // La fila no es una parada de tabulación: la casilla de dentro sí, y dos paradas por
        // línea solo sirven para recorrer la lista dos veces.
        fila.set_focusable(false);
        // Y lleva el mismo nombre que su casilla, aunque no se enfoque: la lista anuncia la fila
        // que cambia de selección, y una fila sin nombre se oye como «elemento de lista» y nada
        // más. Con él, las dos caras de la fila dicen lo mismo.
        fila.update_property(&[accessible::Property::Label(&row.label)]);
        list.append(&fila);
    }

    if let Some(index) = selected
        && let Ok(index) = i32::try_from(index)
        && let Some(row) = list.row_at_index(index)
    {
        list.select_row(Some(&row));
    }
}

/// Avisa, si procede, de que las marcas por palabra no tienen respaldo.
///
/// Si el servicio no está o no contesta, se calla: un aviso que aparece cuando no se puede
/// saber nada sería peor que no darlo.
fn avisar_si_no_hay_respaldo(ui: &Rc<RefCell<Ui>>) {
    let Ok(pasos) = ultra_ai_bus::inferencia::pasos_de(
        "ultra-captions",
        &ultra_ai_bus::inferencia::capacidad(true),
    ) else {
        return;
    };
    if !pasos.is_empty() && !ultra_ai_bus::inferencia::hay_respaldo(&pasos) {
        ui.borrow_mut()
            .document
            .announce_status("status-word-no-fallback");
    }
}

/// La fecha hasta la que se sigue usando el camino antiguo.
///
/// Un modo de compatibilidad sin caducidad es un segundo camino que nadie retira.
const COMPATIBILIDAD_HASTA: (i32, u32, u32) = (2027, 3, 31);

/// Si el camino antiguo sigue vigente hoy.
fn compatibilidad_vigente() -> bool {
    let Ok(ahora) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return false;
    };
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

/// Pregunta en qué idioma está el audio y, al confirmar, transcribe.
///
/// Es una ventana **modal** y no un `gtk::Dialog`, que está desaconsejado desde GTK 4.10 y
/// aquí los avisos son errores: se ata a la ventana principal con `transient_for` y se marca
/// como modal, que es lo que atrapa el foco dentro y lo que hace que el lector anuncie el
/// título al aparecer. El rol accesible se refuerza con una descripción, porque una ventana
/// no se anuncia como diálogo por sí sola.
///
/// No se usa `run()`: bloquea el bucle principal y dejaría la ventana sin hablar. Se usa
/// `connect_clicked` y `present()`, como el resto del proyecto.
fn preguntar_idioma_del_audio(
    ui: &Shared,
    widgets: &Widgets,
    ventana: &gtk::ApplicationWindow,
    path: std::path::PathBuf,
) {
    let e = { ui.borrow().document.texts() };

    let dialogo = gtk::Window::builder()
        .title(e.transcribe_dialog_title.clone())
        .modal(true)
        .resizable(false)
        .build();
    dialogo.set_transient_for(Some(ventana));
    dialogo.set_hide_on_close(true);
    // El nombre accesible del diálogo es su título, y se marca como modal para que el
    // lector lo diga. El **rol** que anuncia AT-SPI será el de una ventana y no el de un
    // diálogo, y es a sabiendas: el rol de diálogo solo lo da `gtk::Dialog`, que está
    // desaconsejado desde GTK 4.10 y aquí los avisos son errores. Lo que importa para quien
    // lo usa —que el foco no se escape y que se anuncie el título— lo da la modalidad; lo
    // de cerrar con Escape **no**, y se pone a mano más abajo.
    dialogo.update_property(&[
        accessible::Property::Label(&e.transcribe_dialog_title),
        accessible::Property::Modal(true),
    ]);

    let caja = gtk::Box::new(Orientation::Vertical, 8);
    caja.set_margin_top(16);
    caja.set_margin_bottom(16);
    caja.set_margin_start(16);
    caja.set_margin_end(16);

    let rotulo = gtk::Label::new(Some(&e.transcribe_dialog_language));
    rotulo.set_xalign(0.0);

    let idiomas = Document::languages();
    let nombres: Vec<&str> = idiomas.iter().map(|idioma| idioma.native_name()).collect();
    let desplegable = gtk::DropDown::from_strings(&nombres);
    desplegable.update_property(&[accessible::Property::Label(&e.transcribe_dialog_language)]);
    // Preseleccionado el idioma de la interfaz: es la mejor suposición y la que menos
    // veces hay que cambiar.
    let actual = ui.borrow().document.language();
    if let Some(posicion) = idiomas.iter().position(|idioma| *idioma == actual) {
        desplegable.set_selected(posicion as u32);
    }
    rotulo.set_mnemonic_widget(Some(&desplegable));

    let botones = gtk::Box::new(Orientation::Horizontal, 8);
    botones.set_halign(gtk::Align::End);
    let cancelar = gtk::Button::with_label(&e.cancel);
    let transcribir = gtk::Button::with_label(&e.transcribe_action);
    transcribir.add_css_class("suggested-action");
    botones.append(&cancelar);
    botones.append(&transcribir);

    caja.append(&rotulo);
    caja.append(&desplegable);
    caja.append(&botones);
    dialogo.set_child(Some(&caja));

    // El foco, en el desplegable: es lo que se viene a contestar.
    let enfoque = desplegable.clone();
    dialogo.connect_map(move |_| {
        enfoque.grab_focus();
    });

    // Escape cierra, como en cualquier diálogo. Una `gtk::Window` no trae el atajo: cerrar con
    // Escape lo hace `gtk::Dialog`, que está desaconsejado desde GTK 4.10 y aquí los avisos son
    // errores. Medido en la VM el 12 de diciembre de 2026: sin esto, con el diálogo abierto y el
    // foco dentro, Escape no hacía nada.
    let atajos = ShortcutController::new();
    atajos.add_shortcut(shortcut(gdk::Key::Escape, gdk::ModifierType::empty(), {
        let dialogo = dialogo.clone();
        move || dialogo.close()
    }));
    dialogo.add_controller(atajos);

    {
        let dialogo = dialogo.clone();
        cancelar.connect_clicked(move |_| {
            dialogo.close();
        });
    }

    {
        let ui = Rc::clone(ui);
        let widgets = widgets.clone();
        let dialogo = dialogo.clone();
        let idiomas = idiomas.clone();
        transcribir.connect_clicked(move |_| {
            // El índice es el de la lista de idiomas; lo que viaja al servicio es el código
            // de dos letras. La conversión es la misma que usa el camino de la
            // transcripción, no una copia.
            let idioma = idiomas
                .get(desplegable.selected() as usize)
                .map(|idioma| idioma.tag().to_string())
                .and_then(|etiqueta| {
                    ultra_ai_bus::inferencia::idioma_de_la_etiqueta(&etiqueta)
                        .ok()
                        .flatten()
                });
            dialogo.close();
            lanzar_transcripcion(&ui, &widgets, path.clone(), idioma);
        });
    }

    dialogo.present();
}

/// Hace la transcripción: avisa, la lanza en su hilo y recoge el resultado.
///
/// Va en su propio hilo porque transcribir bloquea —Whisper local puede estar minutos con un
/// fichero largo, y un servicio remoto depende de la red—: en el de la interfaz la ventana se
/// quedaría congelada y el lector sin poder decir nada. El resultado se deja en una caja
/// compartida y un latido lo recoge ya en el hilo de la interfaz, que es el único que puede
/// tocar los controles. La caja es `Arc` y no `Rc` porque cruza de un hilo a otro.
fn lanzar_transcripcion(
    ui: &Shared,
    widgets: &Widgets,
    path: std::path::PathBuf,
    idioma: Option<String>,
) {
    // El aviso va antes de empezar y no después de hacer esperar: si la capacidad de
    // marcas por palabra tiene un solo proveedor, quien espera tiene que saberlo.
    avisar_si_no_hay_respaldo(ui);
    ui.borrow_mut()
        .document
        .announce_status("status-transcribing");
    announce(ui, &widgets.status);

    let pending: Arc<Mutex<Option<Transcription>>> = Arc::new(Mutex::new(None));
    let slot = Arc::clone(&pending);
    std::thread::spawn(move || {
        let outcome = transcribe(&path, idioma);
        if let Ok(mut slot) = slot.lock() {
            *slot = Some(outcome);
        }
    });

    let ui_for_wait = Rc::clone(ui);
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
}

/// Transcribe un medio por el servicio central, que es el camino nuevo.
///
/// El medio **no se manda tal cual**: se extrae su audio, comprimido y a 16 kHz mono. Mandar el
/// fichero entero no funcionaba nunca, y por los dos motivos a la vez: los servicios de
/// transcripción no aceptan más de 25 MB, y el sobre del transporte multiplicaba cada byte por 45
/// hasta reventar el límite de 64 MiB. Ver `ultra_media::audio_para_transcribir`.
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

/// Transcribe un medio: primero el servicio, y mientras dure, el camino antiguo.
///
/// El mensaje dice por dónde fue cuando falla, porque no es lo mismo no tener servicio que
/// tener el camino antiguo retirado.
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
            let config = ultra_ai::load().map_err(|error| {
                format!("{motivo_servicio}. Y el camino antiguo tampoco: {error}")
            })?;
            let provider = build(config, Arc::new(ultra_ai::SystemStore))
                .map_err(|error| format!("{motivo_servicio}. Y el camino antiguo: {error}"))?;
            // El camino antiguo también sabe de idiomas: se le pasa el mismo, para que caer
            // en él no cambie en qué idioma se transcribe.
            provider
                .transcribe(path, idioma.as_deref())
                .map_err(|error| format!("{motivo_servicio}. Y el camino antiguo: {error}"))
        }
    }
}
