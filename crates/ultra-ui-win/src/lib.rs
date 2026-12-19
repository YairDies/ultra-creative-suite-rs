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
use ultra_a11y::Priority;
use ultra_ai::build;

use ultra_core::{CaptionEntry, Formato};
use ultra_i18n::resolve_language;
use ultra_media::{Ffmpeg, MediaSource, Player};
use ultra_ui_model::{Document, Edge, destino_de_exportacion};
use windows_reactor::*;

/// Cada cuánto se refresca la posición mientras suena.
///
/// Es el mismo ritmo que usa la aplicación original, y está elegido para que la
/// línea de tiempo parezca continua sin que el refresco se note en el consumo.
const TICK: Duration = Duration::from_millis(200);

/// Cuánto se espera tras pulsar `Alt` a que llegue una tecla de acceso.
///
/// Si no llega ninguna, el `Alt` iba solo y el foco va al menú. Es corto a propósito: una
/// persona tarda bastante más en soltar `Alt` y pulsar una letra, y lo que se quiere es que el
/// menú responda a la primera pulsación.
const ALT_A_SOLAS: Duration = Duration::from_millis(50);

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
    /// Llevar el foco a un control concreto, por su zona.
    ///
    /// Es lo que usa la vuelta del tabulador cuando «Traducir» no está disponible: entonces el
    /// último control es «Requisitos» y no hay una referencia aparte para él en el atajo.
    FocusZona(Zona),
    /// Llevar el foco a la barra de menús (`Alt` a solas o `F10`).
    ///
    /// El `MenuBar` de WinUI no se queda el `Alt` a solas (el mismo fallo del Bloc de notas): sin
    /// esto, `Alt` no lleva a ninguna parte y la barra solo se abre con `Alt+letra`. Si el foco
    /// ya está en la barra, devuelve el foco al control que lo tenía.
    FocusMenu,
    /// Se ha pulsado `Alt`: arranca el temporizador del `Alt` a solas.
    AltPulsado,
    /// Venció el temporizador del `Alt` a solas sin que llegara otra tecla.
    AltSuelto,
    /// Un elemento del menú de configuración, por su clave.
    ///
    /// La clave viaja como `String` y no como la del reactor: la del reactor lleva `Rc` dentro y
    /// este mensaje tiene que poder cruzar entre hilos, porque cualquier mensaje puede acabar
    /// enviado desde un temporizador.
    Menu(String),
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
    /// Llevar el foco al primer control de una sección.
    ///
    /// Lleva el número de sección y no la referencia porque los mensajes viajan entre hilos y
    /// una referencia de elemento no lo hace: el número es un dato y la referencia vive en la
    /// ventana.
    FocusSection(u8),
    /// Llevar el foco a la lista de líneas.
    FocusList,
    /// El foco al que se pidió no llegó.
    ///
    /// Va aparte porque el resultado llega **después**: `request_focus` solo encola la petición y
    /// contesta si se pudo encolar, no si el foco se movió. Sin esta vuelta, un atajo que no lleva
    /// a ninguna parte se queda mudo, y quien lo pulsa no sabe si la tecla falló o el programa.
    FocusFailed,
    /// Ha cambiado el idioma de destino, por su índice en la lista de idiomas.
    IdiomaDestino(Option<usize>),
    /// Ha cambiado el tono, por su índice en la lista de tonos.
    Tono(Option<usize>),
    /// Ha cambiado el glosario que se está escribiendo.
    Glosario(String),
    /// Han cambiado los requisitos que se están escribiendo.
    Requisitos(String),
    /// Pulsar «Traducir»: empezar la traducción de todo el documento.
    Traducir,
    /// Latido de la traducción: recoger el avance del contador y repintar.
    TraduccionTick,
    /// La traducción ha terminado, bien o mal.
    Traducida(ultra_ai_bus::inferencia::CambiosDeTraduccion),
    /// Saltar un porcentaje de la duración, arriba o abajo.
    ///
    /// Lleva la fracción —0,05 es un 5 %— y no una posición: cuánto es un 5 % lo sabe la
    /// duración, que la tiene el estado.
    JumpPercent(f64),

    /// Elegir esta línea **y** llevar el foco al campo de texto.
    ///
    /// Es lo que hacen Espacio y Enter sobre una fila: elegirla es querer escribirla.
    ElegirYAEditar(usize),
    /// Mover la línea elegida un puesto arriba o abajo, con las flechas.
    MoverSeleccion(i32),
    /// Ir a una fila concreta, con Inicio y Fin.
    IrAFila(usize),
    /// Llevar el foco fuera de la lista: al control siguiente o al anterior.
    ///
    /// Las filas son casillas, y cada casilla es una parada de tabulación; sin esto, `Tab`
    /// recorrería las filas una por una en vez de salir de la agrupación, que es lo que se
    /// necesita para moverse por la ventana.
    SalirDeLaLista(bool),

    /// Pedir el foco para una fila, **después** de que la vista se haya vuelto a publicar.
    ///
    /// Va aparte de la elección porque en el mismo turno la vista todavía no tiene la fila
    /// nueva publicada y la referencia apuntaría a la anterior.
    EnfocarFila(usize),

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

/// Las referencias de los controles que reciben el foco con un atajo.
///
/// Son cinco y no cuatro porque la lista de líneas tiene el suyo, aparte del primer control de
/// su sección: el atajo `Ctrl+Alt+L` lleva al trabajo —las líneas— sin pasar por los botones.
///
/// `ElementRef` admite el valor por omisión, que es «todavía no hay elemento»: se rellena al
/// publicar la vista y se lee al pulsar el atajo.
#[derive(Default)]
struct Refs {
    /// El botón que abre el medio, que es el primero de la sección de medio.
    medio: ElementRef,
    /// Los otros botones de la sección de medio y la barra de posición. Hacen falta para
    /// devolverles el foco al salir del menú con `F10`/`Alt`, no para un atajo.
    transcribir: ElementRef,
    reproducir: ElementRef,
    marcar_inicio: ElementRef,
    marcar_fin: ElementRef,
    linea: ElementRef,
    /// El borde enfocable que envuelve el fotograma.
    fotograma: ElementRef,
    /// La caja de texto de la línea elegida.
    edicion: ElementRef,
    /// Los botones de la sección de edición. `ajustes` es «Exportar», el control **anterior** a
    /// la lista en el orden de tabulación: es a donde vuelve `Mayús+Tab` desde una fila.
    nueva_linea: ElementRef,
    borrar_linea: ElementRef,
    importar: ElementRef,
    ajustes: ElementRef,

    /// El borde enfocable del primer control de la sección de traducción: el idioma de destino.
    ///
    /// Es un `Border` que envuelve al desplegable, igual que el fotograma y la lista, porque pedir
    /// el foco en esta versión del reactor exige un tipo que sepa recibirlo.
    traduccion: ElementRef,
    tono: ElementRef,
    glosario: ElementRef,
    requisitos: ElementRef,

    /// La barra de menús: es lo que enfoca `Alt` o `F10` (ver el interceptor de la ventana).
    ///
    /// `MenuBar` no admitía `element_ref` en el reactor oficial; la copia vendorizada sí, con
    /// `reference_methods!(MenuBar)` y su `ReferenceElement` (ver `vendor/windows-reactor`).
    menu: ElementRef,

    /// El último control del recorrido de tabulación —«Traducir»—, al que vuelve `Mayús+Tab`
    /// desde el primero para que el menú no entre en la vuelta.
    ultimo: ElementRef,
}

/// Dónde estaba el foco antes de irse al menú, para poder volver a él con `F10`/`Alt`.
///
/// Se guarda **qué**, no una referencia al control: las referencias de las filas cambian de
/// tamaño cuando se añaden o se borran líneas, y una referencia guardada podría quedarse
/// apuntando a una fila que ya no existe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zona {
    Medio,
    Transcribir,
    Reproducir,
    MarcarInicio,
    MarcarFin,
    Linea,
    Fotograma,
    Edicion,
    NuevaLinea,
    BorrarLinea,
    Importar,
    Ajustes,
    /// Una fila de la lista de líneas, por su índice.
    Lista(usize),
    IdiomaDestino,
    Tono,
    Glosario,
    Requisitos,
    Ultimo,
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

    /// La tarea de describir el fotograma, para poder dejarla en curso.
    describing: Option<ComponentTask>,

    /// La tarea de traducir, para poder dejarla en curso y para impedir dos a la vez.
    traduciendo: Option<ComponentTask>,

    /// El contador de lotes hechos y el latido que lo lee.
    ///
    /// El temporizador se guarda: el reactor lo avisa en su firma —soltarlo cancela la entrega—,
    /// y un latido que se cancela solo deja la barra clavada en el primer lote.
    avance_traduccion: Option<(
        std::sync::Arc<std::sync::atomic::AtomicUsize>,
        ComponentTimer,
    )>,

    /// El fotograma que se está enseñando, ya en PNG.
    ///
    /// Se guarda porque Reactor pide **bytes** y no un fichero: la imagen vive en memoria y se
    /// vuelve a declarar en cada vista. Vacío es «no hay fotograma», que es lo que pasa con un
    /// medio de solo audio.
    frame_bytes: Option<Vec<u8>>,

    /// Las referencias de los controles a los que llevan los atajos de sección.
    ///
    /// Hacen falta porque, en esta versión del reactor, **pedir el foco exige una referencia** y
    /// solo veinte tipos de control la admiten. Por eso la lista de líneas y el fotograma van
    /// envueltos en un `Border`: es el tipo que sabe recibir el foco y escuchar las teclas.
    refs: Refs,

    /// Una referencia por fila de la lista de líneas.
    ///
    /// Hacen falta **todas** y no solo la elegida: las flechas tienen que llevar el foco a la fila
    /// siguiente, y para pedir el foco hace falta la referencia de esa fila. Se crean según crecen
    /// las líneas, al principio de cada turno.
    filas: Vec<ElementRef>,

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

    /// El último control que tuvo el foco —salvo el menú—, para devolvérselo con `F10`/`Alt`.
    ///
    /// Lo apuntan los `GotFocus` de los bordes que envuelven cada control. Se guarda la **zona**
    /// y no una referencia: las de las filas se reasignan al añadir o borrar líneas.
    zona_actual: std::rc::Rc<std::cell::RefCell<Option<Zona>>>,

    /// Si el foco está ahora en la barra de menús.
    menu_con_foco: std::rc::Rc<std::cell::Cell<bool>>,

    /// Si el `Alt` está pulsado sin que haya llegado ninguna tecla de acceso después.
    ///
    /// Lo comparten la bajada de tecla (que lo pone en falso en cuanto llega otra tecla) y el
    /// temporizador del `Alt` a solas (que lo consulta al vencer).
    alt_pendiente: std::rc::Rc<std::cell::Cell<bool>>,

    /// El temporizador del `Alt` a solas. Se guarda en el campo y no se descarta: soltarlo
    /// cancela la entrega (trampa 12 del AGENTS.md) y el `Alt` no haría nada.
    alt_a_solas: Option<ComponentTimer>,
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

    /// La referencia del control de una zona, si sigue existiendo.
    ///
    /// Las filas se buscan por índice: la lista puede haber cambiado mientras el foco estaba en
    /// el menú, y una que ya no está se descarta en vez de llevar el foco a la de al lado.
    fn referencia_de(&self, zona: Zona) -> Option<&ElementRef> {
        match zona {
            Zona::Medio => Some(&self.refs.medio),
            Zona::Transcribir => Some(&self.refs.transcribir),
            Zona::Reproducir => Some(&self.refs.reproducir),
            Zona::MarcarInicio => Some(&self.refs.marcar_inicio),
            Zona::MarcarFin => Some(&self.refs.marcar_fin),
            Zona::Linea => Some(&self.refs.linea),
            Zona::Fotograma => Some(&self.refs.fotograma),
            Zona::Edicion => Some(&self.refs.edicion),
            Zona::NuevaLinea => Some(&self.refs.nueva_linea),
            Zona::BorrarLinea => Some(&self.refs.borrar_linea),
            Zona::Importar => Some(&self.refs.importar),
            Zona::Ajustes => Some(&self.refs.ajustes),
            Zona::Lista(indice) => self.filas.get(indice),
            Zona::IdiomaDestino => Some(&self.refs.traduccion),
            Zona::Tono => Some(&self.refs.tono),
            Zona::Glosario => Some(&self.refs.glosario),
            Zona::Requisitos => Some(&self.refs.requisitos),
            Zona::Ultimo => Some(&self.refs.ultimo),
        }
    }

    /// Lleva el foco a la zona que se pida y avisa si no llega.
    fn foco_a_zona(&self, zona: Zona, context: &ComponentContext<Self>) {
        if let Some(referencia) = self.referencia_de(zona) {
            avisar_si_no_llega_el_foco(referencia, context);
        }
    }

    /// `F10` o `Alt`: al menú si el foco no estaba allí, y al control de antes si ya estaba.
    ///
    /// El `MenuBar` de WinUI no se queda el `Alt` a solas (el mismo fallo del Bloc de notas): sin
    /// esto, `Alt` no lleva a ninguna parte y la barra solo se abre con `Alt+letra`. Y ir y
    /// volver con la misma tecla es lo que hace que el menú no sea una trampa: `F10` entra y
    /// `F10` sale al control que tenía el foco.
    fn alternar_menu(&mut self, context: &ComponentContext<Self>) {
        if self.menu_con_foco.get() {
            self.menu_con_foco.set(false);
            // Sin zona guardada no hay a dónde volver: se deja el foco donde está en vez de
            // mandarlo a un control que nadie pidió.
            if let Some(zona) = *self.zona_actual.borrow() {
                self.foco_a_zona(zona, context);
            }
        } else {
            avisar_si_no_llega_el_foco(&self.refs.menu, context);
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

    /// Lanza la traducción de todo el documento.
    ///
    /// Traduce en un hilo aparte: son tantas peticiones como lotes, y en el hilo de la interfaz
    /// la ventana se quedaría congelada hasta la última. El avance viaja como mensaje.
    fn traducir(&mut self, context: &ComponentContext<Self>) {
        if self.traduciendo.is_some() {
            // Dos traducciones a la vez escribirían el mismo documento con dos respuestas
            // distintas: la segunda en llegar ganaría, sin que nadie sepa por qué.
            return;
        }
        if self.document.captions().is_empty() {
            self.document.announce_status("translation-empty");
            self.sync_status();
            return;
        }

        let estado = self.document.traduccion().clone();
        if estado.idioma_destino.is_empty() && self.document.idioma_destino().is_empty() {
            return;
        }

        let encargo = ultra_core::EncargoDeTraduccion {
            idioma_destino: self.document.idioma_destino(),
            tono: estado.tono,
            glosario: ultra_core::Glosario::parsear(&estado.glosario),
            requisitos: estado.requisitos.clone(),
            ..ultra_core::EncargoDeTraduccion::default()
        };

        // Antes de gastar nada: si no hay cadena de traducción, se dice y no se intenta. Es el
        // mismo criterio que la visión y la transcripción, y evita doce peticiones que van a
        // contestar lo mismo.
        if ultra_ai_bus::inferencia::hay_traduccion("ultra-captions") == Some(false) {
            self.document.announce_urgent("status-no-translation-route");
            self.sync_status();
            return;
        }

        let total =
            ultra_core::agrupar_lotes(self.document.captions(), ultra_core::LOTE_POR_DEFECTO).len();
        self.document.empezar_traduccion(total);
        self.document.announce_status("status-translating");
        self.sync_status();

        let mut lineas = self.document.captions().to_vec();
        // El avance cruza los hilos por un contador y no por un mensaje: el remitente de
        // mensajes del componente no es `Send`, así que no puede viajar al hilo de trabajo. Un
        // latido lee el contador y repinta, que es el mismo patrón que la posición de
        // reproducción y que la descarga de modelos.
        let hechos = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let contador = std::sync::Arc::clone(&hechos);
        self.traduciendo = Some(context.spawn_background(move |_| {
            let resultado = ultra_ai_bus::inferencia::traducir_documento_a_cambios(
                "ultra-captions",
                &mut lineas,
                &encargo,
                |numero, _| {
                    contador.store(numero, std::sync::atomic::Ordering::Relaxed);
                },
            );
            // El documento se aplica **en el hilo de la interfaz** y no aquí: el texto nuevo se
            // escribe al llegar el mensaje, con la lista ya en su sitio.
            Message::Traducida(resultado)
        }));
        self.avance_traduccion = Some((hechos, context.set_timeout(TICK, Message::TraduccionTick)));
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

            describing: None,
            traduciendo: None,
            avance_traduccion: None,
            frame_bytes: None,
            refs: Refs::default(),
            filas: Vec::new(),
            transcribe_open: false,
            // Se pone al abrir el diálogo, con el idioma que tenga la interfaz: es la mejor
            // suposición y la que menos veces hay que cambiar.
            audio_language: 0,
            text_dirty: false,
            zona_actual: std::rc::Rc::new(std::cell::RefCell::new(None)),
            menu_con_foco: std::rc::Rc::new(std::cell::Cell::new(false)),
            alt_pendiente: std::rc::Rc::new(std::cell::Cell::new(false)),
            alt_a_solas: None,
        };

        if let Some(path) = input {
            window.open_initial(path.to_path_buf());
            window.sync_status();
        }

        // Una referencia por fila antes del primer dibujo: `view` no puede crearlas, y sin ellas
        // la lista no puede pedir el foco para ninguna fila.
        let total = window.document.captions().len();
        while window.filas.len() < total {
            window.filas.push(ElementRef::new());
        }

        window
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        // Una referencia por fila, y crecen con las líneas: las flechas tienen que poder pedir el
        // foco para la fila siguiente, y para eso hace falta la referencia de esa fila.
        let total_filas = self.document.captions().len();
        while self.filas.len() < total_filas {
            self.filas.push(ElementRef::new());
        }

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

            // Un solo paso: se elige el formato en el desplegable que está al lado y exportar
            // abre directamente el diálogo del sistema. Antes había un diálogo propio en medio
            // —con otro desplegable y otro botón de guardar— para preguntar lo mismo, y dos
            // pasos para una decisión se convierten en una ventana más que leer.
            Message::ExportSrt => {
                self.exportar();
                self.sync_status();
            }

            Message::FocusSection(seccion) => {
                let referencia = match seccion {
                    1 => &self.refs.medio,
                    2 => &self.refs.fotograma,
                    3 => &self.refs.edicion,
                    _ => &self.refs.traduccion,
                };
                avisar_si_no_llega_el_foco(referencia, context);
            }

            Message::FocusList => {
                // Sin ninguna línea elegida, se elige la primera: pedir el foco a una lista que
                // no tiene fila elegida deja al lector sin nada que leer, y es justo lo que
                // pasaba. Con la fila elegida, el atajo lleva a la que ya estaba.
                if self.document.selected().is_none() && !self.document.captions().is_empty() {
                    self.elegir_linea(Some(0));
                }
                // El foco se pide en el turno siguiente, como al mover con las flechas: en este la
                // vista todavía no se ha vuelto a publicar con la fila elegida, y la petición se
                // quedaba sin efecto.
                let _ = context
                    .sender()
                    .send(Message::EnfocarFila(self.document.selected().unwrap_or(0)));
                self.sync_status();
            }

            Message::FocusFailed => {
                self.document.announce_status("status-focus-failed");
                self.sync_status();
            }

            Message::JumpPercent(fraccion) => {
                // Sin duración no hay porcentaje que calcular, y el control está deshabilitado
                // en ese caso: se calla en vez de inventarse un salto.
                let Some(duracion) = self
                    .media
                    .as_ref()
                    .and_then(|media| media.source.info().duration)
                else {
                    return;
                };
                let total = duracion.as_secs_f64();
                let destino = (self.position.as_secs_f64() + total * fraccion).clamp(0.0, total);
                self.position = Duration::from_secs_f64(destino);
                // Saltar para el vídeo, como moverse de fotograma: se pide un instante concreto.
                if self.playing {
                    if let Some(media) = &mut self.media
                        && let Some(player) = &mut media.player
                    {
                        let _ = player.pause();
                    }
                    self.playing = false;
                    self.ticker = None;
                }
                self.document.sincronizar_con(self.position);
                self.show_frame();
                self.document
                    .announce_text(&self.document.fotograma_a_texto(self.position));
                self.sync_status();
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

            Message::FocusMenu => self.alternar_menu(context),

            Message::FocusZona(zona) => self.foco_a_zona(zona, context),

            Message::AltPulsado => {
                // Un temporizador corto: si en 50 ms no llega ninguna tecla de acceso, el `Alt`
                // iba solo y el foco va al menú. Si llega una letra, la bajada de tecla deja
                // `alt_pendiente` en falso y esto no hace nada.
                if self.alt_a_solas.is_none() {
                    self.alt_a_solas = Some(context.set_timeout(ALT_A_SOLAS, Message::AltSuelto));
                }
            }

            Message::AltSuelto => {
                self.alt_a_solas = None;
                if self.alt_pendiente.get() {
                    self.alternar_menu(context);
                }
            }

            Message::Menu(clave) => {
                // El idioma: cada entrada del submenú lleva su código dentro.
                if let Some(codigo) = clave.strip_prefix("lang-") {
                    let elegido = Document::languages()
                        .into_iter()
                        .find(|idioma| idioma.tag() == codigo)
                        .filter(|idioma| *idioma != self.document.language());
                    if let Some(idioma) = elegido {
                        self.document.set_language(idioma);
                        let _ = ultra_i18n::save_language(idioma);
                        self.sync_status();
                    }
                    return;
                }
                if clave == "proveedores" {
                    self.open_settings();
                }
            }

            Message::MoverSeleccion(paso) => {
                let total = self.document.captions().len();
                if total == 0 {
                    return;
                }
                let actual = i64::try_from(self.document.selected().unwrap_or(0)).unwrap_or(0);
                let ultimo = i64::try_from(total).unwrap_or(1) - 1;
                let destino =
                    usize::try_from((actual + i64::from(paso)).clamp(0, ultimo)).unwrap_or(0);
                self.elegir_linea(Some(destino));
                let _ = context.sender().send(Message::EnfocarFila(destino));
            }

            Message::IrAFila(indice) => {
                let total = self.document.captions().len();
                if total == 0 {
                    return;
                }
                let destino = indice.min(total - 1);
                self.elegir_linea(Some(destino));
                let _ = context.sender().send(Message::EnfocarFila(destino));
            }

            Message::SalirDeLaLista(adelante) => {
                let referencia = if adelante {
                    &self.refs.traduccion
                } else {
                    &self.refs.ajustes
                };
                avisar_si_no_llega_el_foco(referencia, context);
            }

            Message::EnfocarFila(indice) => {
                if let Some(referencia) = self.filas.get(indice) {
                    avisar_si_no_llega_el_foco(referencia, context);
                }
            }

            Message::ElegirYAEditar(index) => {
                self.elegir_linea(Some(index));
                // Si el foco no llega, se dice: quedarse callado deja al usuario escribiendo
                // donde no era.
                avisar_si_no_llega_el_foco(&self.refs.edicion, context);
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

            Message::IdiomaDestino(indice) => {
                if let Some(indice) = indice
                    && let Some(idioma) = Document::languages().get(indice)
                {
                    self.document.set_idioma_destino(idioma.tag());
                    self.sync_status();
                }
            }

            Message::Tono(indice) => {
                if let Some(indice) = indice
                    && let Some(tono) = ultra_core::Tono::TODOS.get(indice)
                {
                    self.document.set_tono(*tono);
                }
            }

            Message::Glosario(texto) => self.document.set_glosario(&texto),

            Message::Requisitos(texto) => self.document.set_requisitos(&texto),

            Message::Traducir => self.traducir(context),

            Message::TraduccionTick => {
                // El progreso no se anuncia en cada lote: un lector de pantalla que diga «lote 3 de
                // 12» doce veces mientras traduce es peor que no decir nada. Se anuncia al empezar
                // y al terminar; la barra muestra el avance a quien mira.
                let Some((contador, _)) = &self.avance_traduccion else {
                    return;
                };
                let hechos = contador.load(std::sync::atomic::Ordering::Relaxed);
                while self.document.traduccion().progreso.0 < hechos {
                    self.document.avanzar_traduccion();
                }
                // Se rearma mientras la tarea viva: al soltarla, el latido para solo.
                if self.traduciendo.is_some() {
                    let contador = std::sync::Arc::clone(contador);
                    self.avance_traduccion =
                        Some((contador, context.set_timeout(TICK, Message::TraduccionTick)));
                } else {
                    self.avance_traduccion = None;
                }
            }

            Message::Traducida(resultado) => {
                self.traduciendo = None;
                for (indice, texto) in &resultado.cambios {
                    self.document.escribir_texto(*indice, texto);
                }
                match &resultado.motivo {
                    Some(motivo) => self.document.fallar_traduccion(&resultado.resumen, motivo),
                    None => self.document.terminar_traduccion(&resultado.resumen),
                }
                self.sync_status();
            }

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
        // El título se declara una sola vez, y «window_frame» ya se ocupa de él: declararlo
        // también por separado aborta la publicación de la vista.
        //
        // Y por eso aquí **no hay** un TextBlock con el nombre de la aplicación: lo había, y el
        // lector decía «Ultra Captions» dos veces —una por la barra de título y otra por el
        // encabezado—. En su lugar van los encabezados de sección, que son los que sitúan.
        //
        // Los textos salen juntos del modelo, en vez de pedirlos de uno en uno: así el que falte
        // se ve en un sitio, y no en una pantalla a la que nadie miró.
        let texts = self.document.texts();

        // Un encabezado de sección **no es un control**: no se enfoca y no está en el orden de
        // tabulación. Existe para que el lector pueda saltar de encabezado en encabezado y para
        // que, al recorrer la ventana, se oiga dónde empieza cada bloque. Sin ellos la ventana es
        // una lista plana de botones, que es lo que era.
        let encabezado = |texto: &str| -> View {
            TextBlock::new()
                .text(texto)
                .automation_heading_level(AutomationHeadingLevel::Level2)
                .into()
        };

        // La lista es un ListBox de ListBoxItem, y no un ListView de DataItem, y el motivo está
        // medido en la ventana de ajustes: ListView::items exige DataItem, que sale de una
        // plantilla de datos y **no tiene automation_name** —no hay contrato para esa propiedad
        // en un DataItem—, así que cada elemento se anunciaba con lo que el lector deduce de la
        // plantilla, y acaba diciendo «elemento de lista 1 de 3». ListBoxItem sí lo tiene, y
        // además lleva tag, que es lo que devuelve el evento de selección. En esta revisión de
        // Reactor el ListBox no expone selected_index: la selección se pone con is_selected en el
        // elemento y se lee por la etiqueta, que es el índice.
        //
        // Cada fila enseña su tiempo y el principio del texto —recortado para que la fila no
        // crezca sin fin— y **anuncia** la posición, el tiempo y el texto entero. Son dos cadenas
        // distintas y no pueden ser la misma: lo que cabe en una fila no es lo que hay que oír.
        // La fila elegida y cuántas hay: con eso se compone cada fila y se sabe cuál lleva el
        // control marcado.
        let elegida = self.document.selected();
        let total = self.document.captions().len();

        // Las filas son **botones de opción**, y no un ListBox con filas seleccionadas.
        //
        // Un `ListBoxItem` avisa de que está elegido con su estado `SELECTED`, que NVDA no
        // anuncia de forma fiable en listas densas —el usuario comprobó que solo oye el texto de
        // la fila—, y además no admite que se le pida el foco. Un botón de opción sí: el lector
        // dice «botón de opción, seleccionado» y la posición de la fila, y se opera con el
        // teclado sin ratón.
        //
        // Y el grupo entero es **una sola** parada de tabulación, que es justo lo que hace falta:
        // `Tab` entra en la fila activa y sale al control siguiente, `Mayús+Tab` vuelve al
        // anterior, y las flechas recorren las filas. Nada de eso hay que programarlo.
        // La zona que tiene el foco, compartida con todos los envoltorios de la vista: es lo que
        // `F10`/`Alt` devuelven cuando el foco está en el menú.
        let zona_actual = std::rc::Rc::clone(&self.zona_actual);

        let mut filas: Vec<View> = Vec::with_capacity(total);
        for (index, row) in self.document.rows().into_iter().enumerate() {
            let activa = elegida == Some(index);
            let enviar_tecla = context.sender();

            // El texto que se ve es el de la fila, con su posición; el **nombre accesible** es el
            // nombre completo, que lleva el texto entero aunque la fila esté recortada.
            // El botón de desplegar las palabras solo existe si la línea las tiene: el motor
            // local no las da nunca, y un botón que no hace nada es peor que no tenerlo.
            let texto: View = TextBlock::new().text(row.visible).into();
            let contenido: View = if row.words > 0 {
                let etiqueta = if row.expanded {
                    &texts.hide_words
                } else {
                    &texts.show_words
                };
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        texto,
                        Button::new()
                            .automation_name(row.words_button.clone())
                            .on_click(context.message(Message::ToggleWords(index)))
                            .content(etiqueta.clone()),
                    ))
                    .into()
            } else {
                texto
            };

            // Una **casilla** y no un botón de opción: el lector dice «casilla de verificación
            // marcada», que es lo que hay que oír, y las casillas no se mueven solas con las
            // flechas —el grupo de opciones de WinUI sí, y movía la selección por su cuenta—.
            //
            // Es la casilla la que recibe el foco, para que el lector anuncie su estado. Con
            // ella enfocada, `Tab` recorrería las filas una por una —cada casilla es una parada—,
            // así que la fila se queda `Tab` y `Mayús+Tab` y los pasa a los controles de fuera:
            // ver el manejador de teclas del borde.
            let mut opcion = CheckBox::new()
                .automation_name(row.label)
                .content(contenido)
                .is_checked(activa)
                .on_click(context.message(Message::ElegirYAEditar(index)));

            // La referencia va en la **casilla**, que es quien recibe el foco: pedírselo al borde
            // dejaría el foco en un contenedor que el lector no anuncia con su estado.
            if let Some(referencia) = self.filas.get(index) {
                opcion = opcion.element_ref(referencia);
            }

            // Ojo: la referencia de la fila va en el borde, no aquí —ver más arriba—, con la
            // comprobación de que exista: en el primer turno la vista no puede crearlas.

            // El borde es quien escucha las teclas antes que el botón de opción: en esta versión
            // del reactor los eventos de teclado solo los expone `Border`.
            let zona_de_la_fila = std::rc::Rc::clone(&zona_actual);
            let fila = Border::new()
                .on_got_focus(move |_: FocusEventInfo| {
                    *zona_de_la_fila.borrow_mut() = Some(Zona::Lista(index));
                })
                .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                    match info.key {
                        // `Tab` y `Mayús+Tab` **salen** de la lista al control de al lado. Sin esto, el
                        // recorrido nativo pasaría por cada casilla —una por fila—, y lo que se pedía
                        // es que `Tab` salga de la agrupación.
                        VirtualKey::TAB => {
                            let _ = enviar_tecla.send(Message::SalirDeLaLista(
                                !info.modifiers.contains(InputModifiers::SHIFT),
                            ));
                            true
                        }
                        // Espacio o Enter eligen la fila **y llevan el foco al campo de texto**, que
                        // es lo que se quiere hacer justo después. Funciona con el foco en la fila,
                        // se haya llegado con las flechas o con el atajo.
                        VirtualKey::SPACE | VirtualKey::ENTER => {
                            let _ = enviar_tecla.send(Message::ElegirYAEditar(index));
                            true
                        }
                        // Las flechas recorren las filas. Se atienden aquí y no se dejan al grupo de
                        // botones: el grupo de WinUI no avisa de que ha cambiado la elección —se
                        // comprobó, `on_checked` no llega—, así que la elección la manda el modelo.
                        VirtualKey::DOWN | VirtualKey::RIGHT => {
                            let _ = enviar_tecla.send(Message::MoverSeleccion(1));
                            true
                        }
                        VirtualKey::UP | VirtualKey::LEFT => {
                            let _ = enviar_tecla.send(Message::MoverSeleccion(-1));
                            true
                        }
                        VirtualKey::HOME => {
                            let _ = enviar_tecla.send(Message::IrAFila(0));
                            true
                        }
                        VirtualKey::END => {
                            let _ = enviar_tecla.send(Message::IrAFila(usize::MAX));
                            true
                        }
                        // Las marcas y el borrado siguen colgando de la fila, para no tener que
                        // volver a otro sitio a hacerlo.
                        VirtualKey(0xDB) => enviar_tecla.send(Message::MarkStart),
                        VirtualKey(0xDD) => enviar_tecla.send(Message::MarkEnd),
                        VirtualKey::DELETE => enviar_tecla.send(Message::DeleteLine),
                        VirtualKey::D if info.modifiers.contains(InputModifiers::CONTROL) => {
                            enviar_tecla.send(Message::DescribeFrame)
                        }
                        VirtualKey::N if info.modifiers.contains(InputModifiers::CONTROL) => {
                            enviar_tecla.send(Message::NewLine)
                        }
                        _ => false,
                    }
                }))
                .content(opcion);

            filas.push(fila.into());
        }

        // Las filas van en un desplazable: con un subtítulo largo no caben y hay que poder bajar.
        let lista = ScrollView::new().content(StackPanel::new().spacing(2.0).children(filas));

        // El control del fotograma: la imagen, dentro de un borde enfocable que es quien escucha
        // las teclas. Se declara Image y no un control de vídeo porque esta revisión de Reactor
        // no tiene ninguno; ver docs/ultra-captions-ui.md, fase 4C.0.
        //
        // Los tres botones que había —anterior, siguiente y describir— desaparecen de la barra
        // de tabulación: hacían tres paradas para tres cosas que pertenecen a la imagen, y quien
        // revisa fotogramas tiene el foco ahí. Las flechas la mueven y Ctrl+D la describe, y el
        // nombre accesible lo dice, porque una imagen que no dice lo que hace se oye como una
        // imagen y nada más.
        let frame_label = self
            .document
            .frame_control_label(self.playing, self.position);
        // Las dos ramas son View: Image cuando hay fotograma y un TextBlock vacío cuando no, para
        // que el lector siga encontrando algo que decir en vez de un hueco mudo. Un medio de solo
        // audio no da fotograma, y no es un error.
        let imagen: View = match &self.frame_bytes {
            Some(bytes) => Image::new()
                .source_data(EncodedImage::new(bytes.clone()))
                .stretch(Stretch::Uniform)
                // Ciento veinte y no doscientos cuarenta: con doscientos cuarenta la imagen se
                // comía la fila elástica y la lista de líneas se quedaba en una fila y media, que
                // es donde se trabaja. Y con ciento cincuenta, la sección de traducción —con sus
                // dos campos— quedaba por debajo del borde de la ventana.
                .height(120.0)
                .into(),
            None => TextBlock::new().text(String::new()).into(),
        };

        let fotograma = {
            let sender = context.sender();
            let zona_del_fotograma = std::rc::Rc::clone(&zona_actual);
            Border::new()
                .is_tab_stop(true)
                .automation_name(frame_label.clone())
                .element_ref(&self.refs.fotograma)
                .on_got_focus(move |_: FocusEventInfo| {
                    *zona_del_fotograma.borrow_mut() = Some(Zona::Fotograma);
                })
                .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                    match info.key {
                        VirtualKey::LEFT => sender.send(Message::StepFrame(false)),
                        VirtualKey::RIGHT => sender.send(Message::StepFrame(true)),
                        VirtualKey::D if info.modifiers.contains(InputModifiers::CONTROL) => {
                            sender.send(Message::DescribeFrame)
                        }
                        _ => false,
                    }
                }))
                .content(imagen)
        };

        // El timeline: un Slider de 0 a 1000 y no de 0 a la duración en milisegundos. Una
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
            .element_ref(&self.refs.linea)
            .on_value_changed(context.callback(Message::Timeline));

        // Y el deslizador va dentro de un borde que **no** es parada de tabulación: no se enfoca,
        // solo escucha antes que él. Arriba y abajo saltan un 5 % del medio, que es el eje que el
        // control nativo no usa; las flechas laterales las sigue atendiendo el deslizador con su
        // paso fino, que es lo que hace cualquier barra de posición.
        let brincar = {
            let sender = context.sender();
            let zona_del_timeline = std::rc::Rc::clone(&zona_actual);
            Border::new()
                .on_got_focus(move |_: FocusEventInfo| {
                    *zona_del_timeline.borrow_mut() = Some(Zona::Linea);
                })
                .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                    match info.key {
                        VirtualKey::UP => {
                            let _ = sender.send(Message::JumpPercent(0.05));
                            true
                        }
                        VirtualKey::DOWN => {
                            let _ = sender.send(Message::JumpPercent(-0.05));
                            true
                        }
                        _ => false,
                    }
                }))
                .content(timeline)
        };

        // Los dos extremos del recorrido de tabulación. El menú no es una parada —no debe
        // entrar en la vuelta—, y WinUI lo mete en el ciclo al envolver: se intercepta en el
        // manejador de teclas de la ventana y se salta al otro extremo. Para saber cuándo
        // ocurre, los dos extremos avisan al recibir el foco (GotFocus se propaga hacia arriba,
        // así que basta el `Border` que los envuelve).
        // ── Sección 1: medio ─────────────────────────────────────────────────────────
        //
        // Abrir, transcribir, reproducir, marcar los dos extremos y la barra de posición. Los
        // botones de marcar se quedan aquí y no en edición porque marcar es parte del flujo de
        // escuchar el medio: se marca donde suena, no donde se escribe.
        //
        // Cada botón va envuelto en un borde que apunta su zona: es lo que permite que `F10` o
        // `Alt` devuelvan el foco **a ese** botón y no al principio de la sección.
        let media_row = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                envolver(
                    Button::new()
                        .automation_name(texts.open_media_help)
                        .on_click(context.message(Message::OpenMedia))
                        .content(texts.open_media)
                        .element_ref(&self.refs.medio),
                    &zona_actual,
                    Zona::Medio,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.transcribe_help)
                        .on_click(context.message(Message::Transcribe))
                        .content(texts.transcribe)
                        .element_ref(&self.refs.transcribir),
                    &zona_actual,
                    Zona::Transcribir,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.play_pause_help)
                        .on_click(context.message(Message::TogglePlay))
                        .content(texts.play_pause)
                        .element_ref(&self.refs.reproducir),
                    &zona_actual,
                    Zona::Reproducir,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.mark_start_help)
                        .on_click(context.message(Message::MarkStart))
                        .content(texts.mark_start)
                        .element_ref(&self.refs.marcar_inicio),
                    &zona_actual,
                    Zona::MarcarInicio,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.mark_end_help)
                        .on_click(context.message(Message::MarkEnd))
                        .content(texts.mark_end)
                        .element_ref(&self.refs.marcar_fin),
                    &zona_actual,
                    Zona::MarcarFin,
                ),
            ));

        // ── Sección 3: edición ───────────────────────────────────────────────────────
        //
        // Aquí ya **no** están el selector de idioma ni el botón de proveedores: se mudaron al
        // menú de la barra superior (fase 14). La sección pierde dos paradas de tabulación y
        // queda con lo que es suyo: el texto de la línea y las cuatro acciones que lo rodean.
        let boton_exportar = Button::new()
            .automation_name(texts.export_subtitles_help)
            .on_click(context.message(Message::ExportSrt))
            .content(texts.export_subtitles.clone())
            // Es el último control de la sección, y por tanto a donde vuelve `Mayús+Tab` desde
            // una fila de la lista. Antes era el botón de proveedores, que ya no está aquí.
            .element_ref(&self.refs.ajustes);

        let edit_row = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                envolver(
                    Button::new()
                        .automation_name(texts.new_line_help)
                        .on_click(context.message(Message::NewLine))
                        .content(texts.new_line)
                        .element_ref(&self.refs.nueva_linea),
                    &zona_actual,
                    Zona::NuevaLinea,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.delete_line_help)
                        .on_click(context.message(Message::DeleteLine))
                        .content(texts.delete_line)
                        .element_ref(&self.refs.borrar_linea),
                    &zona_actual,
                    Zona::BorrarLinea,
                ),
                envolver(
                    Button::new()
                        .automation_name(texts.import_subtitles_help)
                        .on_click(context.message(Message::ImportSrt))
                        .content(texts.import_subtitles)
                        .element_ref(&self.refs.importar),
                    &zona_actual,
                    Zona::Importar,
                ),
                envolver(boton_exportar, &zona_actual, Zona::Ajustes),
            ));

        // La caja de detalle permite corregir la línea sin soltar el teclado. Los atajos cuelgan
        // de la lista y no de la ventana, así que escribir aquí no dispara ninguno: no hace falta
        // seguir el foco para silenciarlos.
        //
        // El nombre lleva dentro el número de la línea elegida, y se compone en el modelo: es lo
        // único que dice cuál se está editando sin volver a la lista a mirarlo.
        let line_text = self.document.text_of_selected();
        let nombre_del_campo = self.document.detail_field_label();

        // Y va dentro de un Border por el mismo motivo que la lista: en esta revisión de Reactor
        // la tecla y el foco los expone Border, no el TextBox. Enter confirma, y salir del campo
        // también: son las dos formas de dar la edición por terminada.
        let enviar = context.sender();

        let confirmar = Border::new()
            .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                if info.key == VirtualKey::ENTER {
                    // El true que devuelve send es «encolado», y el true de abajo es «atendida»:
                    // la tecla se para aquí aunque el mensaje no llegue, porque dejarla pasar no
                    // haría nada bueno. Por eso se descarta el primero.
                    let _ = enviar.send(Message::ConfirmText);
                    true
                } else {
                    false
                }
            }))
            .on_lost_focus(context.callback(|_: FocusEventInfo| Message::ConfirmText))
            .on_got_focus({
                let zona = std::rc::Rc::clone(&zona_actual);
                move |_: FocusEventInfo| {
                    *zona.borrow_mut() = Some(Zona::Edicion);
                }
            })
            .content(
                TextBox::new()
                    .automation_name(nombre_del_campo)
                    .text(line_text)
                    // La referencia va en la caja de texto y no en el borde: el TextBox es uno de
                    // los veinte tipos que admiten foco pedido, y enfocarlo es lo que pone el
                    // cursor donde se escribe.
                    .element_ref(&self.refs.edicion)
                    .on_text_changed(
                        context
                            .callback(|text: std::rc::Rc<str>| Message::EditText(text.to_string())),
                    ),
            );

        let detail = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((TextBlock::new().text(texts.detail_label.clone()), confirmar));

        // La línea de estado es la región viva: cuando su texto cambia, el lector lo anuncia sin
        // que nadie tenga que mover el foco. Windows no entrega el anuncio con su urgencia —eso
        // hace announce en Linux—, sino que **declara** la región como educada o como urgente: por
        // eso la urgencia se pone aquí.
        let live = match self.status_priority {
            Priority::Polite => AutomationLiveSetting::Polite,
            Priority::Assertive => AutomationLiveSetting::Assertive,
        };

        // El diálogo del idioma del audio. Como el del formato: vive en el árbol y se abre con
        // estado, así que la transcripción **no empieza** hasta que se confirma.
        //
        // El desplegable lleva los mismos idiomas que el de la interfaz, con sus nombres nativos:
        // la lista ya está traducida por el proyecto y añadir otra obligaría a mantener dos. Lo que
        // viaja al servicio es el código de dos letras, no el nombre.
        //
        // No se ofrece «detectar automáticamente»: el diálogo existe justo para que el usuario
        // decida, y un «auto» ahí sería una forma de no preguntar. Quien no lo sepa elige el idioma
        // más probable y el modelo igualmente acierta casi siempre.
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

        // ── Las secciones y el armazón ───────────────────────────────────────────────
        //
        // Los diálogos van repartidos entre las secciones, y **esto no es cosmético**:
        // content_dialog es una sola ranura por dueño, así que cada llamada sobre el mismo
        // contenedor sobrescribe la anterior. Encadenar los dos en la rejilla dejaba **solo el
        // último** —el del idioma— y el del formato no abría nunca, sin error y sin nada que lo
        // dijera. El dueño es solo el ancla del diálogo —de él saca el Reactor la raíz de XAML y
        // el tema—, y no decide cuándo se abre: eso lo decide su propio is_open. Por eso vale con
        // que cada uno cuelgue de una sección distinta, y por eso importa que sean **distintas**.
        let medio = StackPanel::new().spacing(8.0).children((
            encabezado(&texts.section_media),
            media_row.content_dialog(dialogo_idioma),
            brincar,
        ));

        let seccion_fotograma = StackPanel::new()
            .spacing(8.0)
            .children((encabezado(&texts.section_frame), fotograma));

        let edicion = StackPanel::new().spacing(8.0).children((
            encabezado(&texts.section_edit),
            detail,
            edit_row,
        ));

        // La sección de traducción: qué idioma, con qué tono, con qué glosario y con qué
        // requisitos. El orden es el del trabajo —primero a dónde va, luego cómo— y es también
        // el de tabulación, que es lo que recorre quien no ve la pantalla.
        let idiomas = Document::languages();
        let selector_idioma = ComboBox::new()
            .automation_name(texts.translation_language.clone())
            .items_source(
                idiomas
                    .iter()
                    .map(|idioma| idioma.native_name().to_string())
                    .collect::<Vec<String>>(),
            )
            .selected_index(
                idiomas
                    .iter()
                    .position(|idioma| idioma.tag() == self.document.idioma_destino()),
            )
            .on_selection_changed(context.callback(Message::IdiomaDestino));

        let selector_tono = ComboBox::new()
            .automation_name(texts.translation_tone.clone())
            .items_source(texts.translation_tones.clone())
            .selected_index(
                ultra_core::Tono::TODOS
                    .iter()
                    .position(|tono| *tono == self.document.traduccion().tono),
            )
            .on_selection_changed(context.callback(Message::Tono))
            .element_ref(&self.refs.tono);

        // Los dos campos de texto libre. Son multilínea porque se pega una lista de términos, y
        // `accepts_return` es lo que hace que Intro escriba un salto en vez de confirmar.
        let campo_glosario = TextBox::new()
            .automation_name(texts.translation_glossary.clone())
            .text(self.document.traduccion().glosario.clone())
            .accepts_return(true)
            .text_wrapping(TextWrapping::Wrap)
            .height(72.0)
            .element_ref(&self.refs.glosario)
            .on_text_changed(
                context.callback(|texto: std::rc::Rc<str>| Message::Glosario(texto.to_string())),
            );

        let campo_requisitos = TextBox::new()
            .automation_name(texts.translation_requirements.clone())
            .text(self.document.traduccion().requisitos.clone())
            .accepts_return(true)
            .text_wrapping(TextWrapping::Wrap)
            .height(72.0)
            .element_ref(&self.refs.requisitos)
            .on_text_changed(
                context.callback(|texto: std::rc::Rc<str>| Message::Requisitos(texto.to_string())),
            );

        let boton_traducir = Button::new()
            .automation_name(texts.translation_button.clone())
            .is_enabled(!self.document.captions().is_empty())
            .on_click(context.message(Message::Traducir))
            .content(texts.translation_button.clone())
            .element_ref(&self.refs.ultimo);
        let ultimo_del_recorrido = envolver(boton_traducir, &zona_actual, Zona::Ultimo);

        // El progreso: una barra para quien mira y un texto para quien escucha. El texto no es
        // región viva —anunciar cada lote sería una locución por lote—, pero se lee al llegar.
        let (hechos, total) = self.document.traduccion().progreso;
        let progreso = ProgressBar::new()
            // Con ancho fijo: dentro de una fila horizontal, una barra sin ancho se queda en
            // cero y el lector la da por fuera de la pantalla, que es lo que pasó al probarla.
            .width(240.0)
            .minimum(0.0)
            .maximum(f64::from(u32::try_from(total.max(1)).unwrap_or(1)))
            .value(f64::from(u32::try_from(hechos).unwrap_or(0)))
            .automation_name(texts.translation_progress.clone());
        let texto_progreso = TextBlock::new()
            .automation_name(texts.translation_progress.clone())
            .text(if self.document.traduccion().traduciendo {
                texts.translation_progress_text.clone()
            } else {
                String::new()
            });

        // Dos columnas y no una lista de campos: con ocho controles en vertical la sección
        // no cabía en la ventana y quedaba fuera de la pantalla. Emparejados —idioma con
        // tono, glosario con requisitos— cabe, y el orden de tabulación sigue siendo el mismo
        // de izquierda a derecha y de arriba abajo.
        let fila_idioma = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                StackPanel::new().spacing(4.0).children((
                    TextBlock::new().text(texts.translation_language.clone()),
                    // El atajo de la sección entra por aquí: el idioma es lo primero que hay
                    // que decidir.
                    Border::new()
                        .element_ref(&self.refs.traduccion)
                        .on_got_focus({
                            let zona = std::rc::Rc::clone(&zona_actual);
                            move |_: FocusEventInfo| {
                                *zona.borrow_mut() = Some(Zona::IdiomaDestino);
                            }
                        })
                        .content(selector_idioma),
                )),
                StackPanel::new().spacing(4.0).children((
                    TextBlock::new().text(texts.translation_tone.clone()),
                    envolver(selector_tono, &zona_actual, Zona::Tono),
                )),
            ));

        let fila_textos = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((
                StackPanel::new().spacing(4.0).children((
                    TextBlock::new().text(texts.translation_glossary.clone()),
                    envolver(campo_glosario, &zona_actual, Zona::Glosario),
                )),
                StackPanel::new().spacing(4.0).children((
                    TextBlock::new().text(texts.translation_requirements.clone()),
                    envolver(campo_requisitos, &zona_actual, Zona::Requisitos),
                )),
            ));

        let fila_accion = StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .children((ultimo_del_recorrido, progreso));

        let traduccion = StackPanel::new().spacing(8.0).children((
            encabezado(&texts.section_translation),
            fila_idioma,
            fila_textos,
            fila_accion,
            texto_progreso,
        ));

        // El pie: la posición y la línea de estado, que es la región viva.
        let abajo = StackPanel::new().spacing(12.0).children((
            TextBlock::new()
                .automation_name(texts.playback_position.clone())
                .text(self.position_text()),
            // **Sin** automation_name, y esto es lo importante de toda la línea: en WinUI el
            // nombre automático de un TextBlock es su propio texto, y ponerle uno lo
            // **sustituye**. Con «Estado» puesto, la región viva anunciaba el nombre en cada
            // cambio, así que NVDA decía «Estado» y nunca el mensaje: en la prueba de la fase 7,
            // pulsar «Nueva línea» o «Borrar línea» decía «Estado» y nada más, pasara lo que
            // pasara.
            TextBlock::new()
                .automation_live_setting(live)
                .text(self.status.clone()),
        ));

        // La lista va en una rejilla con fila elástica, y no en la pila con el resto.
        //
        // Dentro de un StackPanel vertical un hijo se mide con altura infinita, y una ListView
        // virtualizada en esa situación se queda en cero: no se dibuja ni expone sus elementos.
        // Se comprobó con UI Automation antes de tocar nada —rectángulo vacío y cero hijos— con
        // tres líneas cargadas y el estado diciendo «Cargado». Los ejemplos de Reactor le ponen
        // una altura fija; con la fila elástica ocupa lo que sobra, igual que en la interfaz de
        // GTK, que la mete en un ScrolledWindow con vexpand.
        // ── La barra de menús ───────────────────────────────────────────────────
        //
        // Arriba del todo, como manda la convención de cualquier ventana: el menú es la puerta de
        // la ventana, no un Control más de una sección. Lleva lo que se quitó de la sección 3 —el
        // idioma de la interfaz y el botón que abre los proveedores— y **solo** eso: un menú con
        // dos cosas es lo que se puede revisar de un vistazo.
        //
        // Los idiomas van en un submenú con su nombre en su idioma, que es lo que se busca al
        // oírlo, y la clave de cada uno lleva su código para poder volver al idioma al pulsarlo.
        // El submenú dice dentro cuál está puesto: en un menú de WinUI no hay forma de marcar la
        // opción activa con una bolita, y recorrer setenta y seis nombres para descubrir cuál es
        // sería peor que decirlo en el rótulo.
        //
        // **Lo que el reactor no da**: ni AccessKey en el MenuBarItem ni en los elementos,
        // ni elementos de radio. Se comprobó en su API pública (revisión c614bab): el tipo
        // MenuBarItem solo tiene title, y Menu solo conoce Item, Separator y Submenu. Por eso el
        // menú se abre y se recorre con el teclado del propio control nativo —Tab hasta él, o
        // Alt/F10 y flechas—, y las letras de acceso se quedan en lo que se puede hacer sin
        // tocar la biblioteca: Alt+P, atendida más abajo.
        let idiomas_del_menu: Vec<MenuItem> = Document::languages()
            .iter()
            .map(|idioma| {
                MenuItem::item(
                    format!("lang-{}", idioma.tag()),
                    idioma.native_name().to_string(),
                )
            })
            .collect();
        let menu_configuracion = Menu::new(
            [
                // Las teclas de acceso son lo que hace que este menú exista para el teclado: sin
                // ellas, `MenuBar` no entra en el modo de `Alt`/`F10` y el menú solo se abre con
                // el ratón. Ver `vendor/windows-reactor/README-VENDOR.md`.
                MenuItem::submenu(
                    "idioma",
                    texts.menu_interface_language.clone(),
                    idiomas_del_menu,
                )
                .access_key("I"),
                MenuItem::separator("separador"),
                MenuItem::item("proveedores", texts.settings_title.clone()).access_key("P"),
            ],
            context.callback(|clave: Key| {
                Message::Menu(clave.as_str().unwrap_or_default().to_string())
            }),
        );
        // La barra **no** debe ser una parada de tabulación: a ella se llega con `Alt` o `F10` (el
        // interceptor de abajo le pide el foco).
        //
        // Lo evidente sería `IsTabStop = false`, y la copia vendorizada lo permite, pero se
        // midió que en WinUI 3 eso deja el control **sin poder recibir el foco**: con `IsTabStop`
        // en falso, `Focus()` devuelve falso, `Alt`/`F10` no llevan a la barra y el lector la da
        // por no enfocable. Así que la barra conserva `IsTabStop` por omisión y la vuelta del
        // tabulador se intercepta en el manejador de teclas: ver los dos extremos del recorrido
        // más abajo.
        let barra_de_menus = MenuBar::new()
            // Nombre accesible: la barra de WinUI no tiene uno propio, y si el foco cae en ella
            // el lector se queda en silencio. Con esto dice qué es.
            .automation_name(texts.menu_bar_name.clone())
            .element_ref(&self.refs.menu)
            .items([MenuBarItem::new()
                .title(texts.menu_settings.clone())
                .access_key("C")
                .menu(menu_configuracion)]);

        // El foco en la barra se sigue con un borde: es lo que distingue «F10 para entrar» de
        // «F10 para volver». El `GotFocus` sube del elemento de menú al borde; el `LostFocus`,
        // al revés, deja de marcar que el menú lo tiene.
        let barra_de_menus = {
            let con_foco = std::rc::Rc::clone(&self.menu_con_foco);
            let sin_foco = std::rc::Rc::clone(&self.menu_con_foco);
            Border::new()
                .on_got_focus(move |_: FocusEventInfo| con_foco.set(true))
                .on_lost_focus(move |_: FocusEventInfo| sin_foco.set(false))
                .content(barra_de_menus)
        };

        let content = Grid::new()
            .rows([
                GridLength::Auto,
                GridLength::Auto,
                GridLength::Auto,
                GridLength::Auto,
                GridLength::STAR,
                GridLength::Auto,
                GridLength::Auto,
            ])
            .row_spacing(12.0)
            .children((
                barra_de_menus.grid_row(0),
                medio.grid_row(1),
                seccion_fotograma.grid_row(2),
                edicion.grid_row(3),
                lista.grid_row(4),
                traduccion.grid_row(5),
                abajo.grid_row(6),
            ));

        // Los atajos de sección cuelgan de la ventana entera y **no** del contenedor que se
        // enfoca: Ctrl+1 tiene que llevar al primer control de una sección esté donde esté el
        // foco, y un atajo que solo funciona desde la lista no sirve para ir a la lista.
        //
        // Se usa un Border porque en esta revisión de Reactor es el único tipo que expone los
        // eventos de teclado, y no lleva is_tab_stop: no es una parada de tabulación, es el
        // atajo.
        let sender_atajos = context.sender();
        let zona_para_teclas = std::rc::Rc::clone(&zona_actual);
        let alt_para_teclas = std::rc::Rc::clone(&self.alt_pendiente);
        // El último control del recorrido depende de si «Traducir» está disponible: con el
        // documento vacío el botón está deshabilitado y el último que se enfoca es «Requisitos».
        // La vuelta del tabulador se ancla al último **enfocable**, para no dejar ningún control
        // fuera del recorrido.
        let traducir_disponible = !self.document.captions().is_empty();
        let raiz = Border::new()
            .on_preview_key_down(RoutedCallback::new(move |info: KeyEventInfo| {
                // La vuelta del tabulador: desde el último control WinUI iría al menú y desde el
                // primero iría al menú al retroceder. El menú no es una parada, así que se salta
                // de un extremo al otro. Se atiende en la bajada de `Tab`, antes de que WinUI
                // mueva el foco.
                if info.key == VirtualKey::TAB {
                    let retrocede = info.modifiers.contains(InputModifiers::SHIFT);
                    let zona = *zona_para_teclas.borrow();
                    let ultima = if traducir_disponible {
                        Zona::Ultimo
                    } else {
                        Zona::Requisitos
                    };
                    if !retrocede && zona == Some(ultima) {
                        let _ = sender_atajos.send(Message::FocusSection(1));
                        return true;
                    }
                    if retrocede && zona == Some(Zona::Medio) {
                        let _ = sender_atajos.send(Message::FocusZona(ultima));
                        return true;
                    }
                }
                // F10 y `Alt`: llevar el foco a la barra de menús. El `MenuBar` de WinUI no se
                // queda el `Alt` a solas —es el mismo fallo que el Bloc de notas de Windows 11—,
                // así que se le pide el foco a mano. El `Alt` se atiende **al pulsarlo**, con un
                // temporizador corto: si en 50 ms no llega ninguna tecla de acceso, iba solo y el
                // foco va al menú; si llega una letra, la combinación es de WinUI y el
                // temporizador se desactiva sin hacer nada.
                if info.key == VirtualKey::F10 {
                    let _ = sender_atajos.send(Message::FocusMenu);
                    return true;
                }
                if info.key == VirtualKey::MENU {
                    alt_para_teclas.set(true);
                    let _ = sender_atajos.send(Message::AltPulsado);
                    return false;
                }
                // Cualquier otra tecla desmiente que el `Alt` fuera a solas.
                alt_para_teclas.set(false);
                // Alt+P: abrir los proveedores sin pasar por el menú. Es el mismo atajo que sería
                // la tecla de acceso de esa entrada, y aquí hay que atenderlo a mano: el reactor
                // no expone `AccessKey` en los elementos de un menú, así que WinUI no tiene
                // ninguna letra que enseñar —ver la nota de arriba de la barra—. Lo que sí se
                // puede es hacer lo mismo que haría la tecla.
                if info.key == VirtualKey::P
                    && info.modifiers.contains(InputModifiers::ALT)
                    && !info.modifiers.contains(InputModifiers::CONTROL)
                {
                    let _ = sender_atajos.send(Message::OpenSettings);
                    return true;
                }
                if !info.modifiers.contains(InputModifiers::CONTROL) {
                    return false;
                }
                // La fila de números de arriba y el teclado numérico valen los dos: quien
                // subtitula con el teclado numérico no debería tener que cambiar de mano.
                let seccion = match info.key.0 {
                    0x31..=0x34 => Some(info.key.0 - 0x30),
                    0x61..=0x64 => Some(info.key.0 - 0x60),
                    _ => None,
                };
                if let Some(seccion) = seccion {
                    let _ = sender_atajos
                        .send(Message::FocusSection(u8::try_from(seccion).unwrap_or(1)));
                    return true;
                }
                // Ctrl+Alt+L: la lista de líneas, el mismo atajo que en la ventana de ajustes
                // lleva al árbol de secciones.
                if info.key == VirtualKey::L && info.modifiers.contains(InputModifiers::ALT) {
                    let _ = sender_atajos.send(Message::FocusList);
                    return true;
                }
                false
            }))
            .content(content);

        context.window_frame(texts.app_name.clone(), raiz)
    }
}

impl CaptionsWindow {
    /// Elige una línea y deja el estado listo para editarla.
    ///
    /// Lo que hubiera a medio editar era de **otra** línea: la marca se borra para que salir del
    /// campo no anuncie la que ya no está elegida.
    fn elegir_linea(&mut self, index: Option<usize>) {
        self.document.select(index);
        self.text_dirty = false;
    }

    /// Pide dónde guardar y escribe, en el formato que diga el nombre elegido.
    ///
    /// El formato **no se pregunta en la ventana**: el diálogo del sistema lleva un filtro por
    /// formato —en su desplegable de tipos, que el lector ya sabe leer porque es el del
    /// sistema— y lo que devuelve es la ruta, con la extensión dentro. De ahí sale el formato,
    /// que es lo que el usuario eligió de verdad y no una segunda respuesta que pudiera
    /// contradecirla.
    fn exportar(&mut self) {
        let sugerido = format!("captions.{}", Formato::por_defecto().extension());
        let Some(elegida) = pedir_destino(&sugerido) else {
            return;
        };
        let (formato, path) = destino_de_exportacion(&elegida);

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

/// Pide el foco y avisa si no llega.
///
/// El resultado **no** lo dice el valor de vuelta de `request_focus`: eso solo cuenta si la
/// petición se pudo encolar. El de verdad llega después, por la vuelta de llamada, y es el que
/// distingue «el foco se movió» de «el control no puede recibirlo» —una lista sin líneas, por
/// ejemplo—. Sin esto, pulsar el atajo y no oír nada deja al usuario sin saber si falló la tecla
/// o el programa.
fn avisar_si_no_llega_el_foco(referencia: &ElementRef, context: &ComponentContext<CaptionsWindow>) {
    let sender = context.sender();
    let _ = referencia.request_focus_result(move |resultado| {
        if !matches!(resultado, Ok(true)) {
            let _ = sender.send(Message::FocusFailed);
        }
    });
}

/// Envuelve un control en un borde que apunta **qué zona** tiene el foco al recibirlo.
///
/// El borde no es parada de tabulación: solo escucha el `GotFocus` que sube del control de
/// dentro. Hace falta un envoltorio por control porque en esta versión del reactor los eventos de
/// foco y de teclado los expone `Border`, no cada control. Así `F10`/`Alt` saben a dónde
/// devolver el foco.
fn envolver(
    contenido: impl Into<View>,
    zona_actual: &std::rc::Rc<std::cell::RefCell<Option<Zona>>>,
    zona: Zona,
) -> View {
    let zona_actual = std::rc::Rc::clone(zona_actual);
    Border::new()
        .on_got_focus(move |_: FocusEventInfo| {
            *zona_actual.borrow_mut() = Some(zona);
        })
        .content(contenido)
        .into()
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

/// Pide dónde guardar, con **un filtro por formato**.
///
/// Ese desplegable de tipos del diálogo es el que decide el formato: es del sistema, el lector lo
/// anuncia como cualquier otro control del sistema, y no hay que explicarlo. El nombre que
/// devuelve el diálogo trae la extensión del tipo elegido, y de ahí se lee el formato.
fn pedir_destino(suggested: &str) -> Option<PathBuf> {
    let mut dialogo = rfd::FileDialog::new().set_file_name(suggested);
    for formato in Formato::TODOS {
        dialogo = dialogo.add_filter(formato.nombre(), &[formato.extension()]);
    }
    dialogo.save_file()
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
