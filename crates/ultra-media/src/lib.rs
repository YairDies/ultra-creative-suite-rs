//! # ultra-media
//!
//! Decodificación, reproducción, duración, posición y búsqueda temporal.
//!
//! **Estado: pendiente (Fase 3).** El crate existe desde el primer commit para
//! fijar la forma del workspace y para que la compilación cruzada se verifique
//! en Windows y en Linux desde el principio.
//!
//! ## La frontera
//!
//! La aplicación nunca hablará con FFmpeg directamente. FFmpeg quedará detrás
//! de un trait definido aquí, con tres motivos:
//!
//! * la interfaz no debe conocer el proceso externo ni sus argumentos;
//! * se puede cambiar de implementación (FFmpeg en proceso, Symphonia, Media
//!   Foundation) sin tocar ni la interfaz ni el núcleo;
//! * se puede sustituir por una implementación de prueba en los tests, sin
//!   audio ni ficheros reales.
//!
//! No se define todavía el trait: hacerlo antes de tener la implementación
//! sería inventar una interfaz que luego habría que corregir. Se diseña en la
//! Fase 3, junto con el código que la cumple.
