//! La configuración del servicio central, como librería.
//!
//! El binario es una cáscara: lee los argumentos y llama aquí. La lógica está en la
//! librería por dos razones de peso:
//!
//! * se puede probar sin abrir una ventana, que es la única forma de tener pruebas de
//!   una interfaz gráfica que de verdad prueben algo;
//! * la ventana, cuando se monte, será otro consumidor de esto y no al revés.
// El árbol usa GTK, así que vive bajo la misma condición que la ventana de Linux: fuera de
// ahí ni el módulo ni GTK se compilan, y el crate sigue construyéndose en Windows.
#[cfg(target_os = "linux")]
pub mod arbol;
// Las variables de entorno del usuario: crearlas y quitarlas desde la ventana. Cada
// plataforma las escribe donde el sistema las lee.
pub mod entorno;
pub mod i18n;
// Instalar una herramienta de una vez: el método elegido y su carpeta al PATH. Sin widgets, para
// que las dos ventanas compartan la misma lógica y no haya dos copias que se separen.
pub mod instalar;
pub mod llavero;
pub mod model;
pub mod probar;
// El cliente del servicio, para pedirle que recargue la configuración tras guardarla.
pub mod servicio;
pub mod vista;

// La ventana de Linux. Fuera de Linux no se compila ni el módulo ni GTK, así que este
// crate se construye en Windows sin arrastrar nada de C.
#[cfg(target_os = "linux")]
pub mod gtk_ui;

// La ventana de Windows, y solo para Windows: fuera de ahí no se compila ni el módulo
// ni WinUI.
#[cfg(windows)]
pub mod win_ui;

pub use i18n::{
    Etiquetas, etiquetas, idioma_del_sistema, idiomas_disponibles, no_disponible, textos,
    textos_con_ruta,
};
pub use model::{Ajustes, ErrorDeEdicion};
pub use vista::{Accion, FilaProveedor, SeccionCadena, Vista};
