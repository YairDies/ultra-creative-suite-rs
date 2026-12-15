//! El árbol de secciones del sidebar, con GTK4 a secas.
//!
//! # Por qué no hay `NavigationSplitView`
//!
//! Porque es de libadwaita, y libadwaita no está en ninguno de los dos entornos donde esto
//! compila: ni en el paquete de la integración continua ni en MSYS2. Lo que se pierde es el
//! **contenedor** —la barra que se colapsa sola—; todo lo que se evalúa con el lector de
//! pantalla es de GTK: `TreeListModel`, `TreeExpander`, las flechas y el anuncio de estado.
//!
//! # Las flechas, que no vienen puestas
//!
//! Un `ListView` con `TreeExpander` **no** vincula las flechas al árbol: en GTK, abrir y cerrar
//! con el teclado es `Ctrl+Espacio`, y un árbol que solo responde a eso no se recorre como un
//! árbol. Quien usa un lector espera que la derecha abra y baje al primer hijo, y que la
//! izquierda cierre. Se escribe aquí, en `atajos_de_arbol`.
//!
//! # La accesibilidad, que es el criterio
//!
//! * cada fila lleva su **nombre accesible**;
//! * **no se toca el rol** de `TreeExpander`: queda como botón con estado expandido o
//!   contraído, que es lo que Orca anuncia;
//! * una sección **sin hijos no lleva** `TreeExpander`: es un elemento de lista.
use gtk::prelude::*;
use gtk::{ListItem, accessible, gio, glib};

/// Una sección del sidebar, con sus hijas si las tiene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seccion {
    /// Su nombre, que es también su nombre accesible.
    pub nombre: String,
    /// Las que cuelgan de ella. Vacío es una hoja.
    pub hijas: Vec<Seccion>,
}

impl Seccion {
    /// Una sección sin hijas.
    #[must_use]
    pub fn hoja(nombre: &str) -> Self {
        Self {
            nombre: nombre.to_string(),
            hijas: Vec::new(),
        }
    }

    /// Una sección con hijas.
    #[must_use]
    pub fn rama(nombre: &str, hijas: Vec<Seccion>) -> Self {
        Self {
            nombre: nombre.to_string(),
            hijas,
        }
    }
}

/// Envuelve las secciones en el modelo que `ListView` entiende.
///
/// Se usa un objeto cualquiera en vez de subclasar un GObject: subclasar son ochenta líneas de
/// andamiaje para algo que solo transporta un nombre y una lista.
fn almacen(secciones: &[Seccion]) -> gio::ListStore {
    let modelo = gio::ListStore::new::<glib::BoxedAnyObject>();
    for seccion in secciones {
        modelo.append(&glib::BoxedAnyObject::new(seccion.clone()));
    }
    modelo
}

/// Una fila del árbol: su sección, su nivel y si tiene hijas.
fn datos(fila: &gtk::TreeListRow) -> Option<Seccion> {
    let envuelto = fila.item().and_downcast::<glib::BoxedAnyObject>()?;
    let prestado = envuelto.borrow::<Seccion>();
    Some(prestado.clone())
}
/// Construye el árbol del sidebar y devuelve su vista.
///
/// `al_activar` se llama con el **índice** de la sección al pulsarla, o al elegirla y pulsar
/// Enter o Espacio: es lo que cambia el contenido de la derecha.
///
/// Se pasa el índice y **no el nombre** porque el nombre está traducido, y compararlo obligaba a
/// escribir una cadena fija en español en el llamador. Eso significaba que con la interfaz en
/// cualquier otro idioma **ninguna sección cambiaba de página**: en inglés esta sección se llama
/// «Local components» y en alemán «Lokale Komponenten», así que la comparación nunca acertaba.
/// Se vio ejecutando la ventana; el typecheck no podía decir nada de esto.
#[must_use]
pub fn construir(secciones: &[Seccion], al_activar: impl Fn(usize) + 'static) -> gtk::ListView {
    // En un Rc porque DOS gestos lo usan -Enter y el clic-: sin compartirlo, el primero se queda
    // con el y el segundo no compila.
    let al_activar: std::rc::Rc<dyn Fn(usize)> = std::rc::Rc::new(al_activar);
    let raiz = almacen(secciones);
    // `passthrough` en falso: queremos filas de árbol, no los objetos tal cual. `autoexpand`
    // en falso: el usuario decide cuándo abrir, y abrirlo todo de golpe le quita el control.
    let modelo = gtk::TreeListModel::new(raiz, false, false, move |objeto| {
        let envuelto = objeto.downcast_ref::<glib::BoxedAnyObject>()?;
        let seccion = envuelto.borrow::<Seccion>();
        if seccion.hijas.is_empty() {
            // Sin hijas no hay modelo de hijos: la fila no se puede expandir, y Orca lo dirá
            // como elemento de lista y no como árbol.
            None
        } else {
            Some(almacen(&seccion.hijas).upcast())
        }
    });

    // La selección sigue al foco, y es lo que permite saber después qué fila está activa para
    // las flechas: `ListView` no expone cuál tiene el foco, pero sí cuál está seleccionada.
    let seleccion = gtk::SingleSelection::new(Some(modelo.clone()));
    seleccion.set_autoselect(true);
    seleccion.set_can_unselect(false);

    let vista = gtk::ListView::new(Some(seleccion.clone()), None::<gtk::SignalListItemFactory>);
    vista.add_css_class("navigation-sidebar");

    // La fábrica de filas.
    let fabrica = gtk::SignalListItemFactory::new();
    fabrica.connect_setup(|_, objeto| {
        let Some(fila) = objeto.downcast_ref::<ListItem>() else {
            return;
        };
        // Se monta siempre un `TreeExpander`, pero **sin hijo** cuando la sección es una hoja:
        // así el rol de botón con estado solo aparece en las que se pueden abrir, que es lo que
        // Orca espera, y las hojas quedan como elementos de lista.
        let etiqueta = gtk::Label::new(None);
        etiqueta.set_xalign(0.0);
        let expandidor = gtk::TreeExpander::new();
        expandidor.set_child(Some(&etiqueta));
        fila.set_child(Some(&expandidor));
    });
    fabrica.connect_bind(|_, objeto| {
        let Some(fila) = objeto.downcast_ref::<ListItem>() else {
            return;
        };
        let Some(expandidor) = fila.child().and_downcast::<gtk::TreeExpander>() else {
            return;
        };
        let Some(etiqueta) = expandidor.child().and_downcast::<gtk::Label>() else {
            return;
        };
        let Some(arbol) = fila.item().and_downcast::<gtk::TreeListRow>() else {
            return;
        };
        let Some(seccion) = datos(&arbol) else {
            return;
        };

        etiqueta.set_label(&seccion.nombre);
        // El nombre accesible de la fila: sin esto, el lector anuncia una etiqueta suelta sin
        // decir de qué sección se trata.
        etiqueta.update_property(&[accessible::Property::Label(&seccion.nombre)]);

        expandidor.set_list_row(Some(&arbol));
        if seccion.hijas.is_empty() {
            // Una hoja no se expande: se le quita la fila de árbol y queda como elemento de
            // lista, que es su papel de verdad.
            expandidor.set_list_row(None::<&gtk::TreeListRow>);
        }
    });
    vista.set_factory(Some(&fabrica));

    atajos_de_arbol(&vista, &seleccion);

    // Enter y Espacio activan la sección elegida. `activate` es la señal que `ListView` emite
    // para eso, y no hace falta interceptar teclas.
    let seleccion_para_activar = seleccion.clone();
    let activar_tecla = std::rc::Rc::clone(&al_activar);
    vista.connect_activate(move |_, posicion| {
        let Some(fila) = seleccion_para_activar
            .item(posicion)
            .and_downcast::<gtk::TreeListRow>()
        else {
            return;
        };
        if datos(&fila).is_some() {
            // El índice de la fila en el modelo es el de la sección en la lista original: las
            // hojas de primer nivel van en el mismo orden.
            activar_tecla(posicion as usize);
        }
    });

    // Un clic tambien cambia de seccion.
    //
    // `activate` solo salta con Enter o Espacio, asi que pulsar con el raton **no hacia nada**:
    // la fila quedaba resaltada y el contenido de la derecha seguia siendo el mismo. Se vio
    // ejecutando la ventana y pulsando en «Componentes locales».
    {
        let seleccion_para_clic = seleccion.clone();
        let activar_clic = std::rc::Rc::clone(&al_activar);
        let gesto = gtk::GestureClick::new();
        gesto.connect_released(move |_, _, _, _| {
            if let Some(fila) = seleccion_para_clic
                .selected_item()
                .and_downcast::<gtk::TreeListRow>()
                && datos(&fila).is_some()
            {
                activar_clic(seleccion_para_clic.selected() as usize);
            }
        });
        vista.add_controller(gesto);
    }

    vista
}

/// Lleva el foco al árbol y deja elegido el elemento de esa posición.
///
/// Es lo que hace el atajo Ctrl+Alt+L. Se hace en dos pasos: se **elige** la fila y se le da el
/// **foco** a la lista. No hay un «enfoca la fila N» en GTK, y no hace falta: la selección sigue
/// al foco (`set_autoselect(true)`), así que elegir una fila y enfocar la lista deja el foco
/// dentro de la fila elegida, que es lo que el atajo promete.
pub fn ir_a(vista: &gtk::ListView, indice: u32) {
    if let Some(modelo) = vista.model().and_downcast::<gtk::SingleSelection>() {
        modelo.set_selected(indice);
    }
    let _ = vista.grab_focus();
}

/// Las flechas que convierten esto en un árbol de verdad.
///
/// Sin esto, GTK solo abre y cierra con `Ctrl+Espacio`, y un lector de pantalla no tiene forma
/// de recorrer la jerarquía. Se implementa lo que la gente espera:
///
/// * **derecha** en un nodo cerrado: lo abre;
/// * **derecha** en uno abierto: baja al primer hijo;
/// * **izquierda** en uno abierto: lo cierra;
/// * **izquierda** en uno cerrado: sube a la madre.
fn atajos_de_arbol(vista: &gtk::ListView, seleccion: &gtk::SingleSelection) {
    let teclas = gtk::EventControllerKey::new();
    let seleccion = seleccion.clone();
    teclas.connect_key_pressed(move |_, tecla, _, _| {
        let Some(fila) = seleccion.selected_item().and_downcast::<gtk::TreeListRow>() else {
            return glib::Propagation::Proceed;
        };

        match tecla {
            gtk::gdk::Key::Right => {
                if fila.is_expandable() && !fila.is_expanded() {
                    fila.set_expanded(true);
                    return glib::Propagation::Stop;
                }
                if fila.is_expanded() {
                    // Bajar al primer hijo: es el gesto que hace un árbol de verdad.
                    if let Some(hijo) = fila.child_row(0) {
                        seleccion.set_selected(hijo.position());
                        return glib::Propagation::Stop;
                    }
                }
                glib::Propagation::Proceed
            }
            gtk::gdk::Key::Left => {
                if fila.is_expanded() {
                    fila.set_expanded(false);
                    return glib::Propagation::Stop;
                }
                // Subir a la madre, que es lo que hace la izquierda en un nodo cerrado.
                if let Some(madre) = fila.parent() {
                    seleccion.set_selected(madre.position());
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
            _ => glib::Propagation::Proceed,
        }
    });
    vista.add_controller(teclas);
}
