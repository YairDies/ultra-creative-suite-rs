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

use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use ultra_ai_capabilities::{DiscoveryOptions, DiscoveryReport, Tri, discover};
use ultra_ai_config::{ApiFlavour, Capability, CredentialRef, ProviderId, TimestampNeed};
use ultra_i18n::Arg;
use windows_reactor::*;

use crate::i18n::{
    self, Etiquetas, etiquetas, no_disponible, textos_con, textos_con_porcentaje, textos_con_ruta,
};
use crate::instalar::{Hecho, Metodo};
use crate::llavero::Origen;
use crate::model::Ajustes;
use crate::vista::{self, Accion};

/// El origen y el nombre de la credencial que dice un formulario, si usa alguna.
///
/// Es **la** fuente del nombre: de aquí salen la referencia que se guarda, el sitio donde se
/// crea la clave, el que se prueba y el que se lee para descubrir. Con una sola función no hay
/// dos caminos que puedan decir cosas distintas, que es exactamente lo que estaba pasando.
///
/// Es libre y no un método para poder probarla sin abrir una ventana: dónde acaba la clave es
/// lo que estaba mal, así que tiene que haber una prueba que lo fije.
fn credencial_de(formulario: &Formulario) -> Option<(Origen, String)> {
    let nombre = formulario.credencial.trim().to_string();
    match formulario.tipo {
        0 => Some((Origen::Entorno, nombre)),
        1 => Some((Origen::Almacen, nombre)),
        _ => None,
    }
}

/// El número del tipo de credencial que quiere decir «ninguna».
///
/// Es la posición en `Etiquetas::tipos` y no un enumerado, porque el desplegable devuelve un
/// índice: con un nombre, el código se lee sin contar posiciones.
const SIN_CREDENCIAL: usize = 2;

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
/// El anuncio de una fila: su nombre y su posición, en forma de rótulo.
///
/// Es una función **libre** y no un método de la ventana porque se llama desde los cierres que
/// construyen cada lista, que solo tienen lo que se les pasa. Y recibe los nombres ya resueltos:
/// el índice es el de esa lista, que empieza en cero, así que el total tiene que venir de la
/// lista concreta y no del conjunto.
fn etiqueta_de_fila(plantilla: &str, nombres: &[String], indice: Option<usize>) -> String {
    let Some(indice) = indice else {
        return String::new();
    };
    let Some(nombre) = nombres.get(indice) else {
        return String::new();
    };
    // Forma de rótulo: el recuento no arrastra concordancia en ningún idioma.
    let mut anuncio = textos_con(plantilla, "{ $position }", &(indice + 1).to_string());
    anuncio = textos_con(&anuncio, "{ $total }", &nombres.len().to_string());
    anuncio = textos_con(&anuncio, "{ $name }", nombre);
    anuncio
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
/// El rótulo de una sección: **`TextBlock`, no `TextBox`**.
///
/// Antes se hacía con `texto_que_se_oye`, que devuelve un `TextBox` de solo lectura. El
/// comentario que había reconocía el compromiso —«un `TextBlock` se ve pero no se alcanza»—,
/// pero el remedio traía dos defectos que solo se notan al usarlo con lector:
///
/// * un `TextBox`, aunque sea de solo lectura, **sigue siendo enfocable y sigue en el orden de
///   tabulación**, así que `Tab` y `Shift+Tab` volvían a pasar por el título y el lector lo
///   repetía;
/// * el foco de `Ctrl+1/2/3` caía en él, de modo que el lector leía el título **como si fuera
///   un campo** («sección 2 de 3, edición de texto»), que no es lo que es.
///
/// Un `TextBlock` se ve igual, **no recibe foco** y no entra en el orden de tabulación. Su
/// nombre accesible sale del texto visible, así que el modo exploración del lector lo encuentra.
/// El anuncio al entrar en la sección ya no depende del foco: lo hace la región viva, en
/// `AjustesWindow::anunciar_seccion`.
fn etiqueta_de_seccion(texto: impl Into<String>) -> TextBlock {
    let texto = texto.into();
    TextBlock::new().text(texto.clone()).automation_name(texto)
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
    /// Llevar el foco al árbol de secciones con Ctrl+Alt+L.
    IrAlArbol,
    /// Se eligió otro método de instalación en el diálogo, por su posición.
    ElegirMetodo(Option<usize>),
    /// Se cerró el diálogo de métodos con lo que se eligiera.
    MetodoCerrado(ContentDialogResult),
    /// Terminó la instalación de una herramienta: llegan **datos**, no texto.
    MetodoHecho(ultra_tools::instaladores::Que, Hecho),
    /// Una acción del núcleo, con sus datos.
    Escalon(Accion),
    /// Se pulsó el botón de FFmpeg.
    ComprobarFfmpeg,
    /// Se pulsó el botón del motor de whisper.cpp.
    ComprobarWhisper,
    /// El descubrimiento de un proveedor terminó, con el reporte o con el motivo del fallo.
    ///
    /// El identificador viaja como cadena y no como `ProviderId` porque cruza de hilo: el
    /// proveedor puede haberse borrado mientras tanto, y reconstruirlo aquí es justo lo que
    /// permite detectarlo sin arrastrar estado entre hilos.
    DescubrimientoTerminado {
        /// El proveedor del que se descubrió, tal como se dio de alta.
        proveedor: String,
        /// El reporte, o el motivo por el que no se pudo.
        resultado: Result<DiscoveryReport, String>,
    },
    /// Volvió el hilo que le pidió al servicio que recargara la configuración.
    RecargaTerminada(crate::servicio::Resultado),
    /// Se eligió otra habilidad en el desplegable de la cadena, por su posición.
    ElegirHabilidad(Option<usize>),
    /// Se pulsó «añadir modelo»: abre la lista si estaba cerrada, y la cierra si no.
    AlternarEligiendoModelo,
    /// Se pidió eliminar un proveedor: hay que confirmarlo antes.
    ///
    /// Lleva el nombre además del identificador porque el anuncio tiene que decir **de quién**
    /// se está confirmando la eliminación.
    PedirQuitar(String, String),
    /// Se cerró el diálogo de confirmación, con lo que se eligiera.
    /// Se cerró el diálogo de confirmación del borrado, con lo que se eligiera.
    ///
    /// Lleva el resultado del **diálogo** y no un booleano: el modal ya dice qué botón se pulsó,
    /// y traducirlo a `true`/`false` sería una conversión de más que se puede equivocar.
    BorradoCerrado(ContentDialogResult),
    /// Se pulsó «probar conexión».
    ProbarConexion,
    /// Llegó el resultado de probar: **datos, no texto**.
    ///
    /// El traductor no se puede mover entre hilos, así que el hilo devuelve el número o el
    /// motivo, y el texto se compone aquí, en el hilo de la interfaz.
    RespuestaDePrueba(ResultadoDePrueba),
    /// Se eligió otra sección en el sidebar.
    CambiarSeccion(String),
    /// Se pulsó «Agregar clave» o «Gestionar clave»: se abre el panel de la clave.
    AbrirClave,
    /// Lo que se está escribiendo en el panel de la clave.
    ClaveTexto(String),
    /// Se cerró el diálogo de la clave: el principal la crea o la reemplaza, el secundario la
    /// borra, y cerrar sin más no toca nada.
    ClaveCerrada(ContentDialogResult),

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

/// El resultado de probar una conexión, sin texto: lo que cruzó desde el hilo.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ResultadoDePrueba {
    /// Contestó: por la red, o el motor local mirando sus ficheros.
    Bien(crate::probar::Comprobado),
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
    tipo: usize,
    dialecto: usize,
    capacidades: Vec<bool>,
    /// De dónde viene el proveedor que se está editando, si se está editando uno.
    ///
    /// Es lo que distingue un motor local de una API remota al probar la conexión: un local no
    /// tiene dirección que pedir, sino un ejecutable y unos pesos que comprobar. Sin esto, editar
    /// el Whisper local y pulsar «probar» contestaba «no hay dirección configurada», que es
    /// verdad y no sirve de nada.
    ubicacion: Option<ultra_ai_config::ProviderLocation>,
}

impl Formulario {
    /// Vacía el formulario, para el siguiente proveedor.
    ///
    /// Se limpia **después** de que el alta salga bien, nunca antes: si el identificador no
    /// vale o falta la credencial, el usuario tiene que poder corregir lo que escribió, y
    /// borrárselo le obligaría a teclearlo todo otra vez.
    fn limpiar(&mut self) {
        self.id.clear();
        self.nombre.clear();
        self.url.clear();
        self.credencial.clear();
        // Los desplegables y las casillas vuelven a su estado de la primera vez: dejarlos
        // como estaban haría que el proveedor siguiente naciera con lo que se eligió para el
        // anterior, que es una forma silenciosa de heredar datos.
        self.tipo = 0;
        self.dialecto = 0;
        self.capacidades = vec![false; capacidades_ofrecidas().len()];
        self.ubicacion = None;
    }
}

/// Vacía el formulario **solo** si el alta salió bien.
///
/// Es una función y no dos líneas dentro del brazo `Ok` para que la regla se pueda probar sin
/// abrir una ventana: lo que no puede pasar es que un identificador rechazado borre lo que el
/// usuario escribió.
fn limpiar_si_salio_bien(
    formulario: &mut Formulario,
    resultado: &Result<ProviderId, crate::model::ErrorDeEdicion>,
) {
    if resultado.is_ok() {
        formulario.limpiar();
    }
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
    /// El nombre del proveedor que se está confirmando, para el título del diálogo.
    ///
    /// Hace falta porque el diálogo se abre desde un botón de la fila y el identificador no es
    /// lo que se quiere leer en un título.
    nombre_a_borrar: Option<String>,
    /// Lo que se está escribiendo en el panel de la clave, si está abierto.
    ///
    /// `Some` lo abre y `None` lo cierra, el mismo patrón que la confirmación de borrado y por
    /// el mismo motivo: el estado vive aquí y el panel no guarda nada propio.
    clave_escribiendo: Option<String>,
    /// Si hay una comprobación de conexión en curso.
    ///
    /// Sirve para deshabilitar el botón mientras dura: dos peticiones seguidas por impaciencia
    /// solo gastan cuota y ensucian la región viva.
    probando: bool,
    /// Los proveedores cuyo descubrimiento está **en curso**.
    ///
    /// Está para no lanzar dos a la vez sobre el mismo: dos pulsaciones seguidas de «Alta»
    /// gastarían cuota dos veces y la segunda respuesta pisaría a la primera. Se quita cuando
    /// el descubrimiento termina.
    descubriendo: HashSet<ProviderId>,
    /// Si está abierto el panel de modelos que se pueden añadir a la cadena.
    ///
    /// Es estado de la ventana y no de la configuración: abrir una lista no cambia nada de lo
    /// que se guarda, y al cerrar la ventana da igual cómo quedara.
    eligiendo_modelo: bool,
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
    /// El motor de whisper.cpp que se encontró al abrir, si hay alguno.
    ///
    /// **No hay campo de ruta**: la aplicación lo busca sola, en este orden —el PATH, su propia
    /// carpeta de binarios y la ruta que ya estuviera configurada— y este campo es el resultado de
    /// esa búsqueda. Un campo de texto para elegir el ejecutable era un trabajo que el
    /// descubrimiento ya hace, y encima se perdía al cerrar la ventana.
    motor: Option<PathBuf>,
    /// Lo que va diciendo la descarga de FFmpeg.
    aviso_ffmpeg: Aviso,
    /// Lo que va diciendo la descarga del motor de whisper.cpp.
    aviso_whisper: Aviso,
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
    /// El temporizador del latido que está armado ahora mismo.
    ///
    /// **Se guarda, y no se descarta.** El reactor avisa en su propia declaración:
    /// `#[must_use = "dropping the timer cancels message delivery"]`, y su `Drop` cancela el
    /// temporizador de verdad. Con `let _ = context.set_timeout(...)` el latido se cancelaba
    /// antes de dispararse, así que ningún `Latido` llegaba nunca: el hilo de descarga escribía
    /// el porcentaje en el atómico y **nadie lo leía**, y la barra y el texto se quedaban en
    /// «0 %» durante una descarga de tres gigabytes que iba avanzando. Es el mismo patrón que
    /// usa `ultra-ui-win` con su `ticker`, que es el que funciona.
    ///
    /// Guardar el nuevo descarta el anterior, que ya se disparó: es justo lo que se quiere.
    latido: Option<ComponentTimer>,
    /// Referencias al **primer control enfocable** de cada sección, para llevar el foco ahí
    /// cuando el usuario salta con Ctrl+1/2/3.
    ///
    /// Antes apuntaban a los rótulos de sección, que eran `TextBox` de solo lectura: el foco
    /// caía en un texto que no es un control y el rótulo se quedaba en el orden de tabulación.
    /// Ahora el rótulo es un `TextBlock` y el foco va al primer control de verdad.
    ///
    /// Son `ElementRef` sin tipo (`AnyElement`) porque el primer control de cada sección no es
    /// siempre del mismo tipo: un `TextBox` en el alta, un `Button` en proveedores y cadenas
    /// —`ListBox` no admite `element_ref` en esta revisión de Reactor—, otro `Button` en
    /// FFmpeg y un `ComboBox` en modelos.
    refs_primer_control: [ElementRef; 3],
    /// Lo mismo para las dos secciones de la página de componentes (Ctrl+1 y Ctrl+2).
    refs_primer_control_componentes: [ElementRef; 2],
    /// El diálogo que pregunta **con qué** instalar, si está abierto.
    ///
    /// Mientras haya una pregunta, el diálogo está abierto: el estado **es** el diálogo, el mismo
    /// patrón que la confirmación de borrado.
    preguntando_metodo: Option<PreguntaDeMetodo>,
    /// El nombre que tenía el método elegido cuando se lanzó, para poder decir cuál falló.
    ///
    /// Se guarda aquí y no en el hecho porque el hecho cruza de hilo: lo que cruza son datos, y el
    /// nombre traducido se compone en el hilo de la ventana.
    ultimo_metodo: String,
    /// Las referencias de la **lista de secciones**: la de «Proveedores» y la de «Componentes
    /// locales», en ese orden.
    ///
    /// Son botones de opción y no un árbol por una limitación **medida** del reactor, no por
    /// gusto: en la revisión que usa este proyecto (windows-rs rev c614bab,
    /// crates/libs/reactor/src/generated_declarations.rs) los controles que aceptan que se les
    /// pida el foco —los que llevan reference_methods!— son veinte, y NavigationView y
    /// NavigationViewItem **no están entre ellos**. Con el árbol no había forma de llevar el foco
    /// al elemento elegido; la única salida era envolverlo en un borde enfocable, y eso metía un
    /// grupo de más en el recorrido del lector de pantalla —lo reportó quien lo usa—. Un
    /// RadioButton sí acepta referencia, así que el foco va **al elemento**.
    ref_secciones: [ElementRef; 2],
    /// Qué sección numerada se anunció por última vez, para no repetir su nombre.
    ///
    /// La región viva solo habla cuando **cambia** su texto, y el texto es el mismo al volver a
    /// pulsar el mismo atajo o al tabular dentro de la sección. Comparar aquí es lo que hace
    /// que el nombre se diga una vez y no en cada salto.
    ///
    /// Se reinicia al cambiar de página: los números de sección de una página no son los de la
    /// otra, y sin reiniciar el primer Ctrl+1 de la página nueva se callaría.
    seccion_anunciada: Option<usize>,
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
        Capability::Translation,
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

/// El diálogo de métodos de instalación: qué se instala y con qué.
#[derive(Debug, Clone)]
struct PreguntaDeMetodo {
    /// La herramienta que se está instalando.
    que: ultra_tools::instaladores::Que,
    /// Las opciones que se ofrecen, en orden.
    opciones: Vec<Metodo>,
    /// La que está marcada.
    elegido: usize,
}

impl PreguntaDeMetodo {
    /// Arma la pregunta con lo que hay de verdad en este equipo.
    fn nueva(que: ultra_tools::instaladores::Que) -> Self {
        Self {
            que,
            opciones: crate::instalar::opciones(que),
            elegido: 0,
        }
    }

    /// El método marcado, si hay alguno.
    fn metodo_elegido(&self) -> Option<Metodo> {
        self.opciones.get(self.elegido).copied()
    }

    /// Los nombres que se leen en la lista.
    ///
    /// Los de las herramientas del sistema no se traducen: son sus nombres. El de la descarga sí,
    /// porque es una frase nuestra.
    fn nombres(&self, e: &Etiquetas) -> Vec<String> {
        self.opciones
            .iter()
            .map(|metodo| match metodo {
                Metodo::Herramienta(instalador) => instalador.nombre().to_string(),
                Metodo::Descarga => e.metodo_descarga.clone(),
            })
            .collect()
    }
}

impl Component for AjustesWindow {
    type Input = (Ajustes, PathBuf);
    type Message = Message;

    fn create(input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        // ── El motor de Whisper, y su migración al PATH ─────────────────────
        //
        // **Al arrancar**: si hay una ruta de motor configurada y su carpeta no está en el PATH,
        // se añade con el procedimiento de siempre: lectura cruda, copia, comprobación y recuento.
        // Es lo que impide que una configuración que funcionaba deje de encontrarse: en este equipo
        // el motor vivía en la carpeta whisper-cpp de G: y esa carpeta no estaba en el PATH, así
        // que buscar solo en el PATH habría dejado la transcripción local sin motor.
        //
        // Después se busca el motor **en el orden acordado**: el PATH, la carpeta de binarios de la
        // aplicación y la ruta que ya estuviera configurada. Lo que salga se guarda en motor y se
        // aplica a la configuración al guardar, para que el proveedor apunte al que se encontró.
        let configurado = input.0.ruta_del_motor();
        let mut mensaje = String::new();
        if let Some(ruta) = configurado.as_deref()
            && let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(ruta)
            && resumen.anadida
        {
            let e = etiquetas(&i18n::textos(input.0.idioma()));
            mensaje = format!("{} {}", i18n::texto_del_path(&e, &resumen), e.path_reinicio);
        }
        let motor = ultra_tools::whisper_cpp::ubicacion(configurado.as_deref())
            .map(|hallazgo| hallazgo.ruta);

        Self {
            ajustes: input.0.clone(),
            ruta: input.1.clone(),
            formulario: Formulario {
                id: String::new(),
                nombre: String::new(),
                url: String::new(),
                credencial: String::new(),
                tipo: 0,
                dialecto: 0,
                capacidades: vec![false; capacidades_ofrecidas().len()],
                ubicacion: None,
            },
            confirmando_borrado: None,
            nombre_a_borrar: None,
            clave_escribiendo: None,
            probando: false,
            descubriendo: HashSet::new(),
            eligiendo_modelo: false,
            resultado_prueba: String::new(),
            prueba_fallida: false,
            // Se empieza por la primera sección, que es la que el sidebar marca como elegida.
            seccion: "servicio".to_string(),
            // El motor y la migración se calculan **antes** de construir la ventana: al arrancar,
            // si hay una ruta de motor configurada y su carpeta no está en el PATH, se añade con el
            // procedimiento de siempre (lectura cruda, copia, comprobación y recuento), y después se
            // busca el motor en el orden acordado: el PATH, la carpeta de binarios de la aplicación
            // y la ruta que ya estuviera configurada. Ver el principio de create().
            motor,
            mensaje,
            aviso_ffmpeg: Aviso::Terminado,
            aviso_whisper: Aviso::Terminado,
            modelo_en_curso: None,
            // Arranca en **el modelo que ya está descargado**, si hay alguno. Empezar siempre por
            // el primero de la lista ofrecería bajar medio gigabyte cuando el que se puede usar
            // es otro, y al guardar dejaría apuntado un modelo que no está. Es lo que pasaba:
            // el Large v3 bajado y el desplegable enseñando «Base (cuantizado q5_1): pendiente».
            modelo_elegido: input.0.indice_del_modelo_inicial(),
            modelo_confirmando: None,
            aviso_modelo: Aviso::Terminado,
            progreso: Arc::new(AtomicU32::new(0)),
            total_descarga: None,
            latido: None,
            refs_primer_control: [ElementRef::new(), ElementRef::new(), ElementRef::new()],
            refs_primer_control_componentes: [ElementRef::new(), ElementRef::new()],
            ref_secciones: [ElementRef::new(), ElementRef::new()],
            preguntando_metodo: None,
            ultimo_metodo: String::new(),
            seccion_anunciada: None,
        }
    }

    fn update(&mut self, message: Message, context: &ComponentContext<Self>) {
        match message {
            Message::IrASeccion(numero) => {
                // El foco va al **primer control enfocable** de la sección, nunca al rótulo: el
                // rótulo es un `TextBlock` y no recibe foco, y si lo recibiera volvería al
                // orden de tabulación, que es justo el defecto que se quitó.
                if let Some(referencia) = self.refs_primer_control.get(numero) {
                    let _ = referencia.request_focus();
                }
                // El nombre se dice por la región viva y **solo al cambiar de sección**: así se
                // oye al entrar, y no se repite al tabular ni al volver a pulsar el mismo atajo.
                self.anunciar_seccion(numero, false);
            }
            Message::IrASeccionComponentes(numero) => {
                if let Some(referencia) = self.refs_primer_control_componentes.get(numero) {
                    let _ = referencia.request_focus();
                }
                self.anunciar_seccion(numero, true);
            }
            Message::IrAlArbol => {
                // El foco va al borde que envuelve el árbol, que es lo más cerca del árbol a lo
                // que llega esta revisión de Reactor (el motivo, en el campo ref_arbol). Y se dice
                // en la región viva **qué** elemento está visible, que es lo que el atajo promete:
                // sin eso, un fallo del foco sería silencioso.
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let visible = if self.seccion == "componentes" {
                    e.locales.clone()
                } else {
                    e.proveedores.clone()
                };
                self.mensaje = textos_con(&e.arbol_anuncio, "{ $section }", &visible);
                // El foco va a **la opción de la sección activa**, que es literalmente el
                // elemento visible: o se oye «Proveedores», o «Componentes locales», el que esté
                // elegido.
                let indice = usize::from(self.seccion == "componentes");
                if self.ref_secciones[indice].request_focus() {
                    self.seccion_anunciada = None;
                } else {
                    self.mensaje = e.arbol_sin_foco.clone();
                }
            }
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
                // Quien no ve la pantalla tiene que saber que se abrió un diálogo y qué se
                // pregunta: el modal se anuncia solo, pero el motivo conviene dicho.
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = format!("{} {nombre}", e.quitar);
                self.confirmando_borrado = Some(id.clone());
                // El diálogo se abre con `is_open`, así que el estado ya cambia la vista; el
                // nombre se guarda para el título y el anuncio.
                self.nombre_a_borrar = Some(nombre);
            }
            Message::BorradoCerrado(resultado) => {
                self.nombre_a_borrar = None;
                if let Some(id) = self.confirmando_borrado.take()
                    && resultado == ContentDialogResult::Primary
                {
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    if let Some(id) = ultra_ai_config::ProviderId::new(id) {
                        self.ajustes.quitar_proveedor(&id);
                        self.mensaje = e.proveedor_quitado.clone();
                    }
                }
            }
            Message::Alta => self.dar_de_alta(context),
            Message::Guardar => self.guardar(context),
            Message::RecargaTerminada(resultado) => {
                // El anuncio se arma antes de escribirlo: lo que dice depende del idioma y
                // del resultado, y así la función que lo arma se puede probar sola.
                let anuncio = crate::vista::anuncio_de_guardado(&self.ajustes, &resultado);
                self.mensaje = anuncio;
            }
            Message::ElegirIdioma(indice) => {
                if let Some(indice) = indice {
                    self.aplicar_accion(&Accion::ElegirIdioma(indice));
                }
            }
            Message::Escalon(accion) => self.aplicar_accion(&accion),
            Message::ElegirHabilidad(posicion) => {
                let habilidades = self.ajustes.habilidades_disponibles();
                let Some(habilidad) = posicion.and_then(|indice| habilidades.get(indice)) else {
                    return;
                };
                // Se anuncia **solo si cambia de verdad**. Es lo que hace que el nombre de la
                // habilidad se diga una vez al elegirla y no se repita al tabular por dentro.
                if self.ajustes.cadenas().habilidad == *habilidad {
                    return;
                }
                let habilidad = habilidad.clone();
                self.ajustes.cambiar_habilidad(habilidad.clone());
                // La lista de modelos que se ofrecen es la de la habilidad nueva: dejarla
                // abierta con la anterior sería enseñar lo que ya no aplica.
                self.eligiendo_modelo = false;
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.mensaje = textos_con(
                    &e.cadena_habilidad_cambiada,
                    "{ $capability }",
                    &habilidad.slug(),
                );
            }
            Message::AlternarEligiendoModelo => {
                self.eligiendo_modelo = !self.eligiendo_modelo;
            }
            Message::ComprobarFfmpeg => {
                // Lo primero de todo es buscar **ffmpeg donde ya esté** —el PATH del sistema,
                // que es el efectivo, y la carpeta de la aplicación— y ejecutarlo para
                // comprobar que responde. Si aparece, no se descarga nada: el botón dice dónde
                // está y su carpeta queda en el PATH del usuario, sin duplicarla si ya resolvía.
                //
                // Antes esto miraba solo nuestra carpeta, así que en un equipo con FFmpeg
                // instalado en el PATH el botón volvía a bajar 350 MB. Comprobado.
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                if let Some(hallazgo) = ultra_tools::ffmpeg::donde_esta() {
                    self.aviso_ffmpeg = Aviso::Terminado;
                    let ruta = hallazgo.ruta.clone();
                    let mut texto =
                        textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string());
                    if let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(&ruta)
                        && resumen.anadida
                    {
                        texto.push(' ');
                        texto.push_str(&i18n::texto_del_path(&e, &resumen));
                        texto.push(' ');
                        texto.push_str(&e.path_reinicio);
                    }
                    self.mensaje = texto;
                } else {
                    // No está: se pregunta **el método**, con una lista de opciones y no un
                    // campo de texto, y solo con lo que hay de verdad en este equipo.
                    self.preguntando_metodo = Some(PreguntaDeMetodo::nueva(
                        ultra_tools::instaladores::Que::Ffmpeg,
                    ));
                }
            }
            Message::ElegirMetodo(indice) => {
                if let Some(indice) = indice
                    && let Some(pregunta) = self.preguntando_metodo.as_mut()
                {
                    pregunta.elegido = indice;
                }
            }
            Message::MetodoCerrado(resultado) => {
                // El diálogo se cierra **antes** de hacer nada: lanzar la instalación con el modal
                // abierto lo dejaría tapando el aviso de lo que va pasando.
                let Some(pregunta) = self.preguntando_metodo.take() else {
                    return;
                };
                if !matches!(resultado, ContentDialogResult::Primary) {
                    return;
                }
                let Some(metodo) = pregunta.metodo_elegido() else {
                    return;
                };
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                self.ultimo_metodo = match metodo {
                    Metodo::Herramienta(instalador) => instalador.nombre().to_string(),
                    Metodo::Descarga => e.metodo_descarga.clone(),
                };
                self.progreso.store(0, Ordering::Relaxed);
                self.total_descarga = None;
                self.aviso_ffmpeg = Aviso::Empezando(None);
                self.aviso_whisper = Aviso::Empezando(None);
                let progreso = Arc::clone(&self.progreso);
                let que = pregunta.que;
                // La instalación va en el conjunto de tareas de la ventana y no en un hilo
                // suelto: así se cancela al cerrarla, y un cierre a mitad de descarga no deja un
                // proceso escribiendo en el disco de nadie.
                context.spawn_background(move |_| {
                    let hecho = crate::instalar::con(que, metodo, &mut |aviso| {
                        // El hilo solo escribe un número: la ventana se entera por su latido.
                        if let ultra_tools::ffmpeg::Progreso::Avance { hechos, total } = aviso
                            && let Some(total) = total
                            && total > 0
                        {
                            progreso
                                .store((hechos * 100 / total).min(100) as u32, Ordering::Relaxed);
                        }
                    });
                    Message::MetodoHecho(que, hecho)
                });
                self.latir(context);
            }
            Message::MetodoHecho(que, hecho) => {
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let mut texto = match (&hecho.instalado, &hecho.hallado) {
                    (Err(motivo), _) => {
                        i18n::texto_de_metodo_fallo(&e, &self.ultimo_metodo, motivo, &hecho.comando)
                    }
                    (Ok(()), Some(ruta)) => {
                        textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string())
                    }
                    // Se instaló y no aparece: es un fallo que hay que decir, no un «hecho».
                    (Ok(()), None) => e.ffmpeg_no_encontrado.clone(),
                };
                match &hecho.path {
                    Some(Ok(resumen)) if resumen.anadida => {
                        texto.push(' ');
                        texto.push_str(&i18n::texto_del_path(&e, resumen));
                        texto.push(' ');
                        texto.push_str(&e.path_reinicio);
                    }
                    Some(Ok(resumen)) => {
                        texto.push(' ');
                        texto.push_str(&i18n::texto_del_path(&e, resumen));
                    }
                    Some(Err(motivo)) => {
                        texto.push(' ');
                        texto.push_str(&i18n::texto_de_path_fallido(
                            &e,
                            &hecho
                                .hallado
                                .as_deref()
                                .and_then(std::path::Path::parent)
                                .map(|carpeta| carpeta.display().to_string())
                                .unwrap_or_default(),
                            motivo,
                        ));
                    }
                    None => {}
                }
                self.mensaje = texto.clone();
                let bien = hecho.instalado.is_ok();
                match que {
                    ultra_tools::instaladores::Que::Ffmpeg => {
                        self.aviso_ffmpeg = if bien {
                            Aviso::Terminado
                        } else {
                            Aviso::Fallo(texto)
                        };
                    }
                    ultra_tools::instaladores::Que::WhisperCpp => {
                        self.aviso_whisper = if bien {
                            Aviso::Terminado
                        } else {
                            Aviso::Fallo(texto)
                        };
                        if bien && let Some(ruta) = hecho.hallado.clone() {
                            self.elegir_motor_instalado(&ruta);
                        }
                    }
                }
            }
            Message::DescubrimientoTerminado {
                proveedor,
                resultado,
            } => {
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let Some(id) = ProviderId::new(proveedor) else {
                    return;
                };
                self.descubriendo.remove(&id);
                match resultado {
                    Ok(reporte) => {
                        // El proveedor pudo borrarse mientras se descubría: entonces no se
                        // escribe nada y se dice, sin tratarlo como un fallo.
                        if !self.ajustes.aplicar_descubrimiento(&id, &reporte) {
                            self.mensaje = e.proveedor_quitado.clone();
                            return;
                        }
                        let modelos = reporte.models.len();
                        let confirmados = reporte
                            .models
                            .iter()
                            .filter(|modelo| {
                                modelo.caps.values().any(|estado| estado.value == Tri::Yes)
                            })
                            .count();
                        let mut texto = textos_con(
                            &e.descubrimiento_terminado,
                            "{ $models }",
                            &modelos.to_string(),
                        );
                        texto = textos_con(&texto, "{ $confirmed }", &confirmados.to_string());
                        // Se guarda **aquí**, en el hilo de la interfaz, y no en el de fondo:
                        // el fichero lo escribe un solo sitio. Y se llama al guardado del
                        // modelo en vez de a `self.guardar()` porque aquel pisaría el mensaje
                        // con «configuración guardada» y el usuario perdería el recuento.
                        self.aplicar_ruta_del_motor();
                        self.aplicar_modelo_del_motor();
                        self.mensaje = match self.ajustes.guardar(&self.ruta) {
                            Ok(()) => texto,
                            Err(motivo) => motivo,
                        };
                    }
                    Err(motivo) => {
                        // El proveedor sigue dado de alta, sin capacidades descubiertas.
                        self.mensaje =
                            textos_con(&e.descubrimiento_fallido, "{ $reason }", &motivo);
                    }
                }
            }
            Message::ComprobarWhisper => {
                // Lo primero es buscar **whisper-cli donde ya esté** —el PATH, la carpeta de
                // binarios de la aplicación y la ruta que ya estuviera configurada— y pedirle la
                // ayuda para comprobar que responde: un motor al que le falta una biblioteca está
                // en su sitio y no arranca. Si aparece, no se descarga nada.
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let configurado = self.ajustes.ruta_del_motor();
                if let Some(hallazgo) = ultra_tools::whisper_cpp::donde_esta(configurado.as_deref())
                {
                    self.aviso_whisper = Aviso::Terminado;
                    let ruta = hallazgo.ruta;
                    self.elegir_motor_instalado(&ruta);
                    let mut texto =
                        textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string());
                    if let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(&ruta)
                        && resumen.anadida
                    {
                        texto.push(' ');
                        texto.push_str(&i18n::texto_del_path(&e, &resumen));
                        texto.push(' ');
                        texto.push_str(&e.path_reinicio);
                    }
                    self.mensaje = texto;
                } else {
                    // No está: se pregunta **con qué** instalarlo, con la lista de lo que hay en
                    // este equipo y la descarga directa siempre al final.
                    self.preguntando_metodo = Some(PreguntaDeMetodo::nueva(
                        ultra_tools::instaladores::Que::WhisperCpp,
                    ));
                }
            }
            Message::ProbarConexion => {
                // Una segunda pulsación mientras la primera prueba está en curso no hace nada. Se
                // ignora aquí y no deshabilitando el botón, que le quitaba el foco.
                if self.probando {
                    return;
                }
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                let base = self.formulario.url.clone();
                // De dónde viene el proveedor que se está probando. Es la diferencia entre
                // preguntarle a una API y mirar el disco: un motor local no tiene dirección, y
                // exigirle una era el fallo que contestaba «no hay dirección configurada».
                let ubicacion = self.formulario.ubicacion.clone();
                // La clave se lee **de donde está**, según el tipo y el nombre que dice el
                // formulario: es la misma que usará el servicio, así que no puede haber
                // desajuste entre lo que se prueba y lo que se va a usar.
                //
                // Antes se probaba con lo escrito en el campo de la clave, que en realidad era
                // el **nombre** —«GROQ_API_KEY»— y se mandaba como si fuera el valor: el
                // proveedor contestaba que no, y parecía que la variable de entorno no se
                // leía. No era eso: se estaba mandando el nombre en lugar de la clave.
                let clave = self.clave_del_formulario();
                self.probando = true;
                self.resultado_prueba = e.probando.clone();
                self.mensaje = e.probando.clone();
                context.spawn_background(move |_| {
                    // El hilo devuelve **datos**: el traductor no cruza de hilo.
                    let resultado = match crate::probar::comprobacion(
                        ubicacion.as_ref(),
                        &base,
                        clave.as_ref(),
                    ) {
                        Ok(comprobado) => ResultadoDePrueba::Bien(comprobado),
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
                    ResultadoDePrueba::Bien(comprobado) => {
                        let cuantos = match comprobado {
                            crate::probar::Comprobado::Remoto { modelos }
                            | crate::probar::Comprobado::Local { modelos, .. } => modelos,
                        }
                        .to_string();
                        let ok = textos
                            .format("settings-connection-ok", &[("count", Arg::Text(&cuantos))]);
                        match comprobado {
                            crate::probar::Comprobado::Remoto { .. } => ok,
                            crate::probar::Comprobado::Local { programa, .. } => {
                                // Un motor local contesta dos cosas: cuántos modelos tiene y
                                // dónde está. La segunda se dice con el mensaje que ya existe
                                // para «esto está instalado aquí», que está traducido en los 74
                                // idiomas; la ruta es el dato con el que se arregla el problema.
                                let donde = textos.format(
                                    "settings-ffmpeg-installed",
                                    &[("path", Arg::Text(&programa.display().to_string()))],
                                );
                                // Con punto entre las dos frases: el mensaje del recuento no
                                // lo lleva, y pegado con un espacio se oiría «…: 1 Instalado
                                // en…», que se lee como si el uno formara parte de la ruta.
                                let separador = if ok.ends_with(['.', '!', '?']) {
                                    " "
                                } else {
                                    ". "
                                };
                                format!("{ok}{separador}{donde}")
                            }
                        }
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
                // Los números de sección de una página no son los de la otra: al cambiar de
                // página hay que empezar de cero, o el primer Ctrl+1 de la página nueva se
                // callaría por creerse ya anunciado.
                self.seccion_anunciada = None;
            }
            Message::AbrirClave => self.clave_escribiendo = Some(String::new()),
            Message::ClaveTexto(texto) => {
                if let Some(escrito) = &mut self.clave_escribiendo {
                    *escrito = texto;
                }
            }
            Message::ClaveCerrada(resultado) => {
                // El diálogo ya dice qué botón se pulsó: el principal crea o reemplaza, el
                // secundario borra, y cerrar sin más no toca nada.
                let escrita = self.clave_escribiendo.take().unwrap_or_default();
                let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                match resultado {
                    ContentDialogResult::Primary => {
                        let Some((origen, nombre)) = self.credencial_del_formulario() else {
                            return;
                        };
                        if nombre.is_empty() {
                            self.mensaje = e.clave_sin_nombre.clone();
                            return;
                        }
                        let clave = crate::llavero::Clave::nueva(escrita);
                        self.mensaje = match crate::llavero::guardar(origen, &nombre, &clave) {
                            Ok(()) => {
                                let mut aviso = e.clave_guardada.clone();
                                // Con una variable de entorno hay que decirlo: el servicio que
                                // ya está marcha no la verá hasta que se reinicie, porque su
                                // entorno quedó fijado cuando arrancó.
                                if origen == Origen::Entorno {
                                    aviso = format!("{aviso} {}", e.clave_reinicio);
                                }
                                aviso
                            }
                            Err(motivo) => motivo,
                        };
                    }
                    ContentDialogResult::Secondary => {
                        let Some((origen, nombre)) = self.credencial_del_formulario() else {
                            return;
                        };
                        self.mensaje = match crate::llavero::borrar(origen, &nombre) {
                            Ok(()) => e.clave_borrada.clone(),
                            Err(motivo) => motivo,
                        };
                    }
                    // Cerrar sin más no toca nada: es lo mismo que «Cancelar». El comodín está
                    // porque el enumerado es `non_exhaustive`: una variante nueva del toolkit
                    // tiene que caer aquí, en no tocar nada, y no romper la compilación.
                    _ => {}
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
                    let carpeta = self.carpeta_modelos();
                    self.mensaje = match ultra_tools::modelos::borrar(&carpeta, &id) {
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
                    // Lo que ya no está en el disco no se puede usar: la sección 3 deja de
                    // ofrecerlo en el acto, y no al reabrir la ventana.
                    let _ = self.ajustes.sembrar_modelos_locales();
                }
            }
            Message::DescargarModelo(id) => {
                self.modelo_en_curso = Some(id.clone());
                self.aviso_modelo = Aviso::Empezando(None);
                let id_trabajo = id.clone();
                self.progreso.store(0, Ordering::Relaxed);
                let progreso = Arc::clone(&self.progreso);
                self.total_descarga = None;
                // La carpeta se resuelve **aquí**, en el hilo de la ventana: el trabajo se lleva
                // una ruta propia y no depende de que la configuración siga igual mientras baja.
                let carpeta = self.carpeta_modelos();
                context.spawn_background(move |_| {
                    let resultado =
                        ultra_tools::modelos::descargar(&carpeta, &id_trabajo, &mut |aviso| {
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
                } else if matches!(
                    self.aviso_whisper,
                    Aviso::Empezando(_) | Aviso::Avance(_, _) | Aviso::Descomprimiendo
                ) {
                    // La descarga del motor de whisper.cpp se cuenta igual que la de FFmpeg: el
                    // porcentaje lo escribe el hilo en el atómico y lo lee este latido.
                    self.aviso_whisper = if porcentaje >= 100 {
                        Aviso::Descomprimiendo
                    } else {
                        Aviso::Avance(u64::from(porcentaje), Some(100))
                    };
                    let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
                    self.mensaje = self.aviso_whisper.texto(&e);
                    self.latir(context);
                } else if self.modelo_en_curso.is_some() {
                    // **Lo mismo para los modelos, y esto faltaba.** El latido solo miraba a
                    // FFmpeg, así que la descarga de un modelo no actualizaba su aviso: la barra
                    // se quedaba en cero y el texto no decía ningún porcentaje hasta el final.
                    // El aviso se reconstruye desde el atómico, que es lo único que el hilo de
                    // descarga escribe.
                    // Se queda en `Avance` también al llegar al 100 %: **un modelo no se
                    // descomprime** —el fichero se escribe tal cual y solo se renombra—, y decirlo
                    // sería mentir. Además `Descomprimiendo` no tiene porcentaje, así que el texto
                    // volvería a «0 %» justo al terminar de bajar los gigabytes. El final de verdad
                    // lo trae `AvisoModelo(…, Terminado)`, que es quien suelta el modelo en curso.
                    self.aviso_modelo = Aviso::Avance(porcentaje.min(100) as u64, Some(100));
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
                if matches!(self.aviso_modelo, Aviso::Terminado) {
                    // Un modelo recién descargado es un modelo que el proveedor local ya puede
                    // usar: la sección 3 tiene que ofrecerlo en cuanto está, sin esperar a
                    // cerrar y volver a abrir la ventana.
                    let _ = self.ajustes.sembrar_modelos_locales();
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
        piezas.push(etiqueta_de_seccion(e.seccion_alta.clone()).into());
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
                        // Primer control de la sección: aquí cae el foco de Ctrl+1.
                        .element_ref(&self.refs_primer_control[0])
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
                    // ── La credencial: el tipo, el nombre y la clave ────────────────
                    //
                    // El tipo decide qué se pide: con una variable de entorno o una entrada del
                    // almacén, el **nombre** de esa variable o de esa entrada; con «ninguna»,
                    // nada. El campo de la clave ya no está aquí: se crea desde su propio
                    // panel, y así el nombre no se puede confundir con el valor.
                    {
                        let mut piezas: Vec<View> = vec![
                            ComboBox::new()
                                .automation_name(e.tipo_credencial.clone())
                                .items_source(e.tipos.to_vec())
                                .selected_index(Some(self.formulario.tipo))
                                .on_selection_changed(context.callback(Message::CambiarTipo))
                                .into(),
                        ];
                        if self.formulario.tipo != SIN_CREDENCIAL {
                            piezas.push(
                                TextBox::new()
                                    .header(e.nombre_credencial.clone())
                                    .automation_name(e.nombre_credencial.clone())
                                    .text(self.formulario.credencial.clone())
                                    .on_text_changed(context.callback(|texto: Rc<str>| {
                                        Message::EditCredencial(texto.to_string())
                                    }))
                                    .into(),
                            );
                            piezas.push(self.bloque_de_la_clave(context, &e));
                        }
                        StackPanel::new().spacing(6.0).children(piezas)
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
        piezas.push(etiqueta_de_seccion(e.seccion_proveedores.clone()).into());
        let total_proveedores = vista.proveedores.len();
        // Las filas van en un \`ListView\`, no en un \`StackPanel\` de \`Border\`. El motivo está medido:
        // dentro de un \`StackPanel\`, WinUI consume las flechas para su navegación direccional
        // **antes** del enrutado y ningún manejador las ve —ni el preview del borde, ni el de la
        // fila, ni \`key_up\`, ni un acelerador con \`Up\`/\`Down\`—. Un control de lista sí las gestiona.
        let mut filas_proveedores: Vec<View> = Vec::new();
        // La plantilla del rótulo, una sola vez: compone la etiqueta de cada fila.
        let plantilla_fila = textos.text("settings-row-position");
        // Los nombres, para que el cierre del aviso componga la etiqueta sin releer el estado.
        let nombres_proveedores: Vec<String> = vista
            .proveedores
            .iter()
            .map(|fila| fila.nombre.clone())
            .collect();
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
            // La confirmación del borrado es un **diálogo modal** (ver `dialogo_de_borrado`), no
            // dos botones que aparecen en la fila: lo pedido era un modal, y así se dice lo que
            // va a pasar sin obligar a recorrer la lista buscando dónde han aparecido.
            let botones: View = {
                let mut editar = Button::new()
                    .automation_name(format!("editar el proveedor {} ({posicion})", fila.nombre))
                    .content(e.editar.clone())
                    .on_click(context.message(Message::Editar(fila.id.clone())));
                // El foco de Ctrl+2 va aquí, y no a la lista: en esta revisión de Reactor
                // `ListBox` **no admite** `element_ref` (lo admiten TextBox, Button, ComboBox,
                // Border, CheckBox, Slider y unos pocos más), así que el primer control de la
                // sección al que se puede llevar el foco es el primer botón de la primera fila.
                if indice == 0 {
                    editar = editar.element_ref(&self.refs_primer_control[1]);
                }
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .children((
                        editar,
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

            // El nombre accesible va en la **raíz del ítem**, que es de donde WinUI lo toma para
            // el elemento de lista. Medido: puesto en un hijo no llega, y el elemento sale con
            // nombre vacío —el lector dice «elemento de lista 2 de 3» y nada más—. Es un Border
            // porque es lo que ListBox acepta como vista y lo que lleva automation_name:
            // ListBoxItem no implementa IntoViews.
            let etiqueta = etiqueta_de_fila(&plantilla_fila, &nombres_proveedores, Some(indice));
            // El ítem es un **Border** con nombre: es lo que `ListBox` acepta como vista y lo
            // que lleva `automation_name`. `ListBoxItem` no implementa `IntoViews`, así que no
            // sirve como elemento.
            filas_proveedores.push(
                Border::new()
                    .automation_name(etiqueta)
                    .padding(Thickness::new(2.0, 2.0, 2.0, 2.0))
                    .content(
                        StackPanel::new()
                            .spacing(4.0)
                            .children([texto_fila, botones]),
                    )
                    .into(),
            );
        }
        if !filas_proveedores.is_empty() {
            piezas.push(
                // `ListBox` y no `ListView`, y es lo que hace que el nombre llegue. Medido:
                // `ListView::items` exige `DataItem`, que **no tiene `automation_name`**, así que
                // el elemento salía con nombre vacío y el lector decía «elemento de lista 2 de 3»
                // y nada más. `ListBox::items` acepta `Vec<View>`, y ahí el nombre del `Border` sí
                // llega. Las flechas siguen funcionando: las dos son listas nativas.
                ListBox::new().items(filas_proveedores).into(),
            );
        }

        // ── Sección 3: la cadena de modelos por habilidad ───────────────────
        //
        // Una lista de **modelos**, no de proveedores, agrupada por habilidad: lo que el
        // usuario elige es qué modelo atiende cada cosa y en qué orden. Los modelos que se
        // ofrecen salen del descubrimiento, así que solo se puede elegir de lo que consta.
        piezas.push(etiqueta_de_seccion(e.cadena_titulo.clone()).into());

        // El desplegable de habilidad, y **el primer control enfocable de la sección**: aquí
        // es donde cae el foco de Ctrl+3, no en el título.
        let habilidades: Vec<String> = vista.cadena.habilidades.clone();
        let hay_habilidades = !habilidades.is_empty();
        piezas.push(
            ComboBox::new()
                .header(e.cadena_habilidad.clone())
                .automation_name(e.cadena_habilidad_nombre.clone())
                .items_source(habilidades)
                .selected_index(if hay_habilidades {
                    Some(vista.cadena.elegida)
                } else {
                    None
                })
                .on_selection_changed(context.callback(Message::ElegirHabilidad))
                .element_ref(&self.refs_primer_control[2])
                .into(),
        );

        // El botón de añadir, que abre y cierra el panel de modelos disponibles.
        let hay_disponibles = !vista.cadena.disponibles.is_empty();
        let mut anadir = Button::new()
            .automation_name(textos_con(
                &e.cadena_anadir,
                "{ $capability }",
                &vista.cadena.habilidad,
            ))
            .content(e.anadir_a_cadena.clone())
            .is_enabled(hay_disponibles)
            .on_click(context.message(Message::AlternarEligiendoModelo));
        if !hay_disponibles {
            // El motivo de que esté apagado, que es lo que hace falta para arreglarlo: un
            // botón deshabilitado sin explicación deja al usuario sin salida. Y hay **dos**
            // motivos que dejan la lista vacía y significan lo contrario: que no haya nada
            // descubierto, o que ya esté todo puesto. Decirle «configura un proveedor» a
            // quien ya lo tiene todo montado lo manda a arreglar lo que no está roto.
            let motivo = if vista.cadena.completo {
                e.cadena_anadir_completo.clone()
            } else {
                e.cadena_anadir_vacio.clone()
            };
            anadir = anadir.automation_help_text(motivo);
        }
        piezas.push(anadir.into());

        // El panel de disponibles, en el árbol **solo mientras está abierto**: un panel que
        // existiera siempre y estuviera oculto sería un control más que el lector tendría que
        // recorrer sin motivo.
        if self.eligiendo_modelo && hay_disponibles {
            let mut opciones: Vec<View> = Vec::new();
            for ofrecido in &vista.cadena.disponibles {
                let mut etiqueta = textos_con(&e.cadena_fila, "{ $model }", &ofrecido.modelo);
                etiqueta = textos_con(&etiqueta, "{ $provider }", &ofrecido.proveedor_nombre);
                opciones.push(
                    Button::new()
                        .automation_name(etiqueta.clone())
                        .content(etiqueta)
                        .on_click(
                            context.message(Message::Escalon(Accion::AnadirModeloACadena {
                                proveedor: ofrecido.proveedor.clone(),
                                modelo: ofrecido.modelo.clone(),
                            })),
                        )
                        .into(),
                );
            }
            piezas.push(StackPanel::new().spacing(4.0).children(opciones).into());
        }

        // Las filas de la cadena, en orden de prioridad.
        // Las filas de la cadena, en **una lista navegable**: es la misma que usa la sección 2
        // para los proveedores, y no por copiar: sin semántica de lista no hay flechas entre
        // filas, y el lector solo puede ir botón a botón con el tabulador.
        //
        // Lo que hace falta para que funcione, y está medido: el nombre accesible va en el
        // **elemento de la lista**, no en el texto de dentro. WinUI no compone el nombre de la
        // fila a partir de su contenido cuando la fila lleva **varios** controles —aquí lleva un
        // texto y tres botones—, así que sin nombre propio el lector diría «1 de 3» y nada más.
        let total = vista.cadena.filas.len();
        let mut filas_cadena: Vec<View> = Vec::new();
        for fila in &vista.cadena.filas {
            let mut texto = textos_con(&e.cadena_fila, "{ $model }", &fila.modelo);
            texto = textos_con(&texto, "{ $provider }", &fila.proveedor_nombre);
            let visible: View = texto_que_se_oye(format!("{}. {texto}", fila.posicion)).into();

            let mut subir = textos_con(&e.cadena_subir, "{ $model }", &fila.modelo);
            subir = textos_con(&subir, "{ $provider }", &fila.proveedor_nombre);
            subir = textos_con(&subir, "{ $position }", &fila.posicion.to_string());
            let mut bajar = textos_con(&e.cadena_bajar, "{ $model }", &fila.modelo);
            bajar = textos_con(&bajar, "{ $provider }", &fila.proveedor_nombre);
            bajar = textos_con(&bajar, "{ $position }", &fila.posicion.to_string());
            let mut quitar = textos_con(&e.cadena_quitar, "{ $model }", &fila.modelo);
            quitar = textos_con(&quitar, "{ $provider }", &fila.proveedor_nombre);

            // El nombre de la fila dice **qué es**, de quién y en qué prioridad. El texto
            // visible dice casi lo mismo, pero el accesible añade las palabras «Modelo» y
            // «proveedor»: al recorrer veinte filas seguidas, los valores sueltos no dicen qué
            // es cada cosa.
            let mut nombre = textos_con(&e.cadena_fila_accesible, "{ $model }", &fila.modelo);
            nombre = textos_con(&nombre, "{ $provider }", &fila.proveedor_nombre);
            nombre = textos_con(&nombre, "{ $position }", &fila.posicion.to_string());

            // `posicion` empieza en 1 y la pone `vista.rs`, así que esta resta no puede
            // bajar de cero. Se deja dicho porque el cero es justo donde el índice de
            // arriba sí desborda.
            let indice = fila.posicion - 1;
            filas_cadena.push(
                Border::new()
                    .automation_name(nombre)
                    .padding(Thickness::new(2.0, 2.0, 2.0, 2.0))
                    .content(
                        StackPanel::new().spacing(4.0).children((
                            visible,
                            StackPanel::new()
                                .orientation(Orientation::Horizontal)
                                .spacing(8.0)
                                .children((
                                    Button::new()
                                        .automation_name(subir)
                                        .content(e.subir.clone())
                                        .is_enabled(fila.posicion > 1)
                                        .on_click(context.message(Message::Escalon(
                                            Accion::MoverModeloEnCadena {
                                                desde: indice,
                                                // `saturating_sub` y no `- 1`: en la
                                                // primera fila el índice es 0, y restar
                                                // desborda **antes** de que el botón
                                                // deshabilitado sirva de nada. Reventaba la
                                                // ventana entera al pintarla, con la primera
                                                // fila que tuviera la cadena.
                                                hacia: indice.saturating_sub(1),
                                            },
                                        ))),
                                    Button::new()
                                        .automation_name(bajar)
                                        .content(e.bajar.clone())
                                        .is_enabled(fila.posicion < total)
                                        .on_click(context.message(Message::Escalon(
                                            Accion::MoverModeloEnCadena {
                                                desde: indice,
                                                hacia: indice + 1,
                                            },
                                        ))),
                                    Button::new()
                                        .automation_name(quitar)
                                        .content(e.quitar.clone())
                                        .on_click(context.message(Message::Escalon(
                                            Accion::QuitarModeloDeCadena { indice },
                                        ))),
                                )),
                        )),
                    )
                    .into(),
            );
        }
        if filas_cadena.is_empty() {
            // Sin filas, el texto va **fuera** de la lista y no dentro: una lista con una fila
            // de relleno sería una fila más que recorrer para oír que no hay nada.
            piezas.push(
                TextBlock::new()
                    .text(textos_con(
                        &e.cadena_vacia,
                        "{ $capability }",
                        &vista.cadena.habilidad,
                    ))
                    .into(),
            );
        } else {
            piezas.push(
                ListBox::new()
                    .automation_name(textos_con(
                        &e.cadena_lista_nombre,
                        "{ $capability }",
                        &vista.cadena.habilidad,
                    ))
                    .items(filas_cadena)
                    .into(),
            );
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
        piezas.push(etiqueta_de_seccion(e.seccion_ffmpeg.clone()).into());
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
                        // Primer control de la sección: aquí cae el foco de Ctrl+1.
                        .element_ref(&self.refs_primer_control_componentes[0])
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

        // El motor de Whisper: su nombre, la ayuda, y el estado con su botón.
        //
        // **No hay campo de ruta ni botón de examinar.** La aplicación localiza whisper-cli sola
        // —el PATH, su carpeta de binarios y la ruta que ya estuviera configurada—, así que pedirle
        // al usuario que la escriba era trabajo de más, y encima se perdía al cerrar la ventana.
        piezas.push(texto_que_se_oye(e.motor.clone()).into());
        piezas.push(texto_que_se_oye(e.motor_ayuda.clone()).into());

        // La descarga del motor, con el mismo patrón que FFmpeg: estado, botón y barra. El motor
        // se baja de las versiones de whisper.cpp y se queda en nuestra carpeta de herramientas;
        // no se toca el PATH ni se instala nada en el sistema.
        piezas.push(
            TextBlock::new()
                .automation_name(e.motor.clone())
                .text(self.estado_whisper_texto(&e))
                // La misma región viva que la línea de estado: el avance se anuncia solo.
                .automation_live_setting(AutomationLiveSetting::Polite)
                .into(),
        );
        piezas.push(
            StackPanel::new()
                .orientation(Orientation::Horizontal)
                .spacing(8.0)
                .children((
                    Button::new()
                        .automation_name(e.motor_descargar.clone())
                        .content(e.motor_descargar.clone())
                        .on_click(context.message(Message::ComprobarWhisper)),
                    ProgressBar::new()
                        .minimum(0.0)
                        .maximum(100.0)
                        .value(self.aviso_whisper.porcentaje().unwrap_or(0.0))
                        .is_indeterminate(false),
                ))
                .into(),
        );

        // Los modelos, con un desplegable en vez de una lista plana.
        //
        // Antes eran once filas seguidas, cada una con su texto y su botón: para llegar al último
        // había que atravesar los diez anteriores, y el que estaba en caché y el que no se
        // distinguían solo por una palabra. Con el desplegable se elige uno y se ve **solo su**
        // estado y **solo su** botón.
        // ── Sección 2: los modelos ──────────────────────────────────────────
        piezas.push(etiqueta_de_seccion(e.seccion_modelos.clone()).into());
        let opciones: Vec<String> = ultra_tools::modelos::catalogo()
            .iter()
            .map(|modelo| format!("{} ({} MB)", modelo.nombre, modelo.megabytes()))
            .collect();
        piezas.push(
            ComboBox::new()
                .automation_name(e.modelo_selector.clone())
                .items_source(opciones)
                .selected_index(Some(self.modelo_elegido))
                // Primer control de la sección: aquí cae el foco de Ctrl+2.
                .element_ref(&self.refs_primer_control_componentes[1])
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

        // **Sin motor no se descarga ningún modelo**, y se dice por qué en vez de dejar un botón
        // muerto: los pesos viven en la subcarpeta models del motor de whisper.cpp, así que sin
        // motor no hay dónde ponerlos ni quién los use. El botón no se dibuja y en su lugar va la
        // explicación, que es lo que el usuario necesita para saber qué hacer (el botón de arriba).
        let sin_motor = self.motor.is_none();
        if sin_motor {
            piezas.push(texto_que_se_oye(e.modelo_sin_motor.clone()).into());
        }

        // El botón contextual: descargar si falta, eliminar si está. Y la confirmación inline,
        // igual que en los proveedores —«No» primero, para que el foco caiga en el seguro—.
        if let Some(modelo) = ultra_tools::modelos::catalogo()
            .get(self.modelo_elegido)
            .filter(|_| !sin_motor)
        {
            let nombre = modelo.nombre.to_string();
            let en_cache = ultra_tools::modelos::esta_en_cache(&self.carpeta_modelos(), modelo.id);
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
                            // «Descargando…» a secas: la plantilla con nombre y porcentaje metería
                            // sus huecos en el nombre accesible, y el porcentaje sería el de otro
                            // modelo. Del que sí baja ya lo dice su propio bloque de estado.
                            format!(
                                "{} {nombre}. {}",
                                e.modelo_descargar, e.modelo_descargando_generico
                            )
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
        //
        // **El nombre es el mensaje, no la etiqueta fija.** Con `automation_name(e.estado)` el
        // volcado mostraba `Name=[Estado de la configuración] Text=[Groq (1 de 3)]`, y NVDA
        // anuncia **el nombre**: el usuario oía «Estado de la configuración» en vez de la fila.
        // Quitarlo del todo tampoco vale: medido, el `TextBlock` desaparece del árbol y con él la
        // región viva, porque una región viva necesita nombre para publicarse. Se le pone el
        // mensaje, que es lo que se quiere oír y lo único que cambia.
        piezas.push(
            TextBlock::new()
                .automation_name(self.mensaje.clone())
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

        // La confirmación del borrado de un **proveedor** es un diálogo modal y se cuelga del
        // contenido de esta página, más abajo. La del borrado de un **modelo** sigue siendo
        // inline: no se tocó en esta fase, y es incoherencia conocida.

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
        // El diálogo del borrado se cuelga **aquí** y no de la raíz: `content_dialog` es una
        // sola ranura por contenedor y cada llamada la sobrescribe, así que dos diálogos en el
        // mismo dueño dejarían uno fuera. `ultra-ui-win` encadena tres sobre la misma rejilla y
        // por eso solo abre el último; aquí se reparten.
        let interior_servicio: View = StackPanel::new()
            .spacing(12.0)
            .automation_name(textos.text("settings-providers"))
            .children(piezas_servicio)
            .content_dialog(self.dialogo_de_borrado(context, &e));
        let panel_servicio: View = interior_servicio;
        let interior_componentes: View = StackPanel::new()
            .spacing(12.0)
            .automation_name(textos.text("settings-local-components"))
            .children(piezas_componentes)
            // El diálogo de métodos se cuelga **aquí**, y no de la raíz ni del panel de
            // servicio, porque `content_dialog` es una sola ranura por contenedor: la raíz ya
            // lleva el de la clave y el panel de servicio el del borrado, y los métodos solo se
            // piden desde esta página.
            .content_dialog(self.dialogo_de_metodo(context, &e));
        let panel_componentes: View = interior_componentes;

        // El panel se cambia eligiendo cuál se pasa como contenido: Reactor no tiene un
        // contenedor de páginas en esta revisión, y montar los dos y ocultar uno deja al lector
        // anunciando lo que no se ve.
        let contenido: View = if self.seccion == "componentes" {
            panel_componentes
        } else {
            panel_servicio
        };

        // ── La lista de secciones ───────────────────────────────────────────
        //
        // Son **botones de opción** y no un NavigationView, y no es una preferencia: el árbol no
        // acepta que se le pida el foco —el motivo entero, en el campo ref_secciones—, así que con
        // él no se puede cumplir «el foco va al elemento visible». Envolverlo en un borde
        // enfocable lo cumplía a medias y metía **un grupo de más** en el recorrido del lector de
        // pantalla, que es lo que reportó quien lo usa: al abrir y con Ctrl+Alt+L se oía un
        // contenedor en vez de la sección. Se cambia el árbol por lo que sí se puede enfocar.
        //
        // El grupo lleva el nombre de la página y cada opción el de su sección, así que al llegar
        // se oye qué es y cuál está elegida. is_checked marca la sección activa: es lo que hace
        // que la lista refleje lo que se está viendo.
        //
        // Y con el NavigationView se van dos cosas que aquí no hacen falta: su propio grupo —que
        // duplicaba el nombre— y el botón de plegar el panel, que con dos secciones fijas no tiene
        // nada que plegar y quien lo usa informó de que no hacía nada.
        let secciones: View = StackPanel::new()
            .spacing(8.0)
            .automation_name(textos.text("settings-title"))
            .children((
                TextBlock::new().text(textos.text("settings-title")),
                RadioButton::new()
                    .group_name("secciones")
                    .automation_name(textos.text("settings-providers"))
                    .content(textos.text("settings-providers"))
                    .is_checked(self.seccion != "componentes")
                    .on_checked(context.callback(|_: Option<bool>| {
                        Message::CambiarSeccion("servicio".to_string())
                    }))
                    .element_ref(&self.ref_secciones[0]),
                RadioButton::new()
                    .group_name("secciones")
                    .automation_name(textos.text("settings-local-components"))
                    .content(textos.text("settings-local-components"))
                    .is_checked(self.seccion == "componentes")
                    .on_checked(context.callback(|_: Option<bool>| {
                        Message::CambiarSeccion("componentes".to_string())
                    }))
                    .element_ref(&self.ref_secciones[1]),
            ))
            .into();

        let cuerpo: Vec<View> = vec![
            secciones,
            contenido,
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
        // La «L» de Ctrl+Alt+L, por el mismo motivo: AcceleratorKey no tiene ninguna letra salvo
        // la «R», así que este atajo tampoco puede declararse como acelerador.
        const LETRA_ELE: u32 = 0x4C; // tecla «L»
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
            let al_arbol: Callback<()> = context.message(Message::IrAlArbol);
            RoutedCallback::new(move |evento: KeyEventInfo| {
                // Ctrl+Alt+L va primero: comparte el Control con los dígitos y se distingue por el
                // Alt, así que si se mirara después, el atajo del árbol no llegaría nunca.
                if evento.modifiers.contains(InputModifiers::CONTROL)
                    && evento.modifiers.contains(InputModifiers::ALT)
                {
                    if evento.key.0 == LETRA_ELE {
                        al_arbol.call(());
                        return true;
                    }
                    return false;
                }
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
        // Los diálogos se montan **en el árbol** y se abren con estado: cerrarlos los deja en el
        // árbol, así que no hay un control de más que el lector recorra —están cerrados y no se
        // alcanzan—. El de la clave, colgado de la raíz.
        // El diálogo se arma **antes** de la llamada: `window_frame` toma prestado `context`
        // para siempre, así que dentro de sus argumentos ya no se le puede pasar otra vez.
        let dialogo_clave = self.dialogo_de_la_clave(context, &e);
        context.window_frame(
            textos.text("settings-title"),
            Border::new()
                .padding(Thickness::from(0.0))
                .on_preview_key_down(atajos)
                .content(StackPanel::new().spacing(12.0).children(cuerpo))
                .content_dialog(dialogo_clave),
        )
    }
}

impl AjustesWindow {
    /// Anuncia el nombre de una sección **por la región viva**, y solo cuando se cambia de una.
    ///
    /// El anuncio ya no depende de que el foco llegue a ninguna parte: antes se conseguía
    /// llevando el foco al rótulo, y eso obligaba a que el rótulo fuera un control enfocable
    /// —un `TextBox` de solo lectura—, que además se quedaba en el orden de tabulación.
    /// Ahora el foco va al primer control de la sección y el nombre se dice por `self.mensaje`,
    /// que es la línea de estado declarada como región viva: el lector la anuncia cuando cambia
    /// su texto.
    ///
    /// Por eso se compara con la última anunciada (`seccion_anunciada`): si no, pulsar dos veces
    /// el mismo atajo —o volver a él después de tabular— repetiría el nombre de la sección, y el
    /// nombre ya se oyó al entrar.
    ///
    /// `componentes` elige la tabla de títulos, porque los números de Ctrl+1/2/3 de una página
    /// no tienen nada que ver con los de la otra.
    fn anunciar_seccion(&mut self, numero: usize, componentes: bool) {
        if self.seccion_anunciada == Some(numero) {
            return;
        }
        self.seccion_anunciada = Some(numero);
        let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
        // Siempre tres huecos: la página de componentes solo usa dos y el tercero queda vacío.
        let titulos: [&str; 3] = if componentes {
            [e.seccion_ffmpeg.as_str(), e.seccion_modelos.as_str(), ""]
        } else {
            [
                e.seccion_alta.as_str(),
                e.seccion_proveedores.as_str(),
                e.seccion_cadenas.as_str(),
            ]
        };
        let titulo = titulos.get(numero).copied().unwrap_or("");
        self.mensaje = textos_con(
            &i18n::textos(self.ajustes.idioma()).text("settings-section-announce"),
            "{ $section }",
            titulo,
        );
    }

    /// Pasa el modelo elegido en el desplegable a la configuración.
    ///
    /// El motor **no adivina** cuál usar: sin esto cae en su valor por defecto, que es un fichero
    /// solo-inglés que no descargamos.
    fn aplicar_modelo_del_motor(&mut self) {
        if self.ajustes.local_de_whisper().is_none() {
            return;
        }
        let Some(modelo) = ultra_tools::modelos::catalogo().get(self.modelo_elegido) else {
            return;
        };
        let _ = self
            .ajustes
            .fijar_modelo_del_motor(Some(modelo.id.to_string()));
    }

    /// Pasa lo que hay en el campo de la ruta a la configuración.
    ///
    /// Se hace al guardar y no con cada tecla: escribir en el campo no es haber decidido, y
    /// escribir el fichero a cada pulsación sería guardar cientos de veces lo mismo. Quien lo
    /// lee mientras tanto —la lista de modelos— usa el campo, no el fichero, así que ve el
    /// cambio igual.
    fn aplicar_ruta_del_motor(&mut self) {
        // Sin un motor local de Whisper no hay dónde apuntarla. Se deja estar en vez de impedir
        // guardar: un dato que no va a ninguna parte no puede bloquear el botón que sí hace cosas.
        if self.ajustes.local_de_whisper().is_none() {
            return;
        }
        // Lo que se guarda es **el motor que se encontró**, no lo que alguien escribió: así el
        // proveedor apunta al que está y no a una ruta que puede no existir.
        let _ = self.ajustes.fijar_ruta_del_motor(self.motor.clone());
    }

    /// La carpeta donde van los modelos: **junto al motor**, en su subcarpeta models.
    ///
    /// Se mira el motor encontrado y no la configuración guardada: si el botón acaba de instalar
    /// uno, la lista de modelos tiene que decir la verdad de ese motor sin esperar a guardar.
    fn carpeta_modelos(&self) -> std::path::PathBuf {
        crate::model::carpeta_de_modelos_para(self.motor.as_deref())
    }

    /// Arma el siguiente latido.
    ///
    /// Cuatro veces por segundo: lo bastante para que el porcentaje se mueva a la vista y en el
    /// oído, y lo bastante espaciado para que el lector no interrumpa lo que está diciendo. Un
    /// anuncio cada cien milisegundos sería información que nadie puede seguir.
    ///
    /// El temporizador entrega el mensaje en el hilo de la ventana, así que aquí no hay nada
    /// que cruce de hilo: el hilo de descarga solo ha escrito un número.
    fn latir(&mut self, context: &ComponentContext<Self>) {
        // El temporizador **se guarda**: descartarlo lo cancela (su `Drop` llama a `cancel`),
        // y el latido no llegaría nunca. Ver el campo `latido`.
        self.latido = Some(context.set_timeout(Duration::from_millis(250), Message::Latido));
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
        if ultra_tools::modelos::esta_en_cache(&self.carpeta_modelos(), modelo.id) {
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
                // Se mira **el PATH y nuestra carpeta**: en este equipo FFmpeg está en el PATH
                // del sistema, y decir «no encontrado» con él delante era el fallo.
                match ultra_tools::ffmpeg::ubicacion() {
                    Some(hallazgo) => {
                        textos_con_ruta(&e.ffmpeg_instalado, &hallazgo.ruta.display().to_string())
                    }
                    None => e.ffmpeg_no_encontrado.clone(),
                }
            }
            otro => otro.texto(e),
        }
    }

    /// Lo que se enseña del motor de whisper.cpp: la etapa de la descarga, o dónde quedó.
    fn estado_whisper_texto(&self, e: &Etiquetas) -> String {
        match &self.aviso_whisper {
            Aviso::Fallo(motivo) => motivo.clone(),
            Aviso::Terminado => match &self.motor {
                Some(ruta) => textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string()),
                None => e.ffmpeg_no_encontrado.clone(),
            },
            otro => otro.texto(e),
        }
    }

    /// Deja elegido el motor que se acaba de instalar, si no había ninguno.
    ///
    /// Sin esto el motor queda en la carpeta de herramientas y **nadie lo usa**: el servicio lo
    /// busca junto a la aplicación y en el PATH, no en los datos de la aplicación, así que el
    /// usuario tendría que ir a escribir la ruta a mano justo después de pedir que se lo bajaran.
    ///
    /// Y al elegir motor cambia la carpeta de modelos —los pesos cuelgan de él—, así que lo que ya
    /// estuviera descargado se muda antes: dejar los modelos atrás convertiría uno bajado hace un
    /// minuto en «pendiente de descarga», y se volverían a bajar gigabytes que ya están.
    fn elegir_motor_instalado(&mut self, ruta: &std::path::Path) {
        if self.motor.is_some() {
            return;
        }
        let antes = self.carpeta_modelos();
        self.motor = Some(ruta.to_path_buf());
        let despues = self.carpeta_modelos();
        if antes != despues {
            let _ = ultra_tools::modelos::adoptar(&antes, &despues);
        }
        self.aplicar_ruta_del_motor();
        self.aplicar_modelo_del_motor();
        let _ = self.ajustes.sembrar_modelos_locales();
    }

    /// Aplica una acción del núcleo y deja el resultado en la región viva.
    ///
    /// Lo que se dice depende de la acción: añadir y quitar un modelo tienen su propio
    /// mensaje, porque un «hecho» genérico no dice **qué** se hizo ni con qué modelo.
    fn aplicar_accion(&mut self, accion: &Accion) {
        let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
        // El nombre del modelo que se va a quitar hay que leerlo **antes** de quitarlo:
        // después ya no está en la cadena que se pueda consultar.
        let quitado = match accion {
            Accion::QuitarModeloDeCadena { indice } => self
                .ajustes
                .config()
                .chain_for(&self.ajustes.cadenas().habilidad)
                .and_then(|cadena| cadena.steps.get(*indice))
                .and_then(|paso| paso.model.clone())
                .unwrap_or_default(),
            _ => String::new(),
        };
        match vista::aplicar(&mut self.ajustes, accion) {
            Ok(()) => {
                self.mensaje = match accion {
                    Accion::AnadirModeloACadena { modelo, .. } => {
                        // Se cierra la lista al añadir: lo que ofrecía acaba de cambiar.
                        self.eligiendo_modelo = false;
                        let texto = textos_con(&e.cadena_modelo_anadido, "{ $model }", modelo);
                        textos_con(
                            &texto,
                            "{ $capability }",
                            &self.ajustes.cadenas().habilidad.slug(),
                        )
                    }
                    Accion::QuitarModeloDeCadena { .. } => {
                        textos_con(&e.cadena_modelo_quitado, "{ $model }", &quitado)
                    }
                    _ => e.hecho.clone(),
                };
            }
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
            // Una GPU remota también tiene dirección —el extremo del servicio—, y enseñarla es lo
            // que permite probarla. Antes se quedaba en cadena vacía como todo lo que no fuera
            // una API, así que su prueba tampoco podía funcionar.
            ultra_ai_config::ProviderLocation::RemoteGpu { endpoint, .. } => endpoint.clone(),
            // Un motor local no tiene dirección: lo que se comprueba de él está en el disco, y
            // de eso se encarga la prueba por su cuenta.
            ultra_ai_config::ProviderLocation::Local { .. } => String::new(),
        };
        // Y se recuerda de dónde viene: es lo que hace que «probar conexión» sepa que este
        // proveedor no se prueba con una petición sino mirando el motor.
        self.formulario.ubicacion = Some(proveedor.location.clone());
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

    /// El origen y el nombre de la credencial que dice el formulario, si usa alguna.
    fn credencial_del_formulario(&self) -> Option<(Origen, String)> {
        credencial_de(&self.formulario)
    }

    /// La clave que dice el formulario, leída de donde esté.
    fn clave_del_formulario(&self) -> Option<crate::llavero::Clave> {
        let (origen, nombre) = self.credencial_del_formulario()?;
        if nombre.is_empty() {
            return None;
        }
        crate::llavero::leer(origen, &nombre).ok().flatten()
    }

    /// La frase que dice dónde está la clave, o que no hay ninguna.
    fn texto_de_la_clave(
        &self,
        origen: Origen,
        nombre: &str,
        existe: bool,
        e: &Etiquetas,
    ) -> String {
        // El hueco del «dónde» lleva el **nombre** entre comillas angulares, no la frase del
        // destino: los mensajes se tradujeron pidiendo ahí un sitio, y meter una frase entera
        // los dejaba diciendo «No hay ninguna clave en Se creará la variable de entorno
        // GROQ_API_KEY». Se midió en la máquina virtual, en el árbol de accesibilidad. El
        // destino, que sí es una frase, va aparte y ya estaba traducido.
        let sitio = format!("«{nombre}»");
        let plantilla = if existe {
            &e.clave_hay
        } else {
            &e.clave_no_hay
        };
        let hay = textos_con(plantilla, "{ $where }", &sitio);
        let destino = match origen {
            Origen::Entorno => textos_con(&e.clave_destino_entorno, "{ $name }", nombre),
            Origen::Almacen => textos_con(&e.clave_destino_almacen, "{ $name }", nombre),
        };
        // Si la variable está y su origen es el entorno hay una mitad que no se ve: **esta**
        // ventana la lee porque hereda el entorno del usuario, y el servicio, que resuelve el
        // suyo, puede no verla. Se avisa aquí —es el sitio donde se lee dónde está la clave— con
        // el mismo mensaje que ya se dice al crearla, en vez de inventar otro.
        let aviso = if existe && origen == Origen::Entorno {
            format!(" {}", e.clave_reinicio)
        } else {
            String::new()
        };
        format!("{hay} {destino}{aviso}")
    }

    /// El bloque de la clave: dónde está, y el botón que abre su diálogo.
    ///
    /// El campo para escribirla **no está aquí**: vive en el diálogo, que es modal. Antes se
    /// abría en su sitio porque se creía que un `ContentDialog` no se podía montar en esta
    /// ventana; no era cierto —ver `dialogo_de_la_clave`—.
    fn bloque_de_la_clave(&self, context: &ViewContext<Self>, e: &Etiquetas) -> View {
        let Some((origen, nombre)) = self.credencial_del_formulario() else {
            // Sin credencial no hay nada que enseñar, y un panel vacío es un nodo mudo que el
            // lector recorre sin decir nada.
            return texto_que_se_oye(e.clave_no_hace_falta.clone()).into();
        };

        let existe = !nombre.is_empty() && crate::llavero::existe(origen, &nombre);
        let etiqueta = if existe {
            e.clave_gestionar.clone()
        } else {
            e.clave_agregar.clone()
        };
        StackPanel::new()
            .spacing(6.0)
            .children(vec![
                texto_que_se_oye(self.texto_de_la_clave(origen, &nombre, existe, e)).into(),
                Button::new()
                    .automation_name(etiqueta.clone())
                    .content(etiqueta)
                    .on_click(context.message(Message::AbrirClave))
                    .into(),
            ])
            .into()
    }

    /// El diálogo de la clave: crearla, reemplazarla o borrarla.
    ///
    /// Es un `ContentDialog` de verdad. Una sesión anterior dejó escrito que en esta ventana no
    /// se podía montar; **no era cierto**. `content_dialog` está disponible para cualquier
    /// `View`, y lo que falla en WinUI 3 es abrirlo **sin `XamlRoot`** —lo confirma la
    /// documentación: hay que fijarlo antes de `ShowAsync`—, y el Reactor lo pone al colgarlo de
    /// un elemento que ya está en el árbol. Se cuelga del borde raíz, igual que `ultra-ui-win`
    /// cuelga el suyo de una rejilla.
    fn dialogo_de_la_clave(&self, context: &mut ViewContext<Self>, e: &Etiquetas) -> ContentDialog {
        let (origen, nombre) = self
            .credencial_del_formulario()
            .unwrap_or((Origen::Entorno, String::new()));
        let existe = !nombre.is_empty() && crate::llavero::existe(origen, &nombre);
        let escrito = self.clave_escribiendo.clone().unwrap_or_default();
        let aviso = self.texto_de_la_clave(origen, &nombre, existe, e);

        let dialogo = ContentDialog::new()
            .title(e.clave_dialogo_titulo.clone())
            .content(
                StackPanel::new().spacing(8.0).children((
                    texto_que_se_oye(aviso),
                    PasswordBox::new()
                        .header(e.clave.clone())
                        .automation_name(e.clave.clone())
                        .password(escrito)
                        .on_password_changed(
                            context
                                .callback(|texto: Rc<str>| Message::ClaveTexto(texto.to_string())),
                        ),
                )),
            )
            .is_open(self.clave_escribiendo.is_some())
            .close_button_text(if existe {
                e.clave_cerrar.clone()
            } else {
                e.cancelar.clone()
            })
            // Cerrar es el botón por defecto: un Enter por inercia no puede guardar ni borrar.
            .default_button(ContentDialogButton::Close)
            .on_closed(context.callback(Message::ClaveCerrada));

        if existe {
            dialogo
                .primary_button_text(e.clave_reemplazar.clone())
                .secondary_button_text(e.clave_borrar.clone())
        } else {
            dialogo.primary_button_text(e.clave_crear.clone())
        }
    }

    /// El diálogo que pregunta **con qué** instalar una herramienta.
    ///
    /// Es una lista de opciones y no un campo de texto: lo que se pregunta es una elección entre
    /// caminos que existen, y escribirla a mano solo daría erratas. Las opciones que no están
    /// disponibles en el equipo no aparecen, así que no hay ninguna que se sepa que va a fallar.
    fn dialogo_de_metodo(&self, context: &mut ViewContext<Self>, e: &Etiquetas) -> ContentDialog {
        let (nombres, elegido) = match &self.preguntando_metodo {
            Some(pregunta) => (pregunta.nombres(e), pregunta.elegido),
            None => (Vec::new(), 0),
        };
        ContentDialog::new()
            .title(e.metodo_titulo.clone())
            .content(
                StackPanel::new().spacing(8.0).children((
                    texto_que_se_oye(e.metodo_pregunta.clone()),
                    RadioButtons::new()
                        .items_source(nombres)
                        .selected_index(Some(elegido))
                        .on_selection_changed(context.callback(Message::ElegirMetodo)),
                )),
            )
            .is_open(self.preguntando_metodo.is_some())
            .primary_button_text(e.metodo_instalar.clone())
            .close_button_text(e.cancelar.clone())
            // Cerrar es el botón por defecto: un Enter por inercia no instala nada.
            .default_button(ContentDialogButton::Close)
            .on_closed(context.callback(Message::MetodoCerrado))
    }

    /// El diálogo que confirma el borrado de un proveedor.
    ///
    /// Sustituye a la confirmación que iba incrustada en la fila: lo pedido era un diálogo
    /// modal, y un modal dice lo que va a pasar sin obligar a recorrer la lista para encontrar
    /// dos botones nuevos en medio.
    fn dialogo_de_borrado(&self, context: &mut ViewContext<Self>, e: &Etiquetas) -> ContentDialog {
        let nombre = self.nombre_a_borrar.clone().unwrap_or_default();
        let pregunta = textos_con(&e.confirmar_borrado, "{ $name }", &nombre);
        ContentDialog::new()
            .title(e.quitar.clone())
            .content(texto_que_se_oye(pregunta))
            .is_open(self.confirmando_borrado.is_some())
            .primary_button_text(e.borrar_si.clone())
            .close_button_text(e.borrar_no.clone())
            // El botón por defecto es no borrar: con Enter por inercia, nada se borra.
            .default_button(ContentDialogButton::Close)
            .on_closed(context.callback(Message::BorradoCerrado))
    }

    /// Da de alta lo que hay en el formulario.
    ///
    /// El alta **nunca se bloquea** esperando al descubrimiento: el proveedor queda guardado
    /// con lo que el usuario escribió y el descubrimiento es un enriquecimiento posterior.
    /// Si falla —401, red, tiempo agotado—, el proveedor sigue dado de alta y lo que se cuenta
    /// es el motivo.
    fn dar_de_alta(&mut self, context: &ComponentContext<Self>) {
        // La credencial es una REFERENCIA, y el nombre es **el mismo** que usa el panel de la
        // clave para guardar: por eso lo que se escribe en el campo es exactamente lo que el
        // servicio buscará después.
        let referencia = match self.credencial_del_formulario() {
            Some((origen, nombre)) => crate::llavero::a_referencia(origen, &nombre),
            None => CredentialRef::None,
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
        let resultado = self
            .ajustes
            .guardar_proveedor(&self.formulario.id, proveedor);
        match &resultado {
            Ok(id) => {
                // La dirección y la clave las necesita el hilo de descubrimiento, y el
                // formulario se vacía justo después: se copian **antes** de limpiarlo, o el
                // descubrimiento saldría a preguntar a una dirección vacía.
                let base = self.formulario.url.trim().to_string();
                let clave = self.clave_para_descubrir(id);
                let mut anuncio = textos_con(&e.proveedor_anadido_limpio, "{ $id }", id.as_str());

                limpiar_si_salio_bien(&mut self.formulario, &resultado);
                // El resultado de la prueba era de **ese** proveedor: dejarlo ahí hablaría
                // de otro.
                self.resultado_prueba.clear();
                self.prueba_fallida = false;
                // El foco vuelve al primer campo, que es donde va a escribir el siguiente.
                let _ = self.refs_primer_control[0].request_focus();

                // El descubrimiento arranca con lo copiado y **añade** su frase al anuncio:
                // si la pisara, el usuario no oiría que el formulario quedó limpio.
                if let Some(aviso) = self.iniciar_descubrimiento(id, base, clave, context) {
                    anuncio = format!("{anuncio} {aviso}");
                }
                self.mensaje = anuncio;
            }
            Err(error) => self.mensaje = error.to_string(),
        }
    }

    /// Arranca el descubrimiento y devuelve la frase que hay que **añadir** al anuncio, si hay.
    ///
    /// Va en segundo plano y **no bloquea el alta**: guardar el proveedor ya ocurrió. Si no hay
    /// ninguna clave con la que preguntar, no se lanza nada y se dice, en vez de gastar una
    /// petición que se sabe que va a fallar.
    ///
    /// Devuelve `None` si ya había uno en curso para ese proveedor: no se dice nada nuevo,
    /// porque el que está corriendo ya lo contó y su resultado llegará igual.
    fn iniciar_descubrimiento(
        &mut self,
        id: &ProviderId,
        base: String,
        clave: Option<String>,
        context: &ComponentContext<Self>,
    ) -> Option<String> {
        let e = etiquetas(&i18n::textos(self.ajustes.idioma()));
        // Uno por proveedor a la vez: dos altas seguidas sobre el mismo gastarían cuota dos
        // veces, y la segunda respuesta pisaría a la primera.
        if !self.descubriendo.insert(id.clone()) {
            return None;
        }
        let Some(clave) = clave else {
            self.descubriendo.remove(id);
            return Some(e.descubrimiento_sin_clave.clone());
        };
        // Al hilo solo cruzan cadenas: ni `self` ni los ajustes, que no son `Send` y no tienen
        // por qué serlo.
        let proveedor = id.to_string();
        context.spawn_background(move |_| Message::DescubrimientoTerminado {
            proveedor,
            resultado: descubrir_capacidades(&base, &clave),
        });
        Some(e.descubriendo.clone())
    }

    /// De dónde sale la clave con la que descubrir.
    ///
    /// El orden es el mismo que usa la ventana para decidir con qué probar la conexión: primero
    /// lo que el usuario acaba de escribir, después lo que ya está guardado. La tercera puerta es
    /// la variable de entorno que el proyecto deriva del identificador, porque un proveedor
    /// configurado con ella tiene credencial aunque no haya nada en el llavero.
    fn clave_para_descubrir(&self, id: &ProviderId) -> Option<String> {
        // De donde diga la **configuración**, que es el mismo sitio donde el panel de la clave
        // guarda: así descubrir, probar y usar no pueden discrepar. Antes se miraba el almacén
        // por el identificador del proveedor y una variable derivada de él, y ninguna de las
        // dos era el nombre que el usuario había escrito.
        let proveedor = self.ajustes.config().providers.get(id)?;
        let (origen, nombre) = crate::llavero::de_referencia(&proveedor.credential)?;
        if nombre.is_empty() {
            return None;
        }
        crate::llavero::leer(origen, &nombre)
            .ok()
            .flatten()
            .filter(|clave| !clave.esta_vacia())
            .map(|clave| clave.exponer().to_string())
    }

    /// Guarda la configuración, y pide al servicio que la recargue.
    ///
    /// El guardado es de la ventana; el servicio es otro proceso, así que la petición va en
    /// segundo plano y la ventana se entera por un mensaje. Hacerla aquí mismo dejaría la
    /// ventana congelada —y con ella el lector de pantalla— mientras se escribe en un canal.
    fn guardar(&mut self, context: &ComponentContext<Self>) {
        // La ruta del motor va en el **mismo** guardado y en el mismo fichero que el resto: es un
        // dato de la configuración como cualquier otro, y guardarla aparte serían dos escrituras
        // y dos momentos en los que puede fallar una.
        self.aplicar_ruta_del_motor();
        self.aplicar_modelo_del_motor();
        match self.ajustes.guardar(&self.ruta) {
            // No se dice nada todavía: el resultado llega en milisegundos, y anunciar
            // «guardando» para corregirlo acto seguido haría que el lector leyera dos avisos
            // seguidos en vez de uno.
            Ok(()) => {
                context.spawn_background(move |_| {
                    Message::RecargaTerminada(crate::servicio::recargar())
                });
            }
            Err(motivo) => self.mensaje = motivo,
        }
    }
}

/// Descubre las capacidades de un proveedor, con un runtime prestado.
///
/// El crate de descubrimiento es `async` y **no** crea runtime: lo pone quien llama. Aquí se
/// crea uno de un solo hilo que se apaga al terminar. Que sea local y no global es deliberado:
/// la ventana no necesita un runtime para nada más, y uno global viviría más que el trabajo
/// que lo justifica.
///
/// Corre en el hilo de fondo que le presta la ventana, así que no toca la interfaz: lo único
/// que devuelve son datos.
fn descubrir_capacidades(base: &str, clave: &str) -> Result<DiscoveryReport, String> {
    let opciones = DiscoveryOptions::for_provider(base, clave);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("no se pudo preparar el descubrimiento: {error}"))?;
    runtime
        .block_on(discover(opciones))
        .map_err(|error| error.to_string())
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

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::model::ErrorDeEdicion;

    /// Un formulario con todo puesto, como el que deja el usuario antes de dar de alta.
    fn formulario_lleno() -> Formulario {
        Formulario {
            id: "groq".to_string(),
            nombre: "Groq".to_string(),
            url: "https://api.groq.com/openai/v1".to_string(),
            credencial: "GROQ_API_KEY".to_string(),
            tipo: 1,
            dialecto: 2,
            capacidades: vec![true; capacidades_ofrecidas().len()],
            ubicacion: None,
        }
    }

    #[test]
    fn el_formulario_se_vacia_entero() {
        let mut formulario = formulario_lleno();
        formulario.limpiar();

        assert!(formulario.id.is_empty());
        assert!(formulario.nombre.is_empty());
        assert!(formulario.url.is_empty());
        assert!(formulario.credencial.is_empty());
        // Los desplegables y las casillas vuelven a su estado de la primera vez: si no, el
        // proveedor siguiente nacería con lo que se eligió para el anterior.
        assert_eq!(formulario.tipo, 0);
        assert_eq!(formulario.dialecto, 0);
        assert_eq!(
            formulario.capacidades,
            vec![false; capacidades_ofrecidas().len()]
        );
    }

    #[test]
    fn el_tipo_de_credencial_decide_donde_esta_la_clave() {
        // Es la pieza que estaba mal: guardar y leer tienen que hablar del **mismo** sitio, y
        // el sitio lo dice el tipo con el nombre que el usuario escribió.
        let mut formulario = formulario_lleno();

        formulario.tipo = 0;
        assert_eq!(
            credencial_de(&formulario),
            Some((Origen::Entorno, "GROQ_API_KEY".to_string()))
        );

        formulario.tipo = 1;
        assert_eq!(
            credencial_de(&formulario),
            Some((Origen::Almacen, "GROQ_API_KEY".to_string()))
        );

        // Con «ninguna» no hay dónde, y eso no es un error: es un proveedor local.
        formulario.tipo = SIN_CREDENCIAL;
        assert_eq!(credencial_de(&formulario), None);
    }

    #[test]
    fn el_nombre_de_la_credencial_se_recorta() {
        // Los espacios de fuera no son parte del nombre: si se colaran, la variable creada se
        // llamaría distinto que la que busca el servicio.
        let mut formulario = formulario_lleno();
        formulario.tipo = 0;
        formulario.credencial = "  GROQ_API_KEY  ".to_string();

        assert_eq!(
            credencial_de(&formulario),
            Some((Origen::Entorno, "GROQ_API_KEY".to_string()))
        );
    }

    #[test]
    fn un_alta_que_sale_bien_vacia_el_formulario() {
        let mut formulario = formulario_lleno();
        let resultado = Ok(ProviderId::new("groq").expect("identificador válido"));
        limpiar_si_salio_bien(&mut formulario, &resultado);
        assert!(formulario.id.is_empty());
        assert!(formulario.url.is_empty());
    }

    #[test]
    fn un_alta_que_falla_no_toca_lo_escrito() {
        // Es la regla que importa: si el identificador no vale, borrar lo que el usuario
        // escribió le obliga a teclearlo todo otra vez.
        let mut formulario = formulario_lleno();
        let resultado = Err(ErrorDeEdicion::IdentificadorInvalido("no vale".to_string()));
        limpiar_si_salio_bien(&mut formulario, &resultado);

        assert_eq!(formulario.id, "groq");
        assert_eq!(formulario.url, "https://api.groq.com/openai/v1");
        assert_eq!(formulario.credencial, "GROQ_API_KEY");
        assert_eq!(formulario.tipo, 1);
    }
}
