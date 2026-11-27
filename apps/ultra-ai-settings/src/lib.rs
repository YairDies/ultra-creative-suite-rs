//! La configuración del servicio central, como librería.
//!
//! El binario es una cáscara: lee los argumentos y llama aquí. La lógica está en la
//! librería por dos razones de peso:
//!
//! * se puede probar sin abrir una ventana, que es la única forma de tener pruebas de
//!   una interfaz gráfica que de verdad prueben algo;
//! * la ventana, cuando se monte, será otro consumidor de esto y no al revés.
pub mod i18n;
pub mod model;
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
};
pub use model::{Ajustes, ErrorDeEdicion};
pub use vista::{Accion, FilaProveedor, SeccionCadena, Vista};
