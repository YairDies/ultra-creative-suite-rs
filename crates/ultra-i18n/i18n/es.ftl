# Ultra Captions — español.
#
# Traducción nueva, añadida en este port. Los identificadores coinciden uno a
# uno con en-US.ftl; si falta alguno, la aplicación muestra el inglés en su
# lugar en vez de dejar el hueco vacío.

app-name = Ultra Captions
app-description = Editor de subtítulos accesible que combina la transcripción automática con Whisper local y la medición manual de tiempos con el teclado. Forma parte de la familia Ultra de programas accesibles.

# ── Estado y anuncios ────────────────────────────────────────────────────────
status-ready = Listo.
status-loaded = Cargado: { $file }
status-mark-start = Inicio marcado en { $time }.
status-mark-snapped = Corte ajustado a la palabra más cercana: { $time }
status-mark-snapped-start = Inicio marcado en { $time } (borde de palabra)
status-mark-snapped-end = Fin marcado en { $time } (borde de palabra)
status-word-no-fallback = La transcripción con marcas por palabra no tiene respaldo externo. Si Groq no está disponible, se usará la transcripción sin marcas por palabra.
status-mark-end = Fin marcado en { $time }.
status-transcribing = Transcribiendo: en archivos largos esto puede tardar...
status-transcription-failed = La transcripción falló: { $error }

# En los mensajes con recuento, `$count` elige la forma del plural y
# `$count_text` es el número ya formateado por ICU4X, que es el que se escribe.
status-transcription-done = { $count ->
    [one] Transcripción completada: { $count_text } línea. Revísala y ajusta el tiempo si hace falta.
   *[other] Transcripción completada: { $count_text } líneas. Revísalas y ajusta el tiempo si hace falta.
  }

status-imported = { $count ->
    [one] Se importó { $count_text } línea de { $file }.
   *[other] Se importaron { $count_text } líneas de { $file }.
  }

status-exported = { $count ->
    [one] Se exportó { $count_text } línea a { $file }.
   *[other] Se exportaron { $count_text } líneas a { $file }.
  }

status-exported-without-words = Las marcas por palabra no se guardan en el formato { $format }.

# ── Errores ──────────────────────────────────────────────────────────────────
error-whisper-not-found = No se encontró el motor de Whisper. Se puede descargar desde la ventana de ajustes, en «Componentes locales»; es whisper.cpp, no el Whisper de Python. Página del proyecto: https://github.com/ggml-org/whisper.cpp
error-whisper-start = No se pudo iniciar el proceso de Whisper.
error-whisper-no-output = Whisper terminó pero no generó ningún archivo .srt.
error-open-media = No se pudo abrir el archivo: { $error }

# ── Barra de herramientas ────────────────────────────────────────────────────
toolbar-open-media = Abrir medio...
toolbar-open-media-help = Abrir un archivo de medios
toolbar-transcribe = Transcribir el medio
toolbar-transcribe-help = Transcribir el medio abierto
toolbar-import-subtitles = Importar subtítulos
toolbar-import-subtitles-help = Importar un archivo de subtítulos
toolbar-export-subtitles = Exportar subtítulos
toolbar-export-subtitles-help = Exportar los subtítulos a un archivo
toolbar-new-line = Nueva línea (Ctrl+N)
toolbar-new-line-help = Añadir una nueva línea de subtítulo
toolbar-delete-line = Borrar línea
toolbar-delete-line-help = Borrar la línea de subtítulo seleccionada

# ── Lista de líneas ──────────────────────────────────────────────────────────
list-captions = Líneas de subtítulo
column-start = Inicio
column-end = Fin
column-text = Texto
caption-row-label = { $number } de { $total }: { $start } a { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } de { $total }: { $start } – { $end }  { $text }
list-empty-line = Línea vacía
list-line-shortened = { $text }…

words-show = Mostrar palabras
words-hide = Ocultar palabras
words-count = { $count } palabras
words-line = { $text } ({ $start }–{ $end })
words-announce = Palabras de la línea { $number }: { $words }
words-hidden = Palabras ocultas
words-none = Esta línea no tiene palabras.

frame-label = Fotograma de vídeo
frame-label-state = { $label }: { $state }
frame-previous = Fotograma anterior
frame-next = Fotograma siguiente
frame-position = Fotograma { $number }, en { $time }
frame-playing = reproduciendo
frame-paused = pausado, en { $time }

timeline-label = Posición de reproducción
timeline-position = { $position } de { $duration }
timeline-position-only = Posición { $position }

frame-describe = Describir el fotograma
frame-description = Fotograma en { $time }: { $description }

# ── Las secciones de la ventana ─────────────────────────────────────────────
section-media = Medio
section-frame = Fotograma
section-edit = Edición
section-translation = Traducción

# ── La sección de traducción ────────────────────────────────────────────────
translation-language = Idioma de destino: { $language }
translation-tone = Tono: { $tone }
translation-tone-formal = Formal
translation-tone-informal = Informal
translation-tone-neutral = Neutro
translation-tone-tecnico = Técnico
translation-tone-literario = Literario
translation-glossary = Glosario de términos, uno por línea, con formato término: traducción
translation-requirements = Requisitos personalizados para la traducción
translation-button = Traducir todas las líneas al { $language }
translation-progress = Progreso de la traducción
translation-progress-text = Traduciendo, lote { $done } de { $total }
translation-empty = Todavía no hay líneas que traducir.
status-translating = Traduciendo...
status-translation-done = Traducción terminada: { $translated } líneas traducidas, { $failed } fallidas.
status-translation-failed = La traducción falló: { $error }
status-no-translation-route = No hay modelos de traducción configurados. Configúralos en Ajustes, sección 3.
list-row-translation-failed = { $text } (sin traducir)
frame-hint = { $frame }. Flechas: mover un fotograma. Control D: describirlo.
frame-no-vision = No hay proveedor de visión configurado.
status-focus-failed = No se pudo llevar el foco a esa sección.
status-describing = Describiendo el fotograma...

# ── Panel de detalle ─────────────────────────────────────────────────────────
detail-selected-line = Línea seleccionada
detail-text-label = Texto:
detail-text-help = Texto del subtítulo de la línea seleccionada
detail-start-label = Inicio:
detail-end-label = Fin:

# ── Medición manual de tiempos ───────────────────────────────────────────────
mark-start = Marcar inicio en la posición actual ( [ )
mark-start-help = Marcar el inicio en la posición actual de reproducción
mark-end = Marcar fin en la posición actual ( ] )
mark-end-help = Marcar el fin en la posición actual de reproducción

# ── Reproducción ─────────────────────────────────────────────────────────────
play-pause = Reproducir / Pausar (Espacio)
play-pause-help = Reproducir o pausar
playback-position = Posición de reproducción

# ── Diálogos de archivo ──────────────────────────────────────────────────────
dialog-filter-media = Archivos de medios
dialog-filter-subtitles = Archivos de subtítulos
dialog-filter-all = Todos los archivos
dialog-format = Formato
dialog-save-as = Guardar como { $format }

close = Cerrar

# ── Idiomas y temas ──────────────────────────────────────────────────────────
language-announce = Idioma: { $language }
language-switch = Cambiar la interfaz a { $language }
menu-settings = Configuración
menu-interface-language = Idioma de la interfaz: { $language }
menu-bar-name = Menú de configuración
status-label = Estado

# ── Proveedores de IA (Fase 4) ───────────────────────────────────────────────
settings-title = Proveedores de IA
settings-base-url = URL base
settings-api-key = Clave de API
settings-test-connection = Probar conexión
settings-testing = Probando la conexión...
settings-test-done = Completado
settings-test-failed = Fallido
settings-connection-ok = Conexión correcta. Modelos disponibles: { $count }
settings-connection-error = Error: { $reason }
settings-api-key-from-env = Usando la variable de entorno { $name }
settings-api-key-save = Guardar en el llavero
settings-api-key-forget = Borrar del llavero
settings-api-key-stored = Guardada en el llavero
settings-api-key-add = Agregar clave
settings-api-key-manage = Gestionar clave
settings-api-key-create = Crear
settings-api-key-replace = Reemplazar
settings-api-key-close = Cerrar
settings-api-key-dialog-title = Clave de API
settings-api-key-target-env = Se creará la variable de entorno { $name }
settings-api-key-target-store = Se guardará en el almacén del sistema como { $name }
settings-api-key-present = Ya hay una clave en { $where }
settings-api-key-absent = No hay ninguna clave en { $where }
settings-api-key-needs-name = Ponle antes un nombre a la credencial
settings-api-key-deleted = Clave borrada
settings-api-key-restart = Reinicia el servicio para que la vea
settings-api-key-not-needed = Este proveedor no usa clave
settings-model = Modelo
settings-provider-local-whisper = Whisper local (no necesita clave)
settings-save = Guardar los ajustes
settings-hint = Deja la dirección vacía para usar Whisper local.
status-settings-saved = Ajustes guardados.
status-line-count = { $count ->
    [one] { $count_text } línea de subtítulo
   *[other] { $count_text } líneas de subtítulo
}


error-missing-key = Un proveedor remoto necesita una clave de API.
error-settings = No se pudieron guardar los ajustes: { $error }
error-no-media = No hay ningún archivo de medios abierto.

# ── Medios (Fase 3) ──────────────────────────────────────────────────────────
media-info = Información del medio { $file }
media-duration = Duración: { $duration }
media-no-duration = Duración: desconocida
media-audio = Audio: { $channels } canales a { $rate } Hz
media-no-audio = Sin pista de audio
media-has-video = Pista de vídeo: presente
media-no-video = Pista de vídeo: ausente
# ── Ventana de configuración del servicio de IA ─────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Añadir un proveedor
settings-section-providers = 2. Proveedores configurados
settings-section-chains = 3. Cadenas de proveedores
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sección: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } de { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponible
settings-add-pending = completa antes los campos obligatorios
# El selector de modelos y su estado.
settings-model-selector = Modelo de Whisper
settings-model-pending = { $name }: pendiente de descarga
settings-model-downloading-name = { $name }: descargando... { $percent } %
settings-model-ready = { $name }: listo para usar
settings-model-delete = Eliminar modelo { $name }
settings-model-deleted = Modelo { $name } eliminado
settings-model-delete-failed = No se pudo eliminar el modelo: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelos de Whisper






settings-providers = Proveedores
settings-provider = Proveedor
settings-identifier = Identificador
settings-name = Nombre
settings-api-flavour = Dialecto de la API
settings-credential-kind = Tipo de credencial
settings-credential-env = Variable de entorno
settings-credential-keyring = Almacén del sistema
settings-credential-none = Ninguna (servicio local)
settings-credential-name = Nombre de la variable o de la entrada del almacén
settings-credential-missing = Falta el nombre de la credencial.
settings-capabilities = Capacidades que cubre
settings-add-provider = Dar de alta el proveedor
settings-edit = Editar
settings-remove = Quitar
settings-remove-confirm = ¿Eliminar el proveedor { $name }?
settings-cancel = Cancelar
settings-remove-yes = Sí, eliminar
settings-remove-no = No
settings-move-up = Subir
settings-move-down = Bajar
settings-add-to-chain = Añadir a la cadena
settings-no-chain = Sin cadena: nadie la atiende todavía
settings-ready = Listo
settings-unavailable = No disponible: { $reason }
settings-status = Estado de la configuración
settings-saved = Configuración guardada.
settings-provider-saved = Proveedor guardado.
settings-provider-removed = Proveedor quitado.
# El alta deja el formulario vacio para el siguiente: se dice que el proveedor quedo dado de
# alta y que el formulario esta limpio, porque el usuario tiene que saber que puede seguir.
settings-provider-added-cleared = Proveedor { $id } anadido. Formulario limpio.
# El descubrimiento va pegado al alta: el proveedor se guarda primero y esto cuenta
# despues como va. El motivo de un fallo viaja en { $reason }, ya en palabras.
settings-discovery-started = Descubriendo las capacidades de los modelos...
settings-discovery-done = { $models } modelos, { $confirmed } con alguna capacidad confirmada.
settings-discovery-failed = El proveedor se guardo, pero no se pudieron descubrir sus capacidades: { $reason }
settings-discovery-no-key = El proveedor se guardo. No hay ninguna clave con la que descubrir sus capacidades.
# ── La cadena por habilidad ────────────────────
# El nombre de una habilidad es su nombre de contrato —speech-to-text+word— y no se traduce:
# es la misma palabra que usa el fichero de configuracion, e inventar un segundo nombre para
# el lector haria que la ventana y el fichero no dijeran lo mismo.
settings-chain-title = Cadena de modelos por habilidad
settings-chain-capability = Habilidad
settings-chain-capability-name = Habilidad de la cadena
settings-chain-add = Anadir un modelo a la cadena de { $capability }
settings-chain-add-empty = No se ha descubierto ningún modelo para esta habilidad. Configura un proveedor en Ctrl+1.
# El boton de anadir esta apagado porque ya esta todo puesto, que es lo contrario de que no
# haya nada descubierto. Por eso tiene su propio mensaje.
settings-chain-add-complete = Ya están en la cadena todos los modelos descubiertos que pueden con esto. Quita uno para cambiarlo.
settings-chain-empty = Todavia no hay ningun modelo en la cadena de { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Subir { $model } de { $provider }, prioridad { $position }
settings-chain-down = Bajar { $model } de { $provider }, prioridad { $position }
settings-chain-remove = Quitar { $model } de { $provider } de la cadena
# Un paso de la cadena puede no nombrar modelo: entonces se usa el del proveedor, y si
# tampoco lo hay, esto es lo que se lee en su lugar.
settings-chain-default-model = modelo por defecto
# El guardado y lo que el servicio hizo con lo guardado. Son tres mensajes enteros y no
# un «Guardado.» al que se le pega una frase: el orden de la oracion cambia de un idioma
# a otro, y pegando trozos se traduce mal sin que nadie lo note.
settings-saved-reloaded = Guardado. El servicio ya usa la configuración nueva (revisión { $revision }).
settings-saved-without-service = Guardado. El servicio no está en marcha; usará esta configuración cuando arranque.
settings-saved-not-applied = Guardado, pero el servicio no la aplicó: { $reason }
# ── La lista de la cadena ────────────────────────
# El nombre accesible de la LISTA y el de cada FILA. Son dos cosas distintas del texto
# visible: el visible puede ser corto, pero el que oye necesita saber que es el modelo,
# de que proveedor y en que prioridad, porque veinte filas seguidas suenan igual.
settings-chain-list-name = Modelos de la cadena de { $capability }
settings-chain-row-accessible = Modelo { $model }, proveedor { $provider }, prioridad { $position }
settings-chain-capability-changed = Habilidad: { $capability }
settings-chain-model-added = { $model } anadido a la cadena de { $capability }
settings-chain-model-removed = { $model } quitado de la cadena
settings-done = Hecho.
# ── Componentes locales ────────────────────
settings-local-components = Componentes locales
settings-local-intro = Todo lo de esta página se descarga en tu propia carpeta. No se instala nada en el sistema.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg hace falta para procesar audio y vídeo. Sin él, la aplicación no puede transcribir archivos de vídeo.
settings-ffmpeg-install = Verificar o instalar FFmpeg
settings-ffmpeg-installed = Instalado en { $path }
settings-ffmpeg-missing = No encontrado
settings-ffmpeg-downloading = Descargando...
settings-ffmpeg-progress = Descargando: { $percent }%
settings-ffmpeg-unpacking = Descomprimiendo...
settings-whisper-engine = Motor de Whisper
settings-whisper-help = El motor no viene incluido. Descárgalo con el botón de abajo, o instala whisper.cpp a mano desde https://github.com/ggml-org/whisper.cpp. La aplicación encuentra whisper-cli sola: en el PATH, junto a la aplicación o donde ya estuviera configurado.
settings-whisper-download = Verificar o descargar whisper.cpp
settings-models = Modelos GGML
settings-model-download = Descargar
settings-model-cached = En caché
settings-model-downloading = Descargando...
settings-tree-announce = Árbol de secciones: { $section }
settings-tree-focus-failed = No se pudo llevar el foco al árbol de secciones.
settings-method-title = Cómo instalarlo
settings-method-ask = Elige el método de instalación:
settings-method-download = Descarga directa
settings-method-install = Instalar
settings-method-none = Ninguna herramienta instalada sabe hacerlo sola.
settings-method-failed = { $method } no pudo instalarlo: { $reason }. Se intentó: { $command }
settings-path-added = Carpeta añadida al PATH: { $path } (entradas { $before } → { $after }).
settings-path-already = La carpeta { $path } ya estaba en el PATH ({ $before } entradas).
settings-path-restart = Reinicia la sesión para que lo vean los programas que ya están abiertos.
settings-path-failed = No se pudo añadir { $path } al PATH: { $reason }
settings-model-no-engine = Los modelos viven en la carpeta models del motor de whisper.cpp, así que primero hace falta el motor: usa el botón de arriba.

# El diálogo que pregunta el idioma del audio antes de transcribir. Existe porque el
# idioma del audio no tiene por qué ser el de la interfaz: la misma persona subtitula
# material en varios idiomas.
transcribe-dialog-title = Transcribir el medio
transcribe-dialog-language = Idioma del audio
transcribe-action = Transcribir
cancel = Cancelar
