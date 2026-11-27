//! La consola del servicio central, como librería.
//!
//! El binario es una cáscara; lo que se puede probar sin ejecutar órdenes vive aquí. El
//! arranque automático es el caso claro: su texto (el lanzador y el fichero de escritorio)
//! se comprueba en las pruebas, y lo que no se puede comprobar —registrar la clave en el
//! sistema— es una llamada a un programa del sistema, no lógica nuestra.
pub mod autostart;
