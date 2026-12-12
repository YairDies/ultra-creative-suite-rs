//! Describe un fotograma de un vídeo, por el mismo camino que `Ctrl+D`.
//!
//! Es una herramienta de comprobación manual: se salta sola si no hay servicio o no hay
//! proveedor de visión, y sirve para ver la descripción literal de un vídeo concreto.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (ruta, segundo) = match args.as_slice() {
        [ruta, segundo] => (ruta.clone(), segundo.parse::<f64>().unwrap_or(5.0)),
        [ruta] => (ruta.clone(), 5.0),
        _ => {
            eprintln!("uso: describir-fotograma <video> [segundo]");
            std::process::exit(2);
        }
    };

    if ultra_ai_bus::inferencia::hay_vision("ultra-captions") != Some(true) {
        println!("no hay proveedor de visión configurado");
        return;
    }

    let fotograma =
        match ultra_media::extract_frame(&ruta, std::time::Duration::from_secs_f64(segundo)) {
            Ok(bytes) => bytes,
            Err(error) => {
                println!("no se pudo extraer el fotograma: {error}");
                return;
            }
        };

    // El último argumento es el idioma de la respuesta, en ISO-639-1. Aquí se deja a
    // `None` para que conteste en el que le parezca; pasando `Some("es")` contesta en
    // español. Una aplicación de verdad pasa el idioma de su interfaz.
    match ultra_ai_bus::inferencia::describir(
        "ultra-captions",
        &fotograma,
        "Describe what is happening in this video frame in one or two sentences, \
         focusing on what a subtitle editor would need to know to caption it.",
        None,
    ) {
        Ok(descripcion) => println!("descrIPCION: {descripcion}"),
        Err(motivo) => println!("error: {motivo}"),
    }
}
