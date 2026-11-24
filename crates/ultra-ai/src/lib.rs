//! # ultra-ai
//!
//! Transcripción y conversación con proveedores configurables.
//!
//! **Estado: pendiente (Fase 4).**
//!
//! ## Lo que tiene que resolver
//!
//! La obra original lanza un `whisper.exe` local y no conoce ninguna API. Aquí
//! el requisito es que el usuario elija **BaseUrl, clave y modelo**, y que
//! funcionen tanto proveedores locales como remotos. La forma prevista:
//!
//! * un trait propio con dos operaciones, transcribir audio y conversar;
//! * implementación para **Whisper local** en proceso, sin Python ni ficheros
//!   temporales, con progreso real;
//! * implementación **compatible con OpenAI**, que cubre de una vez Groq,
//!   OpenAI, Mistral y Token Harbor con DeepSeek;
//! * implementación **Anthropic**, cuyo formato de mensajes no es el de OpenAI.
//!
//! ## Decisión ya tomada
//!
//! Se descartó apoyarse en un cliente multiproveedor de terceros y se hará un
//! trait propio sobre `reqwest`: el formato de la petición de transcripción es
//! justo donde los clientes genéricos no encajan, y el control de los tiempos
//! de espera y del progreso importa en ficheros largos.
//!
//! ## Seguridad
//!
//! La clave nunca se guarda en texto plano: en Windows irá al almacén de
//! credenciales protegido por DPAPI y en Linux al servicio de secretos del
//! escritorio.
