//! Incrusta el manifiesto de Windows en el ejecutable.
//!
//! El manifiesto es uno solo para toda la suite y vive en la raíz del repositorio: lo que
//! declara —asInvoker y conciencia de DPI— es idéntico para las cuatro aplicaciones, y cuatro
//! copias acabarían separándose.
//!
//! La condición mira `CARGO_CFG_WINDOWS`, que es el sistema **de destino**, y no
//! `#[cfg(windows)]`, que en un guion de construcción mira el sistema donde se compila. La
//! diferencia importa: compilando para Windows desde Linux, `#[cfg(windows)]` sería falso y el
//! ejecutable saldría sin manifiesto sin que nadie se enterara.
use std::path::Path;

fn main() {
    // Se avisa de qué fichero depende la construcción: sin esto, cambiar el manifiesto no
    // vuelve a enlazar y el ejecutable se queda con el anterior.
    let manifiesto = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo lo define"))
        .join("../../app.manifest");
    println!("cargo:rerun-if-changed={}", manifiesto.display());

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest::embed_manifest_file(&manifiesto)
            .expect("no se pudo incrustar el manifiesto de Windows");
    }
}
