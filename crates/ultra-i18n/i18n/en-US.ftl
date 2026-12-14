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
status-mark-snapped = Cut moved to the nearest word: { $time }
status-mark-snapped-start = Start marked at { $time } (word edge)
status-mark-snapped-end = End marked at { $time } (word edge)
status-word-no-fallback = Word-level transcription has no external fallback. If Groq is unavailable, transcription without word timings will be used.
status-mark-end = End marked at { $time }.
status-transcribing = Transcribing — this can take a while for longer files...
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

status-exported-without-words = Word-level marks are not saved in the { $format } format.

# ── Errores ──────────────────────────────────────────────────────────────────
error-whisper-not-found = Whisper not found. Install it with: pip install openai-whisper (requires Python + ffmpeg).
error-whisper-start = Failed to start Whisper process.
error-whisper-no-output = Whisper finished but produced no .srt file.
error-open-media = Could not open the file: { $error }

# ── Barra de herramientas ────────────────────────────────────────────────────
toolbar-open-media = Open Media...
toolbar-open-media-help = Open media file
toolbar-transcribe = Transcribe media
toolbar-transcribe-help = Transcribe the media file
toolbar-import-subtitles = Import subtitles
toolbar-import-subtitles-help = Import a subtitle file
toolbar-export-subtitles = Export subtitles
toolbar-export-subtitles-help = Export the subtitles to a file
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
caption-row-label = { $number } of { $total }: { $start } to { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Empty line
list-line-shortened = { $text }…

words-show = Show words
words-hide = Hide words
words-count = { $count } words
words-line = { $text } ({ $start }–{ $end })
words-announce = Words of line { $number }: { $words }
words-hidden = Words hidden
words-none = This line has no words.

frame-label = Video frame
frame-label-state = { $label }: { $state }
frame-previous = Previous frame
frame-next = Next frame
frame-position = Frame { $number }, { $time }
frame-playing = playing
frame-paused = paused, at { $time }

timeline-label = Playback position
timeline-position = { $position } of { $duration }
timeline-position-only = Position { $position }

frame-describe = Describe the frame
frame-description = Frame at { $time }: { $description }
frame-no-vision = No vision provider is configured.
status-describing = Describing the frame...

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
dialog-filter-subtitles = Subtitle files
dialog-filter-all = All files
dialog-format = Format
dialog-save-as = Save as { $format }

# ── Acerca de ────────────────────────────────────────────────────────────────
about = About
about-window-title = About Ultra Captions
about-close = Close about dialog
close = Close
about-created-by = Created by Demir Ajvazi
about-version = Version 0.1 (early skeleton)
about-description = An accessible subtitle and caption editor: automatic transcription with Whisper and timing set from the keyboard. Part of the Ultra family of accessible programs.
about-copyright = © 2026 Demir Ajvazi
about-license = Licence: GPL-3.0

# ── Idiomas y temas ──────────────────────────────────────────────────────────
language-announce = Language: { $language }
language-switch = Switch the interface to { $language }
status-label = Status

# ── Apoyo al proyecto ────────────────────────────────────────────────────────
support-title = How to support this project
support-open-kofi = Open Ko-fi
support-open-sponsors = Open GitHub Sponsors
support-copy-account = Copy bank account number
support-intro = { $app } is free and will stay free. If it helps you and you would like to support its development, here are three ways. Your support goes to the whole Ultra family of apps, not just this one.
support-kofi = 1. BY CARD ON KO-FI (no account needed — easiest)
    https://ko-fi.com/ultracreativesuite
    Press "Open Ko-fi", type an amount, press "Donate" and pay with your card (Visa or Mastercard, credit or debit) or PayPal. You don't need an account.
support-sponsors = 2. GITHUB SPONSORS (monthly or one-time)
    https://github.com/sponsors/demirajvazi10-max
    For people who have a GitHub account (or want one — it's free). Paid with an ordinary payment card, no PayPal needed. Press "Open GitHub Sponsors", sign in, choose a monthly amount or a one-time payment, enter your card details and confirm (your bank may ask you to confirm in its app or with an SMS code). Monthly support can be cancelled at any time in your GitHub settings (Settings > Billing and licensing).
support-bank = 3. BANK TRANSFER FROM SERBIA
    Recipient: Demir Ajvazi
    Account: 265-0000006185877-28
    Bank: Raiffeisen banka
    Purpose: Donation for Ultra apps
    Meant for domestic transfers; international (SWIFT) transfers usually cost more in fees than a small donation is worth, so from abroad Ko-fi is the better choice.
support-thanks = You can also help for free: tell others about the app, report problems, or give the project a star on GitHub. Thank you!
status-account-copied = Account number copied: { $account }

# ── Proveedores de IA (Fase 4) ───────────────────────────────────────────────
settings-title = AI providers
settings-base-url = Base URL
settings-api-key = API key
settings-test-connection = Test connection
settings-testing = Testing the connection...
settings-test-done = Completed
settings-test-failed = Failed
settings-connection-ok = Connection successful. Available models: { $count }
settings-connection-error = Error: { $reason }
settings-api-key-from-env = Using the environment variable { $name }
settings-api-key-save = Save in the keyring
settings-api-key-forget = Delete from the keyring
settings-api-key-stored = Saved in the keyring
settings-api-key-add = Add key
settings-api-key-manage = Manage key
settings-api-key-create = Create
settings-api-key-replace = Replace
settings-api-key-close = Close
settings-api-key-dialog-title = API key
settings-api-key-target-env = The environment variable { $name } will be created
settings-api-key-target-store = It will be saved in the system store as { $name }
settings-api-key-present = There is already a key in { $where }
settings-api-key-absent = There is no key in { $where }
settings-api-key-needs-name = Give the credential a name first
settings-api-key-deleted = Key deleted
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = This provider does not use a key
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
# ── Ventana de configuración del servicio de IA ─────────────────────────────
# Son las cadenas de @@ultra-ai-settings@@, que es un programa aparte: aquí van las que
# necesita su ventana, para que el idioma elegido cambie TODA la ventana y no solo el
# botón de guardar.
# Los títulos de las tres secciones, numerados: el número no es decorativo, es lo que el lector
# anuncia al ciclar entre secciones con F6, y lo que dice cuántas hay.
settings-section-new = 1. Add a provider
settings-section-providers = 2. Configured providers
# La tercera sección: las cadenas por capacidad.
settings-section-chains = 3. Provider chains
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3. Lleva el título dentro porque el
# número ya va en el título, y repetirlo aquí lo diría dos veces.
settings-section-announce = Section: { $section }
# Lo que se anuncia al entrar en una fila con las flechas. Forma de rótulo y no frase compuesta:
# el nombre va entre paréntesis con su posición, y así no hay concordancia que ajustar en ningún
# idioma. Tres huecos, uno por valor.
settings-row-position = { $name } ({ $position } of { $total })
# El estado del botón de alta, que va **en su nombre accesible** además de estar habilitado o no:
# un botón apagado sin decir por qué deja al usuario pulsando sin saber qué falta.
settings-add-ready = available
settings-add-pending = complete the required fields first
# El selector de modelos y su estado. El estado lleva el nombre dentro porque el desplegable ya
# está encima: decir solo «pendiente» no diría de qué.
settings-model-selector = Whisper model
settings-model-pending = { $name }: pending download
settings-model-downloading-name = { $name }: downloading... { $percent } %
settings-model-ready = { $name }: ready to use
settings-model-delete = Delete model { $name }
settings-model-deleted = Model { $name } deleted
settings-model-delete-failed = Could not delete the model: { $reason }
# Los títulos numerados de las dos secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper models
settings-providers = Providers
settings-provider = Provider
settings-identifier = Identifier
settings-name = Name
settings-api-flavour = API dialect
settings-credential-kind = Credential type
settings-credential-env = Environment variable
settings-credential-keyring = System keyring
settings-credential-none = None (local service)
settings-credential-name = Variable or keyring entry name
settings-credential-missing = The credential name is missing.
settings-capabilities = Capabilities
settings-add-provider = Add provider
settings-edit = Edit
settings-remove = Remove
settings-remove-confirm = Delete the provider { $name }?
settings-cancel = Cancel
settings-remove-yes = Yes, delete
settings-remove-no = No
settings-move-up = Move up
settings-move-down = Move down
settings-add-to-chain = Add to chain
settings-no-chain = No chain: nobody serves it yet
settings-ready = Ready
settings-unavailable = Not available: { $reason }
settings-status = Configuration status
settings-saved = Configuration saved.
settings-provider-saved = Provider saved.
settings-provider-removed = Provider removed.
# El alta deja el formulario vacio para el siguiente: se dice que el proveedor quedo dado de
# alta y que el formulario esta limpio, porque el usuario tiene que saber que puede seguir.
settings-provider-added-cleared = Provider { $id } added. Form cleared.
# El descubrimiento va pegado al alta: el proveedor se guarda primero y esto cuenta
# despues como va. El motivo de un fallo viaja en { $reason }, ya en palabras.
settings-discovery-started = Discovering model capabilities...
settings-discovery-done = { $models } models, { $confirmed } with a confirmed capability.
settings-discovery-failed = Provider saved, but its capabilities could not be discovered: { $reason }
settings-discovery-no-key = Provider saved. There is no key to discover its capabilities with.
# ── The chain by skill ────────────────────
# The name of a skill is its contract name —speech-to-text+word— and is not translated: it
# is the same word the configuration file uses, and inventing a second name for the reader
# would make the window and the file disagree.
settings-chain-title = Model chain by skill
settings-chain-capability = Skill
settings-chain-capability-name = Chain skill
settings-chain-add = Add a model to the { $capability } chain
settings-chain-add-empty = No models have been discovered for this skill. Set up a provider in Ctrl+1.
# The add button is off because everything is already in, which is the opposite of nothing
# having been discovered. That is why it has its own message.
settings-chain-add-complete = Every discovered model that can do this is already in the chain. Remove one to change it.
settings-chain-empty = No model in the { $capability } chain yet.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Move { $model } of { $provider } up, priority { $position }
settings-chain-down = Move { $model } of { $provider } down, priority { $position }
settings-chain-remove = Remove { $model } of { $provider } from the chain
# Un paso de la cadena puede no nombrar modelo: entonces se usa el del proveedor, y si
# tampoco lo hay, esto es lo que se lee en su lugar.
settings-chain-default-model = default model
# El guardado y lo que el servicio hizo con lo guardado. Son tres mensajes enteros y no
# un «Guardado.» al que se le pega una frase: el orden de la oracion cambia de un idioma
# a otro, y pegando trozos se traduce mal sin que nadie lo note.
settings-saved-reloaded = Saved. The service is already using the new configuration (revision { $revision }).
settings-saved-without-service = Saved. The service is not running; it will use this configuration when it starts.
settings-saved-not-applied = Saved, but the service did not apply it: { $reason }
# ── The chain list ────────────────────────
# El nombre accesible de la LISTA y el de cada FILA. Son dos cosas distintas del texto
# visible: el visible puede ser corto, pero el que oye necesita saber que es el modelo,
# de que proveedor y en que prioridad, porque veinte filas seguidas suenan igual.
settings-chain-list-name = Models in the { $capability } chain
settings-chain-row-accessible = Model { $model }, provider { $provider }, priority { $position }
settings-chain-capability-changed = Skill: { $capability }
settings-chain-model-added = { $model } added to the { $capability } chain
settings-chain-model-removed = { $model } removed from the chain
settings-done = Done.
# ── Componentes locales ────────────────────
settings-local-components = Local components
settings-local-intro = Everything on this page is downloaded to your own folder. Nothing is installed system-wide.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is needed to process audio and video. Without it, the application cannot transcribe video files.
settings-ffmpeg-install = Check or install FFmpeg
settings-ffmpeg-installed = Installed at { $path }
settings-ffmpeg-missing = Not found
settings-ffmpeg-downloading = Downloading...
settings-ffmpeg-progress = Downloading: { $percent }%
settings-ffmpeg-unpacking = Unpacking...
settings-whisper-engine = Whisper engine
settings-whisper-path = Path to the executable
settings-whisper-browse = Browse...
settings-whisper-help = The engine is not included. Install whisper.cpp from your distribution's package or from its releases page, then choose the executable here.
settings-models = GGML models
settings-model-download = Download
settings-model-cached = In cache
settings-model-downloading = Downloading...

# The dialog that asks for the audio language before transcribing. It exists because the
# audio language need not match the interface language: the same person subtitles
# material in several languages.
transcribe-dialog-title = Transcribe the media
transcribe-dialog-language = Audio language
transcribe-action = Transcribe
cancel = Cancel
