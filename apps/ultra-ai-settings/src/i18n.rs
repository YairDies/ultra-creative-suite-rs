//! Los textos de la interfaz, con el idioma del sistema por defecto.
//!
//! Se reutiliza tal cual el mecanismo de `ultra-i18n`, que es el de la aplicación de
//! subtítulos: los mismos ficheros `.ftl`, el mismo catálogo de idiomas y la misma
//! negociación con el idioma del sistema. Hay dos razones, y la segunda es la que
//! importa:
//!
//! * no hay dos catálogos que se puedan desincronizar;
//! * un traductor que arregle una cadena en un idioma la arregla para las dos
//!   aplicaciones de una vez, en vez de descubrir a mitad de camino que la misma frase
//!   estaba mal escrita en dos sitios.
use ultra_i18n::{Arg, Language, Translator};
/// El idioma con el que arranca la interfaz.
///
/// Se usa **la misma función** que la ventana de subtítulos, y no una consulta propia al
/// sistema. No es un detalle: antes cada aplicación resolvía el idioma por su cuenta, y el
/// resultado era que la misma persona veía una en español y la otra en un idioma que había
/// elegido meses antes en la aplicación de subtítulos. Una preferencia es una, y con dos
/// caminos deja de serlo.
///
/// El orden lo decide `ultra-i18n`: lo que se pase explícito, luego lo que el usuario eligió
/// la última vez, y luego el idioma del sistema.
#[must_use]
pub fn idioma_del_sistema() -> Language {
    ultra_i18n::resolve_language(None)
}
/// Los idiomas que se ofrecen en el desplegable.
///
/// Solo los que tienen traducción, igual que la aplicación de subtítulos: un idioma sin
/// `.ftl` aparecería en la lista y hablaría en otro, que es peor que no ofrecerlo.
#[must_use]
pub fn idiomas_disponibles() -> Vec<Language> {
    Language::available()
}
/// Los textos ya resueltos para un idioma.
#[must_use]
pub fn textos(idioma: Language) -> Translator {
    Translator::new(idioma)
}
/// Todas las cadenas que la ventana usa, resueltas de una vez.
///
/// Existe para que las dos interfaces no repitan la lista de identificadores ni puedan
/// discrepar sobre cuál se usa para qué: piden campos de aquí y ya está. Y si a un idioma
/// le falta una clave, el traductor cae al inglés —el respaldo de @@ultra-i18n@@—, así que
/// una traducción incompleta deja **inglés**, nunca la cadena de otro idioma.
#[derive(Debug, Clone)]
pub struct Etiquetas {
    /// Título de la ventana.
    pub titulo: String,
    /// Título de la sección 1, el formulario de alta. Lleva el número dentro porque es lo que
    /// el lector anuncia al ciclar entre secciones: «sección 1 de 3».
    pub seccion_alta: String,
    /// Título de la sección 2, los proveedores configurados.
    pub seccion_proveedores: String,
    /// Título de la sección 3, las cadenas por capacidad.
    pub seccion_cadenas: String,
    /// Encabezado de la lista de proveedores.
    pub proveedores: String,
    /// Encabezado del formulario.
    pub proveedor: String,
    /// Rótulo del identificador.
    pub identificador: String,
    /// Rótulo del nombre.
    pub nombre: String,
    /// Rótulo de la dirección.
    pub direccion: String,
    /// Rótulo del dialecto de la API.
    pub dialecto: String,
    /// Rótulo del tipo de credencial.
    pub tipo_credencial: String,
    /// Rótulo del nombre de la credencial.
    pub nombre_credencial: String,
    /// Rótulo de las capacidades.
    pub capacidades: String,
    /// Botón que da de alta el proveedor.
    pub alta: String,
    /// Lo que se añade al nombre del botón de alta cuando ya se puede usar.
    pub alta_disponible: String,
    /// Lo que se añade cuando aún faltan campos: dice **por qué** está apagado.
    pub alta_pendiente: String,
    /// Botón de editar.
    pub editar: String,
    /// Botón de quitar.
    pub quitar: String,
    /// Botón de subir un escalón.
    pub subir: String,
    /// Botón de bajar un escalón.
    pub bajar: String,
    /// Botón de añadir un proveedor a la cadena.
    pub anadir_a_cadena: String,
    /// Aviso de una capacidad sin cadena.
    pub sin_cadena: String,
    /// Estado de un proveedor que puede atender.
    pub listo: String,
    /// Nombre de la región viva del estado.
    pub estado: String,
    /// Botón de guardar.
    pub guardar: String,
    /// Los tres tipos de credencial, en el orden del desplegable.
    pub tipos: [String; 3],

    // Mensajes de resultado, que van a la región viva.
    /// Guardado, y el servicio ya lo está usando.
    pub guardada_recargada: String,
    /// Guardado, pero el servicio no está en marcha.
    pub guardada_sin_servicio: String,
    /// Guardado, pero el servicio no lo aplicó, y esto es por qué.
    pub guardada_no_aplicada: String,
    /// El proveedor se dio de alta y el formulario quedó limpio para el siguiente.
    pub proveedor_anadido_limpio: String,
    /// Proveedor quitado.
    pub proveedor_quitado: String,
    /// Se está descubriendo qué sabe hacer cada modelo del proveedor recién dado de alta.
    pub descubriendo: String,
    /// El descubrimiento terminó, con cuántos modelos hay y cuántos confirmaron algo.
    pub descubrimiento_terminado: String,
    /// El descubrimiento no se pudo completar, con el motivo.
    pub descubrimiento_fallido: String,
    /// El proveedor se guardó, pero no hay ninguna clave con la que descubrir nada.
    pub descubrimiento_sin_clave: String,
    /// Título de la sección de la cadena por habilidad.
    pub cadena_titulo: String,
    /// Rótulo del desplegable de habilidad.
    pub cadena_habilidad: String,
    /// El nombre accesible del desplegable, que dice qué es y de qué.
    pub cadena_habilidad_nombre: String,
    /// El botón de añadir un modelo, con la habilidad dentro.
    pub cadena_anadir: String,
    /// Lo que se dice cuando no hay ningún modelo descubierto que ofrecer.
    pub cadena_anadir_vacio: String,
    /// Lo mismo, pero cuando lo que pasa es que ya está todo puesto.
    pub cadena_anadir_completo: String,
    /// Lo que se dice cuando la cadena de la habilidad está vacía.
    pub cadena_vacia: String,
    /// Una fila: el modelo y su proveedor.
    pub cadena_fila: String,
    /// Subir un modelo, con su proveedor y su prioridad.
    pub cadena_subir: String,
    /// Bajar un modelo, con su proveedor y su prioridad.
    pub cadena_bajar: String,
    /// Quitar un modelo de la cadena.
    pub cadena_quitar: String,
    /// Lo que se lee donde iría el modelo cuando el escalón no nombra ninguno.
    pub cadena_modelo_por_defecto: String,
    /// El nombre accesible de la lista de la cadena, con la habilidad dentro.
    pub cadena_lista_nombre: String,
    /// El nombre accesible de una fila: modelo, proveedor y prioridad.
    pub cadena_fila_accesible: String,
    /// El anuncio al cambiar de habilidad.
    pub cadena_habilidad_cambiada: String,
    /// El anuncio al añadir un modelo.
    pub cadena_modelo_anadido: String,
    /// El anuncio al quitar un modelo.
    pub cadena_modelo_quitado: String,
    /// Acción hecha.
    pub hecho: String,
    /// Falta la credencial.
    pub falta_credencial: String,
    /// El título de la pestaña de componentes locales.
    pub locales: String,
    /// La explicación de que nada se instala en el sistema.
    pub locales_intro: String,
    /// La sección de FFmpeg.
    pub ffmpeg: String,
    /// Para qué hace falta FFmpeg.
    pub ffmpeg_necesario: String,
    /// El botón que comprueba o instala FFmpeg.
    pub ffmpeg_boton: String,
    /// Dónde quedó instalado, con la ruta sin sustituir.
    pub ffmpeg_instalado: String,
    /// No se encontró.
    pub ffmpeg_no_encontrado: String,
    /// Se está descargando, sin porcentaje.
    pub ffmpeg_descargando: String,
    /// Se está descargando, con el porcentaje dentro.
    pub ffmpeg_progreso: String,
    /// Se está descomprimiendo.
    pub ffmpeg_descomprimiendo: String,
    /// Terminó bien.
    pub ffmpeg_terminado: String,
    /// La sección del motor de Whisper.
    pub motor: String,
    /// El anuncio al llevar el foco al árbol de secciones, con el elemento visible dentro.
    pub arbol_anuncio: String,
    /// No se pudo llevar el foco al árbol de secciones.
    pub arbol_sin_foco: String,
    /// El título del diálogo que pregunta qué método de instalación usar.
    pub metodo_titulo: String,
    /// La pregunta del diálogo de métodos.
    pub metodo_pregunta: String,
    /// La opción de descargar el paquete nosotros mismos.
    pub metodo_descarga: String,
    /// El botón que confirma el método elegido.
    pub metodo_instalar: String,
    /// No hay ninguna herramienta instalada que sepa instalarlo sola.
    pub metodo_ninguno: String,
    /// El método elegido falló, con el comando que se intentó.
    pub metodo_fallo: String,
    /// La carpeta quedó en el PATH, con el recuento de entradas antes y después.
    pub path_anadido: String,
    /// La carpeta ya estaba en el PATH.
    pub path_ya_estaba: String,
    /// Hay que reiniciar la sesión para que lo vean los programas ya abiertos.
    pub path_reinicio: String,
    /// No se pudo escribir el PATH.
    pub path_fallo: String,
    /// Los modelos viven junto al motor, así que sin motor no se puede descargar ninguno.
    pub modelo_sin_motor: String,
    /// La ayuda sobre el motor externo.
    pub motor_ayuda: String,
    /// El botón que comprueba o descarga el motor de whisper.cpp.
    pub motor_descargar: String,
    /// El botón de probar la conexión.
    pub probar: String,
    /// El sufijo de la prueba terminada bien.
    pub prueba_completada: String,
    /// El sufijo de la prueba fallida.
    pub prueba_fallida: String,
    /// El aviso de que se está probando.
    pub probando: String,
    /// La conexión fue bien, con el número de modelos.
    pub conexion_ok: String,
    /// La conexión falló, con el motivo.
    pub conexion_error: String,
    /// La pregunta de confirmación antes de eliminar un proveedor.
    pub confirmar_borrado: String,
    /// El botón que confirma la eliminación.
    pub borrar_si: String,
    /// El botón que la cancela.
    pub borrar_no: String,
    /// El botón de cancelar.
    pub cancelar: String,
    /// La sección de modelos.
    pub modelos: String,
    /// El rótulo del campo de la clave de API.
    pub clave: String,
    /// El aviso de que la clave viene del entorno, con el nombre de la variable.
    pub clave_del_entorno: String,
    /// El botón de guardar la clave en el llavero.
    pub clave_guardar: String,
    /// El botón de borrar la clave del llavero.
    pub clave_borrar: String,
    /// El aviso de que quedó guardada.
    pub clave_guardada: String,
    /// El aviso de que se borró.
    pub clave_borrada: String,
    /// El botón que abre el diálogo cuando **no** hay clave: la va a crear.
    pub clave_agregar: String,
    /// El mismo botón cuando **sí** hay clave: la va a reemplazar o a borrar.
    pub clave_gestionar: String,
    /// El botón que crea la clave en el diálogo.
    pub clave_crear: String,
    /// El botón que la reemplaza.
    pub clave_reemplazar: String,
    /// El botón que cierra el diálogo sin tocar nada cuando la clave ya existe.
    pub clave_cerrar: String,
    /// El título del diálogo de la clave.
    pub clave_dialogo_titulo: String,
    /// Dónde se va a crear: una variable de entorno, con su nombre.
    pub clave_destino_entorno: String,
    /// Dónde se va a guardar: el almacén del sistema, con su nombre.
    pub clave_destino_almacen: String,
    /// El aviso de que ya hay una clave ahí.
    pub clave_hay: String,
    /// El aviso de que no hay ninguna.
    pub clave_no_hay: String,
    /// Lo que se dice si se intenta crear la clave sin haber puesto nombre.
    pub clave_sin_nombre: String,
    /// El recordatorio de que el servicio hay que reiniciarlo para que vea una variable nueva.
    pub clave_reinicio: String,
    /// Lo que se dice cuando el proveedor no usa credencial ninguna.
    pub clave_no_hace_falta: String,
    /// El botón de descargar un modelo.
    pub modelo_descargar: String,
    /// Un modelo que ya está.
    pub modelo_en_cache: String,
    /// Título de la sección 1 de componentes: FFmpeg.
    pub seccion_ffmpeg: String,
    /// Título de la sección 2 de componentes: los modelos.
    pub seccion_modelos: String,
    /// El rótulo del desplegable de modelos.
    pub modelo_selector: String,
    /// Un modelo que aún no se ha descargado.
    pub modelo_pendiente: String,
    /// Un modelo que se está descargando.
    pub modelo_descargando: String,
    /// «Descargando…» a secas, sin nombre ni porcentaje.
    ///
    /// Hace falta para el nombre accesible de un botón: ahí no cabe la plantilla con sus
    /// huecos —el lector diría «{$name}»— y el porcentaje sería el de otro modelo.
    pub modelo_descargando_generico: String,
    /// Un modelo que ya se puede usar.
    pub modelo_listo: String,
    /// El botón de eliminar un modelo.
    pub modelo_eliminar: String,
    /// El resultado de eliminar un modelo.
    pub modelo_borrado: String,
    /// Cuando no se pudo eliminar, con el motivo.
    pub modelo_no_borrado: String,
}

/// Resuelve todas las etiquetas para un idioma.
#[must_use]
pub fn etiquetas(textos: &Translator) -> Etiquetas {
    Etiquetas {
        titulo: textos.text("settings-title"),
        seccion_alta: textos.text("settings-section-new"),
        seccion_proveedores: textos.text("settings-section-providers"),
        seccion_cadenas: textos.text("settings-section-chains"),
        proveedores: textos.text("settings-providers"),
        proveedor: textos.text("settings-provider"),
        identificador: textos.text("settings-identifier"),
        nombre: textos.text("settings-name"),
        direccion: textos.text("settings-base-url"),
        dialecto: textos.text("settings-api-flavour"),
        tipo_credencial: textos.text("settings-credential-kind"),
        nombre_credencial: textos.text("settings-credential-name"),
        capacidades: textos.text("settings-capabilities"),
        alta: textos.text("settings-add-provider"),
        alta_disponible: textos.text("settings-add-ready"),
        alta_pendiente: textos.text("settings-add-pending"),
        editar: textos.text("settings-edit"),
        quitar: textos.text("settings-remove"),
        subir: textos.text("settings-move-up"),
        bajar: textos.text("settings-move-down"),
        anadir_a_cadena: textos.text("settings-add-to-chain"),
        sin_cadena: textos.text("settings-no-chain"),
        listo: textos.text("settings-ready"),
        estado: textos.text("settings-status"),
        guardar: textos.text("settings-save"),
        tipos: [
            textos.text("settings-credential-env"),
            textos.text("settings-credential-keyring"),
            textos.text("settings-credential-none"),
        ],
        guardada_recargada: textos.text("settings-saved-reloaded"),
        guardada_sin_servicio: textos.text("settings-saved-without-service"),
        guardada_no_aplicada: textos.text("settings-saved-not-applied"),
        proveedor_anadido_limpio: textos.text("settings-provider-added-cleared"),
        proveedor_quitado: textos.text("settings-provider-removed"),
        descubriendo: textos.text("settings-discovery-started"),
        descubrimiento_terminado: textos.text("settings-discovery-done"),
        descubrimiento_fallido: textos.text("settings-discovery-failed"),
        descubrimiento_sin_clave: textos.text("settings-discovery-no-key"),
        cadena_titulo: textos.text("settings-chain-title"),
        cadena_habilidad: textos.text("settings-chain-capability"),
        cadena_habilidad_nombre: textos.text("settings-chain-capability-name"),
        cadena_anadir: textos.text("settings-chain-add"),
        cadena_anadir_vacio: textos.text("settings-chain-add-empty"),
        cadena_anadir_completo: textos.text("settings-chain-add-complete"),
        cadena_vacia: textos.text("settings-chain-empty"),
        cadena_fila: textos.text("settings-chain-row"),
        cadena_subir: textos.text("settings-chain-up"),
        cadena_bajar: textos.text("settings-chain-down"),
        cadena_quitar: textos.text("settings-chain-remove"),
        cadena_modelo_por_defecto: textos.text("settings-chain-default-model"),
        cadena_lista_nombre: textos.text("settings-chain-list-name"),
        cadena_fila_accesible: textos.text("settings-chain-row-accessible"),
        cadena_habilidad_cambiada: textos.text("settings-chain-capability-changed"),
        cadena_modelo_anadido: textos.text("settings-chain-model-added"),
        cadena_modelo_quitado: textos.text("settings-chain-model-removed"),
        hecho: textos.text("settings-done"),
        falta_credencial: textos.text("settings-credential-missing"),
        locales: textos.text("settings-local-components"),
        locales_intro: textos.text("settings-local-intro"),
        ffmpeg: textos.text("settings-ffmpeg"),
        ffmpeg_necesario: textos.text("settings-ffmpeg-needed"),
        ffmpeg_boton: textos.text("settings-ffmpeg-install"),
        ffmpeg_instalado: textos.text("settings-ffmpeg-installed"),
        ffmpeg_no_encontrado: textos.text("settings-ffmpeg-missing"),
        ffmpeg_descargando: textos.text("settings-ffmpeg-downloading"),
        ffmpeg_progreso: textos.text("settings-ffmpeg-progress"),
        ffmpeg_descomprimiendo: textos.text("settings-ffmpeg-unpacking"),
        // Terminado no tiene clave propia: cuando acaba, lo que se enseña es dónde quedó, que
        // es la información útil. El texto de la etapa sirve para las que sí lo son.
        ffmpeg_terminado: textos.text("settings-done"),
        motor: textos.text("settings-whisper-engine"),
        motor_ayuda: textos.text("settings-whisper-help"),
        motor_descargar: textos.text("settings-whisper-download"),
        clave: textos.text("settings-api-key"),
        clave_del_entorno: textos.text("settings-api-key-from-env"),
        clave_guardar: textos.text("settings-api-key-save"),
        clave_borrar: textos.text("settings-api-key-forget"),
        clave_guardada: textos.text("settings-api-key-stored"),
        clave_borrada: textos.text("settings-api-key-deleted"),
        clave_agregar: textos.text("settings-api-key-add"),
        clave_gestionar: textos.text("settings-api-key-manage"),
        clave_crear: textos.text("settings-api-key-create"),
        clave_reemplazar: textos.text("settings-api-key-replace"),
        clave_cerrar: textos.text("settings-api-key-close"),
        clave_dialogo_titulo: textos.text("settings-api-key-dialog-title"),
        clave_destino_entorno: textos.text("settings-api-key-target-env"),
        clave_destino_almacen: textos.text("settings-api-key-target-store"),
        clave_hay: textos.text("settings-api-key-present"),
        clave_no_hay: textos.text("settings-api-key-absent"),
        clave_sin_nombre: textos.text("settings-api-key-needs-name"),
        clave_reinicio: textos.text("settings-api-key-restart"),
        clave_no_hace_falta: textos.text("settings-api-key-not-needed"),
        confirmar_borrado: textos.text("settings-remove-confirm"),
        probar: textos.text("settings-test-connection"),
        probando: textos.text("settings-testing"),
        prueba_completada: textos.text("settings-test-done"),
        prueba_fallida: textos.text("settings-test-failed"),
        conexion_ok: textos.text("settings-connection-ok"),
        conexion_error: textos.text("settings-connection-error"),
        borrar_si: textos.text("settings-remove-yes"),
        borrar_no: textos.text("settings-remove-no"),
        cancelar: textos.text("settings-cancel"),
        modelos: textos.text("settings-models"),
        modelo_descargar: textos.text("settings-model-download"),
        modelo_en_cache: textos.text("settings-model-cached"),
        seccion_ffmpeg: textos.text("settings-section-ffmpeg"),
        seccion_modelos: textos.text("settings-section-models"),
        modelo_selector: textos.text("settings-model-selector"),
        modelo_pendiente: textos.text("settings-model-pending"),
        modelo_descargando: textos.text("settings-model-downloading-name"),
        modelo_descargando_generico: textos.text("settings-model-downloading"),
        modelo_listo: textos.text("settings-model-ready"),
        modelo_eliminar: textos.text("settings-model-delete"),
        modelo_borrado: textos.text("settings-model-deleted"),
        modelo_no_borrado: textos.text("settings-model-delete-failed"),
        arbol_anuncio: textos.text("settings-tree-announce"),
        arbol_sin_foco: textos.text("settings-tree-focus-failed"),
        metodo_titulo: textos.text("settings-method-title"),
        metodo_pregunta: textos.text("settings-method-ask"),
        metodo_descarga: textos.text("settings-method-download"),
        metodo_instalar: textos.text("settings-method-install"),
        metodo_ninguno: textos.text("settings-method-none"),
        metodo_fallo: textos.text("settings-method-failed"),
        path_anadido: textos.text("settings-path-added"),
        path_ya_estaba: textos.text("settings-path-already"),
        path_reinicio: textos.text("settings-path-restart"),
        path_fallo: textos.text("settings-path-failed"),
        modelo_sin_motor: textos.text("settings-model-no-engine"),
    }
}

/// La frase de lo que pasó con el PATH del usuario, con sus datos dentro.
///
/// Es una sola función para las dos frases —la de «añadida» y la de «ya estaba»— porque las dos
/// llevan los mismos datos y elegir cuál toca en cada sitio es justo lo que se equivoca.
#[must_use]
pub fn texto_del_path(e: &Etiquetas, resumen: &crate::entorno::ResumenDelPath) -> String {
    let plantilla = if resumen.anadida {
        &e.path_anadido
    } else {
        &e.path_ya_estaba
    };
    let mut texto = textos_con(
        plantilla,
        "{ $path }",
        &resumen.carpeta.display().to_string(),
    );
    texto = textos_con(&texto, "{ $before }", &resumen.entradas_antes.to_string());
    textos_con(&texto, "{ $after }", &resumen.entradas_despues.to_string())
}

/// La frase del método de instalación que falló, con el comando que se intentó.
#[must_use]
pub fn texto_de_metodo_fallo(e: &Etiquetas, metodo: &str, motivo: &str, comando: &str) -> String {
    let mut texto = textos_con(&e.metodo_fallo, "{ $method }", metodo);
    texto = textos_con(&texto, "{ $reason }", motivo);
    textos_con(&texto, "{ $command }", comando)
}

/// La frase de no haber podido dejar una carpeta en el PATH.
#[must_use]
pub fn texto_de_path_fallido(e: &Etiquetas, carpeta: &str, motivo: &str) -> String {
    let texto = textos_con(&e.path_fallo, "{ $path }", carpeta);
    textos_con(&texto, "{ $reason }", motivo)
}

/// Un mensaje con un porcentaje dentro, ya sustituido.
///
/// El porcentaje se enseña **y se anuncia**: una barra que solo cambia no dice cuánto falta a
/// quien no la ve, y para eso está el texto de la región viva.
#[must_use]
pub fn textos_con_porcentaje(plantilla: &str, porcentaje: u32) -> String {
    // Se delega en `textos_con` y no se repite el `replace`: aquí se buscaba solo la forma
    // del catálogo —`{ $percent }`, con espacios— y el formateador deja la normalizada
    // —`{$percent}`—, así que **no sustituía nada** y el mensaje salía en pantalla con las
    // llaves dentro: «descargando... {$percent} %». Lo reportó el usuario con NVDA. Con la
    // delegación hay un solo sitio que conoce las dos formas y no pueden volver a separarse.
    textos_con(plantilla, "{ $percent }", &porcentaje.to_string())
}

/// Un mensaje con un valor dentro, ya sustituido.
///
/// El marcador se busca literal —`{ $lo_que_sea }`— y se cambia por el valor. Se hace así y
/// no con formato de cadena porque el traductor puede moverlo de sitio, que en algunos idiomas
/// hace falta.
#[must_use]
pub fn textos_con(plantilla: &str, marcador: &str, valor: &str) -> String {
    let sustituido = plantilla.replace(marcador, valor);
    // Y también la forma **normalizada por Fluent**.
    //
    // `Translator::text()` pasa el mensaje por el formateador, y con el argumento ausente no lo
    // sustituye pero **normaliza el hueco**: `{ $name }` queda como `{$name}`. Buscar solo la
    // forma del catálogo —la que lleva espacios— no encuentra nada y el mensaje acaba en pantalla
    // con las llaves dentro. Se vio en el volcado AT-SPI, con
    // «text name='{$name}: pendiente de descarga'».
    //
    // Se corrigen las dos formas aquí y no en cada llamada: son veinte sitios y el siguiente que
    // escriba `textos_con` no tiene por qué saber este detalle del formateador.
    if sustituido == plantilla {
        let sin_espacios = marcador.replace("{ $", "{$").replace(" }", "}");
        return plantilla.replace(&sin_espacios, valor);
    }
    sustituido
}

/// Un mensaje con una ruta dentro, ya sustituida.
///
/// El valor va como argumento y no pegado con formato de cadena: así el traductor puede moverlo
/// de sitio, que en algunos idiomas hace falta.
#[must_use]
pub fn textos_con_ruta(plantilla: &str, ruta: &str) -> String {
    return textos_con(plantilla, "{ $path }", ruta);
    #[allow(unreachable_code)]
    let mut salida = String::with_capacity(plantilla.len() + ruta.len());
    let mut resto = plantilla;
    while let Some(inicio) = resto.find("{ $path }") {
        salida.push_str(&resto[..inicio]);
        salida.push_str(ruta);
        resto = &resto[inicio + "{ $path }".len()..];
    }
    salida.push_str(resto);
    salida
}

/// El aviso de un proveedor que no puede atender, con su motivo.
#[must_use]
pub fn no_disponible(textos: &Translator, motivo: &str) -> String {
    textos.format("settings-unavailable", &[("reason", Arg::Text(motivo))])
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn hay_idiomas_que_ofrecer() {
        // Si esto se quedara vacío, el desplegable estaría en blanco y la interfaz se
        // quedaría sin textos.
        let idiomas = idiomas_disponibles();
        assert!(!idiomas.is_empty());
        assert!(
            idiomas
                .iter()
                .any(|l| l.tag() == "en-US" || l.tag() == "en")
        );
    }
    #[test]
    fn el_idioma_del_sistema_siempre_devuelve_algo_utilizable() {
        // Lo importante no es CUÁL sale, sino que salga uno con traducción: si el
        // sistema está en un idioma que no está traducido, se cae al de reserva y la
        // interfaz sigue teniendo textos.
        let idioma = idioma_del_sistema();
        assert!(idiomas_disponibles().contains(&idioma));
    }
    #[test]
    fn la_configuracion_y_los_subtitulos_eligen_el_idioma_igual() {
        // Este es el fallo que se vio usando las dos aplicaciones: la de subtítulos salía en
        // el idioma que el usuario había elegido en su selector y la de configuración en el
        // del sistema, así que la misma persona veía dos idiomas en la misma suite.
        //
        // Ahora las dos preguntan a `ultra-i18n`, y esta prueba fija el contrato: si alguien
        // vuelve a resolverlo por su cuenta, deja de cumplirse.
        assert_eq!(idioma_del_sistema(), ultra_i18n::resolve_language(None));
    }
    #[test]
    fn cambiar_de_idioma_cambia_la_ventana_entera_y_no_solo_un_boton() {
        // Este es el fallo que se vio usando la ventana: al cambiar de idioma solo se
        // traducía el botón de guardar, porque el resto de las cadenas estaban escritas a
        // mano en español. La prueba compara las etiquetas campo a campo: si alguna
        // volviera a quedar fija, esta prueba se cae.
        let espanol = etiquetas(&textos(Language::from_locale("es").expect("hay español")));
        let ingles = etiquetas(&textos(Language::EN));

        let distintos = [
            (espanol.titulo != ingles.titulo, "titulo"),
            (espanol.proveedores != ingles.proveedores, "proveedores"),
            (espanol.proveedor != ingles.proveedor, "proveedor"),
            (
                espanol.identificador != ingles.identificador,
                "identificador",
            ),
            (espanol.nombre != ingles.nombre, "nombre"),
            (espanol.direccion != ingles.direccion, "direccion"),
            (espanol.dialecto != ingles.dialecto, "dialecto"),
            (
                espanol.tipo_credencial != ingles.tipo_credencial,
                "tipo_credencial",
            ),
            (
                espanol.nombre_credencial != ingles.nombre_credencial,
                "nombre_credencial",
            ),
            (espanol.capacidades != ingles.capacidades, "capacidades"),
            (espanol.alta != ingles.alta, "alta"),
            (espanol.editar != ingles.editar, "editar"),
            (espanol.quitar != ingles.quitar, "quitar"),
            (espanol.subir != ingles.subir, "subir"),
            (espanol.bajar != ingles.bajar, "bajar"),
            (
                espanol.anadir_a_cadena != ingles.anadir_a_cadena,
                "anadir_a_cadena",
            ),
            (espanol.sin_cadena != ingles.sin_cadena, "sin_cadena"),
            (espanol.listo != ingles.listo, "listo"),
            (espanol.estado != ingles.estado, "estado"),
            (espanol.guardar != ingles.guardar, "guardar"),
            (
                espanol.guardada_recargada != ingles.guardada_recargada,
                "guardada_recargada",
            ),
            (
                espanol.guardada_sin_servicio != ingles.guardada_sin_servicio,
                "guardada_sin_servicio",
            ),
            (
                espanol.guardada_no_aplicada != ingles.guardada_no_aplicada,
                "guardada_no_aplicada",
            ),
            (
                espanol.falta_credencial != ingles.falta_credencial,
                "falta_credencial",
            ),
        ];

        let iguales: Vec<&str> = distintos
            .iter()
            .filter(|(cambia, _)| !cambia)
            .map(|(_, nombre)| *nombre)
            .collect();
        assert!(
            iguales.is_empty(),
            "estas cadenas NO cambian con el idioma: {iguales:?}"
        );
    }

    #[test]
    fn un_idioma_sin_traduccion_cae_al_ingles_y_no_al_espanol() {
        // El traductor recurre al inglés cuando le falta una clave. Lo que no puede pasar
        // es que enseñe la cadena de otro idioma, que es peor que enseñar inglés.
        //
        // El idioma se busca en vez de fijarlo: la traducción avanza por lotes, y cuando le
        // llegó el turno al alemán esta prueba quedó mintiendo —afirmaba que el alemán
        // seguía sin traducir— y tumbó la integración continua. Un idioma que todavía
        // muestre el inglés es el único sitio donde el respaldo se puede observar.
        let ingles = etiquetas(&textos(Language::EN));
        let espanol = etiquetas(&textos(Language::ES));

        let sin_traducir = Language::available().into_iter().find(|idioma| {
            *idioma != Language::EN
                && *idioma != Language::ES
                && etiquetas(&textos(*idioma)).proveedores == ingles.proveedores
        });

        let Some(idioma) = sin_traducir else {
            // Cuando no quede ninguno, el respaldo ya no se puede observar desde aquí. Se
            // dice en voz alta en vez de dar por bueno lo que no se ha comprobado.
            eprintln!(
                "todos los idiomas tienen traducidas estas claves: el respaldo a inglés ya no\n\
se puede observar con ellas"
            );
            return;
        };

        let suyo = etiquetas(&textos(idioma));
        // Se enseña el inglés...
        assert_eq!(suyo.proveedores, ingles.proveedores, "idioma: {idioma:?}");
        // ...y nunca el español, que es el error que esta prueba existe para impedir.
        assert_ne!(suyo.proveedores, espanol.proveedores, "idioma: {idioma:?}");
    }

    #[test]
    fn los_textos_de_ajustes_llegan_en_el_idioma_pedido() {
        // Se comprueban las cadenas que usa esta aplicación, para que un cambio en el
        // catálogo no deje la interfaz con marcadores sin sustituir.
        let espanol = textos(Language::from_locale("es").expect("el español está traducido"));
        let titulo = espanol.text("settings-title");
        assert!(!titulo.is_empty());
        assert!(
            !titulo.contains('{'),
            "quedó un marcador sin sustituir: {titulo}"
        );
    }
}
