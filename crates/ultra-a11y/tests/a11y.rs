//! Pruebas de la capa de accesibilidad.
//!
//! Lo que se comprueba aquí es **la política**: qué se anuncia y qué no. Es
//! donde están los errores que hacen inservible una aplicación accesible, porque
//! una que habla demasiado es tan inutilizable como una que no habla. La entrega
//! al lector de verdad no se puede probar sin un lector delante, y se verifica a
//! mano con NVDA, JAWS y Orca.

use ultra_a11y::{
    Announcement, Announcer, LiveRegion, Priority, RecordingAnnouncer, Theme, high_contrast,
    preferred_theme, screen_reader_running,
};

/// Vacía una región en un anunciante, como haría la interfaz en su bucle.
fn volcar(region: &mut LiveRegion, announcer: &RecordingAnnouncer) {
    while let Some(announcement) = region.take() {
        announcer
            .announce(&announcement)
            .expect("el registro debería aceptar el anuncio");
    }
}

// ── El anuncio ──────────────────────────────────────────────────────────────

#[test]
fn un_anuncio_lleva_su_texto_y_su_urgencia() {
    let educado = Announcement::polite("Listo.");
    assert_eq!(educado.text, "Listo.");
    assert_eq!(educado.priority, Priority::Polite);

    let urgente = Announcement::assertive("Se perdió el fichero.");
    assert_eq!(urgente.priority, Priority::Assertive);
}

#[test]
fn el_anunciante_de_prueba_guarda_lo_anunciado() {
    let announcer = RecordingAnnouncer::new();
    assert!(announcer.is_empty());

    announcer
        .announce(&Announcement::polite("uno"))
        .expect("debería aceptar");
    announcer
        .announce(&Announcement::assertive("dos"))
        .expect("debería aceptar");

    assert_eq!(announcer.len(), 2);
    assert_eq!(announcer.texts(), vec!["uno", "dos"]);
    assert_eq!(announcer.last().expect("debería haber uno").text, "dos");

    announcer.clear();
    assert!(announcer.is_empty());
}

// ── La política: qué se anuncia y qué no ────────────────────────────────────

#[test]
fn lo_educado_se_queda_solo_con_lo_ultimo() {
    // Es el caso de la posición de reproducción, que cambia sin parar. Si cada
    // cambio se anunciara, el lector no terminaría ninguna frase.
    let mut region = LiveRegion::new();

    for segundo in 0..100 {
        region.publish(format!("Posición {segundo}"), Priority::Polite);
    }

    assert_eq!(region.pending(), 1, "solo debería quedar el último");
    assert_eq!(
        region.take().expect("debería haber uno").text,
        "Posición 99"
    );
    assert!(region.is_empty());
}

#[test]
fn lo_urgente_se_acumula_en_orden() {
    // Interrumpir es justo lo que se le pide a lo urgente, así que no se puede
    // tirar ninguno.
    let mut region = LiveRegion::new();

    region.publish("primero", Priority::Assertive);
    region.publish("segundo", Priority::Assertive);
    region.publish("tercero", Priority::Assertive);

    assert_eq!(region.pending(), 3);

    let textos: Vec<String> = std::iter::from_fn(|| region.take())
        .map(|announcement| announcement.text)
        .collect();
    assert_eq!(textos, vec!["primero", "segundo", "tercero"]);
}

#[test]
fn lo_urgente_va_antes_que_lo_educado() {
    let mut region = LiveRegion::new();

    region.publish("estado tranquilo", Priority::Polite);
    region.publish("error grave", Priority::Assertive);

    assert_eq!(
        region.take().expect("debería haber uno").text,
        "error grave"
    );
    assert_eq!(
        region.take().expect("debería quedar el otro").text,
        "estado tranquilo"
    );
}

#[test]
fn no_se_repite_el_mismo_mensaje_seguido() {
    let mut region = LiveRegion::new();

    region.publish("Listo.", Priority::Polite);
    assert!(region.take().is_some());

    // Publicar otra vez lo mismo no tiene nada que contar.
    region.publish("Listo.", Priority::Polite);
    assert!(
        region.take().is_none(),
        "un estado que no cambia no debería volver a decirse"
    );
}

#[test]
fn un_mensaje_distinto_si_se_anuncia_despues() {
    let mut region = LiveRegion::new();

    region.publish("Listo.", Priority::Polite);
    assert!(region.take().is_some());

    region.publish("Abriendo el fichero...", Priority::Polite);
    assert_eq!(
        region.take().expect("es distinto, debería decirse").text,
        "Abriendo el fichero..."
    );

    // Y el de antes vuelve a decirse si vuelve a pasar.
    region.publish("Listo.", Priority::Polite);
    assert!(region.take().is_some());
}

#[test]
fn vaciar_olvida_lo_ultimo_para_que_el_contexto_nuevo_hable() {
    let mut region = LiveRegion::new();

    region.publish("Listo.", Priority::Polite);
    assert!(region.take().is_some());

    // Se abre otro fichero: el contexto cambió.
    region.clear();
    assert!(region.is_empty());

    // El mismo mensaje del principio vuelve a ser información nueva.
    region.publish("Listo.", Priority::Polite);
    assert!(
        region.take().is_some(),
        "tras cambiar de contexto el mismo mensaje sí debe decirse"
    );
}

#[test]
fn la_region_y_el_anunciante_encajan() {
    // El recorrido completo: se publica mucho, se anuncia lo justo.
    let mut region = LiveRegion::new();
    let announcer = RecordingAnnouncer::new();

    region.publish("Abriendo medios...", Priority::Polite);
    for milisegundo in 0..50 {
        region.publish(format!("Posición {milisegundo}"), Priority::Polite);
    }
    region.publish("No se pudo abrir el fichero.", Priority::Assertive);
    region.publish("Listo.", Priority::Polite);

    volcar(&mut region, &announcer);

    assert_eq!(
        announcer.texts(),
        vec!["No se pudo abrir el fichero.", "Listo.",],
        "cincuenta posiciones intermedias no deberían llegar al lector"
    );
}

// ── Los temas ───────────────────────────────────────────────────────────────

#[test]
fn los_temas_van_y_vuelven_de_su_codigo() {
    for theme in Theme::ALL {
        assert_eq!(Theme::from_code(theme.code()), Some(theme));
    }
    assert_eq!(Theme::from_code("ALTO-CONTRASTE"), None);
    assert_eq!(Theme::from_code("high-contrast"), Some(Theme::HighContrast));
    assert_eq!(Theme::from_code("contrast"), Some(Theme::HighContrast));
    assert_eq!(Theme::from_code("claro"), None);
}

// ── Lo que se le pregunta al sistema ────────────────────────────────────────

#[test]
fn preguntar_al_sistema_no_revienta() {
    // En integración continua no hay lector de pantalla ni, en Linux, bus de
    // accesibilidad, así que lo que se comprueba es que la consulta se responde
    // sin fallar. El valor depende de la máquina, y por eso no se afirma nada
    // sobre él.
    let lector = screen_reader_running();
    let contraste = high_contrast();
    eprintln!("lector de pantalla: {lector}, alto contraste: {contraste}");

    // Lo que sí es una regla: el tema de alto contraste solo se elige cuando el
    // sistema lo pide.
    assert_eq!(
        preferred_theme() == Theme::HighContrast,
        high_contrast(),
        "el tema y la consulta al sistema tienen que decir lo mismo"
    );
}
