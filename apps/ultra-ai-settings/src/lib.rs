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
pub use i18n::{idioma_del_sistema, idiomas_disponibles, textos};
pub use model::{Ajustes, ErrorDeEdicion};
pub use vista::{Accion, FilaProveedor, SeccionCadena, Vista};
