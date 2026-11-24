# Ultra Captions — English.
#
# Este es el idioma de origen: todo mensaje existe aquí antes que en ningún
# otro sitio. Los identificadores son estables; renombrarlos invalida las
# traducciones que ya existan.

app-name = Ultra Captions
app-description = An accessible subtitle/caption editor, combining local Whisper auto-transcription with manual keyboard-driven timing. Part of the Ultra suite of accessible software.

# ── Estado y anuncios ────────────────────────────────────────────────────────
status-ready = Ready.
status-loaded = Loaded: { $file }
status-mark-start = Start marked at { $time }.
status-mark-end = End marked at { $time }.
status-transcribing = Transcribing with Whisper — this can take a while for longer files...
status-transcription-failed = Transcription failed: { $error }

# En los mensajes con recuento, `$count` elige la forma del plural y
# `$count_text` es el número ya formateado por ICU4X, que es el que se escribe.
status-transcription-done = { $count ->
    [one] Transcription complete: { $count_text } line. Review and adjust timing as needed.
   *[other] Transcription complete: { $count_text } lines. Review and adjust timing as needed.
  }

status-imported = { $count ->
    [one] Imported { $count_text } line from { $file }.
   *[other] Imported { $count_text } lines from { $file }.
  }

status-exported = { $count ->
    [one] Exported { $count_text } line to { $file }.
   *[other] Exported { $count_text } lines to { $file }.
  }

# ── Errores ──────────────────────────────────────────────────────────────────
error-whisper-not-found = Whisper not found. Install it with: pip install openai-whisper (requires Python + ffmpeg).
error-whisper-start = Failed to start Whisper process.
error-whisper-no-output = Whisper finished but produced no .srt file.
error-open-media = Could not open the file: { $error }

# ── Barra de herramientas ────────────────────────────────────────────────────
toolbar-open-media = Open Media...
toolbar-open-media-help = Open media file
toolbar-transcribe = Transcribe with Whisper
toolbar-transcribe-help = Transcribe media with Whisper
toolbar-import-srt = Import .srt
toolbar-import-srt-help = Import SRT file
toolbar-export-srt = Export .srt
toolbar-export-srt-help = Export SRT file
toolbar-new-line = New Line (Ctrl+N)
toolbar-new-line-help = Add new caption line
toolbar-delete-line = Delete Line
toolbar-delete-line-help = Delete selected caption line

# ── Lista de líneas ──────────────────────────────────────────────────────────
list-captions = Caption lines
column-start = Start
column-end = End
column-text = Text

# Etiqueta de una fila para el lector de pantalla: principio, fin y texto en un
# solo anuncio, sin tener que recorrer columnas.
caption-row-label = { $start } to { $end }: { $text }

# ── Panel de detalle ─────────────────────────────────────────────────────────
detail-selected-line = Selected line
detail-text-label = Text:
detail-text-help = Caption text for selected line
detail-start-label = Start:
detail-end-label = End:

# ── Medición manual de tiempos ───────────────────────────────────────────────
mark-start = Mark Start at current position ( [ )
mark-start-help = Mark start time at current playback position
mark-end = Mark End at current position ( ] )
mark-end-help = Mark end time at current playback position

# ── Reproducción ─────────────────────────────────────────────────────────────
play-pause = Play / Pause (Space)
play-pause-help = Play or pause playback
playback-position = Playback position

# ── Diálogos de fichero ──────────────────────────────────────────────────────
# Solo el texto visible: las listas de extensiones son código, no traducción.
dialog-filter-media = Media files
dialog-filter-srt = SubRip subtitle
dialog-filter-all = All files

# ── Acerca de ────────────────────────────────────────────────────────────────
about = About
about-window-title = About Ultra Captions
about-close = Close about dialog
about-created-by = Created by Demir Ajvazi
about-version = Version 0.1 (early skeleton)

# ── Idiomas y temas ──────────────────────────────────────────────────────────
theme-label = Theme:
theme-selector = Theme selector
theme-light = Light
theme-dark = Dark
theme-high-contrast = High Contrast
language-announce = Language: { $language }
language-switch = Switch the interface to { $language }
status-label = Status

# ── Apoyo al proyecto ────────────────────────────────────────────────────────
support-title = How to support this project

# ── Proveedores de IA (Fase 4) ───────────────────────────────────────────────
settings-title = AI providers
settings-base-url = Base URL
settings-api-key = API key
settings-model = Model
settings-provider-local-whisper = Local Whisper (no key needed)
settings-save = Save settings
settings-hint = Leave the address empty to use local Whisper.
status-settings-saved = Settings saved.
status-line-count = { $count ->
    [one] { $count_text } caption line
   *[other] { $count_text } caption lines
}
error-missing-key = A remote provider needs an API key.
error-settings = Could not save the settings: { $error }
error-no-media = No media file is open.

# ── Medios (Fase 3) ──────────────────────────────────────────────────────────
media-info = Media information for { $file }
media-duration = Duration: { $duration }
media-no-duration = Duration: unknown
media-audio = Audio: { $channels } channels at { $rate } Hz
media-no-audio = No audio track
media-has-video = Video track: present
media-no-video = Video track: absent
