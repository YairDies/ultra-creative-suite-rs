//! La ventana de configuración en Linux, sobre GTK4.
//!
//! Es un **renderizador**: no decide nada. Recibe la [`Vista`] que compone el núcleo y
//! devuelve [`Accion`]es a [`aplicar`]. Toda la lógica —qué se puede hacer, qué
//! significa cada botón, qué queda incoherente— vive en la librería, y por eso se prueba
//! sin abrir esto.
//!
//! # Accesibilidad
//!
//! Cada control tiene su **nombre accesible explícito** con `update_property`, y no
//! depende del rótulo visible: un botón que solo dice «✕» no dice nada a quien no lo ve.
//! Los campos se asocian a su rótulo con `mnemonic_widget`, que es como GTK los une. La
//! línea de estado se anuncia con `announce`, que es la vía de GTK 4.14 para hablar sin
//! mover el foco: lo que cambia tras pulsar un botón no lo ve quien no mira la pantalla.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{Orientation, accessible};
use ultra_ai_capabilities::{DiscoveryOptions, DiscoveryReport, Tri, discover};
use ultra_ai_config::{ApiFlavour, Capability, CredentialRef, ProviderId, TimestampNeed};

use crate::i18n::{
    self, etiquetas, no_disponible, textos_con, textos_con_porcentaje, textos_con_ruta,
};
use crate::model::Ajustes;
use crate::vista::{self, Accion};

/// El estado compartido que la ventana toca.
struct Estado {
    ajustes: Ajustes,
    ruta: PathBuf,
    /// El proveedor cuya fila está esperando un «sí» o un «no». Mientras hay uno, esa fila
    /// enseña la confirmación en lugar de sus botones.
    confirmando: Option<String>,
    /// La fila a la que hay que devolver el foco tras cancelar un borrado. Se consume en el
    /// repintado siguiente: si no, el foco se queda en el aire al desaparecer el botón que lo
    /// tenía.
    devolver_foco: Option<String>,
    /// Los tres títulos de sección de la página de servicio, para llevarles el foco con Ctrl+1/2/3.
    ///
    /// Se guardan aquí porque `repintar` los reconstruye en cada cambio: una referencia al título
    /// viejo apuntaría a un control que ya no está en la ventana.
    /// `Widget` y no `Entry` desde la fase 4: la sección 3 ya no es un título, es el
    /// desplegable de habilidad, que es donde tiene que caer el foco de Ctrl+3.
    refs_secciones: std::rc::Rc<std::cell::RefCell<Vec<gtk::Widget>>>,
    /// El modelo elegido en el desplegable de Whisper, por índice en el catálogo.
    modelo_elegido: std::rc::Rc<std::cell::Cell<usize>>,
    /// El modelo cuya eliminación se está confirmando, si hay alguna.
    ///
    /// Como en los proveedores: el estado **es** el diálogo, así que no puede quedarse
    /// descuadrado con la lista.
    modelo_confirmando: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    /// Los dos títulos de sección de la página de componentes, para Ctrl+1 y Ctrl+2.
    refs_secciones_componentes: std::rc::Rc<std::cell::RefCell<Vec<gtk::Entry>>>,
    /// Si la página visible es la de componentes.
    ///
    /// Hace falta porque Ctrl+1 y Ctrl+2 significan cosas distintas en cada página: en el servicio
    /// son el formulario y los proveedores, y aquí FFmpeg y los modelos. Sin saber cuál se ve, el
    /// atajo llevaría el foco a una sección de la otra página.
    seccion_componentes: bool,
    /// Los proveedores cuyo descubrimiento está **en curso**.
    ///
    /// Está para no lanzar dos a la vez sobre el mismo: dos pulsaciones seguidas de «Alta»
    /// gastarían cuota dos veces y la segunda respuesta pisaría a la primera.
    descubriendo: std::collections::HashSet<ultra_ai_config::ProviderId>,
    /// Si está abierto el panel de modelos que se pueden añadir a la cadena.
    eligiendo_modelo: bool,
}

/// Los widgets que se crean una sola vez.
struct Ui {
    estado: Rc<RefCell<Estado>>,
    ventana: gtk::ApplicationWindow,
    /// Las listas, que se reconstruyen enteras cada vez que algo cambia.
    cuerpo: gtk::Box,
    /// El formulario del proveedor, creado una sola vez: se coloca en la página de servicio
    /// como sección 1 y no se reconstruye, para no borrar lo que se está escribiendo.
    ///
    /// En un contenedor y no suelto porque `gtk::Box` no deja mover un hijo de sitio: para que
    /// el formulario quede **antes** de las listas hay que quitarlo y volverlo a añadir donde
    /// toca, y eso solo se puede hacer sobre el contenedor que lo envuelve.
    formulario: gtk::Box,
    /// La línea de estado, que es la que se anuncia.
    linea: gtk::Label,
    /// El cuerpo de la página de componentes, que se **rehace entero** en cada repintado.
    ///
    /// Medido el 4 de diciembre de 2026, pulsando de verdad en la máquina virtual: esta página se
    /// construía una sola vez, al montar la ventana, y no se volvía a tocar. Como el repintado
    /// reemplaza el estado por uno recién compuesto, el botón que había en pantalla seguía
    /// cerrando sobre el estado **viejo**: pulsar «Eliminar modelo» ponía la confirmación en el
    /// estado nuevo, que nadie leía, y en la pantalla no pasaba nada. Lo estructural —títulos,
    /// desplegable, botones— estaba bien; lo que fallaba era que no se reconstruía.
    ///
    /// Se reconstruye en cada repintado por la misma razón que el de servicio: el estado es la
    /// única fuente, y una vista que solo se pinta al principio se queda contando la de antes.
    cuerpo_componentes: gtk::Box,
    idiomas: gtk::DropDown,
    // El formulario del proveedor: se crea una vez, para no borrar lo que se está
    // escribiendo cada vez que se pulsa algo en las listas.
    entrada_id: gtk::Entry,
    entrada_nombre: gtk::Entry,
    entrada_url: gtk::Entry,
    entrada_credencial: gtk::Entry,
    tipo_credencial: gtk::DropDown,
    /// El estado de la clave: dónde está, o que no hay ninguna.
    ///
    /// Es un widget guardado y no algo que se componga al vuelo porque el formulario se monta
    /// **una sola vez** —para no borrar lo que se está escribiendo—, así que lo que cambia se
    /// actualiza en su sitio. Sin esto, crear una clave dejaría el rótulo diciendo que no hay.
    clave_estado: gtk::Label,
    /// El botón que abre el diálogo de la clave: «Agregar» o «Gestionar», según haya o no.
    clave_boton: gtk::Button,
    /// La fila del nombre de la credencial, para poder enseñarla o esconderla según el tipo.
    fila_credencial: gtk::Box,
    dialecto: gtk::DropDown,
    capacidades: Vec<(Capability, gtk::CheckButton)>,
    /// El motor de whisper.cpp que se encontró al abrir, si hay alguno.
    ///
    /// **No hay campo de ruta**: la aplicación lo busca sola —el PATH, su carpeta de binarios y la
    /// ruta que ya estuviera configurada— y esto es el resultado de esa búsqueda. Se guarda aquí
    /// porque el estado de los modelos lo necesitan funciones que no tienen la ventana en la mano,
    /// y la carpeta de los pesos cuelga del motor.
    motor: std::cell::RefCell<Option<PathBuf>>,
    /// De dónde viene el proveedor que se está editando, si se está editando uno.
    ///
    /// Es lo que distingue un motor local de una API remota al probar la conexión: un local no
    /// tiene dirección que pedir, sino un ejecutable y unos pesos que comprobar. Sin esto, editar
    /// el Whisper local y pulsar «probar» contestaba «no hay dirección configurada», que es verdad
    /// y no sirve de nada.
    ubicacion_editada: std::rc::Rc<std::cell::RefCell<Option<ultra_ai_config::ProviderLocation>>>,
}

/// El origen y el nombre de la credencial que dice el formulario, si usa alguna.
///
/// Es **la** fuente del nombre: de aquí salen la referencia que se guarda, el sitio donde se
/// crea la clave, el que se prueba y el que se lee para descubrir. Con una sola función no hay
/// dos caminos que puedan decir cosas distintas, que es exactamente lo que estaba pasando.
fn credencial_del_formulario(ui: &Rc<Ui>) -> Option<(crate::llavero::Origen, String)> {
    let nombre = ui.entrada_credencial.text().trim().to_string();
    match ui.tipo_credencial.selected() {
        0 => Some((crate::llavero::Origen::Entorno, nombre)),
        1 => Some((crate::llavero::Origen::Almacen, nombre)),
        _ => None,
    }
}

/// La clave que dice el formulario, leída de donde esté.
fn clave_del_formulario(ui: &Rc<Ui>) -> Option<crate::llavero::Clave> {
    let (origen, nombre) = credencial_del_formulario(ui)?;
    if nombre.is_empty() {
        return None;
    }
    crate::llavero::leer(origen, &nombre).ok().flatten()
}

/// Pone al día el estado de la clave y el botón que la abre.
///
/// Se llama al montar, cada vez que cambian el tipo o el nombre, y después de crear o borrar la
/// clave. El formulario se monta **una sola vez** —para no borrar lo que se está escribiendo—,
/// así que lo que cambia se actualiza en su sitio; sin esto, crear una clave dejaría el rótulo
/// diciendo que no hay ninguna.
fn actualizar_clave(ui: &Rc<Ui>) {
    let textos = i18n::textos(ui.estado.borrow().ajustes.idioma());
    let e = etiquetas(&textos);
    let credencial = credencial_del_formulario(ui);

    // El campo del nombre solo se enseña cuando el tipo lo pide: con «ninguna» no hay dónde
    // buscar, y una pregunta que no se usa es una pregunta de más.
    ui.fila_credencial.set_visible(credencial.is_some());

    let Some((origen, nombre)) = credencial else {
        ui.clave_estado.set_text(&e.clave_no_hace_falta);
        ui.clave_boton.set_visible(false);
        return;
    };

    // Sin nombre no hay dónde buscar: se dice qué falta en vez de un «no hay ninguna clave» que
    // el usuario no puede resolver escribiendo una clave.
    if nombre.is_empty() {
        ui.clave_estado.set_text(&e.clave_sin_nombre);
        clave_visible(ui, &e, false);
        return;
    }

    let existe = crate::llavero::existe(origen, &nombre);
    // El hueco del «dónde» lleva el **nombre** entre comillas angulares, no la frase del
    // destino: los mensajes se tradujeron pidiendo ahí un sitio, y meter una frase entera los
    // dejaba diciendo «No hay ninguna clave en Se creará la variable de entorno GROQ_API_KEY».
    // Se midió en la máquina virtual, en el árbol de accesibilidad. El destino, que sí es una
    // frase, va aparte y ya estaba traducido.
    let sitio = format!("«{nombre}»");
    let plantilla = if existe {
        &e.clave_hay
    } else {
        &e.clave_no_hay
    };
    let hay = textos_con(plantilla, "{ $where }", &sitio);
    // Si la variable está y su origen es el entorno hay una mitad que no se ve: **esta** ventana
    // la lee porque hereda el entorno del usuario, y el servicio, que resuelve el suyo, puede no
    // verla. Se avisa aquí —es el sitio donde se lee dónde está la clave— con el mismo mensaje
    // que ya se dice al crearla, en vez de inventar otro.
    let aviso_reinicio = if existe && origen == crate::llavero::Origen::Entorno {
        format!(" {}", e.clave_reinicio)
    } else {
        String::new()
    };
    let destino = match origen {
        crate::llavero::Origen::Entorno => {
            textos_con(&e.clave_destino_entorno, "{ $name }", &nombre)
        }
        crate::llavero::Origen::Almacen => {
            textos_con(&e.clave_destino_almacen, "{ $name }", &nombre)
        }
    };
    ui.clave_estado
        .set_text(&format!("{hay} {destino}{aviso_reinicio}"));
    clave_visible(ui, &e, existe);
}

/// Deja el rótulo y el botón de la clave legibles para un lector, con el texto que toca.
fn clave_visible(ui: &Rc<Ui>, e: &crate::i18n::Etiquetas, existe: bool) {
    let estado = ui.clave_estado.text().to_string();
    ui.clave_estado
        .update_property(&[accessible::Property::Label(&estado)]);
    let etiqueta = if existe {
        e.clave_gestionar.clone()
    } else {
        e.clave_agregar.clone()
    };
    ui.clave_boton.set_visible(true);
    ui.clave_boton.set_label(&etiqueta);
    ui.clave_boton
        .update_property(&[accessible::Property::Label(&etiqueta)]);
}

/// Pregunta la clave en una ventana modal: la crea, la reemplaza o la borra.
///
/// Es una gtk::Window modal y no un gtk::Dialog a propósito: el diálogo clásico está
/// desaconsejado desde GTK 4.10 y en este proyecto los avisos son errores. Se le pone el nombre
/// accesible del título y se marca como modal, que es lo que un lector necesita para decir que
/// hay algo delante, y Escape lo cierra, como en cualquier diálogo.
fn preguntar_clave(ui: &Rc<Ui>) {
    let textos = i18n::textos(ui.estado.borrow().ajustes.idioma());
    let e = etiquetas(&textos);
    let Some((origen, nombre)) = credencial_del_formulario(ui) else {
        return;
    };
    if nombre.is_empty() {
        anunciar(ui, &e.clave_sin_nombre);
        return;
    }
    let existe = crate::llavero::existe(origen, &nombre);

    // Se dice dónde va a ir antes de pedirla: crear una variable de entorno y guardar una
    // entrada del almacén son cosas distintas, y quien escribe tiene derecho a saber cuál es.
    let donde = match origen {
        crate::llavero::Origen::Entorno => {
            textos_con(&e.clave_destino_entorno, "{ $name }", &nombre)
        }
        crate::llavero::Origen::Almacen => {
            textos_con(&e.clave_destino_almacen, "{ $name }", &nombre)
        }
    };

    let dialogo = gtk::Window::builder()
        .title(e.clave_dialogo_titulo.clone())
        .modal(true)
        .resizable(false)
        .build();
    dialogo.set_transient_for(Some(&ui.ventana));
    dialogo.set_hide_on_close(true);
    dialogo.update_property(&[
        accessible::Property::Label(&e.clave_dialogo_titulo),
        accessible::Property::Modal(true),
    ]);

    let caja = gtk::Box::new(Orientation::Vertical, 8);
    caja.set_margin_top(16);
    caja.set_margin_bottom(16);
    caja.set_margin_start(16);
    caja.set_margin_end(16);

    let rotulo_destino = gtk::Label::new(Some(&donde));
    rotulo_destino.set_xalign(0.0);
    rotulo_destino.set_wrap(true);

    let entrada = gtk::PasswordEntry::new();
    // El valor no se enseña en claro: la ventana flotante que GTK ofrece para mirarlo se quita,
    // porque un campo de secreto que se puede descubrir con un botón no lo es.
    entrada.set_show_peek_icon(false);
    entrada.update_property(&[accessible::Property::Label(&e.clave)]);
    rotulo_destino.set_mnemonic_widget(Some(&entrada));

    // El botón de guardar solo vale con algo escrito: una clave vacía no se guarda, y decirlo
    // antes de pulsar es mejor que un aviso después.
    let confirmar = gtk::Button::with_label(if existe {
        &e.clave_reemplazar
    } else {
        &e.clave_crear
    });
    confirmar.set_sensitive(false);
    confirmar.add_css_class("suggested-action");
    let cancelar = gtk::Button::with_label(&e.cancelar);

    // La acción de guardar, en un solo sitio: la usan el botón y Enter.
    let guardar = {
        let ui_guardar = Rc::clone(ui);
        let dialogo_cerrar = dialogo.clone();
        let campo = entrada.clone();
        let nombre = nombre.clone();
        move || {
            let escrita = campo.text().to_string();
            if escrita.trim().is_empty() {
                return;
            }
            let clave = crate::llavero::Clave::nueva(escrita);
            let mensaje = match crate::llavero::guardar(origen, &nombre, &clave) {
                Ok(()) => {
                    let e = etiquetas(&i18n::textos(ui_guardar.estado.borrow().ajustes.idioma()));
                    let mut aviso = e.clave_guardada.clone();
                    // Con una variable de entorno hay que decirlo: el servicio que ya está en
                    // marcha no la verá hasta que se reinicie, porque su entorno quedó fijado
                    // cuando arrancó.
                    if origen == crate::llavero::Origen::Entorno {
                        aviso = format!("{aviso} {}", e.clave_reinicio);
                    }
                    aviso
                }
                Err(motivo) => motivo,
            };
            anunciar(&ui_guardar, &mensaje);
            actualizar_clave(&ui_guardar);
            dialogo_cerrar.close();
        }
    };

    {
        let guardar_boton = Rc::new(guardar);
        let para_boton = Rc::clone(&guardar_boton);
        confirmar.connect_clicked(move |_| para_boton());
        // Y con Enter, que es lo que se espera al terminar de escribir una clave. Va en el
        // campo y no en la ventana: aquí Enter no tiene otro papel, y en la ventana sí.
        let para_enter = Rc::clone(&guardar_boton);
        entrada.connect_activate(move |_| para_enter());
        let confirmar_revisar = confirmar.clone();
        entrada.connect_changed(move |campo| {
            confirmar_revisar.set_sensitive(!campo.text().trim().is_empty());
        });
    }

    // Borrar solo se ofrece cuando hay algo que borrar.
    if existe {
        let ui_borrar = Rc::clone(ui);
        let dialogo_cerrar = dialogo.clone();
        let borrar = gtk::Button::with_label(&e.clave_borrar);
        let nombre_borrar = nombre.clone();
        borrar.connect_clicked(move |_| {
            let e = etiquetas(&i18n::textos(ui_borrar.estado.borrow().ajustes.idioma()));
            let mensaje = match crate::llavero::borrar(origen, &nombre_borrar) {
                Ok(()) => e.clave_borrada.clone(),
                Err(motivo) => motivo,
            };
            anunciar(&ui_borrar, &mensaje);
            actualizar_clave(&ui_borrar);
            dialogo_cerrar.close();
        });
        caja.append(&borrar);
    }

    let botones = gtk::Box::new(Orientation::Horizontal, 8);
    botones.set_halign(gtk::Align::End);
    botones.append(&cancelar);
    botones.append(&confirmar);
    caja.append(&rotulo_destino);
    caja.append(&entrada);
    caja.append(&botones);
    dialogo.set_child(Some(&caja));

    {
        let dialogo_cerrar = dialogo.clone();
        cancelar.connect_clicked(move |_| dialogo_cerrar.close());
    }

    // Escape cierra. Una gtk::Window no trae el atajo: eso lo pone gtk::Dialog, que está
    // desaconsejado. Está medido y explicado en el diálogo del idioma de ultra-captions.
    {
        let dialogo_escape = dialogo.clone();
        let teclas = gtk::EventControllerKey::new();
        teclas.connect_key_pressed(move |_, tecla, _, _| {
            if tecla == gtk::gdk::Key::Escape {
                dialogo_escape.close();
                return gtk::glib::Propagation::Stop;
            }
            gtk::glib::Propagation::Proceed
        });
        dialogo.add_controller(teclas);
    }

    dialogo.present();
    // El foco, en el campo: es lo que se viene a escribir.
    entrada.grab_focus();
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
fn dialectos_ofrecidos() -> [(&'static str, ApiFlavour); 3] {
    [
        ("OpenAI compatible", ApiFlavour::OpenAiCompatible),
        ("Anthropic", ApiFlavour::Anthropic),
        ("Google", ApiFlavour::Google),
    ]
}

/// Las formas de referenciar una credencial. Nunca se escribe la clave.
fn credenciales_ofrecidas() -> [&'static str; 3] {
    [
        "variable de entorno",
        "almacén del sistema",
        "ninguna (servicio local)",
    ]
}

/// Abre la ventana.
///
/// # Errors
///
/// Devuelve el motivo si GTK no puede arrancar. En un sistema sin pantalla eso pasa, y el
/// binario lo cuenta en vez de caerse.
pub fn arrancar(ajustes: Ajustes, ruta: PathBuf) -> Result<(), String> {
    let aplicacion = gtk::Application::builder()
        // `NON_UNIQUE` para que lanzar el programa dos veces abra **dos** ventanas. Sin esto, la
        // segunda instancia se conecta a la primera y se cierra, y verificar con una
        // configuración distinta a la que ya está abierta mide la ventana vieja. Costó un rato
        // entenderlo: el volcado enseñaba datos de antes y parecía que se ignoraba el fichero.
        .application_id("org.ultra.CreativeSuite.AiSettings")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();

    // El modelo del que ya hay pesos se calcula **antes** de montar el estado: dentro del propio
    // literal no se puede preguntar a quien todavía no existe.
    let modelo_inicial = ajustes.indice_del_modelo_inicial();

    // ── El motor de Whisper, y su migración al PATH ─────────────────────────
    //
    // **Al arrancar**: si hay una ruta de motor configurada y su carpeta no está en el PATH, se
    // añade con el procedimiento de siempre —lectura cruda, copia, comprobación y recuento—. Es lo
    // que impide que una configuración que funcionaba deje de encontrarse: en este equipo el motor
    // vive en una carpeta fuera del PATH, así que buscar solo en el PATH habría dejado la
    // transcripción local sin motor. Después se busca en el orden acordado: el PATH, la carpeta de
    // binarios de la aplicación y la ruta ya configurada.
    let configurado = ajustes.ruta_del_motor();
    let mut aviso_de_arranque = String::new();
    if let Some(ruta) = configurado.as_deref()
        && let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(ruta)
        && resumen.anadida
    {
        let e = etiquetas(&i18n::textos(ajustes.idioma()));
        aviso_de_arranque = format!("{} {}", i18n::texto_del_path(&e, &resumen), e.path_reinicio);
    }
    let motor =
        ultra_tools::whisper_cpp::ubicacion(configurado.as_deref()).map(|hallazgo| hallazgo.ruta);

    let estado = Rc::new(RefCell::new(Estado {
        ajustes,
        ruta,
        confirmando: None,
        devolver_foco: None,
        refs_secciones: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        // Arranca en **el modelo que ya está descargado**, si hay alguno: empezar siempre por el
        // primero de la lista ofrecería bajar medio gigabyte cuando el que se puede usar es otro,
        // y al guardar dejaría apuntado un modelo que no está.
        modelo_elegido: std::rc::Rc::new(std::cell::Cell::new(modelo_inicial)),
        modelo_confirmando: std::rc::Rc::new(std::cell::RefCell::new(None)),
        refs_secciones_componentes: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        seccion_componentes: false,
        descubriendo: std::collections::HashSet::new(),
        eligiendo_modelo: false,
    }));

    aplicacion.connect_activate(move |aplicacion| {
        if let Some(ventana) = aplicacion.active_window() {
            ventana.present();
            return;
        }
        // La migración del motor va **antes de montar**: si hay una ruta configurada y su carpeta
        // no está en el PATH, se añade con el procedimiento de siempre (lectura cruda, copia,
        // comprobación y recuento), y después se busca el motor en el orden acordado. Sin esto,
        // una configuración que funcionaba dejaría de encontrarse. Ver ultimo_aviso_arranque().
        // Se clona dentro del cierre: `connect_activate` es `Fn` y puede llamarse más de una vez,
        // así que no puede llevarse el valor por delante.
        let ui = montar(aplicacion, Rc::clone(&estado), motor.clone());
        repintar(&ui);
        // Lo que pasó con el PATH se dice al abrir, por la región viva: es un cambio que el
        // usuario tiene que conocer y que no ha pedido en este momento.
        if !aviso_de_arranque.is_empty() {
            anunciar(&ui, &aviso_de_arranque);
        }
        ui.ventana.present();
    });

    // `run` no vuelve hasta que se cierra la ventana.
    //
    // Se le pasan **solo el nombre del programa**, sin los argumentos de la línea de comandos.
    // `main` ya ha leído `--config` y `--idioma` y ha construido los ajustes con ellos; a partir
    // de aquí no le sirven a nadie, pero GTK procesa los argumentos por su cuenta y responde
    // «opción desconocida» a lo que no conoce, muriendo antes de abrir la ventana.
    //
    // Se vio ejecutando: `--config` funcionaba con `--modelo` —esa ruta sale antes de GTK— y al
    // abrir la ventana no. Es el tipo de fallo que una comprobación de compilación no toca,
    // porque solo aparece cuando el programa recorre ese camino.
    let solo_el_nombre = std::env::args().take(1).collect::<Vec<String>>();
    let _ = aplicacion.run_with_args(&solo_el_nombre);
    Ok(())
}

/// Monta la ventana y conecta los controles.
fn montar(
    aplicacion: &gtk::Application,
    estado: Rc<RefCell<Estado>>,
    motor: Option<PathBuf>,
) -> Rc<Ui> {
    let textos = i18n::textos(estado.borrow().ajustes.idioma());

    let ventana = gtk::ApplicationWindow::builder()
        .application(aplicacion)
        .title(textos.text("settings-title"))
        // 760 no daba: con los 220 del sidebar quedaban 540 para un formulario de siete campos,
        // y el contenido se cortaba por la derecha. Se vio en la captura, no compilando.
        .default_width(1100)
        .default_height(820)
        .build();

    let cabecera = gtk::HeaderBar::new();
    ventana.set_titlebar(Some(&cabecera));

    // Los idiomas, con el del sistema ya elegido por el núcleo.
    let disponibles = i18n::idiomas_disponibles();
    let nombres: Vec<String> = disponibles
        .iter()
        .map(|idioma| format!("{} ({})", idioma.native_name(), idioma.tag()))
        .collect();
    let referencias: Vec<&str> = nombres.iter().map(String::as_str).collect();
    let idiomas = gtk::DropDown::from_strings(&referencias);
    // El mismo nombre accesible que usa el desplegable de la ventana de subtítulos: dice
    // qué es el control y cuál está puesto. El título de la ventana no serviría para eso.
    let idioma_actual = estado.borrow().ajustes.idioma().native_name().to_string();
    let nombre_del_idioma = textos.format(
        "language-announce",
        &[("language", ultra_i18n::Arg::Text(&idioma_actual))],
    );
    idiomas.update_property(&[accessible::Property::Label(&nombre_del_idioma)]);
    // Y se **elige** el que está en uso, que no es lo mismo que anunciarlo: sin esto, la etiqueta
    // decía «Español» y el desplegable mostraba el primero de la lista —«English»—. Se vio al
    // ejecutar la ventana en la máquina virtual; ninguna comprobación lo habría dicho.
    if let Some(posicion) = disponibles
        .iter()
        .position(|idioma| *idioma == estado.borrow().ajustes.idioma())
    {
        idiomas.set_selected(posicion as u32);
    }

    let entrada_id = gtk::Entry::new();
    let entrada_nombre = gtk::Entry::new();
    let entrada_url = gtk::Entry::new();
    let entrada_credencial = gtk::Entry::new();
    let tipos: Vec<&str> = credenciales_ofrecidas().to_vec();
    let tipo_credencial = gtk::DropDown::from_strings(&tipos);
    let dialectos: Vec<&str> = dialectos_ofrecidos()
        .iter()
        .map(|(nombre, _)| *nombre)
        .collect();
    let dialecto = gtk::DropDown::from_strings(&dialectos);

    let clave_estado = gtk::Label::new(None);
    clave_estado.set_xalign(0.0);
    clave_estado.set_wrap(true);
    let clave_boton = gtk::Button::new();
    // La fila del nombre se construye aquí y no dentro de `formulario` porque `actualizar_clave`
    // tiene que poder enseñarla o esconderla según el tipo, y para eso hace falta una
    // referencia que dure más que ese montaje.
    let fila_credencial =
        fila_con_rotulo(&etiquetas(&textos).nombre_credencial, &entrada_credencial);

    let capacidades: Vec<(Capability, gtk::CheckButton)> = capacidades_ofrecidas()
        .into_iter()
        .map(|capacidad| {
            let casilla = gtk::CheckButton::with_label(&capacidad.slug());
            casilla.update_property(&[accessible::Property::Label(&capacidad.slug())]);
            (capacidad, casilla)
        })
        .collect();

    let cuerpo = gtk::Box::new(Orientation::Vertical, 12);
    // El formulario necesita el `Ui` ya montado —lo recibe para leer y escribir el estado—, así
    // que se crea vacío aquí y se rellena justo después. El contenedor existe desde el principio
    // para poder colocarlo donde toca.
    let formulario_ui = gtk::Box::new(Orientation::Vertical, 12);
    let linea = gtk::Label::new(None);
    linea.set_xalign(0.0);
    linea.set_wrap(true);

    let ui = Rc::new(Ui {
        estado: Rc::clone(&estado),
        ventana: ventana.clone(),
        cuerpo,
        cuerpo_componentes: gtk::Box::new(Orientation::Vertical, 12),
        formulario: formulario_ui,
        linea,
        idiomas,
        entrada_id,
        entrada_nombre,
        entrada_url,
        entrada_credencial,
        tipo_credencial,
        clave_estado,
        clave_boton,
        fila_credencial,
        dialecto,
        capacidades,
        motor: std::cell::RefCell::new(motor),
        ubicacion_editada: std::rc::Rc::new(std::cell::RefCell::new(None)),
    });

    // Y ahora sí, el formulario dentro de su contenedor.
    ui.formulario.append(&formulario(&ui, &textos));

    // El estado de la clave se pone al día al montar y cada vez que cambian el tipo o el
    // nombre: es lo que hace que el rótulo y el botón digan la verdad sin reconstruir el
    // formulario, que se monta una sola vez para no borrar lo que se está escribiendo.
    {
        let ui_tipo = Rc::clone(&ui);
        ui.tipo_credencial
            .connect_selected_notify(move |_| actualizar_clave(&ui_tipo));
    }
    {
        let ui_nombre = Rc::clone(&ui);
        ui.entrada_credencial
            .connect_changed(move |_| actualizar_clave(&ui_nombre));
    }
    {
        let ui_clave = Rc::clone(&ui);
        ui.clave_boton
            .connect_clicked(move |_| preguntar_clave(&ui_clave));
    }
    actualizar_clave(&ui);

    // ── Las secciones, una por página del Stack ──────────────────────────────
    //
    // El sidebar no es decoración: es la navegación, y su criterio de aceptación es que un
    // lector de pantalla anuncie en qué sección está y cuántas hay. Por eso cada sección es una
    // página y el árbol dice su nombre.
    let pagina_servicio = gtk::Box::new(Orientation::Vertical, 12);
    pagina_servicio.append(&fila_con_rotulo(&nombre_del_idioma, &ui.idiomas));
    // El contenido de la página lo pone `repintar`, que es quien sabe el orden de las tres
    // secciones: formulario, proveedores y cadenas. Aquí solo va el hueco, dentro de un
    // desplazable porque la lista crece.
    let desplazable = gtk::ScrolledWindow::builder()
        .child(&ui.cuerpo)
        .vexpand(true)
        .build();
    pagina_servicio.append(&desplazable);

    // Los componentes locales son otra cosa: aquí no se configura el servicio, se instalan las
    // herramientas que la aplicación necesita para funcionar. Por eso son su propia sección.
    let pagina_componentes = gtk::Box::new(Orientation::Vertical, 12);
    // Lo que va dentro lo pone `repintar`, igual que la página de servicio: así esta también
    // refleja el estado en vez de quedarse con la foto de cuando se montó la ventana.
    pagina_componentes.append(&ui.cuerpo_componentes);

    let paginas = gtk::Stack::new();
    paginas.set_transition_type(gtk::StackTransitionType::Crossfade);
    // El foco entra en la página al activarla: sin esto, elegir una sección no lleva a ninguna
    // parte y quien usa el teclado se queda en el sidebar sin saber qué ha cambiado.
    // La primera página que se añade queda visible: no hay que decírselo.
    paginas.add_titled(
        &pagina_servicio,
        Some("servicio"),
        &textos.text("settings-providers"),
    );
    paginas.add_titled(
        &pagina_componentes,
        Some("componentes"),
        &textos.text("settings-local-components"),
    );

    // ── El árbol del sidebar ─────────────────────────────────────────────────
    let secciones = [
        crate::arbol::Seccion::hoja(&textos.text("settings-providers")),
        crate::arbol::Seccion::hoja(&textos.text("settings-local-components")),
    ];
    let paginas_para_arbol = paginas.clone();
    let ui_pagina = Rc::clone(&ui);
    let arbol = crate::arbol::construir(&secciones, move |indice| {
        // Se recuerda qué página está visible, porque Ctrl+1 y Ctrl+2 significan cosas distintas
        // en cada una: en el servicio, formulario y proveedores; en componentes, FFmpeg y modelos.
        ui_pagina.estado.borrow_mut().seccion_componentes = indice == 1;
        // Se elige por **número de sección**, no por su nombre: el nombre está traducido, y
        // compararlo obligaba a escribir «Componentes locales» fijo, que solo acertaba en
        // español. El orden de esta lista es el contrato; si se añade una sección, se añade aquí.
        let pagina = match indice {
            1 => "componentes",
            _ => "servicio",
        };
        paginas_para_arbol.set_visible_child_name(pagina);
    });
    arbol.update_property(&[accessible::Property::Label(&textos.text("settings-title"))]);

    // Al abrir, el árbol queda **elegido y enfocado en «Proveedores»**, que es la sección que se
    // ve. Antes no había ninguna seleccionada: el árbol parecía no tener sección activa y el
    // lector no anunciaba ninguna. Va en un ciclo de inactividad porque enfocar un widget solo
    // vale cuando la ventana ya está mapeada, y aquí todavía no lo está.
    {
        let arbol_inicial = arbol.clone();
        gtk::glib::idle_add_local_once(move || {
            crate::arbol::ir_a(&arbol_inicial, 0);
        });
    }

    // El `Paned` reparte la ventana en dos columnas: el árbol a la izquierda y el contenido a la
    // derecha. **Las dos hijas**: el árbol en la primera y las páginas en la segunda.
    //
    // Antes faltaba la segunda: se añadía el `Paned` con el árbol solo y las páginas se ponían
    // **debajo**, como hermana en la caja vertical. El resultado era el sidebar arriba y el
    // contenido abajo, con el `Paned` sin nada que partir. Se vio en la captura, no compilando.
    let lateral = gtk::Paned::new(Orientation::Horizontal);
    lateral.set_start_child(Some(&arbol));
    lateral.set_end_child(Some(&paginas));
    lateral.set_resize_start_child(false);
    lateral.set_shrink_start_child(false);
    // La segunda hija **sí** crece: es el contenido, y es lo que tiene que ocupar el ancho.
    lateral.set_resize_end_child(true);
    lateral.set_position(220);

    let cuerpo = gtk::Box::new(Orientation::Vertical, 12);
    cuerpo.set_margin_top(12);
    cuerpo.set_margin_bottom(12);
    cuerpo.set_margin_start(12);
    cuerpo.set_margin_end(12);
    cuerpo.append(&lateral);
    // La línea de estado y el guardar son de la ventana, no de una sección: siguen visibles
    // cambie la sección que cambie.
    cuerpo.append(&ui.linea);

    let guardar = gtk::Button::with_label(&textos.text("settings-save"));
    guardar.update_property(&[accessible::Property::Label(&textos.text("settings-save"))]);
    let ui_guardar = Rc::clone(&ui);
    guardar.connect_clicked(move |_| ejecutar(&ui_guardar, &Accion::Guardar));
    cuerpo.append(&guardar);

    ventana.set_child(Some(&cuerpo));
    // ── Los atajos de sección ───────────────────────────────────────────────
    //
    // Ctrl+1, Ctrl+2 y Ctrl+3 llevan a cada sección de la página de servicio y **mueven el foco
    // a su título**. Sin lo segundo el anuncio sería falso: diría «sección 2» con el foco todavía
    // en la 1, y el siguiente Tab seguiría donde estaba.
    //
    // El controlador va en la **ventana** y no en la página: así funciona también cuando el foco
    // está dentro de un `Entry`, que consume las teclas que le llegan. Una sección de la página
    // no interceptaría el atajo si el foco estuviera en un campo de otra.
    {
        let atajos = gtk::ShortcutController::new();
        atajos.set_scope(gtk::ShortcutScope::Global);
        let ui_atajo = Rc::clone(&ui);
        // **Un solo juego de atajos, que despacha según la página.** Antes había dos bucles con
        // los MISMOS disparadores —`<Control>1` y `<Control>2` estaban en los dos— y cada uno
        // filtraba por su página. Funcionaba a medias: al pulsar Ctrl+2 desde Componentes, el
        // bucle de servicio llevaba el foco a «2. Proveedores» y el de
        // componentes a «2. Modelos», así que el foco acababa donde debía pero el anuncio decía
        // lo del otro. El usuario lo oyó con Orca: «dice Proveedores aunque esté en la sección
        // correcta». Con un solo bucle que mira la página **no hay dos verdades que discrepen**.
        //
        // Ctrl+3 solo existe en el servicio: la página de componentes tiene dos secciones, así
        // que ese disparador no se registra y en componentes no hace nada, que es lo correcto.
        for (numero, tecla) in [(0usize, "<Control>1"), (1, "<Control>2"), (2, "<Control>3")] {
            let Some(disparador) = gtk::ShortcutTrigger::parse_string(tecla) else {
                continue;
            };
            let ui_tecla = Rc::clone(&ui_atajo);
            let accion = gtk::CallbackAction::new(move |_, _| {
                let en_componentes = ui_tecla.estado.borrow().seccion_componentes;
                // En componentes solo hay dos secciones: Ctrl+3 no lleva a ninguna.
                if en_componentes && numero == 2 {
                    return gtk::glib::Propagation::Stop;
                }
                let (titulo, rotulo) = {
                    let textos = i18n::textos(ui_tecla.estado.borrow().ajustes.idioma());
                    let e = etiquetas(&textos);
                    if en_componentes {
                        // Se sube a `Widget` para que las dos ramas tengan el mismo tipo:
                        // la de servicio ya no guarda títulos, sino el desplegable de habilidad.
                        let t = ui_tecla
                            .estado
                            .borrow()
                            .refs_secciones_componentes
                            .borrow()
                            .get(numero)
                            .cloned()
                            .map(gtk::prelude::Cast::upcast);
                        // El rótulo sale de la MISMA página que el título: es lo que hacía que se
                        // anunciara la sección de la otra.
                        let r = if numero == 0 {
                            e.seccion_ffmpeg
                        } else {
                            e.seccion_modelos
                        };
                        (t, r)
                    } else {
                        let t = ui_tecla
                            .estado
                            .borrow()
                            .refs_secciones
                            .borrow()
                            .get(numero)
                            .cloned();
                        let r = match numero {
                            0 => e.seccion_alta.clone(),
                            1 => e.seccion_proveedores.clone(),
                            _ => e.seccion_cadenas.clone(),
                        };
                        (t, r)
                    }
                };
                if let Some(titulo) = titulo {
                    // `grab_focus` lleva el foco a la ventana del control, y el título ya está
                    // en ella: se pide aquí, no antes de colgarlo.
                    let _ = titulo.grab_focus();
                    let textos = i18n::textos(ui_tecla.estado.borrow().ajustes.idioma());
                    anunciar(
                        &ui_tecla,
                        &textos_con(
                            &textos.text("settings-section-announce"),
                            "{ $section }",
                            &rotulo,
                        ),
                    );
                }
                gtk::glib::Propagation::Stop
            });
            atajos.add_shortcut(gtk::Shortcut::new(Some(disparador), Some(accion)));
        }

        // Y **Ctrl+Alt+L**, que lleva el foco al árbol de secciones y deja el foco en el elemento
        // que se está viendo. En Windows el mismo atajo va por el camino de las teclas crudas
        // (Reactor no tiene un acelerador para la «L»); aquí GTK sí sabe declararlo.
        if let Some(disparador) = gtk::ShortcutTrigger::parse_string("<Control><Alt>l") {
            let arbol_atajo = arbol.clone();
            let ui_arbol = Rc::clone(&ui);
            let accion = gtk::CallbackAction::new(move |_, _| {
                // El elemento visible es el de la sección activa: «servicio» es la fila 0 y
                // «componentes» la 1, que es el mismo orden con que se construyó el árbol.
                let indice = u32::from(ui_arbol.estado.borrow().seccion_componentes);
                crate::arbol::ir_a(&arbol_atajo, indice);
                gtk::glib::Propagation::Stop
            });
            atajos.add_shortcut(gtk::Shortcut::new(Some(disparador), Some(accion)));
        }

        // Y **Ctrl+Enter** para dar de alta desde cualquier campo, sin tabular hasta el botón.
        // Va en el mismo controlador y no en un botón, porque un acelerador de botón solo actúa
        // cuando el botón tiene el foco: aquí se pulsa desde cualquier campo del formulario.
        if let Some(disparador) = gtk::ShortcutTrigger::parse_string("<Control>Return") {
            let ui_atajo_alta = Rc::clone(&ui);
            let accion = gtk::CallbackAction::new(move |_, _| {
                // La misma condición que el botón: si no está completo, no se intenta y se dice
                // qué falta, que es lo que el usuario necesita saber.
                let textos = i18n::textos(ui_atajo_alta.estado.borrow().ajustes.idioma());
                let e = etiquetas(&textos);
                if alta_disponible(&ui_atajo_alta) {
                    aplicar_formulario(&ui_atajo_alta);
                } else {
                    anunciar(&ui_atajo_alta, &format!("{}. {}", e.alta, e.alta_pendiente));
                }
                gtk::glib::Propagation::Stop
            });
            atajos.add_shortcut(gtk::Shortcut::new(Some(disparador), Some(accion)));
        }
        ventana.add_controller(atajos);
    }

    // El idioma se elige por posición, que es lo que entiende la acción.
    let ui_idioma = Rc::clone(&ui);
    ui.idiomas.connect_selected_notify(move |desplegable| {
        let posicion = desplegable.selected() as usize;
        ejecutar(&ui_idioma, &Accion::ElegirIdioma(posicion));
    });

    ui
}

/// Texto informativo que se puede **oír**.
///
/// Un `Label` de GTK se ve pero no se alcanza con el tabulador: el lector recorre lo enfocable, así
/// que un título de sección o el ordinal de una fila se quedan fuera. Un `Entry` de solo lectura sí
/// es enfocable, y con el marco quitado (`set_has_frame(false)`) **se ve como el rótulo de antes**.
///
/// No se usa para las **regiones vivas**: la línea de estado y el estado de FFmpeg ya se anuncian
/// con `announce`, y hacerlas además enfocables las anunciaría dos veces. Se quedan como `Label`.
/// Da a un botón un nombre accesible distinto de su etiqueta visible.
///
/// # Por qué no basta `update_property(Label)`
///
/// En GTK 4.22, `AccessibleProperty::Label` **no cambia el nombre accesible de un botón que ya
/// tiene etiqueta visible**: el árbol AT-SPI sigue diciendo «Subir», «Bajar», «Quitar». Se midió
/// con el volcado; en los `Entry` de solo lectura la misma propiedad **sí** funciona, así que el
/// fallo es de los controles con texto propio.
///
/// La vía que sí llega al árbol es la **relación `LabelledBy`**: se le dice al botón de qué otro
/// control toma el nombre. Hace falta que ese otro control **exista para la accesibilidad**, y un
/// `Label` suelto con `set_visible(false)` no siempre está: por eso se cuelga del propio botón y
/// se deja invisible, que es lo que lo mantiene en el árbol sin verse.
///
/// El botón **sigue siendo un botón** —enfocable y activable con Enter o Espacio—, que es lo que
/// no se puede perder.
fn nombrar_boton(boton: &gtk::Button, nombre: &str) {
    let oculto = gtk::Label::new(Some(nombre));
    oculto.set_visible(false);
    // Colgado del botón: así el `Label` viaja con él y la relación no apunta a algo que no está.
    oculto.set_parent(boton);
    boton.update_relation(&[accessible::Relation::LabelledBy(&[oculto.upcast_ref()])]);
}
/// Una fila de una lista que se recorre con las flechas, con sus botones dentro.
///
/// # Por qué un `ListBox` y no un `Entry` por fila
///
/// El texto informativo se hace con `Entry` de solo lectura, y eso funciona para un título o un
/// estado. **No funciona para una fila navegable**: un `Entry` consume las flechas para mover el
/// cursor de texto, así que nunca llegarían a la lista. La fila tiene que ser un contenedor.
///
/// Se usa `ListBox` con `SelectionMode::None` porque GTK ya trae ahí el recorrido con flechas
/// arriba y abajo, `Inicio` y `Fin`, y —esto es lo que importa— **el anuncio de la fila**: al
/// moverse, GTK comunica el cambio por AT-SPI. Hacerlo a mano con un `EventControllerKey` sería
/// reimplementar lo que el toolkit ya hace, y peor: sin el anuncio, que es lo que un lector
/// necesita para saber que se ha movido.
///
/// Los botones de dentro se alcanzan con Tab, que es el reparto acordado: flechas entre filas,
/// Tab dentro de la fila.
#[must_use]
fn fila_navegable(contenido: &gtk::Widget, nombre: &str) -> gtk::ListBoxRow {
    let caja = gtk::Box::new(Orientation::Horizontal, 8);
    caja.append(contenido);
    let fila = gtk::ListBoxRow::new();
    fila.set_child(Some(&caja));
    // El nombre accesible lleva la **posición** además del nombre: al recorrer con flechas, sin
    // el ordinal se oyen varias filas seguidas sin saber cuántas hay ni en cuál se está.
    fila.update_property(&[accessible::Property::Label(nombre)]);
    fila
}

/// Una lista que se recorre con las flechas, con Tab a los botones de cada fila.
#[must_use]
fn lista_navegable() -> gtk::ListBox {
    let lista = gtk::ListBox::new();
    // Sin selección: las filas no se «eligen», se recorren. Con selección habría dos estados
    // —fila seleccionada y botón pulsable— y el lector tendría que decir los dos.
    lista.set_selection_mode(gtk::SelectionMode::None);
    lista
}
fn texto_que_se_oye(texto: &str) -> gtk::Entry {
    let entrada = gtk::Entry::new();
    entrada.set_text(texto);
    entrada.set_editable(false);
    // Enfocable para que el tabulador llegue; el marco fuera para que no parezca un campo.
    entrada.set_can_focus(true);
    entrada.set_has_frame(false);
    entrada.update_property(&[accessible::Property::Label(texto)]);
    entrada
}
/// Un campo con su rótulo visible, unido con `mnemonic_widget`.
///
/// El rótulo es un widget de verdad y no solo el nombre accesible: quien mira la pantalla
/// también tiene que saber qué va en cada caja.
fn fila_con_rotulo<W: IsA<gtk::Widget>>(texto: &str, control: &W) -> gtk::Box {
    let rotulo = gtk::Label::new(Some(texto));
    rotulo.set_xalign(0.0);
    rotulo.set_mnemonic_widget(Some(control));
    let caja = gtk::Box::new(Orientation::Vertical, 4);
    caja.append(&rotulo);
    caja.append(control);
    caja
}
/// Vuelve a pintar las listas desde la Vista.
///
/// Se reconstruye entero en cada cambio en vez de actualizar en sitio: es más código por
/// pulsación y menos código total, y sobre todo no hay dos caminos que puedan discrepar
/// sobre lo que hay en pantalla.
fn repintar(ui: &Rc<Ui>) {
    while let Some(hijo) = ui.cuerpo.first_child() {
        ui.cuerpo.remove(&hijo);
    }
    // La página de componentes se rehace aquí y no solo al montar. Ver el campo
    // `cuerpo_componentes`: sin esto, pulsar «Eliminar modelo» no hacía nada.
    while let Some(hijo) = ui.cuerpo_componentes.first_child() {
        ui.cuerpo_componentes.remove(&hijo);
    }
    // El formulario sale de la página para volver a entrar donde toca: un hijo de `gtk::Box`
    // no se puede mover de sitio sin quitarlo antes.
    if let Some(padre) = ui.formulario.parent()
        && let Ok(caja) = padre.downcast::<gtk::Box>()
    {
        caja.remove(&ui.formulario);
    }

    let vista = vista::componer(&ui.estado.borrow().ajustes);
    let textos = i18n::textos(ui.estado.borrow().ajustes.idioma());
    // Todas las cadenas salen del catálogo: si solo saliera el título y el botón de
    // guardar, cambiar de idioma no cambiaría la ventana.
    let e = etiquetas(&textos);

    // Se toma una sola vez, en el repintado que sigue a una cancelación: es la fila a la que
    // hay que devolver el foco, porque el botón que lo tenía acaba de desaparecer con el
    // repintado.
    let devolver_foco = ui.estado.borrow_mut().devolver_foco.take();

    // Los dos títulos de la página de componentes se reconstruyen con ella, así que sus
    // referencias también se rehacen: una guardada del repintado anterior apuntaría a un control
    // que ya no está en la ventana. El relleno va al final, cuando los títulos ya existen.
    ui.estado
        .borrow()
        .refs_secciones_componentes
        .borrow_mut()
        .clear();

    // ── Sección 1: el formulario de alta ────────────────────────────────────
    //
    // Va **primero**, y antes iba último: para dar de alta un proveedor había que atravesar toda
    // la lista y todas las cadenas con el tabulador. El número va en el rótulo porque es lo que
    // el lector anuncia al saltar con Ctrl+1.
    let titulo_alta = texto_que_se_oye(&e.seccion_alta);
    titulo_alta.add_css_class("heading");
    ui.cuerpo.append(&titulo_alta);
    // Se guarda para que Ctrl+1 pueda llevar el foco aquí. El vector se rehace entero en cada
    // repintado, porque los títulos también.
    ui.estado.borrow().refs_secciones.borrow_mut().clear();
    ui.estado
        .borrow()
        .refs_secciones
        .borrow_mut()
        .push(titulo_alta.clone().upcast());
    ui.cuerpo.append(&ui.formulario);

    // ── Sección 2: los proveedores configurados ─────────────────────────────
    let titulo_proveedores = texto_que_se_oye(&e.seccion_proveedores);
    titulo_proveedores.add_css_class("heading");
    ui.cuerpo.append(&titulo_proveedores);
    ui.estado
        .borrow()
        .refs_secciones
        .borrow_mut()
        .push(titulo_proveedores.clone().upcast());

    if vista.proveedores.is_empty() {
        let vacio = texto_que_se_oye("todavía no hay ninguno");
        ui.cuerpo.append(&vacio);
    }

    let total_proveedores = vista.proveedores.len();
    // Las filas van en una lista navegable: las flechas recorren, Tab entra en los botones.
    let lista_proveedores = lista_navegable();
    for (indice, fila) in vista.proveedores.iter().enumerate() {
        let caja = gtk::Box::new(Orientation::Horizontal, 8);
        // La posición va **en el nombre accesible** de los tres controles de la fila: en GTK
        // tampoco hay una propiedad de conjunto que el lector lea por su cuenta, y sin ella se
        // oyen varios «Editar» seguidos sin saber de cuál ni cuántos hay.
        let posicion = format!("{}/{total_proveedores}", indice + 1);

        // El estado se dice con palabras, no con un icono: un icono sin texto no dice
        // nada a quien usa un lector, y el motivo es lo que hace falta para arreglarlo.
        let estado = if fila.listo {
            e.listo.clone()
        } else {
            match &fila.detalle {
                Some(detalle) => no_disponible(&textos, detalle),
                None => no_disponible(&textos, &e.listo),
            }
        };
        // El texto visible es el de siempre; el nombre accesible añade la posición, que es lo
        // que distingue una fila de otra al recorrer la lista.
        let etiqueta = texto_que_se_oye(&format!("{} — {} — {estado}", fila.nombre, fila.donde));
        etiqueta.set_hexpand(true);
        etiqueta.update_property(&[accessible::Property::Label(&format!(
            "{}: {}. {estado} ({posicion})",
            fila.nombre, fila.donde
        ))]);
        caja.append(&etiqueta);

        // La fila entera es una fila de la lista, con **su nombre y su posición** en el nombre
        // accesible: es lo que el lector anuncia al moverse con las flechas.
        let posicion_fila = format!(
            "{nombre} — {donde} ({indice} de {total_proveedores})",
            nombre = fila.nombre,
            donde = fila.donde,
            indice = indice + 1
        );
        // La confirmación del borrado ocurre **en la propia fila**, igual que en la ventana de
        // Windows: un diálogo del sistema saca al lector de la lista y no dice de qué proveedor
        // se trata. Mientras se espera respuesta, los dos botones de la fila son «No» y
        // «Sí, eliminar», y el foco va al «No»: la opción que no destruye nada.
        let mut foco: Option<gtk::Button> = None;
        let esperando = ui.estado.borrow().confirmando.as_deref() == Some(fila.id.as_str());
        if esperando {
            // El «No» va primero, que es como se lee y como se tabula. En Windows hubo que
            // ponerlo al final porque allí no hay forma de mover el foco y caía siempre en el
            // último botón añadido; aquí sí se puede, así que el orden visual y el del foco
            // coinciden.
            let no = gtk::Button::with_label(&e.borrar_no);
            nombrar_boton(
                &no,
                &format!("{}: {} {} ({posicion})", e.borrar_no, e.quitar, fila.nombre),
            );
            let ui_no = Rc::clone(ui);
            let id_no = fila.id.clone();
            no.connect_clicked(move |_| {
                {
                    let mut estado = ui_no.estado.borrow_mut();
                    estado.confirmando = None;
                    // El foco vuelve al botón que abrió la confirmación, que es donde estaba
                    // quien la cancela: si no, el control que lo tenía desaparece y el foco se
                    // queda en el aire.
                    estado.devolver_foco = Some(id_no.clone());
                }
                // La pregunta ya no está en pantalla, así que no puede quedarse en la línea de
                // estado: diría que sigue esperando una respuesta que ya se dio.
                ui_no.linea.set_text("");
                repintar(&ui_no);
            });
            caja.append(&no);
            foco = Some(no);

            let si = gtk::Button::with_label(&e.borrar_si);
            nombrar_boton(
                &si,
                &format!("{}: {} ({posicion})", e.borrar_si, fila.nombre),
            );
            let ui_si = Rc::clone(ui);
            let id_si = fila.id.clone();
            // El borrado se **anuncia**: la fila desaparece sin que nadie mueva el foco, así que
            // sin el aviso quien usa un lector no se entera de que la confirmación tuvo efecto.
            let borrado = e.proveedor_quitado.clone();
            si.connect_clicked(move |_| {
                ui_si.estado.borrow_mut().confirmando = None;
                ejecutar(&ui_si, &Accion::QuitarProveedor(id_si.clone()));
                anunciar(&ui_si, &borrado);
            });
            caja.append(&si);
        } else {
            let editar = gtk::Button::with_label(&e.editar);
            // El nombre accesible dice qué hace y sobre qué, con el verbo traducido.
            nombrar_boton(
                &editar,
                &format!("{} {} ({posicion})", e.editar, fila.nombre),
            );
            let ui_editar = Rc::clone(ui);
            let id_editar = fila.id.clone();
            editar.connect_clicked(move |_| cargar_en_formulario(&ui_editar, &id_editar));
            caja.append(&editar);

            let quitar = gtk::Button::with_label(&e.quitar);
            nombrar_boton(
                &quitar,
                &format!("{} {} ({posicion})", e.quitar, fila.nombre),
            );
            // La pregunta se resuelve **antes** de crear el manejador: el traductor no se puede
            // mover al cierre. El texto del catálogo trae el hueco del nombre, así que se
            // sustituye con `textos_con`, igual que el resto de los mensajes que llevan un
            // valor dentro: leerlo sin sustituir enseñaría las llaves.
            let pregunta = textos_con(&e.confirmar_borrado, "{ $name }", &fila.nombre);
            let aviso = format!("{pregunta} {} / {}.", e.borrar_no, e.borrar_si);
            let ui_quitar = Rc::clone(ui);
            let id_quitar = fila.id.clone();
            quitar.connect_clicked(move |_| {
                ui_quitar.estado.borrow_mut().confirmando = Some(id_quitar.clone());
                repintar(&ui_quitar);
                anunciar(&ui_quitar, &aviso);
            });
            caja.append(&quitar);

            // Si se acaba de cancelar este borrado, el foco vuelve al botón que lo pidió.
            if devolver_foco.as_deref() == Some(fila.id.as_str()) {
                foco = Some(quitar);
            }
        }

        lista_proveedores.append(&fila_navegable(caja.upcast_ref(), &posicion_fila));
        // El foco se pide cuando la ventana ya ha colocado lo que se acaba de reconstruir, no en
        // el acto: `grab_focus` durante el repintado **no siempre gana**, porque el contenedor
        // todavía está colocando a sus hijos.
        //
        // Medido el 4 de diciembre de 2026 pulsando de verdad en la máquina virtual: al abrir la
        // confirmación de borrado, el foco se quedaba en el título «1. Añadir un proveedor» y
        // **no en el «No»**, que es donde tiene que estar. Los dos botones sí existían y se
        // alcanzaban tabulando —estaban en su sitio de la lista—, así que el fallo era solo el
        // momento de pedir el foco. Con un turno de espera se coloca donde debe.
        if let Some(boton) = foco {
            gtk::glib::idle_add_local_once(move || {
                boton.grab_focus();
            });
        }
    }
    // ── Sección 3: la cadena de modelos por habilidad ───────────────────────
    //
    // Una lista de **modelos**, no de proveedores, agrupada por habilidad. El título es un
    // `Label` y no un `Entry`: no es un campo, no se enfoca y no entra en el tabulador.
    let titulo_cadena = gtk::Label::new(Some(&e.cadena_titulo));
    titulo_cadena.set_xalign(0.0);
    titulo_cadena.add_css_class("heading");
    ui.cuerpo.append(&titulo_cadena);

    let habilidades = vista.cadena.habilidades.clone();
    let referencias: Vec<&str> = habilidades.iter().map(String::as_str).collect();
    let elegir_habilidad = gtk::DropDown::from_strings(&referencias);
    elegir_habilidad.update_property(&[accessible::Property::Label(&e.cadena_habilidad_nombre)]);
    if !habilidades.is_empty() {
        elegir_habilidad.set_selected(vista.cadena.elegida as u32);
        // Ctrl+3 lleva el foco **aquí**, que es el primer control de la sección.
        ui.estado
            .borrow()
            .refs_secciones
            .borrow_mut()
            .push(elegir_habilidad.clone().upcast());
    }
    {
        let ui_habilidad = Rc::clone(ui);
        let lista = habilidades.clone();
        elegir_habilidad.connect_selected_notify(move |desplegable| {
            let Some(habilidad) = lista.get(desplegable.selected() as usize).cloned() else {
                return;
            };
            // Cambiar de habilidad cierra la lista de disponibles: la de la habilidad nueva es
            // otra, y dejar abierta la anterior sería enseñar lo que ya no aplica.
            ui_habilidad.estado.borrow_mut().eligiendo_modelo = false;
            let ui_boton = Rc::clone(&ui_habilidad);
            aplicar_diciendo(
                &ui_boton,
                &Accion::CambiarHabilidad(habilidad.clone()),
                textos_con(
                    &etiquetas(&i18n::textos(ui_boton.estado.borrow().ajustes.idioma()))
                        .cadena_habilidad_cambiada,
                    "{ $capability }",
                    &habilidad.clone(),
                ),
            );
        });
    }
    let rotulo_habilidad = gtk::Label::new(Some(&e.cadena_habilidad));
    rotulo_habilidad.set_xalign(0.0);
    rotulo_habilidad.set_mnemonic_widget(Some(&elegir_habilidad));
    ui.cuerpo.append(&rotulo_habilidad);
    ui.cuerpo.append(&elegir_habilidad);

    // El botón de añadir, que abre y cierra el panel de modelos disponibles.
    let hay_disponibles = !vista.cadena.disponibles.is_empty();
    let anadir = gtk::Button::with_label(&e.anadir_a_cadena);
    let nombre_anadir = textos_con(&e.cadena_anadir, "{ $capability }", &vista.cadena.habilidad);
    nombrar_boton(&anadir, &nombre_anadir);
    anadir.set_sensitive(hay_disponibles);
    if !hay_disponibles {
        // El motivo de que esté apagado: un botón deshabilitado sin explicación deja al
        // usuario sin salida. Y hay **dos** motivos que dejan la lista vacía y significan lo
        // contrario: que no haya nada descubierto, o que ya esté todo puesto.
        let motivo = if vista.cadena.completo {
            &e.cadena_anadir_completo
        } else {
            &e.cadena_anadir_vacio
        };
        anadir.update_property(&[accessible::Property::Description(motivo)]);
    }
    {
        let ui_anadir = Rc::clone(ui);
        anadir.connect_clicked(move |_| {
            let abierto = ui_anadir.estado.borrow().eligiendo_modelo;
            ui_anadir.estado.borrow_mut().eligiendo_modelo = !abierto;
            repintar(&ui_anadir);
        });
    }
    ui.cuerpo.append(&anadir);

    // El panel de disponibles, solo mientras está abierto.
    if ui.estado.borrow().eligiendo_modelo && hay_disponibles {
        let caja = gtk::Box::new(Orientation::Vertical, 4);
        for ofrecido in &vista.cadena.disponibles {
            let mut etiqueta = textos_con(&e.cadena_fila, "{ $model }", &ofrecido.modelo);
            etiqueta = textos_con(&etiqueta, "{ $provider }", &ofrecido.proveedor_nombre);
            let boton = gtk::Button::with_label(&etiqueta);
            nombrar_boton(&boton, &etiqueta);
            let ui_opcion = Rc::clone(ui);
            let accion = Accion::AnadirModeloACadena {
                proveedor: ofrecido.proveedor.clone(),
                modelo: ofrecido.modelo.clone(),
            };
            let aviso = textos_con(
                &textos_con(&e.cadena_modelo_anadido, "{ $model }", &ofrecido.modelo),
                "{ $capability }",
                &vista.cadena.habilidad,
            );
            boton.connect_clicked(move |_| {
                ui_opcion.estado.borrow_mut().eligiendo_modelo = false;
                aplicar_diciendo(&ui_opcion, &accion, aviso.clone());
            });
            caja.append(&boton);
        }
        ui.cuerpo.append(&caja);
    }

    // Las filas de la cadena, en orden de prioridad.
    let total_modelos = vista.cadena.filas.len();
    if total_modelos > 0 {
        let lista_modelos = lista_navegable();
        // El nombre de la lista, para que al entrar en ella se sepa de qué cadena es.
        let nombre_lista = textos_con(
            &e.cadena_lista_nombre,
            "{ $capability }",
            &vista.cadena.habilidad,
        );
        lista_modelos.update_property(&[accessible::Property::Label(&nombre_lista)]);
        for fila_actual in &vista.cadena.filas {
            let fila = gtk::Box::new(Orientation::Horizontal, 8);
            let mut texto = textos_con(&e.cadena_fila, "{ $model }", &fila_actual.modelo);
            texto = textos_con(&texto, "{ $provider }", &fila_actual.proveedor_nombre);
            let nombre = texto_que_se_oye(&format!("{}. {texto}", fila_actual.posicion));
            nombre.set_hexpand(true);
            fila.append(&nombre);

            let indice = fila_actual.posicion - 1;
            let mut subir = textos_con(&e.cadena_subir, "{ $model }", &fila_actual.modelo);
            subir = textos_con(&subir, "{ $provider }", &fila_actual.proveedor_nombre);
            subir = textos_con(&subir, "{ $position }", &fila_actual.posicion.to_string());
            let mut bajar = textos_con(&e.cadena_bajar, "{ $model }", &fila_actual.modelo);
            bajar = textos_con(&bajar, "{ $provider }", &fila_actual.proveedor_nombre);
            bajar = textos_con(&bajar, "{ $position }", &fila_actual.posicion.to_string());
            let mut quitar = textos_con(&e.cadena_quitar, "{ $model }", &fila_actual.modelo);
            quitar = textos_con(&quitar, "{ $provider }", &fila_actual.proveedor_nombre);

            for (rotulo, accion, nombre, activo) in [
                (
                    &e.subir,
                    Accion::MoverModeloEnCadena {
                        desde: indice,
                        hacia: indice.saturating_sub(1),
                    },
                    subir,
                    fila_actual.posicion > 1,
                ),
                (
                    &e.bajar,
                    Accion::MoverModeloEnCadena {
                        desde: indice,
                        hacia: indice + 1,
                    },
                    bajar,
                    fila_actual.posicion < total_modelos,
                ),
                (
                    &e.quitar,
                    Accion::QuitarModeloDeCadena { indice },
                    quitar,
                    true,
                ),
            ] {
                let boton = gtk::Button::with_label(rotulo);
                // El nombre accesible dice **de qué** modelo se trata y en qué prioridad:
                // «Subir» a secas, repetido en cada fila, no distingue nada al leer.
                nombrar_boton(&boton, &nombre);
                boton.set_sensitive(activo);
                let ui_boton = Rc::clone(ui);
                boton.connect_clicked(move |_| {
                    aplicar_diciendo(&ui_boton, &accion, nombre.clone());
                });
                fila.append(&boton);
            }

            // El nombre de la fila dice **qué es**, de quién y en qué prioridad: al
            // recorrer varias seguidas, los valores sueltos no dicen qué es cada cosa.
            let mut nombre_fila =
                textos_con(&e.cadena_fila_accesible, "{ $model }", &fila_actual.modelo);
            nombre_fila = textos_con(&nombre_fila, "{ $provider }", &fila_actual.proveedor_nombre);
            nombre_fila = textos_con(
                &nombre_fila,
                "{ $position }",
                &fila_actual.posicion.to_string(),
            );
            lista_modelos.append(&fila_navegable(fila.upcast_ref(), &nombre_fila));
        }
        ui.cuerpo.append(&lista_modelos);
    } else {
        let vacio = gtk::Label::new(Some(&textos_con(
            &e.cadena_vacia,
            "{ $capability }",
            &vista.cadena.habilidad,
        )));
        vacio.set_xalign(0.0);
        vacio.set_wrap(true);
        ui.cuerpo.append(&vacio);
    }

    // ── La página de componentes ────────────────────────────────────────────
    //
    // Se rellena aquí, al final, por lo mismo que los dos vectores de títulos se vacían al
    // principio: los controles nacen ahora.
    ui.cuerpo_componentes
        .append(&componentes_locales(ui, &textos));

    ui.ventana.set_title(Some(&vista.titulo));
    ui.linea.set_text(&vista.estado);
}

/// El formulario de proveedor: alta y edición.
///
/// Es el mismo para las dos cosas: «Editar» carga los valores del proveedor elegido y el
/// botón de abajo lo reemplaza, porque el modelo da de alta o reemplaza con la misma
/// operación.
fn formulario(ui: &Rc<Ui>, textos: &ultra_i18n::Translator) -> gtk::Box {
    let e = etiquetas(textos);
    let caja = gtk::Box::new(Orientation::Vertical, 8);
    let titulo = gtk::Label::new(Some(&textos.text("settings-title")));
    titulo.set_xalign(0.0);
    titulo.add_css_class("heading");
    caja.append(&titulo);

    for (rotulo, entrada) in [
        (&*e.identificador, &ui.entrada_id),
        (&*e.nombre, &ui.entrada_nombre),
        (&*e.direccion, &ui.entrada_url),
    ] {
        entrada.update_property(&[accessible::Property::Label(rotulo)]);
        caja.append(&fila_con_rotulo(rotulo, entrada));
    }

    caja.append(&fila_con_rotulo(&e.dialecto, &ui.dialecto));
    caja.append(&fila_con_rotulo(&e.tipo_credencial, &ui.tipo_credencial));
    // El campo del nombre solo se enseña cuando el tipo lo pide: con «ninguna» no hay dónde
    // buscar, y una pregunta que no se usa es una pregunta de más. Quién lo enseña es
    // `actualizar_clave`, que es donde se sabe si el proveedor usa credencial.
    caja.append(&ui.fila_credencial);

    // ── La credencial: dónde está la clave, y cómo crearla ──────────────────
    //
    // El tipo y el nombre deciden **dónde** está la clave, y de ahí sale todo lo demás: lo que
    // se guarda en la configuración, lo que se prueba y lo que se lee para descubrir. Ese es el
    // arreglo: antes se guardaba con el identificador del proveedor y se leía con el nombre del
    // campo, así que una clave escrita aquí quedaba donde el servicio no la buscaba.
    //
    // El campo de la clave ya no está: se crea desde su propio diálogo, para que el nombre no
    // se pueda confundir con el valor —que es justo lo que pasaba, y lo que hacía que «probar
    // conexión» mandara el nombre como si fuera la clave—.
    caja.append(&ui.clave_estado);
    caja.append(&ui.clave_boton);

    // ── Probar la conexión ──────────────────────────────────────────────────
    //
    // Comprueba la dirección y la clave de verdad, antes de guardar nada: es lo que evita
    // descubrir un proveedor mal configurado en la primera transcripción. Y sale **siempre**:
    // antes vivía dentro de la rama que se ocultaba cuando había variable de entorno, así que
    // con la variable puesta no se podía probar.
    //
    // La petición va en un hilo y el resultado se recoge con un latido, porque bloquear el hilo
    // de la interfaz congelaría la ventana y el lector no podría decir nada mientras tanto.
    let probar = gtk::Button::with_label(&e.probar);
    nombrar_boton(&probar, &e.probar);
    {
        let ui_boton = Rc::clone(ui);
        let probar_para_estado = probar.clone();
        // Todo lo que el cierre necesita se resuelve **antes** de crearlo: el traductor es una
        // referencia y el cierre tiene que ser `'static`, así que no puede capturarlo.
        let e_probar = etiquetas(textos);
        let aviso_probando = e_probar.probando.clone();
        let plantilla_ok = e_probar.conexion_ok.clone();
        let plantilla_error = e_probar.conexion_error.clone();
        // La frase «está instalado en <ruta>», que ya existe y está traducida en los 74 idiomas:
        // es la que dice **dónde** quedó el motor cuando el proveedor es local.
        let plantilla_instalado = e_probar.ffmpeg_instalado.clone();
        probar.connect_clicked(move |_| {
            let base = ui_boton.entrada_url.text().to_string();
            // De dónde viene el proveedor que se está probando: un motor local no tiene
            // dirección, y exigirle una era el fallo que contestaba «no hay dirección
            // configurada».
            let ubicacion = ui_boton.ubicacion_editada.borrow().clone();
            // La clave se lee **de donde está**, según el tipo y el nombre que dice el
            // formulario: es la misma que usará el servicio, así que no puede haber desajuste
            // entre lo que se prueba y lo que se va a usar.
            //
            // Antes se probaba con lo escrito en el campo de la clave, que en realidad era el
            // **nombre** —«GROQ_API_KEY»— y se mandaba como si fuera el valor: el proveedor
            // contestaba que no, y parecía que la variable de entorno no se leía. No era eso:
            // se estaba mandando el nombre en lugar de la clave.
            let clave = clave_del_formulario(&ui_boton);
            probar_para_estado.set_sensitive(false);
            anunciar(&ui_boton, &aviso_probando);
            // Al hilo solo van `String` ya hechos: el traductor no se puede mover entre hilos.
            let plantilla_error_hilo = plantilla_error.clone();
            let plantilla_ok_hilo = plantilla_ok.clone();
            let plantilla_instalado_hilo = plantilla_instalado.clone();
            let (aviso, receptor) = std::sync::mpsc::channel::<String>();
            std::thread::spawn(move || {
                let mensaje =
                    match crate::probar::comprobacion(ubicacion.as_ref(), &base, clave.as_ref()) {
                        Ok(crate::probar::Comprobado::Remoto { modelos }) => {
                            textos_con(&plantilla_ok_hilo, "{ $count }", &modelos.to_string())
                        }
                        Ok(crate::probar::Comprobado::Local { programa, modelos }) => {
                            // Un motor local contesta dos cosas: cuántos modelos tiene y dónde
                            // está. La segunda se dice con el mensaje que ya existe para «esto
                            // está instalado aquí»; la ruta es el dato con el que se arregla el
                            // problema si algo no cuadra.
                            let ok =
                                textos_con(&plantilla_ok_hilo, "{ $count }", &modelos.to_string());
                            let donde = textos_con(
                                &plantilla_instalado_hilo,
                                "{ $path }",
                                &programa.display().to_string(),
                            );
                            // Con punto entre las dos frases: el mensaje del recuento no lo
                            // lleva, y pegado con un espacio se oiría «…: 1 Instalado en…».
                            let separador = if ok.ends_with(['.', '!', '?']) {
                                " "
                            } else {
                                ". "
                            };
                            format!("{ok}{separador}{donde}")
                        }
                        Err(motivo) => textos_con(&plantilla_error_hilo, "{ $reason }", &motivo),
                    };
                // Si la ventana se cerró, no hay a quién decírselo: no es un error.
                let _ = aviso.send(mensaje);
            });
            // El latido del hilo de la interfaz recoge el resultado en cuanto llega.
            let ui_latido = Rc::clone(&ui_boton);
            // El latido también necesita su copia: se mueve a un cierre distinto del del hilo.
            let plantilla_error_latido = plantilla_error.clone();
            let probar_latido = probar_para_estado.clone();
            gtk::glib::timeout_add_local(Duration::from_millis(200), move || {
                match receptor.try_recv() {
                    Ok(mensaje) => {
                        anunciar(&ui_latido, &mensaje);
                        probar_latido.set_sensitive(true);
                        gtk::glib::ControlFlow::Break
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
                    // El hilo murió sin mandar nada: se dice y se vuelve a habilitar el botón.
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        anunciar(&ui_latido, &plantilla_error_latido);
                        probar_latido.set_sensitive(true);
                        gtk::glib::ControlFlow::Break
                    }
                }
            });
        });
    }
    caja.append(&probar);

    let capacidades = gtk::Box::new(Orientation::Horizontal, 8);
    for (_, casilla) in &ui.capacidades {
        capacidades.append(casilla);
    }
    caja.append(&fila_con_rotulo(&e.capacidades, &capacidades));

    // El botón arranca **según el formulario**, que puede venir con datos si se está editando.
    let guardar = gtk::Button::with_label(&e.alta);
    guardar.set_sensitive(alta_disponible(ui));
    nombrar_boton(
        &guardar,
        &format!(
            "{} {}",
            e.alta,
            if alta_disponible(ui) {
                e.alta_disponible.clone()
            } else {
                e.alta_pendiente.clone()
            }
        ),
    );
    let ui_guardar = Rc::clone(ui);
    guardar.connect_clicked(move |_| aplicar_formulario(&ui_guardar));

    // El botón se actualiza **mientras se escribe**, no solo al crearse: un botón que sigue
    // apagado con el formulario completo deja al usuario sin saber qué más falta.
    {
        let boton = guardar.clone();
        let ui_estado = Rc::clone(ui);
        let revisar = move || {
            let disponible = alta_disponible(&ui_estado);
            boton.set_sensitive(disponible);
            let textos = i18n::textos(ui_estado.estado.borrow().ajustes.idioma());
            let e = etiquetas(&textos);
            nombrar_boton(
                &boton,
                &format!(
                    "{} {}",
                    e.alta,
                    if disponible {
                        e.alta_disponible.clone()
                    } else {
                        e.alta_pendiente.clone()
                    }
                ),
            );
        };
        for campo in [
            &ui.entrada_id,
            &ui.entrada_nombre,
            &ui.entrada_url,
            &ui.entrada_credencial,
        ] {
            let revisar = revisar.clone();
            campo.connect_changed(move |_| revisar());
        }
        // El tipo de credencial decide si hace falta el campo de la credencial, así que también
        // cuenta: con «ninguna», el botón puede estar disponible con ese campo vacío.
        let revisar_tipo = revisar.clone();
        ui.tipo_credencial
            .connect_selected_notify(move |_| revisar_tipo());
    }

    caja.append(&guardar);

    caja
}

/// Si el formulario tiene lo imprescindible para dar de alta un proveedor.
///
/// Es **una sola fuente** para el botón, para el atajo y para el anuncio: si se calculara en tres
/// sitios, uno acabaría diciendo «disponible» y otro no. Se pide lo mismo que la validación de
/// `aplicar_formulario`: identificador, nombre, dirección, y la credencial cuando el tipo la pide
/// (el tipo 2 es «ninguna»).
#[must_use]
fn alta_disponible(ui: &Rc<Ui>) -> bool {
    let pide_credencial = ui.tipo_credencial.selected() != 2;
    !ui.entrada_id.text().trim().is_empty()
        && !ui.entrada_nombre.text().trim().is_empty()
        && !ui.entrada_url.text().trim().is_empty()
        && (!pide_credencial || !ui.entrada_credencial.text().trim().is_empty())
}
/// Lee el formulario y da de alta (o reemplaza) el proveedor.
fn aplicar_formulario(ui: &Rc<Ui>) {
    let id = ui.entrada_id.text().to_string();
    let nombre = ui.entrada_nombre.text().to_string();
    let url = ui.entrada_url.text().to_string();
    let credencial = ui.entrada_credencial.text().to_string();

    let capacidades: Vec<Capability> = ui
        .capacidades
        .iter()
        .filter(|(_, casilla)| casilla.is_active())
        .map(|(capacidad, _)| capacidad.clone())
        .collect();

    // La credencial es una REFERENCIA. Si el campo está vacío y el tipo no es «ninguna»,
    // se avisa en vez de guardar una referencia a nada.
    // La credencial es una REFERENCIA, y el nombre es **el mismo** que usa el diálogo de la
    // clave para guardar: por eso lo que se escribe en el campo es exactamente lo que el
    // servicio buscará después.
    let referencia = match credencial_del_formulario(ui) {
        Some((origen, nombre)) => crate::llavero::a_referencia(origen, &nombre),
        None => CredentialRef::None,
    };

    if !matches!(referencia, CredentialRef::None) && credencial.trim().is_empty() {
        anunciar(
            ui,
            &etiquetas(&i18n::textos(ui.estado.borrow().ajustes.idioma())).falta_credencial,
        );
        return;
    }

    let dialecto = dialectos_ofrecidos()
        .get(ui.dialecto.selected() as usize)
        .map_or(ApiFlavour::OpenAiCompatible, |(_, dialecto)| *dialecto);

    let proveedor = Ajustes::proveedor_remoto(&nombre, &url, dialecto, referencia, capacidades);
    let resultado = ui
        .estado
        .borrow_mut()
        .ajustes
        .guardar_proveedor(&id, proveedor);

    match resultado {
        Ok(id) => {
            let e = etiquetas(&i18n::textos(ui.estado.borrow().ajustes.idioma()));
            let anuncio = textos_con(&e.proveedor_anadido_limpio, "{ $id }", id.as_str());

            // El formulario se vacía para el siguiente proveedor. Se vacía **solo aquí**,
            // cuando el alta salió bien: si el identificador no vale, el usuario tiene que
            // poder corregir lo que escribió sin teclearlo todo otra vez.
            ui.entrada_id.set_text("");
            ui.entrada_nombre.set_text("");
            ui.entrada_url.set_text("");
            ui.entrada_credencial.set_text("");
            // Los desplegables y las casillas vuelven a su estado de la primera vez: dejarlos
            // como estaban haría que el siguiente naciera con lo que se eligió para el anterior.
            ui.tipo_credencial.set_selected(0);
            ui.dialecto.set_selected(0);
            for (_, casilla) in &ui.capacidades {
                casilla.set_active(false);
            }
            // Y se olvida de dónde venía el proveedor que se estaba editando: lo que se dé de
            // alta ahora nace como API remota, que es lo que es este formulario. Sin esto, la
            // prueba del siguiente proveedor miraría el motor del anterior.
            *ui.ubicacion_editada.borrow_mut() = None;

            anunciar(ui, &anuncio);
            repintar(ui);
            // El foco vuelve al primer campo, que es donde va a escribir el siguiente.
            ui.entrada_id.grab_focus();
            // El alta **no** se bloquea esperando al descubrimiento: el proveedor ya está
            // dado de alta y esto es un enriquecimiento posterior.
            lanzar_descubrimiento(ui, &id, &url);
        }
        Err(error) => anunciar(ui, &error.to_string()),
    }
}

/// Lanza el descubrimiento de capacidades del proveedor recién dado de alta.
///
/// Va en un hilo aparte y la ventana se entera sondeando, que es el mismo reparto que usa la
/// descarga de modelos: el hilo trabaja y el hilo principal mira. No se puede llamar a
/// `idle_add_local_once` desde el hilo —su documentación dice que revienta si se hace—, así que
/// el resultado viaja por un canal y lo recoge el sondeo, ya en el hilo de la interfaz.
///
/// La clave sale del **llavero**, y si no, de la variable de entorno del proveedor. En GTK no
/// se mira lo que haya escrito en el campo de la clave porque ese campo se rehace en cada
/// repintado: lo que el usuario escribe ahí se guarda con su botón, y hasta entonces no hay
/// clave. Es una diferencia con la ventana de Windows, donde el campo sí persiste.
fn lanzar_descubrimiento(ui: &Rc<Ui>, id: &ProviderId, base: &str) {
    if !ui.estado.borrow_mut().descubriendo.insert(id.clone()) {
        return;
    }
    let e = etiquetas(&i18n::textos(ui.estado.borrow().ajustes.idioma()));
    let Some(clave) = clave_para_descubrir(ui.estado.borrow().ajustes.config(), id) else {
        ui.estado.borrow_mut().descubriendo.remove(id);
        anunciar(ui, &e.descubrimiento_sin_clave);
        return;
    };

    let base = base.trim().to_string();
    let (emisor, receptor) = std::sync::mpsc::channel::<Result<DiscoveryReport, String>>();
    std::thread::spawn(move || {
        // El hilo devuelve **datos**: ni el traductor ni el estado cruzan de hilo.
        let _ = emisor.send(descubrir_capacidades(&base, &clave));
    });

    anunciar(ui, &e.descubriendo);
    let ui_sondeo = Rc::clone(ui);
    let id_sondeo = id.clone();
    gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
        match receptor.try_recv() {
            Ok(resultado) => {
                terminar_descubrimiento(&ui_sondeo, &id_sondeo, resultado);
                gtk::glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
            // El hilo se murió sin mandar nada: no se puede esperar a algo que ya no va a
            // llegar, así que se suelta el proveedor y se sigue.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                ui_sondeo
                    .estado
                    .borrow_mut()
                    .descubriendo
                    .remove(&id_sondeo);
                gtk::glib::ControlFlow::Break
            }
        }
    });
}

/// Pide al servicio que recargue la configuración, sin congelar la ventana.
///
/// Es el mismo reparto que la descarga de modelos y el descubrimiento: el hilo trabaja y el
/// hilo principal mira, porque `idle_add_local_once` desde otro hilo revienta. Aquí el sondeo
/// es más fino que en el descubrimiento porque la respuesta tarda milisegundos: esperar un
/// cuarto de segundo para contarlo se notaría como que el guardado «no hace nada».
fn pedir_recarga(ui: &Rc<Ui>) {
    let (emisor, receptor) = std::sync::mpsc::channel::<crate::servicio::Resultado>();
    std::thread::spawn(move || {
        // El hilo devuelve **datos**: ni el traductor ni el estado cruzan de hilo.
        let _ = emisor.send(crate::servicio::recargar());
    });

    let ui_sondeo = Rc::clone(ui);
    gtk::glib::timeout_add_local(Duration::from_millis(60), move || {
        match receptor.try_recv() {
            Ok(resultado) => {
                let anuncio = {
                    let estado = ui_sondeo.estado.borrow();
                    vista::anuncio_de_guardado(&estado.ajustes, &resultado)
                };
                anunciar(&ui_sondeo, &anuncio);
                gtk::glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
            // El hilo se murió sin contestar. Se dice que se guardó, que es lo que consta,
            // en vez de dejar al usuario sin saber: lo que no puede pasar es que la ventana
            // se quede callada después de guardar.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                let e = etiquetas(&i18n::textos(ui_sondeo.estado.borrow().ajustes.idioma()));
                anunciar(&ui_sondeo, &e.guardada_sin_servicio);
                gtk::glib::ControlFlow::Break
            }
        }
    });
}

/// De dónde sale la clave con la que descubrir, en GTK.
fn clave_para_descubrir(config: &ultra_ai_config::SuiteConfig, id: &ProviderId) -> Option<String> {
    // De donde diga la **configuración**, que es el mismo sitio donde el diálogo de la clave
    // guarda: así descubrir, probar y usar no pueden discrepar. Antes se miraba el almacén por
    // el identificador del proveedor y una variable derivada de él, y ninguna de las dos era el
    // nombre que el usuario había escrito.
    let proveedor = config.providers.get(id)?;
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

/// Aplica el reporte, lo persiste y lo cuenta.
fn terminar_descubrimiento(
    ui: &Rc<Ui>,
    id: &ProviderId,
    resultado: Result<DiscoveryReport, String>,
) {
    ui.estado.borrow_mut().descubriendo.remove(id);
    let e = etiquetas(&i18n::textos(ui.estado.borrow().ajustes.idioma()));
    match resultado {
        Ok(reporte) => {
            let aplicado = ui
                .estado
                .borrow_mut()
                .ajustes
                .aplicar_descubrimiento(id, &reporte);
            if !aplicado {
                anunciar(ui, &e.proveedor_quitado);
                return;
            }
            let modelos = reporte.models.len();
            let confirmados = reporte
                .models
                .iter()
                .filter(|modelo| modelo.caps.values().any(|estado| estado.value == Tri::Yes))
                .count();
            let mut texto = textos_con(
                &e.descubrimiento_terminado,
                "{ $models }",
                &modelos.to_string(),
            );
            texto = textos_con(&texto, "{ $confirmed }", &confirmados.to_string());
            // El fichero lo escribe un solo sitio, el hilo de la interfaz, y el mensaje del
            // recuento no se pisa: si el guardado falla, eso es lo urgente que hay que contar.
            aplicar_ruta_del_motor(ui);
            aplicar_modelo_del_motor(ui);
            let mensaje = {
                let estado = ui.estado.borrow();
                match estado.ajustes.guardar(&estado.ruta) {
                    Ok(()) => texto,
                    Err(motivo) => motivo,
                }
            };
            anunciar(ui, &mensaje);
        }
        // El proveedor sigue dado de alta, sin capacidades descubiertas.
        Err(motivo) => {
            let texto = textos_con(&e.descubrimiento_fallido, "{ $reason }", &motivo);
            anunciar(ui, &texto);
        }
    }
    repintar(ui);
}

/// Descubre las capacidades de un proveedor, con un runtime prestado.
///
/// El crate es `async` y no crea runtime: se crea uno de un solo hilo que se apaga al
/// terminar. Corre en el hilo de fondo, así que no toca la interfaz.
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

/// Carga un proveedor en el formulario para editarlo.
fn cargar_en_formulario(ui: &Rc<Ui>, id: &str) {
    let estado = ui.estado.borrow();
    let Some(proveedor) = estado.ajustes.config().providers.get(
        &ultra_ai_config::ProviderId::new(id).unwrap_or_else(|| {
            // Solo se llama con identificadores que vienen de la propia lista, así que
            // esto no debería ocurrir; si ocurre, no se carga nada.
            ultra_ai_config::ProviderId::new("no-valido").unwrap_or_else(|| unreachable!())
        }),
    ) else {
        return;
    };

    ui.entrada_id.set_text(id);
    ui.entrada_nombre.set_text(&proveedor.display_name);
    match &proveedor.location {
        ultra_ai_config::ProviderLocation::RemoteApi { base_url, .. } => {
            ui.entrada_url.set_text(base_url);
        }
        // Una GPU remota también tiene dirección —el extremo del servicio—, y enseñarla es lo que
        // permite probarla. Antes se quedaba vacía como todo lo que no fuera una API.
        ultra_ai_config::ProviderLocation::RemoteGpu { endpoint, .. } => {
            ui.entrada_url.set_text(endpoint);
        }
        // Un motor local no tiene dirección: lo que se comprueba de él está en el disco.
        ultra_ai_config::ProviderLocation::Local { .. } => ui.entrada_url.set_text(""),
    }
    // Y se recuerda de dónde viene: es lo que hace que «probar conexión» sepa que este proveedor
    // no se prueba con una petición sino mirando el motor.
    *ui.ubicacion_editada.borrow_mut() = Some(proveedor.location.clone());
    match &proveedor.credential {
        CredentialRef::EnvVar { name } => {
            ui.tipo_credencial.set_selected(0);
            ui.entrada_credencial.set_text(name);
        }
        CredentialRef::Keyring { entry } => {
            ui.tipo_credencial.set_selected(1);
            ui.entrada_credencial.set_text(entry);
        }
        CredentialRef::None => {
            ui.tipo_credencial.set_selected(2);
            ui.entrada_credencial.set_text("");
        }
    }
    for (capacidad, casilla) in &ui.capacidades {
        casilla.set_active(proveedor.capabilities.contains(capacidad));
    }
    // Y el estado de la clave, que depende del tipo y del nombre que se acaban de poner: sin
    // esto, editar un proveedor cuyo tipo es «ninguna» dejaría la fila del nombre a la vista.
    actualizar_clave(ui);
}

/// Aplica una acción y repinta.
fn ejecutar(ui: &Rc<Ui>, accion: &Accion) {
    if let Err(motivo) = vista::aplicar(&mut ui.estado.borrow_mut().ajustes, accion) {
        anunciar(ui, &motivo);
        return;
    }

    // Guardar es la única acción que toca el disco, y lo hace de forma atómica.
    if matches!(accion, Accion::Guardar) {
        // La ruta del motor va en el **mismo** guardado y en el mismo fichero que el resto: es un
        // dato de la configuración como cualquier otro, y guardarla aparte serían dos escrituras
        // y dos momentos en los que puede fallar una.
        aplicar_ruta_del_motor(ui);
        aplicar_modelo_del_motor(ui);
        let guardado = {
            let estado = ui.estado.borrow();
            estado.ajustes.guardar(&estado.ruta)
        };
        match guardado {
            // Guardar solo escribe el fichero; el servicio es el que lo tiene cargado, así
            // que hay que pedirle que lo relea. Va en su hilo: hacerlo aquí dejaría la
            // ventana congelada, y con ella el lector de pantalla.
            Ok(()) => pedir_recarga(ui),
            Err(motivo) => anunciar(ui, &motivo),
        }
    }

    repintar(ui);
}

/// Aplica una acción, dice lo que pasó y repinta.
///
/// Es `ejecutar` con mensaje propio, para las acciones que tienen algo que contar: un
/// «hecho» genérico no dice qué modelo se movió ni de qué cadena.
fn aplicar_diciendo(ui: &Rc<Ui>, accion: &Accion, al_ir_bien: String) {
    let resultado = vista::aplicar(&mut ui.estado.borrow_mut().ajustes, accion);
    match resultado {
        Ok(()) => anunciar(ui, &al_ir_bien),
        Err(motivo) => anunciar(ui, &motivo),
    }
    repintar(ui);
}

/// Dice algo en la línea de estado **y lo anuncia**.
///
/// Lo segundo no es opcional: el texto cambia sin que nadie mueva el foco, y quien no mira
/// la pantalla no se entera si no se anuncia.
fn anunciar(ui: &Rc<Ui>, mensaje: &str) {
    ui.linea.set_text(mensaje);
    // `Medium` es la prioridad educada de GTK y `High` la urgente. Aquí nada es
    // urgente: lo que se anuncia es el resultado de algo que el usuario acaba de pedir.
    ui.linea
        .announce(mensaje, gtk::AccessibleAnnouncementPriority::Medium);
}

/// La sección de componentes locales: FFmpeg, el motor externo y los modelos.
///
/// El diálogo que pregunta **con qué** instalar una herramienta.
///
/// Es una lista de opciones y no un campo de texto: lo que se pregunta es una elección entre
/// caminos que existen, y escribirla a mano solo daría erratas. Las herramientas que no están en
/// el equipo no aparecen, así que no hay ninguna opción que se sepa que va a fallar.
fn preguntar_metodo(
    ui: &Rc<Ui>,
    que: ultra_tools::instaladores::Que,
    e: &crate::i18n::Etiquetas,
    al_elegir: impl Fn(crate::instalar::Metodo) + 'static,
) {
    let opciones = crate::instalar::opciones(que);
    let ventana = gtk::Window::builder()
        .title(&e.metodo_titulo)
        .modal(true)
        .transient_for(&ui.ventana)
        .default_width(420)
        .build();
    let caja = gtk::Box::new(Orientation::Vertical, 8);
    caja.set_margin_top(12);
    caja.set_margin_bottom(12);
    caja.set_margin_start(12);
    caja.set_margin_end(12);

    let pregunta = texto_que_se_oye(&e.metodo_pregunta);
    caja.append(&pregunta);

    // Las opciones son botones de radio: un grupo donde uno está marcado y el lector anuncia
    // cuál. La primera queda marcada, que es la que no pide administrador.
    let mut primera: Option<gtk::CheckButton> = None;
    let mut botones: Vec<gtk::CheckButton> = Vec::new();
    for (indice, metodo) in opciones.iter().enumerate() {
        let nombre = match metodo {
            crate::instalar::Metodo::Herramienta(instalador) => instalador.nombre().to_string(),
            crate::instalar::Metodo::Descarga => e.metodo_descarga.clone(),
        };
        let opcion = gtk::CheckButton::with_label(&nombre);
        opcion.update_property(&[accessible::Property::Label(&nombre)]);
        match &primera {
            Some(primera) => opcion.set_group(Some(primera)),
            None => primera = Some(opcion.clone()),
        }
        if indice == 0 {
            opcion.set_active(true);
        }
        caja.append(&opcion);
        botones.push(opcion);
    }

    let acciones = gtk::Box::new(Orientation::Horizontal, 8);
    acciones.set_halign(gtk::Align::End);
    let instalar = gtk::Button::with_label(&e.metodo_instalar);
    nombrar_boton(&instalar, &e.metodo_instalar);
    let cancelar = gtk::Button::with_label(&e.cancelar);
    nombrar_boton(&cancelar, &e.cancelar);
    acciones.append(&cancelar);
    acciones.append(&instalar);
    caja.append(&acciones);
    ventana.set_child(Some(&caja));

    {
        let ventana = ventana.clone();
        cancelar.connect_clicked(move |_| ventana.close());
    }
    {
        let ventana = ventana.clone();
        instalar.connect_clicked(move |_| {
            let indice = botones
                .iter()
                .position(gtk::prelude::CheckButtonExt::is_active);
            if let Some(metodo) = indice.and_then(|indice| opciones.get(indice)).copied() {
                al_elegir(metodo);
            }
            ventana.close();
        });
    }
    ventana.present();
}

/// Instala con el método elegido y cuenta lo que va pasando.
///
/// El hilo que instala **no toca GTK**: deja el texto ya compuesto y, si es el motor, la ruta en un
/// hueco compartido, y el temporizador de la interfaz es quien actualiza el estado y la barra. Es
/// el mismo reparto que en la ventana de Windows y por la misma razón: los objetos de GTK son de
/// un solo hilo.
fn lanzar_instalacion(
    ui: &Rc<Ui>,
    estado: &gtk::Label,
    barra: &gtk::ProgressBar,
    boton: &gtk::Button,
    e: &crate::i18n::Etiquetas,
    que: ultra_tools::instaladores::Que,
    metodo: crate::instalar::Metodo,
) {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    boton.set_sensitive(false);
    barra.set_visible(true);
    barra.set_fraction(0.0);
    barra.set_text(Some(&textos_con_porcentaje(&e.ffmpeg_progreso, 0)));

    let porcentaje = Arc::new(AtomicU32::new(0));
    let terminado = Arc::new(AtomicBool::new(false));
    let resultado = Arc::new(Mutex::new(None::<(String, Option<PathBuf>)>));
    {
        let porcentaje = Arc::clone(&porcentaje);
        let terminado = Arc::clone(&terminado);
        let resultado = Arc::clone(&resultado);
        let e = e.clone();
        std::thread::spawn(move || {
            let hecho = crate::instalar::con(que, metodo, &mut |aviso| {
                if let ultra_tools::ffmpeg::Progreso::Avance { hechos, total } = aviso
                    && let Some(total) = total
                    && total > 0
                {
                    porcentaje.store((hechos * 100 / total).min(100) as u32, Ordering::Relaxed);
                }
            });
            let nombre = match metodo {
                crate::instalar::Metodo::Herramienta(instalador) => instalador.nombre().to_string(),
                crate::instalar::Metodo::Descarga => e.metodo_descarga.clone(),
            };
            let mut texto = match (&hecho.instalado, &hecho.hallado) {
                (Err(motivo), _) => {
                    i18n::texto_de_metodo_fallo(&e, &nombre, motivo, &hecho.comando)
                }
                (Ok(()), Some(ruta)) => {
                    textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string())
                }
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
                    let carpeta = hecho
                        .hallado
                        .as_deref()
                        .and_then(std::path::Path::parent)
                        .map(|carpeta| carpeta.display().to_string())
                        .unwrap_or_default();
                    texto.push(' ');
                    texto.push_str(&i18n::texto_de_path_fallido(&e, &carpeta, motivo));
                }
                None => {}
            }
            let motor = match que {
                ultra_tools::instaladores::Que::WhisperCpp => hecho.hallado.clone(),
                ultra_tools::instaladores::Que::Ffmpeg => None,
            };
            if let Ok(mut hueco) = resultado.lock() {
                *hueco = Some((texto, motor));
            }
            terminado.store(true, Ordering::Relaxed);
        });
    }

    {
        let estado = estado.clone();
        let barra = barra.clone();
        let boton = boton.clone();
        let e = e.clone();
        let ui = Rc::clone(ui);
        // Cuatro veces por segundo: lo justo para que el porcentaje se mueva a la vista y en el
        // oído, y lo bastante espaciado para no interrumpir lo que se está diciendo.
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
            let valor = porcentaje.load(Ordering::Relaxed);
            if !terminado.load(Ordering::Relaxed) {
                barra.set_fraction(f64::from(valor) / 100.0);
                let texto = textos_con_porcentaje(&e.ffmpeg_progreso, valor);
                barra.set_text(Some(&texto));
                estado.set_text(&texto);
                return gtk::glib::ControlFlow::Continue;
            }
            let final_ = resultado.lock().ok().and_then(|hueco| hueco.clone());
            barra.set_visible(false);
            boton.set_sensitive(true);
            if let Some((texto, motor)) = final_ {
                estado.set_text(&texto);
                estado.announce(&texto, gtk::AccessibleAnnouncementPriority::Medium);
                anunciar(&ui, &texto);
                if let Some(ruta) = motor {
                    elegir_motor_instalado(&ui, &ruta);
                }
                // El repintado va **el último**: rehace la página de componentes entera, y los
                // widgets que este cierre tiene en la mano dejan de estar en la ventana.
                repintar(&ui);
            }
            gtk::glib::ControlFlow::Break
        });
    }
}

/// # Cómo se sigue la descarga sin romper GTK
///
/// Los objetos de GTK **no se pueden tocar desde otro hilo**, así que el hilo que descarga no
/// toca ninguno: escribe el porcentaje en un atómico y termina. El hilo de la interfaz lo lee con
/// un temporizador de GLib, y es ahí donde se actualiza la barra y se anuncia. Es el mismo reparto
/// que en la ventana de Windows, por la misma razón.
///
/// Y no basta con mover la barra: una barra no habla. El texto «Descargando: 45 %» se anuncia con
/// `announce`, que es la vía de GTK 4.14 para hablar sin mover el foco.
fn componentes_locales(ui: &Rc<Ui>, textos: &ultra_i18n::Translator) -> gtk::Box {
    // La ventana sale del estado: se recibe el `Ui` entero y no sueltos, porque el selector de
    // modelos necesita **su** estado (qué modelo se eligió, cuál se está confirmando).
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    let e = etiquetas(textos);
    let caja = gtk::Box::new(Orientation::Vertical, 8);

    let titulo = texto_que_se_oye(&e.locales);
    titulo.add_css_class("heading");
    caja.append(&titulo);
    let intro = texto_que_se_oye(&e.locales_intro);
    intro.set_width_chars(60);
    caja.append(&intro);

    // ── Sección 1: FFmpeg ───────────────────────────────────────────────────
    //
    // Va primero porque es requisito para lo demás: sin FFmpeg no se procesa audio ni vídeo. El
    // número va en el rótulo porque es lo que el lector anuncia al saltar con Ctrl+1.
    let seccion_ffmpeg = texto_que_se_oye(&e.seccion_ffmpeg);
    seccion_ffmpeg.add_css_class("heading");
    caja.append(&seccion_ffmpeg);
    // Se guardan para que Ctrl+1/2 lleven el foco aquí. **El vaciado va en `repintar`**, no
    // aquí: esta función se llama en cada repintado, y vaciar aquí antes de que el bucle de
    // atajos lea el vector dejaría Ctrl+1 sin destino.
    ui.estado
        .borrow()
        .refs_secciones_componentes
        .borrow_mut()
        .push(seccion_ffmpeg.clone());
    let ffmpeg_titulo = texto_que_se_oye(&e.ffmpeg);
    ffmpeg_titulo.add_css_class("heading");
    caja.append(&ffmpeg_titulo);
    let necesario = texto_que_se_oye(&e.ffmpeg_necesario);
    necesario.set_width_chars(60);
    caja.append(&necesario);

    let estado = gtk::Label::new(Some(&texto_de_ffmpeg(&e)));
    estado.set_xalign(0.0);
    estado.set_wrap(true);
    // El nombre accesible del estado no es su texto, que cambia: es lo que el control es.
    estado.update_property(&[accessible::Property::Label(&e.ffmpeg)]);
    caja.append(&estado);

    let barra = gtk::ProgressBar::new();
    barra.set_show_text(true);
    barra.set_visible(false);
    barra.update_property(&[accessible::Property::Label(&e.ffmpeg_progreso)]);
    caja.append(&barra);

    let instalar = gtk::Button::with_label(&e.ffmpeg_boton);
    nombrar_boton(&instalar, &e.ffmpeg_boton);
    caja.append(&instalar);

    {
        let estado = estado.clone();
        let barra = barra.clone();
        let instalar_para_el_clic = instalar.clone();
        let e = e.clone();
        let ui_ffmpeg = Rc::clone(ui);
        instalar.connect_clicked(move |_| {
            // Lo primero de todo es buscar **ffmpeg donde ya esté** —el PATH del sistema, que es
            // el efectivo, y la carpeta de la aplicación— y ejecutarlo para comprobar que
            // responde. Si aparece, no se descarga nada: se dice dónde está y su carpeta queda en
            // el PATH del usuario (sin duplicarla si ya resolvía).
            if let Some(hallazgo) = ultra_tools::ffmpeg::donde_esta() {
                let ruta = hallazgo.ruta;
                let mut texto = textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string());
                if let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(&ruta)
                    && resumen.anadida
                {
                    texto.push(' ');
                    texto.push_str(&i18n::texto_del_path(&e, &resumen));
                    texto.push(' ');
                    texto.push_str(&e.path_reinicio);
                }
                estado.set_text(&texto);
                estado.announce(&texto, gtk::AccessibleAnnouncementPriority::Medium);
                anunciar(&ui_ffmpeg, &texto);
                return;
            }
            // No está: se pregunta **el método**, con una lista de opciones y no un campo de
            // texto, y solo con lo que hay de verdad en este equipo.
            let estado = estado.clone();
            let barra = barra.clone();
            let boton = instalar_para_el_clic.clone();
            let e_metodo = e.clone();
            let ui_metodo = Rc::clone(&ui_ffmpeg);
            preguntar_metodo(
                &ui_ffmpeg,
                ultra_tools::instaladores::Que::Ffmpeg,
                &e,
                move |metodo| {
                    lanzar_instalacion(
                        &ui_metodo,
                        &estado,
                        &barra,
                        &boton,
                        &e_metodo,
                        ultra_tools::instaladores::Que::Ffmpeg,
                        metodo,
                    );
                },
            );
        });
    }

    // ── El motor de Whisper ─────────────────────────────────────────────────
    let motor_titulo = texto_que_se_oye(&e.motor);
    motor_titulo.add_css_class("heading");
    caja.append(&motor_titulo);
    let ayuda = texto_que_se_oye(&e.motor_ayuda);
    ayuda.set_width_chars(60);
    caja.append(&ayuda);

    // **No hay campo de ruta ni botón de examinar**: la aplicación localiza whisper-cli sola —el
    // PATH, su carpeta de binarios y la ruta que ya estuviera configurada—, así que pedirle al
    // usuario que la escriba era trabajo de más, y encima se perdía al cerrar la ventana.

    // ── La descarga del motor, con el mismo patrón que FFmpeg ──────────────
    //
    // El motor de whisper.cpp no se pide instalado: se baja de sus versiones y se queda en
    // nuestra carpeta de herramientas, sin tocar el PATH ni pedir permisos. Es lo que hace la
    // sección de FFmpeg, y aquí se cuenta igual: estado, botón y barra.
    let motor_ahora = ui.motor.borrow().clone();
    let estado_motor = gtk::Label::new(Some(&texto_de_whisper(&e, motor_ahora.as_deref())));
    estado_motor.set_xalign(0.0);
    estado_motor.set_wrap(true);
    estado_motor.update_property(&[accessible::Property::Label(&e.motor)]);
    caja.append(&estado_motor);

    let barra_motor = gtk::ProgressBar::new();
    barra_motor.set_show_text(true);
    barra_motor.set_visible(false);
    barra_motor.update_property(&[accessible::Property::Label(&e.ffmpeg_progreso)]);
    caja.append(&barra_motor);

    let descargar_motor = gtk::Button::with_label(&e.motor_descargar);
    nombrar_boton(&descargar_motor, &e.motor_descargar);
    caja.append(&descargar_motor);
    {
        let estado = estado_motor.clone();
        let barra = barra_motor.clone();
        let boton_para_el_clic = descargar_motor.clone();
        let e = e.clone();
        let ui_motor = Rc::clone(ui);
        descargar_motor.connect_clicked(move |_| {
            // Lo primero es buscar **whisper-cli donde ya esté** —el PATH, la carpeta de binarios
            // de la aplicación y la ruta que ya estuviera configurada— y pedirle la ayuda, que es
            // la única forma de distinguir «descargado» de «utilizable»: un motor al que le falta
            // una biblioteca está en su sitio y no arranca. Si aparece, no se descarga nada.
            let configurado = ui_motor.estado.borrow().ajustes.ruta_del_motor();
            if let Some(hallazgo) = ultra_tools::whisper_cpp::donde_esta(configurado.as_deref()) {
                let ruta = hallazgo.ruta;
                elegir_motor_instalado(&ui_motor, &ruta);
                let mut texto = textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string());
                if let Some(Ok(resumen)) = crate::instalar::dejar_en_el_path(&ruta)
                    && resumen.anadida
                {
                    texto.push(' ');
                    texto.push_str(&i18n::texto_del_path(&e, &resumen));
                    texto.push(' ');
                    texto.push_str(&e.path_reinicio);
                }
                estado.set_text(&texto);
                estado.announce(&texto, gtk::AccessibleAnnouncementPriority::Medium);
                anunciar(&ui_motor, &texto);
                repintar(&ui_motor);
                return;
            }
            // No está: se pregunta **con qué** instalarlo, con la lista de lo que hay en este
            // equipo y la descarga directa siempre al final.
            let estado = estado.clone();
            let barra = barra.clone();
            let boton = boton_para_el_clic.clone();
            let e_metodo = e.clone();
            let ui_metodo = Rc::clone(&ui_motor);
            preguntar_metodo(
                &ui_motor,
                ultra_tools::instaladores::Que::WhisperCpp,
                &e,
                move |metodo| {
                    lanzar_instalacion(
                        &ui_metodo,
                        &estado,
                        &barra,
                        &boton,
                        &e_metodo,
                        ultra_tools::instaladores::Que::WhisperCpp,
                        metodo,
                    );
                },
            );
        });
    }

    // ── Sección 2: los modelos ──────────────────────────────────────────────
    let seccion_modelos = texto_que_se_oye(&e.seccion_modelos);
    seccion_modelos.add_css_class("heading");
    caja.append(&seccion_modelos);
    ui.estado
        .borrow()
        .refs_secciones_componentes
        .borrow_mut()
        .push(seccion_modelos.clone());
    //
    // Un desplegable en vez de once filas seguidas: antes había que atravesar los diez modelos
    // anteriores para llegar al último, y «en caché» y «por descargar» se distinguían solo por
    // una palabra.
    let modelos_titulo = texto_que_se_oye(&e.modelos);
    modelos_titulo.add_css_class("heading");
    caja.append(&modelos_titulo);

    let catalogo = ultra_tools::modelos::catalogo();
    let opciones: Vec<String> = catalogo
        .iter()
        .map(|modelo| format!("{} ({} MB)", modelo.nombre, modelo.megabytes()))
        .collect();
    let referencias: Vec<&str> = opciones.iter().map(String::as_str).collect();
    let elegir = gtk::DropDown::from_strings(&referencias);
    elegir.set_selected(ui.estado.borrow().modelo_elegido.get() as u32);
    // El nombre accesible dice **qué es** el control, y el modelo elegido va en el estado de
    // abajo: repetirlo aquí lo diría dos veces al recorrer la pareja.
    elegir.update_property(&[accessible::Property::Label(&e.modelo_selector)]);
    {
        let ui_elegir = Rc::clone(ui);
        elegir.connect_selected_notify(move |desplegable| {
            ui_elegir
                .estado
                .borrow()
                .modelo_elegido
                .set(desplegable.selected() as usize);
            repintar(&ui_elegir);
            // Y se anuncia el estado del modelo elegido, que es lo que el usuario necesita saber
            // para decidir: si ya está, o si hay que bajarlo.
            let textos = i18n::textos(ui_elegir.estado.borrow().ajustes.idioma());
            let aviso = estado_del_modelo(&ui_elegir, &textos);
            anunciar(&ui_elegir, &aviso);
        });
    }
    caja.append(&elegir);

    // El estado del modelo elegido, en **un solo bloque**: el texto dice la etapa y, mientras
    // baja, el porcentaje.
    let estado_modelo = texto_que_se_oye(&estado_del_modelo(ui, textos));
    caja.append(&estado_modelo);

    // El botón contextual: descargar si falta, eliminar si está. Y la confirmación inline,
    // como en los proveedores: borrar un modelo cuesta una descarga entera.
    {
        let elegido = ui.estado.borrow().modelo_elegido.get();
        if let Some(modelo) = catalogo.get(elegido) {
            let nombre = modelo.nombre.to_string();
            let id = modelo.id.to_string();
            let en_cache = ultra_tools::modelos::esta_en_cache(&carpeta_modelos(ui), modelo.id);
            let confirmando = ui.estado.borrow().modelo_confirmando.borrow().clone();
            if confirmando.as_deref() == Some(modelo.id) {
                let no = gtk::Button::with_label(&e.borrar_no);
                nombrar_boton(&no, &format!("{}: {nombre}", e.borrar_no));
                let ui_no = Rc::clone(ui);
                no.connect_clicked(move |_| {
                    *ui_no.estado.borrow().modelo_confirmando.borrow_mut() = None;
                    repintar(&ui_no);
                });
                caja.append(&no);

                let si = gtk::Button::with_label(&e.borrar_si);
                nombrar_boton(&si, &format!("{}: {nombre}", e.borrar_si));
                let ui_si = Rc::clone(ui);
                let id_si = id.clone();
                si.connect_clicked(move |_| {
                    *ui_si.estado.borrow().modelo_confirmando.borrow_mut() = None;
                    let textos = i18n::textos(ui_si.estado.borrow().ajustes.idioma());
                    let e = etiquetas(&textos);
                    // El error distingue «ya no estaba» de «no se pudo»: lo primero no es un
                    // fallo y decirlo así mandaría a mirar permisos sin motivo.
                    let aviso = match ultra_tools::modelos::borrar(&carpeta_modelos(&ui_si), &id_si)
                    {
                        Ok(()) | Err(ultra_tools::modelos::ErrorAlBorrar::NoExiste) => {
                            textos_con(&e.modelo_borrado, "{ $name }", &nombre_borrado(&id_si))
                        }
                        Err(fallo) => {
                            textos_con(&e.modelo_no_borrado, "{ $reason }", &fallo.to_string())
                        }
                    };
                    // Lo que ya no está en el disco deja de ofrecerse en el acto.
                    let _ = ui_si.estado.borrow_mut().ajustes.sembrar_modelos_locales();
                    repintar(&ui_si);
                    anunciar(&ui_si, &aviso);
                });
                caja.append(&si);

                // El foco va al «No», que es la opción que no destruye nada, igual que en la
                // confirmación de los proveedores. Y se pide en el turno siguiente por la misma
                // razón que allí: `grab_focus` durante el repintado no siempre gana, porque el
                // contenedor todavía está colocando a sus hijos. Medido pulsando de verdad: sin
                // esto el foco se quedaba en el título de la página.
                let no_con_foco = no.clone();
                gtk::glib::idle_add_local_once(move || {
                    no_con_foco.grab_focus();
                });
            } else if en_cache {
                let borrar =
                    gtk::Button::with_label(&textos_con(&e.modelo_eliminar, "{ $name }", &nombre));
                nombrar_boton(
                    &borrar,
                    &textos_con(&e.modelo_eliminar, "{ $name }", &nombre),
                );
                let ui_borrar = Rc::clone(ui);
                let id_borrar = id.clone();
                borrar.connect_clicked(move |_| {
                    *ui_borrar.estado.borrow().modelo_confirmando.borrow_mut() =
                        Some(id_borrar.clone());
                    repintar(&ui_borrar);
                });
                caja.append(&borrar);
            } else if ui.motor.borrow().is_none() {
                // **Sin motor no se descarga ningún modelo**, y se dice por qué en vez de dejar un
                // botón muerto: los pesos viven en la subcarpeta models del motor de whisper.cpp,
                // así que sin motor no hay dónde ponerlos ni quién los use.
                caja.append(&texto_que_se_oye(&e.modelo_sin_motor));
            } else {
                let descargar = gtk::Button::with_label(&e.modelo_descargar);
                nombrar_boton(&descargar, &format!("{} {nombre}", e.modelo_descargar));
                let ui_descargar = Rc::clone(ui);
                let e_boton = e.clone();
                let id_descarga = id.clone();
                descargar.connect_clicked(move |boton| {
                    boton.set_sensitive(false);
                    let porcentaje = Arc::new(AtomicU32::new(0));
                    {
                        let porcentaje = Arc::clone(&porcentaje);
                        let id_hilo = id_descarga.clone();
                        // La carpeta se resuelve en el hilo de la interfaz: el trabajo se lleva
                        // una ruta propia y no depende de que el campo siga igual mientras baja.
                        let carpeta = carpeta_modelos(&ui_descargar);
                        std::thread::spawn(move || {
                            let _ =
                                ultra_tools::modelos::descargar(&carpeta, &id_hilo, &mut |aviso| {
                                    if let ultra_tools::ffmpeg::Progreso::Avance { hechos, total } =
                                        aviso
                                        && let Some(total) = total
                                        && total > 0
                                    {
                                        let valor = (hechos * 100 / total).min(100) as u32;
                                        porcentaje.store(valor, Ordering::Relaxed);
                                    }
                                });
                        });
                    }
                    let boton = boton.clone();
                    let e = e_boton.clone();
                    let ui_latido = Rc::clone(&ui_descargar);
                    let id_latido = id_descarga.clone();
                    gtk::glib::timeout_add_local(
                        std::time::Duration::from_millis(250),
                        move || {
                            let valor = porcentaje.load(Ordering::Relaxed);
                            if ultra_tools::modelos::esta_en_cache(
                                &carpeta_modelos(&ui_latido),
                                &id_latido,
                            ) {
                                // Al terminar se anuncia y se repinta para que el estado pase a
                                // «listo para usar» y el botón cambie a eliminar.
                                anunciar(
                                    &ui_latido,
                                    &textos_con(
                                        &e.modelo_borrado,
                                        "{ $name }",
                                        &nombre_borrado(&id_latido),
                                    ),
                                );
                                // El modelo recién descargado ya se puede usar: la sección 3
                                // tiene que ofrecerlo sin esperar a reabrir la ventana.
                                let _ = ui_latido
                                    .estado
                                    .borrow_mut()
                                    .ajustes
                                    .sembrar_modelos_locales();
                                repintar(&ui_latido);
                                return gtk::glib::ControlFlow::Break;
                            }
                            boton.set_label(&textos_con_porcentaje(&e.modelo_descargar, valor));
                            gtk::glib::ControlFlow::Continue
                        },
                    );
                });
                caja.append(&descargar);
            }
        }
    }
    caja
}

/// El estado del modelo elegido, en palabras y en **un solo sitio**.
///
/// Es la única fuente del texto de estado: la usan el rótulo de debajo del desplegable y el
/// anuncio al cambiar de modelo, así que no pueden discrepar. Distingue tres casos y no dos:
/// mientras baja interesa el porcentaje; después, el botón.
/// Donde van los modelos, según lo que hay escrito ahora en el campo de la ruta del motor.
///
/// Se mira **el campo** y no la configuración guardada, y es a propósito: el usuario cambia la
/// ruta y la lista de modelos tiene que decir la verdad de la ruta nueva en cuanto la escribe,
/// sin esperar a guardar.
fn carpeta_modelos(ui: &Rc<Ui>) -> std::path::PathBuf {
    crate::model::carpeta_de_modelos_para(ui.motor.borrow().as_deref())
}

/// Pasa el modelo elegido en el desplegable a la configuración, antes de escribirla.
///
/// El motor **no adivina** cuál usar: sin esto cae en su valor por defecto, que es un fichero
/// solo-inglés que no descargamos, y la transcripción local falla con un mensaje que no dice que
/// lo que falta es el modelo.
fn aplicar_modelo_del_motor(ui: &Rc<Ui>) {
    let elegido = ui.estado.borrow().modelo_elegido.get();
    let Some(modelo) = ultra_tools::modelos::catalogo().get(elegido) else {
        return;
    };
    let id = modelo.id.to_string();

    let mut estado = ui.estado.borrow_mut();
    if estado.ajustes.local_de_whisper().is_none() {
        return;
    }
    let _ = estado.ajustes.fijar_modelo_del_motor(Some(id));
}

/// Pasa lo que hay en el campo de la ruta a la configuración, antes de escribirla.
///
/// Se hace al guardar y no con cada tecla: escribir en el campo no es haber decidido, y escribir
/// el fichero a cada pulsación sería guardar cientos de veces lo mismo.
fn aplicar_ruta_del_motor(ui: &Rc<Ui>) {
    let motor = ui.motor.borrow().clone();
    let mut estado = ui.estado.borrow_mut();
    // Sin un motor local de Whisper no hay dónde apuntarlo. Se deja estar en vez de impedir
    // guardar: un dato que no va a ninguna parte no puede bloquear lo que sí importa.
    if estado.ajustes.local_de_whisper().is_none() {
        return;
    }
    // Lo que se guarda es **el motor que se encontró**, no lo que alguien escribió: así el
    // proveedor apunta al que está y no a una ruta que puede no existir.
    let _ = estado.ajustes.fijar_ruta_del_motor(motor);
}

fn estado_del_modelo(ui: &Rc<Ui>, textos: &ultra_i18n::Translator) -> String {
    let e = etiquetas(textos);
    let elegido = ui.estado.borrow().modelo_elegido.get();
    let Some(modelo) = ultra_tools::modelos::catalogo().get(elegido) else {
        return String::new();
    };
    let nombre = modelo.nombre.to_string();
    if ultra_tools::modelos::esta_en_cache(&carpeta_modelos(ui), modelo.id) {
        return textos_con(&e.modelo_listo, "{$name}", &nombre);
    }
    // El marcador **normalizado**, que es lo que Fluent deja: `text()` pasa el mensaje por el
    // formateador y normaliza `{ $name }` a `{$name}`. Buscar la forma del catálogo con espacios
    // no encuentra nada y el mensaje sale con las llaves dentro. Se vio en el volcado:
    // «text name='{$name}: pendiente de descarga'».
    textos_con(&e.modelo_pendiente, "{$name}", &nombre)
}

/// El nombre en pantalla de un modelo, por su identificador.
fn nombre_borrado(id: &str) -> String {
    ultra_tools::modelos::catalogo()
        .iter()
        .find(|modelo| modelo.id == id)
        .map_or_else(|| id.to_string(), |modelo| modelo.nombre.to_string())
}
/// Lo que se dice de FFmpeg: la ruta si está, y si no que no está.
/// Lo que se dice del motor de whisper.cpp: dónde quedó, o que no está.
fn texto_de_whisper(e: &crate::i18n::Etiquetas, motor: Option<&std::path::Path>) -> String {
    match motor {
        Some(ruta) => textos_con_ruta(&e.ffmpeg_instalado, &ruta.display().to_string()),
        None => e.ffmpeg_no_encontrado.clone(),
    }
}

/// Deja elegido el motor que se acaba de instalar, si no había ninguno.
///
/// Sin esto el motor queda en la carpeta de herramientas y **nadie lo usa**: el servicio lo busca
/// junto a la aplicación y en el PATH, no en los datos de la aplicación.
///
/// Y al elegir motor cambia la carpeta de modelos —los pesos cuelgan de él—, así que lo que ya
/// estuviera descargado se muda antes: dejar los modelos atrás convertiría uno bajado hace un
/// minuto en «pendiente de descarga», y se volverían a bajar gigabytes que ya están.
fn elegir_motor_instalado(ui: &Rc<Ui>, ruta: &std::path::Path) {
    if ui.motor.borrow().is_some() {
        return;
    }
    let antes = carpeta_modelos(ui);
    *ui.motor.borrow_mut() = Some(ruta.to_path_buf());
    let despues = carpeta_modelos(ui);
    if antes != despues {
        let _ = ultra_tools::modelos::adoptar(&antes, &despues);
    }
    aplicar_ruta_del_motor(ui);
    aplicar_modelo_del_motor(ui);
}

fn texto_de_ffmpeg(e: &crate::i18n::Etiquetas) -> String {
    // Se mira **el PATH y nuestra carpeta**: en este equipo FFmpeg está en el PATH del sistema, y
    // decir «no encontrado» con él delante era el fallo.
    match ultra_tools::ffmpeg::ubicacion() {
        Some(hallazgo) => {
            textos_con_ruta(&e.ffmpeg_instalado, &hallazgo.ruta.display().to_string())
        }
        None => e.ffmpeg_no_encontrado.clone(),
    }
}
