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

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use ultra_ai_config::{ApiFlavour, Capability, CredentialRef, TimestampNeed};
use ultra_i18n::Arg;
use windows_reactor::*;

use crate::i18n::{
    self, Etiquetas, etiquetas, no_disponible, textos_con, textos_con_porcentaje, textos_con_ruta,
};
use crate::model::Ajustes;
use crate::vista::{self, Accion};

/// Texto informativo que se puede **oír**.
///
/// Un `TextBlock` se ve pero no se alcanza: el lector de pantalla no lo recorre, así que un título
/// de sección o el ordinal de una fila se quedan fuera del recorrido salvo que algo los anuncie. Un
/// `TextBox` de solo lectura sí entra en el orden de tabulación y se anuncia como texto de solo
/// lectura.
///
/// El precio era la caja visible, y resultó no ser inevitable: `TextBox` expone `background`,
/// `border_brush`, `border_thickness` y `padding`, así que con ellos a cero y el color transparente
/// **se ve como el `TextBlock` de antes**. Se creyó lo contrario cuando se probó el contador de
/// modelos: se miró `Border`, que sí tiene `is_tab_stop` pero no esas propiedades, en vez de
/// `TextBox`, que tiene las cuatro.
///
/// No se usa para las **regiones vivas**: la línea de estado y el estado de FFmpeg ya se anuncian
/// con `AutomationLiveSetting::Polite`, y hacerlas además enfocables las anunciaría dos veces —una al
/// cambiar y otra al pasar por encima—. Se quedan como `TextBlock`.
/// Una fila de una lista que se recorre con las flechas.
///
/// Envuelve el contenido en un `Border` enfocable, que es el único control de esta revisión de
/// Reactor que expone a la vez `is_tab_stop` y **eventos de teclado** (`on_preview_key_down`,
/// `on_got_focus`). Con eso la fila hace tres cosas que un `StackPanel` no puede:
///
/// * entra en el orden de tabulación, así que se llega a ella una vez y no una por control;
/// * **mueve el foco** con las flechas arriba y abajo entre filas hermanas;
/// * **se anuncia al recibir el foco**, que es lo que hace que moverse no sea silencioso.
///
/// Los botones de dentro se alcanzan con Tab, que es el reparto que se pidió: flechas entre
/// filas, Tab dentro de la fila.
///
/// Las flechas se interceptan con `on_preview_key_down` y se devuelve `true` cuando se manejan:
/// `RoutedCallback` es `Fn(T) -> bool`, y ese `bool` es justo «ya lo hice».
/// Lo que el ayudante necesita de un contexto: pedir mensajes. Lo cumplen `ViewContext` —el que
/// hay dentro de `view`— y `ComponentContext` —el que hay en `update`—, y así el ayudante sirve
/// en los dos sitios sin duplicarse.
trait ContextoDeMensajes {
    fn mensaje(&self, mensaje: Message) -> Callback<()>;
}

impl ContextoDeMensajes for ComponentContext<'_, AjustesWindow> {
    fn mensaje(&self, mensaje: Message) -> Callback<()> {
        self.message(mensaje)
    }
}

impl ContextoDeMensajes for ViewContext<AjustesWindow> {
    fn mensaje(&self, mensaje: Message) -> Callback<()> {
        self.message(mensaje)
    }
}

fn fila_navegable(
    contenido: View,
    nombre: String,
    contexto: &impl ContextoDeMensajes,
    lista: Lista,
    posicion: usize,
    referencia: &ElementRef<Border>,
) -> Border {
    let mut fila = Border::new()
        .is_tab_stop(true)
        .element_ref(referencia)
        .padding(Thickness::new(2.0, 2.0, 2.0, 2.0))
        .automation_name(nombre.clone())
        .content(contenido)
        // Al recibir el foco se pide el anuncio: el foco se mueve solo, y el lector no dice
        // nada de una fila a la que no ha llegado «él».
        .on_got_focus({
            let anuncio = contexto.mensaje(Message::FilaEnfocada(lista, posicion));
            move |_| anuncio.call(())
        });
    let arriba = contexto.mensaje(Message::MoverFoco(lista, posicion, -1));
    let abajo = contexto.mensaje(Message::MoverFoco(lista, posicion, 1));
    let inicio = contexto.mensaje(Message::MoverFoco(lista, posicion, isize::MIN));
    let fin = contexto.mensaje(Message::MoverFoco(lista, posicion, isize::MAX));
    fila = fila.on_preview_key_down(RoutedCallback::new(move |evento: KeyEventInfo| {
        let destino = match evento.key {
            VirtualKey::UP => &arriba,
            VirtualKey::DOWN => &abajo,
            VirtualKey::HOME => &inicio,
            VirtualKey::END => &fin,
            _ => return false,
        };
        destino.call(());
        true
    }));
    fila
}
fn texto_que_se_oye(texto: impl Into<String>) -> TextBox {
    let texto = texto.into();
    TextBox::new()
        .text(texto.clone())
        // El nombre accesible es el propio texto: al llegar aquí hay que oír el contenido, no el
        // rótulo del control de al lado.
        .automation_name(texto)
        .is_read_only(true)
        .background(Color::transparent())
        .border_brush(Color::transparent())
        .border_thickness(Thickness::from(0.0))
        .padding(Thickness::from(0.0))
        .text_wrapping(TextWrapping::Wrap)
}
/// Lo que la ventana se dice a sí misma.
#[derive(Debug, Clone)]
enum Message {
    /// El idioma elegido en el desplegable.
    ElegirIdioma(Option<usize>),

    /// Cargar un proveedor en el formulario para editarlo.
    Editar(String),
    /// El identificador escrito en el formulario.
    EditId(String),
    /// El nombre escrito en el formulario.
    EditNombre(String),
    /// La dirección de la API escrita en el formulario.
    EditUrl(String),
    /// El nombre de la credencial escrita en el formulario.
    EditCredencial(String),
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
    /// Ir a una sección concreta de la página, por su número. Llega de Ctrl+1/2/3.
    IrASeccion(usize),
    /// Ir a una sección de **componentes** con Ctrl+1 o Ctrl+2.
    IrASeccionComponentes(usize),
    /// Mover el foco a otra fila: la lista, desde qué posición y cuántas filas saltar.
    ///
    /// El salto es un `isize` y no «arriba/abajo» porque también sirve para Inicio y Fin, que
    /// van a los extremos con `isize::MIN` y `isize::MAX`.
    MoverFoco(Lista, usize, isize),
    /// El foco entró en una fila de una lista. Lleva qué lista y en qué posición, para poder
    /// anunciarla: sin el anuncio, moverse con las flechas es silencioso y el usuario ciego no
    /// sabe que se ha movido.
    FilaEnfocada(Lista, usize),
    /// Una acción del núcleo, con sus datos.
    Escalon(Accion),
    /// Se pulsó el botón de FFmpeg.
    ComprobarFfmpeg,
    /// Lo que va diciendo el trabajo de FFmpeg, que corre en otro hilo.
    AvisoFfmpeg(Aviso),
    /// Se pidió eliminar un proveedor: hay que confirmarlo antes.
    ///
    /// Lleva el nombre además del identificador porque el anuncio tiene que decir **de quién**
    /// se está confirmando la eliminación.
    PedirQuitar(String, String),
    /// Se cerró el diálogo de confirmación, con lo que se eligiera.
    RespuestaDeBorrado(bool),
    /// Se pulsó «probar conexión».
    ProbarConexion,
    /// Llegó el resultado de probar: **datos, no texto**.
    ///
    /// El traductor no se puede mover entre hilos, así que el hilo devuelve el número o el
    /// motivo, y el texto se compone aquí, en el hilo de la interfaz.
    RespuestaDePrueba(ResultadoDePrueba),
    /// Se eligió otra sección en el sidebar.
    CambiarSeccion(String),
    /// La clave de API escrita en el formulario.
    EditClave(String),
    /// Se pulsó guardar la clave en el llavero.
    GuardarClave,
    /// La ruta del motor de Whisper escrita a mano.
    EditarRutaMotor(String),
    /// Se pulsó «Examinar» para buscar el ejecutable del motor.
    ExaminarMotor,
    /// Se pulsó descargar en un modelo, por su identificador.
    DescargarModelo(String),
    /// Se eligió otro modelo en el desplegable.
    ElegirModelo(Option<usize>),
    /// Se pidió eliminar el modelo elegido.
    PedirBorrarModelo(String),
    /// Se confirmó o se canceló el borrado del modelo: cierto si se confirmó.
    RespuestaDeBorradoModelo(bool),
    /// Lo que va diciendo el trabajo de un modelo, que corre en otro hilo.
    AvisoModelo(String, Aviso),
    /// Un latido del temporizador: toca leer el porcentaje y, si sigue, volver a latir.
    Latido,
}

/// Las dos listas de filas navegables de la página del servicio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lista {
    /// Los proveedores configurados.
    Proveedores,
    /// Los escalones de una cadena.
    Cadena,
}

/// Las referencias de las filas navegables, **una lista por cada lista de filas**.
///
/// No es un vector compartido, y el motivo es un fallo que costó una tarde: los índices de una
/// lista y de otra empiezan los dos en cero, así que con un solo vector la fila 0 de los
/// proveedores y la fila 0 de las cadenas eran **la misma** `ElementRef`. El toolkit lo rechaza
/// al construir la declaración —«element reference declared more than once»— y aborta antes de
/// pintar nada, así que la ventana no abría y no decía por qué. Un campo por lista hace que
/// confundirlas no compile.
#[derive(Default)]
struct RefsFilas {
    /// Los proveedores configurados, en el orden en que se pintan.
    proveedores: Vec<ElementRef<Border>>,
    /// Los escalones de todas las cadenas, en el orden en que se pintan.
    cadena: Vec<ElementRef<Border>>,
}

impl RefsFilas {
    fn de(&self, lista: Lista) -> &Vec<ElementRef<Border>> {
        match lista {
            Lista::Proveedores => &self.proveedores,
            Lista::Cadena => &self.cadena,
        }
    }

    fn de_mut(&mut self, lista: Lista) -> &mut Vec<ElementRef<Border>> {
        match lista {
            Lista::Proveedores => &mut self.proveedores,
            Lista::Cadena => &mut self.cadena,
        }
    }

    /// Las vacía todas: las filas se reconstruyen en cada repintado y una referencia vieja
    /// apuntaría a un control que ya no está.
    fn limpiar(&mut self) {
        self.proveedores.clear();
        self.cadena.clear();
    }
}

/// El resultado de probar una conexión, sin texto: lo que cruzó desde el hilo.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ResultadoDePrueba {
    /// Contestó, y lista estos modelos.
    Bien(usize),
    /// No contestó, por este motivo en palabras.
    Mal(String),
}

/// Lo que un trabajo de descarga cuenta mientras va.
///
/// Es `Send` a propósito —todo son datos propios y ninguna referencia—: estos avisos viajan
/// desde el hilo que descarga hasta la ventana, y con un `Rc` dentro no compilaría.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Aviso {
    /// Empieza, con el total si el servidor lo dice.
    Empezando(Option<u64>),
    /// Van estos bytes.
    Avance(u64, Option<u64>),
    /// Se está descomprimiendo.
    Descomprimiendo,
    /// Terminó bien.
    Terminado,
    /// Falló, con el motivo en palabras.
    Fallo(String),
}

impl Aviso {
    /// El porcentaje se calcula solo si el total se conoce: inventarlo cuando no se sabe sería
    /// mentir en la barra y en el anuncio del lector de pantalla.
    fn texto(&self, e: &Etiquetas) -> String {
        match self {
            // Con porcentaje se dice cuánto falta; sin él, solo que empezó. El porcentaje es
            // el dato que necesita quien no ve la barra.
            Self::Avance(_, _) => textos_con_porcentaje(
                &e.ffmpeg_progreso,
                self.porcentaje().unwrap_or(0.0).round() as u32,
            ),
            Self::Empezando(_) => textos_con_porcentaje(&e.ffmpeg_progreso, 0),
            Self::Descomprimiendo => e.ffmpeg_descomprimiendo.clone(),
            Self::Terminado => e.ffmpeg_terminado.clone(),
            Self::Fallo(motivo) => motivo.clone(),
        }
    }

    /// El porcentaje de avance, de 0 a 100, si se puede saber.
    fn porcentaje(&self) -> Option<f64> {
        match self {
            Self::Avance(hechos, Some(total)) if *total > 0 => {
                Some((*hechos as f64 / *total as f64) * 100.0)
            }
            _ => None,
        }
    }
}

/// Lo que hay escrito en el formulario, que todavía no es configuración.
#[derive(Debug, Clone)]
struct Formulario {
    id: String,
    nombre: String,
    url: String,
    credencial: String,
    /// La clave de API que se está escribiendo, antes de guardarla.
    clave: String,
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
    /// El proveedor cuya eliminación se está confirmando.
    ///
    /// Es el estado que abre el diálogo: mientras haya un identificador, el diálogo está
    /// abierto. Así el diálogo no guarda estado propio y no puede quedarse descuadrado con la
    /// lista.
    confirmando_borrado: Option<String>,
    /// Si hay una comprobación de conexión en curso.
    ///
    /// Sirve para deshabilitar el botón mientras dura: dos peticiones seguidas por impaciencia
    /// solo gastan cuota y ensucian la región viva.
    probando: bool,
    /// El resultado de la última prueba de conexión, para enseñarlo **junto al botón**.
    ///
    /// No basta con la línea de estado de la ventana: el usuario pulsa aquí y tiene que oír la
    /// respuesta aquí. La línea de estado sigue anunciándolo también, pero el texto pegado al
    /// botón es lo que se lee al volver a él con el tabulador.
    resultado_prueba: String,
    /// Si la última prueba falló, para el sufijo del botón.
    prueba_fallida: bool,
    /// La sección elegida en el sidebar.
    ///
    /// Se guarda como cadena y no como enumerado porque viaja así desde el control: la etiqueta
    /// del ítem es lo que `NavigationView` devuelve al cambiar de selección.
    seccion: String,
    /// La ruta del motor que el usuario ha escrito o elegido.
    ruta_motor: String,
    /// Lo que va diciendo la descarga de FFmpeg.
    aviso_ffmpeg: Aviso,
    /// El modelo que se está descargando, si hay alguno.
    modelo_en_curso: Option<String>,
    /// El modelo elegido en el desplegable.
    ///
    /// Es un índice y no un id porque el desplegable devuelve posiciones: guardar el índice evita
    /// tener que buscar el id cada vez, y el catálogo no cambia en caliente.
    modelo_elegido: usize,
    /// El modelo cuya eliminación se está confirmando, si hay alguna.
    ///
    /// Como en los proveedores: el estado **es** el diálogo, así que no puede quedarse
    /// descuadrado con la lista.
    modelo_confirmando: Option<String>,
    /// Lo que va diciendo esa descarga.
    aviso_modelo: Aviso,
    /// El porcentaje que escribe el hilo de descarga y lee el latido.
    ///
    /// Es un atómico y no un mensaje porque el mensaje tendría que cruzar de hilo, y el canal
    /// de esta ventana no es `Send`. El hilo escribe, el latido lee, y la ventana se entera
    /// por su propio hilo: nadie toca la interfaz desde fuera.
    progreso: Arc<AtomicU32>,
    /// El total de la descarga en curso, si el servidor lo dijo.
    total_descarga: Option<u64>,
    /// Referencias a los tres rótulos de sección, para poder **llevar el foco** a uno cuando el
    /// usuario salta con Ctrl+1/2/3. Sin esto se anunciaría la sección y el foco se quedaría
    /// donde estaba, que es peor que no hacer nada: el lector diría «sección 2» y el cursor
    /// seguiría en la 1.
    refs_secciones: [ElementRef<TextBox>; 3],
    /// Las dos secciones de la página de componentes, para Ctrl+1 y Ctrl+2.
    refs_secciones_componentes: [ElementRef<TextBox>; 2],
    /// Una referencia por fila navegable, para poder moverle el foco desde el manejador de las
    /// flechas. Se rehacen en cada repintado porque las filas se reconstruyen enteras.
    ///
    /// **Una lista por vector**, y no un vector compartido: los índices de una lista y de otra
    /// empiezan los dos en cero, así que con un solo vector la fila 0 de los proveedores y la
    /// fila 0 de las cadenas serían *la misma* `ElementRef`, y el toolkit lo rechaza con
    /// «element reference declared more than once» y aborta antes de pintar nada. El usuario ve
    /// que la ventana no abre.
    refs_filas: RefCell<RefsFilas>,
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
                clave: String::new(),
                tipo: 0,
                dialecto: 0,
                capacidades: vec![false; capacidades_ofrecidas().len()],
            },
            mensaje: String::new(),
            confirmando_borrado: None,
            probando: false,
            resultado_prueba: String::new(),
            prueba_fallida: false,
            // Se empieza por la primera sección, que es la que el sidebar marca como elegida.
            seccion: "servicio".to_string(),
            // El campo arranca vacío y con su ayuda a la vista. Rellenarlo con lo que la
            // aplicación encuentre por su cuenta pediría que esta ventana dependiera del
            // descubridor del motor, y esa dependencia arrastra medio crate antiguo por un
            // solo dato; el día que el descubridor viva en un sitio ligero, se enlaza aquí.
            ruta_motor: String::new(),
            aviso_ffmpeg: Aviso::Terminado,
            modelo_en_curso: None,
            modelo_elegido: 0,
            modelo_confirmando: None,
            aviso_modelo: Aviso::Terminado,
            progreso: Arc::new(AtomicU32::new(0)),
            total_descarga: None,
            refs_secciones: [ElementRef::new(), ElementRef::new(), ElementRef::new()],
            refs_secciones_componentes: [ElementRef::new(), ElementRef::new()],
            refs_filas: RefCell::new(RefsFilas::default()),
        }
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::IrASeccion(numero) => {
                // Se lleva el foco **al rótulo de la sección**, y solo si se pudo mover se
                // anuncia: decir «sección 2» con el foco todavía en la 1 sería mentir, y el
                // usuario siguiente que pulse Tab seguiría donde estaba.
                if let Some(referencia) = self.refs_secciones.get(numero)
                    && referencia.request_focus()
                {
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    let titulo = [&e.seccion_alta, &e.seccion_proveedores, &e.seccion_cadenas]
                        .get(numero)
                        .map_or("", |cadena| cadena.as_str());
                    self.mensaje = textos_con(
                        &i18n::textos(self.ajustes.idioma()).text("settings-section-announce"),
                        "{ $section }",
                        titulo,
                    );
                }
            }
            Message::IrASeccionComponentes(numero) => {
                // Mismo contrato que en el servicio: se lleva el foco al rótulo y solo entonces
                // se anuncia. Al revés sería mentir, porque el lector diría «sección 2» con el
                // foco todavía en la 1.
                if let Some(referencia) = self.refs_secciones_componentes.get(numero)
                    && referencia.request_focus()
                {
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    let titulo = [&e.seccion_ffmpeg, &e.seccion_modelos]
                        .get(numero)
                        .map_or("", |cadena| cadena.as_str());
                    self.mensaje = textos_con(
                        &i18n::textos(self.ajustes.idioma()).text("settings-section-announce"),
                        "{ $section }",
                        titulo,
                    );
                }
            }
            Message::MoverFoco(lista, posicion, salto) => {
                // El destino se calcula aquí y no en el cierre de la flecha porque el número de
                // filas cambia con cada repintado: un destino fijo se quedaría obsoleto en cuanto
                // se diera de alta o se quitara un proveedor.
                let refs = self.refs_filas.borrow();
                let filas = refs.de(lista);
                let cuantas = filas.len();
                if cuantas == 0 {
                    return;
                }
                let destino = if salto == isize::MIN {
                    0
                } else if salto == isize::MAX {
                    cuantas - 1
                } else {
                    let actual = posicion as isize;
                    (actual + salto).clamp(0, cuantas as isize - 1) as usize
                };
                // Se pide el foco; el anuncio llega solo, porque la fila lo pide al recibirlo.
                if let Some(referencia) = filas.get(destino) {
                    let _ = referencia.request_focus();
                }
            }
            Message::FilaEnfocada(lista, posicion) => {
                // Se anuncia **la fila que acaba de recibir el foco**, con su nombre y su
                // posición. Es lo que hace que moverse con las flechas no sea silencioso: el
                // foco se mueve solo, y un lector no lo anuncia por su cuenta al moverse sin
                // cambiar de control de otra forma.
                let textos = i18n::textos(self.ajustes.idioma());
                let vista = vista::componer(&self.ajustes);
                let (nombre, cuantos) = match lista {
                    Lista::Proveedores => (
                        vista
                            .proveedores
                            .get(posicion)
                            .map(|fila| fila.nombre.clone())
                            .unwrap_or_default(),
                        vista.proveedores.len(),
                    ),
                    Lista::Cadena => {
                        // Los escalones de todas las cadenas, en el orden en que se pintan: la
                        // posición que llega es la de esa lista completa.
                        let escalones: Vec<&String> = vista
                            .cadenas
                            .iter()
                            .flat_map(|seccion| seccion.escalones.iter())
                            .collect();
                        (
                            escalones
                                .get(posicion)
                                .map(|nombre| (*nombre).clone())
                                .unwrap_or_default(),
                            escalones.len(),
                        )
                    }
                };
                if cuantos > 0 {
                    // Forma de rótulo: el recuento no arrastra concordancia en ningún idioma.
                    // «{ $name } ({ $position } de { $total })» se sustituye en un solo paso por
                    // el nombre y los dos números, sin componer frases a trozos.
                    let mut anuncio = textos_con(
                        &textos.text("settings-row-position"),
                        "{ $position }",
                        &(posicion + 1).to_string(),
                    );
                    anuncio = textos_con(&anuncio, "{ $total }", &cuantos.to_string());
                    anuncio = textos_con(&anuncio, "{ $name }", &nombre);
                    self.mensaje = anuncio;
                }
            }
            // Al escribir en el formulario, se comprueba si el botón de alta **acaba de**
            // habilitarse o deshabilitarse, y solo en ese cambio se anuncia. Anunciar en cada
            // pulsación sería insoportable: repetiría «disponible» con cada letra.
            Message::EditId(texto) => {
                self.campo_editado(|formulario| formulario.id = texto.to_string())
            }
            Message::EditNombre(texto) => {
                self.campo_editado(|formulario| formulario.nombre = texto.to_string());
            }
            Message::EditUrl(texto) => {
                self.campo_editado(|formulario| formulario.url = texto.to_string());
            }
            Message::EditCredencial(texto) => {
                self.campo_editado(|formulario| formulario.credencial = texto.to_string());
            }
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
            Message::PedirQuitar(id, nombre) => {
                // Se anuncia el estado y qué se puede hacer: quien no ve la pantalla tiene que
                // saber que la fila cambió, y que hay un «sí» y un «no».
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = format!("{} {nombre}. {} / {}.", e.quitar, e.borrar_si, e.borrar_no);
                self.confirmando_borrado = Some(id);
            }
            Message::RespuestaDeBorrado(confirmado) => {
                if let Some(id) = self.confirmando_borrado.take()
                    && confirmado
                {
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    if let Some(id) = ultra_ai_config::ProviderId::new(id) {
                        self.ajustes.quitar_proveedor(&id);
                        self.mensaje = e.proveedor_quitado.clone();
                    }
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
            Message::ComprobarFfmpeg => {
                // Si ya está, no hay nada que descargar y se dice sin más: el botón sirve para
                // las dos cosas y no tiene por qué bajar nada para contestar eso.
                if ultra_tools::ffmpeg::esta_instalado() {
                    self.aviso_ffmpeg = Aviso::Terminado;
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    self.mensaje = match ultra_tools::ffmpeg::ffmpeg_instalado() {
                        Ok(ruta) => {
                            textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string())
                        }
                        Err(error) => error.to_string(),
                    };
                } else {
                    // La descarga va en el conjunto de tareas de la ventana y no en un hilo
                    // suelto: así se cancela al cerrarla, y un cierre a mitad de descarga no
                    // deja un proceso escribiendo en el disco de nadie.
                    self.aviso_ffmpeg = Aviso::Empezando(None);
                    self.progreso.store(0, Ordering::Relaxed);
                    let progreso = Arc::clone(&self.progreso);
                    self.total_descarga = None;
                    context.spawn_background(move |_| {
                        let resultado = ultra_tools::ffmpeg::instalar(&mut |aviso| {
                            // El hilo de descarga solo escribe un número. No toca la
                            // interfaz ni manda mensajes: la ventana se entera por su
                            // latido, en su propio hilo.
                            if let ultra_tools::ffmpeg::Progreso::Avance { hechos, total } = aviso
                                && let Some(total) = total
                                && total > 0
                            {
                                let porcentaje = (hechos * 100 / total) as u32;
                                progreso.store(porcentaje.min(100), Ordering::Relaxed);
                            }
                        });
                        match resultado {
                            Ok(_) => Message::AvisoFfmpeg(Aviso::Terminado),
                            Err(error) => Message::AvisoFfmpeg(Aviso::Fallo(error.to_string())),
                        }
                    });
                    // El latido se arma ya: tardará un cuarto de segundo, y lo que hace es
                    // leer el porcentaje y volver a armarse mientras la descarga siga.
                    self.latir(context);
                }
            }
            Message::AvisoFfmpeg(aviso) => {
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = aviso.texto(&e);
                self.aviso_ffmpeg = aviso;
            }
            Message::ProbarConexion => {
                // Una segunda pulsación mientras la primera prueba está en curso no hace nada.
                // Se ignora aquí y no deshabilitando el botón, que le quitaba el foco.
                if self.probando {
                    return;
                }
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let base = self.formulario.url.clone();
                // La clave que se va a probar es la que se está escribiendo, y si no hay, la
                // que esté guardada para ese proveedor: probar con la que hay es lo útil.
                let escrita = self.formulario.clave.clone();
                self.probando = true;
                self.resultado_prueba = e.probando.clone();
                self.mensaje = e.probando.clone();
                context.spawn_background(move |_| {
                    let clave = if escrita.trim().is_empty() {
                        None
                    } else {
                        Some(crate::llavero::Clave::nueva(escrita))
                    };
                    // El hilo devuelve **datos**: el traductor no cruza de hilo.
                    let resultado = match crate::probar::conexion(&base, clave.as_ref()) {
                        Ok(cuantos) => ResultadoDePrueba::Bien(cuantos),
                        Err(motivo) => ResultadoDePrueba::Mal(motivo),
                    };
                    Message::RespuestaDePrueba(resultado)
                });
            }
            Message::RespuestaDePrueba(resultado) => {
                self.probando = false;
                // El texto se compone **aquí**, con `format` y sus argumentos: con `text`
                // el hueco se queda escrito —`{$count}`— porque Fluent solo interpola si le
                // llegan argumentos. Es la forma que usa el resto del proyecto.
                let textos = i18n::textos(self.ajustes.idioma());
                // El indicador se lee **antes** de mover el resultado: después ya no está.
                self.prueba_fallida = matches!(resultado, ResultadoDePrueba::Mal(_));
                let texto = match resultado {
                    ResultadoDePrueba::Bien(cuantos) => {
                        let cuantos = cuantos.to_string();
                        textos.format("settings-connection-ok", &[("count", Arg::Text(&cuantos))])
                    }
                    ResultadoDePrueba::Mal(motivo) => textos.format(
                        "settings-connection-error",
                        &[("reason", Arg::Text(&motivo))],
                    ),
                };
                self.resultado_prueba = texto.clone();
                // A la región viva y **sin tocar el foco**: quien está escribiendo el formulario
                // no debe perder el sitio por una comprobación que él mismo pidió.
                self.mensaje = texto;
            }
            Message::CambiarSeccion(seccion) => {
                // Se anuncia el cambio: sin esto, quien no ve la pantalla sabe que pulsó pero
                // no qué apareció. La región viva es la misma de la línea de estado.
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = if seccion == "componentes" {
                    e.locales.clone()
                } else {
                    e.proveedores.clone()
                };
                self.seccion = seccion;
            }
            Message::EditClave(texto) => self.formulario.clave = texto,
            Message::GuardarClave => {
                let proveedor = self.formulario.id.trim();
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                if proveedor.is_empty() {
                    // Sin identificador no hay cuenta donde guardar: se dice en vez de guardarlo
                    // en una entrada sin nombre que nadie encontraría después.
                    self.mensaje = e.ffmpeg_no_encontrado.clone();
                } else if self.formulario.clave.trim().is_empty() {
                    self.mensaje = e.clave_borrar.clone();
                } else {
                    let clave = crate::llavero::Clave::nueva(self.formulario.clave.trim());
                    match crate::llavero::guardar(proveedor, &clave) {
                        Ok(()) => {
                            self.mensaje = e.clave_guardada.clone();
                            // Se vacía el campo en cuanto se guarda: dejarlo escrito mantiene
                            // la clave en memoria y en pantalla sin necesidad.
                            self.formulario.clave.clear();
                        }
                        Err(motivo) => self.mensaje = motivo,
                    }
                }
            }
            Message::EditarRutaMotor(texto) => self.ruta_motor = texto.to_string(),
            Message::ExaminarMotor => {
                if let Some(ruta) = crate::examinar::elegir_ejecutable(
                    &etiquetas(&i18n::textos(self.ajustes.idioma())).motor_examinar_titulo,
                    &self.ruta_motor,
                ) {
                    self.ruta_motor = ruta.display().to_string();
                }
            }
            Message::ElegirModelo(indice) => {
                if let Some(indice) = indice {
                    self.modelo_elegido = indice;
                    // Al cambiar de modelo se anuncia su estado, que es lo que el usuario
                    // necesita saber para decidir: si ya está, o si hay que bajarlo.
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    let anuncio = self.estado_modelo_texto(&e, indice);
                    self.mensaje = anuncio;
                }
            }
            Message::PedirBorrarModelo(id) => {
                // Se pide confirmación en la propia fila, como en los proveedores: borrar un
                // modelo cuesta una descarga entera, así que no puede ser un clic sin más.
                self.modelo_confirmando = Some(id);
            }
            Message::RespuestaDeBorradoModelo(confirmado) => {
                if let Some(id) = self.modelo_confirmando.take()
                    && confirmado
                {
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    self.mensaje = match ultra_tools::modelos::borrar(&id) {
                        Ok(()) => {
                            textos_con(&e.modelo_borrado, "{ $name }", &self.nombre_del_modelo(&id))
                        }
                        // El error distingue dos casos y aquí se dice cuál: «ya no estaba» no es
                        // un fallo del usuario ni del disco, y decir «no se pudo borrar» a secas
                        // mandaría a mirar permisos cuando no hacía falta.
                        Err(ultra_tools::modelos::ErrorAlBorrar::NoExiste) => {
                            textos_con(&e.modelo_borrado, "{ $name }", &self.nombre_del_modelo(&id))
                        }
                        Err(fallo) => {
                            textos_con(&e.modelo_no_borrado, "{ $reason }", &fallo.to_string())
                        }
                    };
                }
            }
            Message::DescargarModelo(id) => {
                self.modelo_en_curso = Some(id.clone());
                self.aviso_modelo = Aviso::Empezando(None);
                let id_trabajo = id.clone();
                self.progreso.store(0, Ordering::Relaxed);
                let progreso = Arc::clone(&self.progreso);
                self.total_descarga = None;
                context.spawn_background(move |_| {
                    let resultado = ultra_tools::modelos::descargar(&id_trabajo, &mut |aviso| {
                        if let ultra_tools::ffmpeg::Progreso::Avance { hechos, total } = aviso
                            && let Some(total) = total
                            && total > 0
                        {
                            let porcentaje = (hechos * 100 / total) as u32;
                            progreso.store(porcentaje.min(100), Ordering::Relaxed);
                        }
                    });
                    let final_aviso = match resultado {
                        Ok(_) => Aviso::Terminado,
                        Err(error) => Aviso::Fallo(error.to_string()),
                    };
                    Message::AvisoModelo(id_trabajo, final_aviso)
                });
                self.latir(context);
            }
            Message::Latido => {
                // Se lee el atómico en el hilo de la ventana y se actualiza el estado, que es
                // de donde salen **a la vez** la barra y el texto que se anuncia.
                let porcentaje = self.progreso.load(Ordering::Relaxed);
                let en_marcha = matches!(
                    self.aviso_ffmpeg,
                    Aviso::Empezando(_) | Aviso::Avance(_, _) | Aviso::Descomprimiendo
                );
                if en_marcha {
                    // Al llegar al 100 % la descarga ha terminado y empieza a descomprimir,
                    // que también tarda y también hay que contar: si no, el usuario ve el
                    // 100 % quieto y cree que se ha colgado.
                    self.aviso_ffmpeg = if porcentaje >= 100 {
                        Aviso::Descomprimiendo
                    } else {
                        Aviso::Avance(porcentaje as u64, Some(100))
                    };
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    self.mensaje = self.aviso_ffmpeg.texto(&e);
                    self.latir(context);
                } else if self.modelo_en_curso.is_some() {
                    // **Lo mismo para los modelos, y esto faltaba.** El latido solo miraba a
                    // FFmpeg, así que la descarga de un modelo no actualizaba su aviso: la barra
                    // se quedaba en cero y el texto no decía ningún porcentaje hasta el final.
                    // El aviso se reconstruye desde el atómico, que es lo único que el hilo de
                    // descarga escribe.
                    self.aviso_modelo = if porcentaje >= 100 {
                        Aviso::Descomprimiendo
                    } else {
                        Aviso::Avance(porcentaje as u64, Some(100))
                    };
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    self.mensaje = self.estado_modelo_texto(&e, self.modelo_elegido);
                    self.latir(context);
                }
            }
            Message::AvisoModelo(id, aviso) => {
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = aviso.texto(&e);
                self.aviso_modelo = aviso;
                // Al terminar se suelta el modelo en curso para que la lista deje de enseñar
                // su barra: la descarga ya no está pasando.
                if !matches!(self.aviso_modelo, Aviso::Empezando(_) | Aviso::Avance(_, _)) {
                    self.modelo_en_curso = None;
                }
                let _ = id;
            }
        }
    }

    // La vista se construye acumulando piezas en varios vectores, uno por sección: el aviso de
    // «push inmediatamente después de crear» no aplica a una construcción larga partida en
    // trozos, y convertirlo en literales haría ilegible el orden de la ventana.
    #[allow(clippy::vec_init_then_push)]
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

        // Las referencias de fila se rehacen enteras en cada repintado: las filas se
        // reconstruyen y una referencia vieja apuntaría a un control que ya no está. Sin esto,
        // las flechas llevarían el foco a una fila que ya no existe, o a la equivocada.
        self.refs_filas.borrow_mut().limpiar();

        // El idioma, con el nombre accesible que ya usa la ventana de subtítulos: dice qué
        // es el control y cuál está puesto. El título de la ventana no serviría para eso.
        let idioma_actual = self.ajustes.idioma().native_name().to_string();
        let nombre_del_idioma = textos.format(
            "language-announce",
            &[("language", Arg::Text(&idioma_actual))],
        );
        piezas.push(texto_que_se_oye(nombre_del_idioma.clone()).into());
        piezas.push(
            ComboBox::new()
                .automation_name(nombre_del_idioma)
                .items_source(vista.idiomas.clone())
                .selected_index(Some(vista.idioma))
                .on_selection_changed(context.callback(Message::ElegirIdioma))
                .into(),
        );

        // ── Sección 1: el formulario de alta ────────────────────────────────
        piezas.push(
            texto_que_se_oye(e.seccion_alta.clone())
                .element_ref(&self.refs_secciones[0])
                .into(),
        );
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
                    texto_que_se_oye(e.proveedor.clone()),
                    TextBox::new()
                        .header(e.identificador.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.identificador))
                        .text(self.formulario.id.clone())
                        .on_text_changed(
                            context.callback(|texto: Rc<str>| Message::EditId(texto.to_string())),
                        ),
                    TextBox::new()
                        .header(e.nombre.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.nombre))
                        .text(self.formulario.nombre.clone())
                        .on_text_changed(
                            context
                                .callback(|texto: Rc<str>| Message::EditNombre(texto.to_string())),
                        ),
                    TextBox::new()
                        .header(e.direccion.clone())
                        .automation_name(format!("{}: {}", e.proveedor, e.direccion))
                        .text(self.formulario.url.clone())
                        .on_text_changed(
                            context.callback(|texto: Rc<str>| Message::EditUrl(texto.to_string())),
                        ),
                    ComboBox::new()
                        .automation_name(e.tipo_credencial.clone())
                        .items_source(e.tipos.to_vec())
                        .selected_index(Some(self.formulario.tipo))
                        .on_selection_changed(context.callback(Message::CambiarTipo)),
                    TextBox::new()
                        .header(e.nombre_credencial.clone())
                        .automation_name(e.nombre_credencial.clone())
                        .text(self.formulario.credencial.clone())
                        .on_text_changed(
                            context.callback(|texto: Rc<str>| {
                                Message::EditCredencial(texto.to_string())
                            }),
                        ),
                    // La clave de API.
                    //
                    // Va en un `PasswordBox` y no en una caja de texto: el valor no se enseña
                    // en claro ni un instante, ni siquiera al escribirlo.
                    //
                    // Y si la variable de entorno existe, se dice y no se deja editar:
                    // sobrescribirla desde aquí dejaría al servicio con una clave que quien
                    // administra el equipo no puso.
                    {
                        let estado = crate::llavero::estado(self.formulario.id.trim());
                        let mut piezas_clave: Vec<View> = Vec::new();
                        if let Some(variable) = estado.variable.clone() {
                            piezas_clave.push(
                                texto_que_se_oye(textos_con(
                                    &e.clave_del_entorno,
                                    "{ $name }",
                                    &variable,
                                ))
                                .into(),
                            );
                        } else {
                            piezas_clave.push(
                                PasswordBox::new()
                                    .header(e.clave.clone())
                                    .automation_name(e.clave.clone())
                                    .password(self.formulario.clave.clone())
                                    .on_password_changed(context.callback(|texto: Rc<str>| {
                                        Message::EditClave(texto.to_string())
                                    }))
                                    .into(),
                            );
                            piezas_clave.push(
                                Button::new()
                                    .automation_name(e.clave_guardar.clone())
                                    .content(e.clave_guardar.clone())
                                    .on_click(context.message(Message::GuardarClave))
                                    .into(),
                            );
                        }
                        // Un panel para las piezas de la clave: el campo y su botón, o solo el
                        // aviso. Reactor quiere un `View` y no una lista.
                        StackPanel::new().spacing(6.0).children(piezas_clave)
                    },
                    // El botón de probar la conexión, con su resultado debajo.
                    // Las piezas de la prueba se recogen en una lista para poder **omitir el
                    // resultado mientras no haya ninguno**: un control con el nombre vacío es
                    // un objeto mudo que el lector anuncia sin decir nada, y sacarlo del
                    // recorrido no se puede —el toolkit no expone la propiedad de tabulación
                    // en los botones— así que se hace lo equivalente: no crearlo.
                    StackPanel::new().spacing(6.0).children({
                        // **No se deshabilita, y no es un descuido.** En XAML, deshabilitar el
                        // control que tiene el foco hace que el foco se vaya al siguiente
                        // enfocable: aquí, el desplegable de dialecto. Eso era exactamente lo
                        // que se veía al pulsar. La protección contra dobles pulsaciones va en
                        // el manejador.
                        //
                        // El nombre lleva un **sufijo corto**, no el resultado entero: repetir
                        // aquí las once palabras de «conexión correcta: 11 modelos disponibles»
                        // hacía que el lector dijera dos veces lo mismo al recorrer la pareja.
                        let probar_boton = Button::new()
                            .automation_name(if self.resultado_prueba.is_empty() {
                                e.probar.clone()
                            } else if self.prueba_fallida {
                                format!("{}. {}", e.probar, e.prueba_fallida)
                            } else {
                                format!("{}. {}", e.probar, e.prueba_completada)
                            })
                            .content(e.probar.clone())
                            .on_click(context.message(Message::ProbarConexion));
                        let mut piezas_prueba: Vec<View> = vec![probar_boton.into()];
                        // El resultado, **aquí mismo**: es donde está el usuario cuando
                        // pulsa, y una respuesta que aparece al otro extremo de la
                        // ventana no se encuentra. Va en su propia región viva para que
                        // se anuncie al cambiar, sin mover el foco.
                        // Un `TextBlock` **no se puede hacer enfocable** —no tiene la
                        // propiedad de tabulación—, así que el tabulador saltaba por encima del
                        // resultado. Se usa `texto_que_se_oye`, que da un `TextBox` de solo
                        // lectura: enfocable por naturaleza, y el lector lo anuncia como «texto de
                        // solo lectura» y no como «botón».
                        //
                        // Y ya no tiene caja: cuando se probó esto se dejó escrito que `TextBox`
                        // «no expone relleno ni borde» y que el precio era verlo como una caja. Era
                        // falso: los expone los cuatro, y con ellos a cero se ve como el texto
                        // plano que es. El comentario se quedó ahí y el aspecto también.
                        if !self.resultado_prueba.is_empty() {
                            piezas_prueba.push(
                                texto_que_se_oye(self.resultado_prueba.clone())
                                    .automation_live_setting(AutomationLiveSetting::Polite)
                                    .into(),
                            );
                        }
                        piezas_prueba
                    }),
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
                    // El botón está **deshabilitado hasta que el formulario está completo**, y
                    // el nombre accesible lo dice: un botón apagado sin explicación deja al
                    // usuario pulsando sin saber qué falta.
                    //
                    // El atajo Ctrl+Enter lleva aquí desde cualquier campo del formulario, que
                    // es lo que hace que no haya que tabular hasta el botón.
                    Button::new()
                        .is_enabled(self.alta_disponible())
                        .automation_name(if self.alta_disponible() {
                            format!("{}. {}", e.alta, e.alta_disponible)
                        } else {
                            format!("{}. {}", e.alta, e.alta_pendiente)
                        })
                        .content(e.alta.clone())
                        .key_accelerators(KeyAccelerators::new([KeyAccelerator::new(
                            AcceleratorKey::Enter,
                            AcceleratorModifiers::Control,
                            context.message(Message::Alta),
                        )]))
                        .on_click(context.message(Message::Alta)),
                ))
                .into(),
        );

        // ── Sección 2: los proveedores configurados ─────────────────────────
        //
        // El rótulo es el numerado, no el suelto: el número es lo que permite decir «sección 2
        // de 3» al ciclar, y sin él el lector anuncia tres títulos sin jerarquía.
        piezas.push(
            texto_que_se_oye(e.seccion_proveedores.clone())
                .element_ref(&self.refs_secciones[1])
                .into(),
        );
        let total_proveedores = vista.proveedores.len();
        for (indice, fila) in vista.proveedores.iter().enumerate() {
            // La posición va **dentro del nombre accesible** porque el toolkit no expone las
            // propiedades de conjunto: sin ella, el lector dice «Editar» varias veces sin
            // decir de cuál, y no hay forma de saber cuántos proveedores hay.
            let posicion = format!("{}/{total_proveedores}", indice + 1);
            let estado = match (&fila.detalle, fila.listo) {
                (_, true) => e.listo.clone(),
                (Some(detalle), false) => no_disponible(&textos, detalle),
                // Sin motivo no se puede decir más, y decir menos sería mentir.
                (None, false) => no_disponible(&textos, &e.listo),
            };
            // El texto de la fila no se empuja suelto: va **dentro** del borde navegable, junto
            // con sus botones, para que la fila sea una unidad y no dos controles sueltos.
            let texto_fila: View =
                texto_que_se_oye(format!("{} — {} — {estado}", fila.nombre, fila.donde)).into();
            // Si esta fila está esperando confirmación, en su lugar van dos botones.
            //
            // La confirmación es **inline y no un diálogo** porque el toolkit de esta revisión
            // no deja montar `ContentDialog` —no se convierte en `View` y `window_frame` no
            // tiene ranura para capas—. Un botón que no hace nada es peor que uno que
            // pregunta, así que se pregunta aquí mismo.
            //
            // **El orden de añadido importa y no es el que parece**: el foco cae en el último
            // botón, así que «No» va al final. Está explicado donde se añaden, con lo que se
            // midió.
            let esperando = self.confirmando_borrado.as_deref() == Some(fila.id.as_str());
            let botones: View = if esperando {
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        // **«Sí» se añade primero y «No» después, y es a propósito.**
                        //
                        // Medido con NVDA: en esta revisión del toolkit el foco cae en el
                        // **último** botón añadido, no en el primero. Con «No» añadido
                        // primero —que era lo natural de leer— el foco quedaba en «Sí,
                        // eliminar», y un Enter por inercia borraba. Poner «No» al final
                        // es lo único que garantiza que el foco caiga en el seguro.
                        //
                        // El precio: visualmente «Sí» queda a la izquierda. Se acepta y
                        // se documenta, porque el toolkit no ofrece `TabIndex` ni
                        // `IsDefault` —solo `IsTabStop`, que es un booleano— y no hay
                        // forma de separar el orden visual del de tabulación.
                        Button::new()
                            .automation_name(format!(
                                "confirmar eliminación del proveedor {}",
                                fila.nombre
                            ))
                            .content(e.borrar_si.clone())
                            .on_click(context.message(Message::RespuestaDeBorrado(true))),
                        Button::new()
                            .automation_name(format!(
                                "cancelar eliminación del proveedor {}",
                                fila.nombre
                            ))
                            .content(e.borrar_no.clone())
                            .on_click(context.message(Message::RespuestaDeBorrado(false))),
                    ))
                    .into()
            } else {
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        Button::new()
                            .automation_name(format!(
                                "editar el proveedor {} ({posicion})",
                                fila.nombre
                            ))
                            .content(e.editar.clone())
                            .on_click(context.message(Message::Editar(fila.id.clone()))),
                        Button::new()
                            .automation_name(format!(
                                "quitar el proveedor {} ({posicion})",
                                fila.nombre
                            ))
                            .content(e.quitar.clone())
                            .on_click(context.message(Message::PedirQuitar(
                                fila.id.clone(),
                                fila.nombre.clone(),
                            ))),
                    ))
                    .into()
            };

            // La fila entera, navegable: el foco entra en ella con las flechas y sus botones se
            // alcanzan con Tab.
            // La referencia de cada fila se crea **una vez** y se guarda por índice; el ayudante
            // la recibe prestada. `ElementRef` no se clona, así que no puede viajar por valor.
            let mut refs = self.refs_filas.borrow_mut();
            let refs = refs.de_mut(Lista::Proveedores);
            while refs.len() <= indice {
                refs.push(ElementRef::new());
            }
            let referencia = &refs[indice];
            piezas.push(
                fila_navegable(
                    StackPanel::new()
                        .spacing(4.0)
                        .children([texto_fila, botones])
                        .into(),
                    format!("{} ({}/{total_proveedores})", fila.nombre, indice + 1),
                    context,
                    Lista::Proveedores,
                    indice,
                    referencia,
                )
                .into(),
            );
        }

        // ── Sección 3: las cadenas por capacidad ────────────────────────────
        //
        // Una sección por capacidad, incluidas las que no tienen cadena: es como se ve lo
        // que falta, en vez de solo lo que hay.
        piezas.push(
            texto_que_se_oye(e.seccion_cadenas.clone())
                .element_ref(&self.refs_secciones[2])
                .into(),
        );
        // Las filas de todas las cadenas comparten el vector de referencias, así que el índice
        // tiene que ser corrido y no reiniciarse en cada sección.
        let mut total_filas_cadena = 0usize;
        for seccion in &vista.cadenas {
            piezas.push(texto_que_se_oye(seccion.capacidad.clone()).into());
            if !seccion.enrutable {
                piezas.push(texto_que_se_oye(e.sin_cadena.clone()).into());
            }
            for (posicion, proveedor) in seccion.escalones.iter().enumerate() {
                let capacidad = seccion.capacidad.clone();
                let texto_escalon: View =
                    texto_que_se_oye(format!("{}. {proveedor}", posicion + 1)).into();
                let botones_escalon: View = StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        Button::new()
                            .automation_name(format!("subir {proveedor} en {capacidad}"))
                            .content(e.subir.clone())
                            .on_click(context.message(Message::Escalon(Accion::SubirEscalon {
                                capacidad: capacidad.clone(),
                                posicion,
                            }))),
                        Button::new()
                            .automation_name(format!("bajar {proveedor} en {capacidad}"))
                            .content(e.bajar.clone())
                            .on_click(context.message(Message::Escalon(Accion::BajarEscalon {
                                capacidad: capacidad.clone(),
                                posicion,
                            }))),
                        Button::new()
                            .automation_name(format!("quitar {proveedor} de {capacidad}"))
                            .content("Quitar")
                            .on_click(context.message(Message::Escalon(Accion::QuitarEscalon {
                                capacidad: capacidad.clone(),
                                posicion,
                            }))),
                    ))
                    .into();

                // La fila del escalón, navegable igual que las de proveedores. La posición que
                // se anuncia es la de la fila **dentro de su cadena**, y el nombre lleva la
                // capacidad para que no se diga «Groq (1/2)» sin decir de qué cadena.
                let mut refs = self.refs_filas.borrow_mut();
                let refs = refs.de_mut(Lista::Cadena);
                let indice_fila = total_filas_cadena;
                while refs.len() <= indice_fila {
                    refs.push(ElementRef::new());
                }
                let referencia = &refs[indice_fila];
                piezas.push(
                    fila_navegable(
                        StackPanel::new()
                            .spacing(4.0)
                            .children([texto_escalon, botones_escalon])
                            .into(),
                        format!(
                            "{proveedor} en {capacidad} ({}/{})",
                            posicion + 1,
                            seccion.escalones.len()
                        ),
                        context,
                        Lista::Cadena,
                        indice_fila,
                        referencia,
                    )
                    .into(),
                );
                total_filas_cadena += 1;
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

        // Aquí se acaba lo que configura el **servicio** y empieza otra cosa: instalar las
        // herramientas. Son dos secciones distintas del sidebar, así que se recogen aparte.
        let piezas_servicio = piezas;
        let mut piezas: Vec<View> = Vec::new();

        // ── Componentes locales ─────────────────────────────────────────────
        //
        // Va antes del botón de guardar porque es otra cosa: aquí no se configura el servicio,
        // se instalan las herramientas que la aplicación necesita para funcionar.
        piezas.push(texto_que_se_oye(e.locales.clone()).into());
        piezas.push(texto_que_se_oye(e.locales_intro.clone()).into());

        // ── Sección 1: FFmpeg ───────────────────────────────────────────────
        //
        // Va primero porque es requisito para lo demás: sin FFmpeg no se procesa audio ni vídeo.
        // El rótulo lleva el número porque es lo que el lector anuncia al saltar con Ctrl+1.
        piezas.push(
            texto_que_se_oye(e.seccion_ffmpeg.clone())
                .element_ref(&self.refs_secciones_componentes[0])
                .into(),
        );
        piezas.push(texto_que_se_oye(e.ffmpeg_necesario.clone()).into());
        piezas.push(
            TextBlock::new()
                .automation_name(e.ffmpeg.clone())
                .text(self.estado_ffmpeg_texto(&e))
                // La misma región viva que la línea de estado: es lo que hace que el lector
                // anuncie el avance sin que el usuario tenga que ir a buscarlo.
                .automation_live_setting(AutomationLiveSetting::Polite)
                .into(),
        );

        piezas.push(
            StackPanel::new()
                .orientation(Orientation::Horizontal)
                .spacing(8.0)
                .children((
                    Button::new()
                        .automation_name(e.ffmpeg_boton.clone())
                        .content(e.ffmpeg_boton.clone())
                        .on_click(context.message(Message::ComprobarFfmpeg)),
                    ProgressBar::new()
                        .minimum(0.0)
                        .maximum(100.0)
                        .value(self.aviso_ffmpeg.porcentaje().unwrap_or(0.0))
                        // Determinada siempre que haya descarga en curso: el porcentaje lo
                        // escribe el hilo y lo lee el latido, así que se sabe. La barra
                        // indeterminada se descartó por accesibilidad: no dice cuánto falta.
                        .is_indeterminate(false),
                ))
                .into(),
        );

        // El motor de Whisper: ruta, examinar y la ayuda que explica que es externo.
        piezas.push(texto_que_se_oye(e.motor.clone()).into());
        piezas.push(texto_que_se_oye(e.motor_ayuda.clone()).into());
        piezas.push(
            TextBox::new()
                .header(e.motor_ruta.clone())
                .automation_name(e.motor_ruta.clone())
                .text(self.ruta_motor.clone())
                .on_text_changed(
                    context.callback(|texto: Rc<str>| Message::EditarRutaMotor(texto.to_string())),
                )
                .into(),
        );
        piezas.push(
            Button::new()
                .automation_name(e.motor_examinar.clone())
                .content(e.motor_examinar.clone())
                .on_click(context.message(Message::ExaminarMotor))
                .into(),
        );

        // Los modelos, con un desplegable en vez de una lista plana.
        //
        // Antes eran once filas seguidas, cada una con su texto y su botón: para llegar al último
        // había que atravesar los diez anteriores, y el que estaba en caché y el que no se
        // distinguían solo por una palabra. Con el desplegable se elige uno y se ve **solo su**
        // estado y **solo su** botón.
        // ── Sección 2: los modelos ──────────────────────────────────────────
        piezas.push(
            texto_que_se_oye(e.seccion_modelos.clone())
                .element_ref(&self.refs_secciones_componentes[1])
                .into(),
        );
        let opciones: Vec<String> = ultra_tools::modelos::catalogo()
            .iter()
            .map(|modelo| format!("{} ({} MB)", modelo.nombre, modelo.megabytes()))
            .collect();
        piezas.push(
            ComboBox::new()
                .automation_name(e.modelo_selector.clone())
                .items_source(opciones)
                .selected_index(Some(self.modelo_elegido))
                .on_selection_changed(context.callback(Message::ElegirModelo))
                .into(),
        );

        // El estado del modelo elegido, **en un solo bloque con la barra**: el texto dice la
        // etapa y, mientras baja, el porcentaje; la barra va debajo y solo entonces. Antes eran
        // dos controles sueltos y la barra no se movía porque el latido solo miraba a FFmpeg.
        let estado_modelo = self.estado_modelo_texto(&e, self.modelo_elegido);
        piezas.push(texto_que_se_oye(estado_modelo.clone()).into());
        let descargando_elegido = ultra_tools::modelos::catalogo()
            .get(self.modelo_elegido)
            .is_some_and(|modelo| self.modelo_en_curso.as_deref() == Some(modelo.id));
        if descargando_elegido {
            piezas.push(
                ProgressBar::new()
                    .minimum(0.0)
                    .maximum(100.0)
                    .value(self.aviso_modelo.porcentaje().unwrap_or(0.0))
                    .is_indeterminate(false)
                    .into(),
            );
        }

        // El botón contextual: descargar si falta, eliminar si está. Y la confirmación inline,
        // igual que en los proveedores —«No» primero, para que el foco caiga en el seguro—.
        if let Some(modelo) = ultra_tools::modelos::catalogo().get(self.modelo_elegido) {
            let nombre = modelo.nombre.to_string();
            let en_cache = ultra_tools::modelos::esta_en_cache(modelo.id);
            let esperando = self.modelo_confirmando.as_deref() == Some(modelo.id);
            if esperando {
                piezas.push(
                    StackPanel::new()
                        .orientation(Orientation::Horizontal)
                        .spacing(8.0)
                        .children((
                            Button::new()
                                .automation_name(format!("{}: {nombre}", e.borrar_si))
                                .content(e.borrar_si.clone())
                                .on_click(context.message(Message::RespuestaDeBorradoModelo(true))),
                            Button::new()
                                .automation_name(format!("{}: {nombre}", e.borrar_no))
                                .content(e.borrar_no.clone())
                                .on_click(
                                    context.message(Message::RespuestaDeBorradoModelo(false)),
                                ),
                        ))
                        .into(),
                );
            } else if en_cache && !descargando_elegido {
                let id = modelo.id.to_string();
                piezas.push(
                    Button::new()
                        .automation_name(textos_con(&e.modelo_eliminar, "{ $name }", &nombre))
                        .content(textos_con(&e.modelo_eliminar, "{ $name }", &nombre))
                        .on_click(
                            context.callback(move |()| Message::PedirBorrarModelo(id.clone())),
                        )
                        .into(),
                );
            } else if descargando_elegido {
                // Mientras baja no hay botón: el bloque de estado ya dice el porcentaje, y un
                // botón aquí solo podría cancelar algo que el usuario ya pidió.
            } else {
                let id = modelo.id.to_string();
                let ocupado = self.modelo_en_curso.is_some();
                piezas.push(
                    Button::new()
                        .is_enabled(!ocupado)
                        .automation_name(if ocupado {
                            // El motivo va en el nombre: un botón apagado sin decir por qué deja
                            // al usuario pulsando sin saber qué pasa.
                            format!("{} {nombre}. {}", e.modelo_descargar, e.modelo_descargando)
                        } else {
                            format!("{} {nombre}", e.modelo_descargar)
                        })
                        .content(e.modelo_descargar.clone())
                        .on_click(context.callback(move |()| Message::DescargarModelo(id.clone())))
                        .into(),
                );
            }
        }
        let piezas_componentes = piezas;

        // La línea de estado y el guardar son de la **ventana**, no de una sección: siguen
        // visibles cambie la sección que cambie.
        let mut piezas: Vec<View> = Vec::new();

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

        // La confirmación **no** es un diálogo: va dentro de la fila, porque el toolkit de esta
        // revisión no deja montar `ContentDialog` —no se convierte en `View` y
        // `window_frame` no tiene ranura para capas—. Está explicado donde se construye la
        // fila, que es donde hay que leerlo.

        // ── La navegación ────────────────────────────────────────────────────
        //
        // `NavigationView` en modo lateral, que es lo que usa Configuración de Windows: anuncia
        // nivel y estado de expansión, y las flechas izquierda y derecha abren y cierran los
        // ítems anidados sin que haya que escribirlo.
        //
        // Cada ítem lleva su nombre accesible y una `etiqueta` con el identificador de la
        // página; al cambiar la selección, el evento trae esa etiqueta y se elige el panel.
        // ── Las dos páginas ─────────────────────────────────────────────────
        //
        // Los atajos **no** van aquí: se ponen una sola vez, en el borde que envuelve la ventana
        // entera, más abajo. Estaban en un `Grid` con `key_accelerators`, y eso funcionaba con
        // los dígitos del **teclado numérico** y no con los de la fila de arriba, que es lo que
        // cualquiera pulsa: `AcceleratorKey` solo ofrece `NumberPad1..9` y ninguna tecla de la
        // fila numérica superior. El usuario lo reportó como «Ctrl+1 no hace nada» y tenía razón.
        let interior_servicio: View = StackPanel::new()
            .spacing(12.0)
            .automation_name(textos.text("settings-providers"))
            .children(piezas_servicio)
            .into();
        let panel_servicio: View = interior_servicio;
        let interior_componentes: View = StackPanel::new()
            .spacing(12.0)
            .automation_name(textos.text("settings-local-components"))
            .children(piezas_componentes)
            .into();
        let panel_componentes: View = interior_componentes;

        // El panel se cambia eligiendo cuál se pasa como contenido: Reactor no tiene un
        // contenedor de páginas en esta revisión, y montar los dos y ocultar uno deja al lector
        // anunciando lo que no se ve.
        let contenido: View = if self.seccion == "componentes" {
            panel_componentes
        } else {
            panel_servicio
        };

        let navegacion = NavigationView::new()
            .pane_display_mode(NavigationViewPaneDisplayMode::Left)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .is_settings_visible(false)
            .pane_title(textos.text("settings-title"))
            .automation_name(textos.text("settings-title"))
            .menu_items((
                NavigationViewItem::new()
                    .tag("servicio")
                    .automation_name(textos.text("settings-providers"))
                    .content(textos.text("settings-providers")),
                NavigationViewItem::new()
                    .tag("componentes")
                    .automation_name(textos.text("settings-local-components"))
                    .content(textos.text("settings-local-components")),
            ))
            .content(contenido)
            // La etiqueta llega opcional porque puede no haber nada elegido; sin ella no se
            // cambia de sección, que es lo correcto: no se ha elegido ninguna.
            .on_selected_tag_changed(context.callback(|etiqueta: Option<Rc<str>>| {
                let seccion =
                    etiqueta.map_or_else(|| "servicio".to_string(), |valor| valor.to_string());
                Message::CambiarSeccion(seccion)
            }));

        let cuerpo: Vec<View> = vec![
            navegacion.into(),
            StackPanel::new().spacing(12.0).children(piezas).into(),
        ];

        // ── Los atajos de sección: Ctrl+1, Ctrl+2 y Ctrl+3 ──────────────────
        //
        // Van en un `Border` que **envuelve la ventana entera**, y no en un `Grid` con
        // `key_accelerators`. Los dos motivos:
        //
        //  * `AcceleratorKey` **no tiene los dígitos de la fila superior**, solo
        //    `NumberPad1..9`. Con `key_accelerators`, Ctrl+1 con el teclado de arriba no hacía
        //    nada y Ctrl+1 con el numérico sí: el usuario lo reportó y tenía razón. Un atajo que
        //    solo funciona en medio teclado es peor que no tenerlo.
        //  * `on_preview_key_down` existe **solo en `Border`** en esta revisión de Reactor, y
        //    es la única puerta que da un `VirtualKey` crudo, donde `Number1` (49) sí está.
        //
        // `preview` es justo lo que hace falta: el evento **tunela** desde la ventana hacia
        // abajo, así que este borde lo ve antes que el control que tenga el foco, y los atajos
        // funcionan desde cualquier campo —incluidos los que se comen las teclas— sin robarle a
        // nadie su comportamiento cuando la tecla no es una de estas.
        //
        // No es F6 porque esta revisión no expone ninguna tecla de función: `AcceleratorKey`
        // tiene 24 teclas y ninguna lo es. Ir directo es además menos pulsaciones que ciclar.
        //
        // Los códigos van a mano y no con constantes con nombre porque `VirtualKey` **no tiene
        // ninguna para los dígitos**: su lista salta de la Z (0x5a) a las flechas. El campo es
        // `pub u32`, así que el código de tecla de Windows se escribe tal cual: 0x31 es el «1»
        // de la fila de arriba y 0x61 el del teclado numérico.
        const DIGITO_UNO: u32 = 0x31; // tecla «1»
        const DIGITO_UNO_NUMPAD: u32 = 0x61; // tecla «1» del teclado numérico
        let atajos = {
            let ir_servicio: Vec<(u32, Callback<()>)> = (0..3)
                .map(|numero| {
                    (
                        DIGITO_UNO + numero as u32,
                        context.message(Message::IrASeccion(numero)),
                    )
                })
                .collect();
            let ir_componentes: Vec<(u32, Callback<()>)> = (0..2)
                .map(|numero| {
                    (
                        DIGITO_UNO + numero as u32,
                        context.message(Message::IrASeccionComponentes(numero)),
                    )
                })
                .collect();
            let en_componentes = self.seccion == "componentes";
            RoutedCallback::new(move |evento: KeyEventInfo| {
                if !evento.modifiers.contains(InputModifiers::CONTROL) {
                    return false;
                }
                // El teclado numérico hace lo mismo: quien lo tenga a mano no debería tener que
                // recordar que aquí solo valen los de arriba. Se normaliza a la fila superior.
                let codigo = evento.key.0;
                let codigo = if (DIGITO_UNO_NUMPAD..DIGITO_UNO_NUMPAD + 9).contains(&codigo) {
                    codigo - DIGITO_UNO_NUMPAD + DIGITO_UNO
                } else {
                    codigo
                };
                let tabla = if en_componentes {
                    &ir_componentes
                } else {
                    &ir_servicio
                };
                let Some((_, mensaje)) = tabla.iter().find(|(tecla, _)| *tecla == codigo) else {
                    return false;
                };
                mensaje.call(());
                true
            })
        };
        // El diálogo se monta **en el árbol** cuando hay algo que confirmar: un diálogo que
        // existiera siempre, cerrado, sería un control de más que el lector tendría que
        // recorrer sin motivo.
        context.window_frame(
            textos.text("settings-title"),
            Border::new()
                .padding(Thickness::from(0.0))
                .on_preview_key_down(atajos)
                .content(StackPanel::new().spacing(12.0).children(cuerpo)),
        )
    }
}

impl AjustesWindow {
    /// Arma el siguiente latido.
    ///
    /// Cuatro veces por segundo: lo bastante para que el porcentaje se mueva a la vista y en el
    /// oído, y lo bastante espaciado para que el lector no interrumpa lo que está diciendo. Un
    /// anuncio cada cien milisegundos sería información que nadie puede seguir.
    ///
    /// El temporizador entrega el mensaje en el hilo de la ventana, así que aquí no hay nada
    /// que cruce de hilo: el hilo de descarga solo ha escrito un número.
    fn latir(&mut self, context: &ComponentContext<Self>) {
        let _ = context.set_timeout(Duration::from_millis(250), Message::Latido);
    }

    /// El nombre en pantalla de un modelo, por su identificador.
    fn nombre_del_modelo(&self, id: &str) -> String {
        ultra_tools::modelos::catalogo()
            .iter()
            .find(|modelo| modelo.id == id)
            .map_or_else(|| id.to_string(), |modelo| modelo.nombre.to_string())
    }

    /// El estado de un modelo, en palabras y en **un solo sitio**.
    ///
    /// Es la única fuente del texto de estado: lo usan el anuncio al elegir y el rótulo que se ve
    /// bajo el desplegable, así que no pueden discrepar. Distingue tres casos y no dos, porque
    /// «descargando» no es lo mismo que «pendiente»: mientras baja, el usuario necesita el
    /// porcentaje; después, el botón.
    fn estado_modelo_texto(&self, e: &Etiquetas, indice: usize) -> String {
        let Some(modelo) = ultra_tools::modelos::catalogo().get(indice) else {
            return String::new();
        };
        let nombre = modelo.nombre.to_string();
        if ultra_tools::modelos::esta_en_cache(modelo.id) {
            return textos_con(&e.modelo_listo, "{ $name }", &nombre);
        }
        if self.modelo_en_curso.as_deref() == Some(modelo.id) {
            // El porcentaje sale del aviso, que es el mismo que alimenta la barra.
            let porcentaje = self.aviso_modelo.porcentaje().unwrap_or(0.0).round() as u32;
            let plantilla = textos_con(&e.modelo_descargando, "{ $name }", &nombre);
            return textos_con_porcentaje(&plantilla, porcentaje);
        }
        textos_con(&e.modelo_pendiente, "{ $name }", &nombre)
    }

    /// Lo que se enseña del estado de FFmpeg: la etapa, o dónde quedó si ya está.
    ///
    /// Cuando está instalado se enseña **la ruta**, que es el dato útil: «instalado» a secas no
    /// dice dónde, y quien lo busca a mano no lo encuentra.
    fn estado_ffmpeg_texto(&self, e: &Etiquetas) -> String {
        match &self.aviso_ffmpeg {
            Aviso::Fallo(motivo) => motivo.clone(),
            Aviso::Terminado => {
                if ultra_tools::ffmpeg::esta_instalado() {
                    match ultra_tools::ffmpeg::ffmpeg_instalado() {
                        Ok(ruta) => {
                            textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string())
                        }
                        Err(_) => e.ffmpeg_no_encontrado.clone(),
                    }
                } else {
                    e.ffmpeg_no_encontrado.clone()
                }
            }
            otro => otro.texto(e),
        }
    }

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

    /// Aplica un cambio al formulario y anuncia **solo si el botón de alta cambió de estado**.
    ///
    /// Se guarda si estaba disponible antes y después: sin esa comparación habría que anunciar
    /// con cada tecla, y el lector repetiría «disponible» letra a letra. Solo interesa el
    /// momento en que se puede pulsar.
    fn campo_editado(&mut self, cambio: impl FnOnce(&mut Formulario)) {
        let antes = self.alta_disponible();
        cambio(&mut self.formulario);
        let despues = self.alta_disponible();
        if antes != despues {
            let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
            self.mensaje = if despues {
                format!("{}. {}", e.alta, e.alta_disponible)
            } else {
                format!("{}. {}", e.alta, e.alta_pendiente)
            };
        }
    }

    /// Si el formulario tiene lo imprescindible para dar de alta un proveedor.
    ///
    /// Es **una sola fuente** para el botón y para el atajo: si se calculase en dos sitios, uno
    /// acabaría diciendo «disponible» y el otro no. Se pide lo mismo que la validación de
    /// `dar_de_alta`: identificador, nombre, dirección, y la credencial cuando el tipo la pide
    /// (el tipo 2 es «ninguna»).
    fn alta_disponible(&self) -> bool {
        let pide_credencial = !matches!(self.formulario.tipo, 2);
        !self.formulario.id.trim().is_empty()
            && !self.formulario.nombre.trim().is_empty()
            && !self.formulario.url.trim().is_empty()
            && (!pide_credencial || !self.formulario.credencial.trim().is_empty())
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
