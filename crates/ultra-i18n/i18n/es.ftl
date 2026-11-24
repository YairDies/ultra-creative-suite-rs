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
status-mark-end = Fin marcado en { $time }.
status-transcribing = Transcribiendo con Whisper: en archivos largos esto puede tardar...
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

# ── Errores ──────────────────────────────────────────────────────────────────
error-whisper-not-found = No se encontró Whisper. Instálalo con: pip install openai-whisper (requiere Python y ffmpeg).
error-whisper-start = No se pudo iniciar el proceso de Whisper.
error-whisper-no-output = Whisper terminó pero no generó ningún archivo .srt.
error-open-media = No se pudo abrir el archivo: { $error }

# ── Barra de herramientas ────────────────────────────────────────────────────
toolbar-open-media = Abrir medio...
toolbar-open-media-help = Abrir un archivo de medios
toolbar-transcribe = Transcribir con Whisper
toolbar-transcribe-help = Transcribir el medio con Whisper
toolbar-import-srt = Importar .srt
toolbar-import-srt-help = Importar un archivo SRT
toolbar-export-srt = Exportar .srt
toolbar-export-srt-help = Exportar un archivo SRT
toolbar-new-line = Nueva línea (Ctrl+N)
toolbar-new-line-help = Añadir una nueva línea de subtítulo
toolbar-delete-line = Borrar línea
toolbar-delete-line-help = Borrar la línea de subtítulo seleccionada

# ── Lista de líneas ──────────────────────────────────────────────────────────
list-captions = Líneas de subtítulo
column-start = Inicio
column-end = Fin
column-text = Texto
caption-row-label = { $start } a { $end }: { $text }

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
dialog-filter-srt = Subtítulo SubRip
dialog-filter-all = Todos los archivos

# ── Acerca de ────────────────────────────────────────────────────────────────
about = Acerca de
about-window-title = Acerca de Ultra Captions
about-close = Cerrar el diálogo Acerca de
about-created-by = Creado por Demir Ajvazi
about-version = Versión 0.1 (esqueleto inicial)

# ── Idiomas y temas ──────────────────────────────────────────────────────────
theme-label = Tema:
theme-selector = Selector de tema
theme-light = Clara
theme-dark = Oscura
theme-high-contrast = Alto contraste
language-announce = Idioma: { $language }
language-switch = Cambiar la interfaz a { $language }
status-label = Estado

# ── Apoyo al proyecto ────────────────────────────────────────────────────────
support-title = Cómo apoyar este proyecto

# ── Proveedores de IA (Fase 4) ───────────────────────────────────────────────
settings-title = Proveedores de IA
settings-base-url = URL base
settings-api-key = Clave de API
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
