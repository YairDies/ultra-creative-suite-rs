# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Catalan (ca).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en catalán (CLDR: one, other).

app-name = Ultra Captions
app-description = Un editor de subtítols accessible que combina la transcripció automàtica amb Whisper local i l'ajust dels temps amb el teclat. Forma part de la família Ultra de programari accessible.

status-ready = A punt.
status-loaded = Carregat: { $file }
status-mark-start = Inici marcat a { $time }.
status-mark-snapped = El tall s'ha mogut a la paraula més propera: { $time }
status-mark-snapped-start = Inici marcat a { $time } (vora de paraula)
status-mark-snapped-end = Final marcat a { $time } (vora de paraula)
status-word-no-fallback = La transcripció per paraules no té cap alternativa externa. Si Groq no està disponible, es farà servir la transcripció sense temps de paraula.
status-mark-end = Final marcat a { $time }.
status-transcribing = Transcripció: això pot trigar una estona per a fitxers més llargs...
status-transcription-failed = La transcripció ha fallat: { $error }

status-transcription-done = { $count ->
    [one] Transcripció completada: { $count_text } línia. Revisa i ajusta els temps si cal.
   *[other] Transcripció completada: { $count_text } línies. Revisa i ajusta els temps si cal.
}

status-imported = { $count ->
    [one] { $count_text } línia importada de { $file }.
   *[other] { $count_text } línies importades de { $file }.
}

status-exported = { $count ->
    [one] { $count_text } línia exportada a { $file }.
   *[other] { $count_text } línies exportades a { $file }.
}

status-exported-without-words = Les marques de nivell de paraula no es guarden en el format { $format }.



error-whisper-not-found = No s'ha trobat el motor de xiuxiueig. Es pot descarregar des de la finestra de configuració, a Components locals; això és whisper.cpp, no la versió de Python. Pàgina del projecte: https://github.com/ggml-org/whisper.cpp
error-whisper-start = No s'ha pogut iniciar el procés del Whisper.
error-whisper-no-output = El Whisper ha acabat però no ha creat cap fitxer .srt.
error-open-media = No s'ha pogut obrir el fitxer: { $error }

toolbar-open-media = Obre mitjans...
toolbar-open-media-help = Obre un fitxer multimèdia
toolbar-transcribe = Transcriure els mitjans
toolbar-transcribe-help = Transcriviu el fitxer multimèdia
toolbar-import-subtitles = Importa subtítols
toolbar-import-subtitles-help = Importa un fitxer de subtítols
toolbar-export-subtitles = Exporta subtítols
toolbar-export-subtitles-help = Exporta els subtítols a un fitxer
toolbar-new-line = Línia nova (Ctrl+N)
toolbar-new-line-help = Afegeix una línia de subtítol nova
toolbar-delete-line = Elimina la línia
toolbar-delete-line-help = Elimina la línia de subtítol seleccionada

list-captions = Línies de subtítol
column-start = Inici
column-end = Final
column-text = Text

caption-row-label = { $number } de { $total }: { $start } a { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } de { $total }: { $start } – { $end } { $text }
list-empty-line = Línia buida
list-line-shortened = { $text }…

words-show = Mostra paraules
words-hide = Amaga paraules
words-count = { $count } paraules
words-line = { $text } ({ $start }–{ $end })
words-announce = Paraules de la línia { $number }: { $words }
words-hidden = Paraules amagades
words-none = Aquesta línia no té paraules.

frame-label = Fotograma de vídeo
frame-label-state = { $label }: { $state }
frame-previous = Fotograma anterior
frame-next = Fotograma següent
frame-position = Fotograma { $number }, a les { $time }
frame-playing = S'està reproduint el vídeo
frame-paused = El vídeo està en pausa a { $time }

timeline-label = Posició de reproducció
timeline-position = { $position } de { $duration }
timeline-position-only = Posició { $position }

frame-describe = Descriu el fotograma
frame-description = Fotograma a { $time }: { $description }
section-media = Mitjans de comunicació
section-frame = Marc
section-edit = Edició
section-translation = Traducció
translation-language = Idioma objectiu: { $language }
translation-tone = To: { $tone }
translation-tone-formal = Formal
translation-tone-informal = Informal
translation-tone-neutral = Neutre
translation-tone-tecnico = Tècnic
translation-tone-literario = Literària
translation-glossary = Glossari de termes, un per línia, com a terme: traducció
translation-requirements = Requisits personalitzats per a la traducció
translation-button = Tradueix totes les línies al { $language }
translation-progress = Progrés de la traducció
translation-progress-text = Traduint, lot { $done } de { $total }
translation-empty = Encara no hi ha línies per traduir.
status-translating = S'està traduint...
status-translation-done = Traducció acabada: { $translated } línies traduïdes, { $failed } fallides.
status-translation-failed = La traducció ha fallat: { $error }
status-no-translation-route = No hi ha models de traducció configurats. Configureu-los a Configuració, secció 3.
list-row-translation-failed = { $text } (sense traduir)
frame-hint = { $frame }. Fletxes: mou un fotograma. Control D: descriu-ho.
frame-no-vision = No hi ha cap proveïdor de visió configurat.
status-focus-failed = El focus no es va traslladar a aquesta secció.
status-describing = Descrivint el marc...

detail-selected-line = Línia seleccionada
detail-text-label = Text:
detail-text-help = Text del subtítol de la línia seleccionada
detail-start-label = Inici:
detail-end-label = Final:

mark-start = Marca l'inici a la posició actual ( [ )
mark-start-help = Marca el temps d'inici a la posició de reproducció actual
mark-end = Marca el final a la posició actual ( ] )
mark-end-help = Marca el temps final a la posició de reproducció actual

play-pause = Reprodueix / Pausa (Espai)
play-pause-help = Reprodueix o posa en pausa
playback-position = Posició de reproducció

dialog-filter-media = Fitxers multimèdia
dialog-filter-subtitles = Fitxers de subtítols
dialog-filter-all = Tots els fitxers
dialog-format = Format
dialog-save-as = Desa com a { $format }

close = Tanca

language-announce = Llengua: { $language }
language-switch = Canvia la interfície a { $language }
menu-settings = Configuració
menu-interface-language = Idioma de la interfície: { $language }
menu-bar-name = Menú de configuració
status-label = Estat

settings-title = Proveïdors d'IA
settings-base-url = URL base
settings-api-key = Clau d'API
settings-test-connection = Prova la connexió
settings-testing = S'està provant la connexió...
settings-test-done = Completat
settings-test-failed = Ha fallat
settings-connection-ok = Connexió correcta. Models disponibles: { $count }
settings-connection-error = Error: { $reason }
settings-api-key-from-env = S'usa la variable d'entorn { $name }
settings-api-key-save = Desa a l'anell de claus del sistema
settings-api-key-forget = Elimina de l'anell de claus del sistema
settings-api-key-stored = Desat a l'anell de claus del sistema
settings-model = Model
settings-provider-local-whisper = Whisper local (no cal cap clau)
settings-save = Desa la configuració
settings-hint = Deixa l'adreça buida per fer servir el Whisper local.
status-settings-saved = Configuració desada.
status-line-count = { $count ->
    [one] { $count_text } línia de subtítol
   *[other] { $count_text } línies de subtítol
}
error-missing-key = Un proveïdor remot necessita una clau d'API.
error-settings = No s'ha pogut desar la configuració: { $error }
error-no-media = No hi ha cap fitxer multimèdia obert.

media-info = Informació del mitjà { $file }
media-duration = Durada: { $duration }
media-no-duration = Durada: desconeguda
media-audio = Àudio: { $channels } canals a { $rate } Hz
media-no-audio = Sense pista d'àudio
media-has-video = Pista de vídeo: present
media-no-video = Pista de vídeo: absent

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Afegeix un proveïdor
settings-section-providers = 2. Proveïdors configurats
settings-section-chains = 3. Cadenes de proveïdors
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Secció: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } de { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponible
settings-add-pending = completa abans els camps obligatoris
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: pendent de baixar
settings-model-downloading-name = { $name }: s'està baixant... { $percent } %
settings-model-ready = { $name }: llest per usar
settings-model-delete = Elimina el model { $name }
settings-model-deleted = Model { $name } eliminat
settings-model-delete-failed = No s'ha pogut eliminar el model: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Models Whisper






settings-providers = Proveïdors
settings-provider = Proveïdor
settings-identifier = Identificador
settings-name = Nom
settings-api-flavour = Dialecte de l'API
settings-credential-kind = Tipus de credencial
settings-credential-env = Variable d'entorn
settings-credential-keyring = Anell de claus del sistema
settings-credential-none = Cap (servei local)
settings-credential-name = Nom de la variable o de l'entrada de l'anell de claus
settings-credential-missing = Falta el nom de la credencial.
settings-capabilities = Capacitats
settings-add-provider = Afegeix un proveïdor
settings-edit = Edita
settings-remove = Elimina
settings-remove-confirm = Eliminar el proveïdor { $name }?
settings-cancel = Cancel·la
settings-remove-yes = Sí, elimina
settings-remove-no = No
settings-move-up = Mou cap amunt
settings-move-down = Mou cap avall
settings-add-to-chain = Afegeix a la cadena
settings-no-chain = Sense cadena: encara no la serveix ningú
settings-ready = A punt
settings-unavailable = No disponible: { $reason }
settings-status = Estat de la configuració
settings-saved = Configuració desada.
settings-provider-saved = Proveïdor desat.
settings-provider-removed = Proveïdor eliminat.
settings-done = Fet.
# ── Componentes locales ────────────────────
settings-local-components = Components locals
settings-local-intro = Tot el que hi ha en aquesta pàgina es descarrega a la vostra carpeta. No s'instal·la res al sistema.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Cal FFmpeg per processar àudio i vídeo. Sense ell, l'aplicació no pot transcriure fitxers de vídeo.
settings-ffmpeg-install = Comprova o instal·la FFmpeg
settings-ffmpeg-installed = Instal·lat a { $path }
settings-ffmpeg-missing = No s'ha trobat
settings-ffmpeg-downloading = S'està baixant...
settings-ffmpeg-progress = S'està baixant: { $percent } %
settings-ffmpeg-unpacking = S'està descomprimint...
settings-whisper-engine = Motor de Whisper
settings-whisper-help = El motor no està inclòs. Baixeu-lo amb el botó següent o instal·leu whisper.cpp a mà des de https://github.com/ggml-org/whisper.cpp. L'aplicació troba whisper-cli per si mateixa: al PATH, al costat de l'aplicació o on ja estava configurada.
settings-whisper-download = Comproveu o descarregueu whisper.cpp
settings-models = Models GGML
settings-model-download = Baixa
settings-model-cached = A la memòria cau
settings-model-downloading = S'està baixant...
settings-tree-announce = Arbre de seccions: { $section }
settings-tree-focus-failed = No s'ha pogut moure el focus a l'arbre de seccions.
settings-method-title = Com instal·lar-lo
settings-method-ask = Trieu el mètode d'instal·lació:
settings-method-download = Descàrrega directa
settings-method-install = Instal·lar
settings-method-none = Cap eina instal·lada sap com fer-ho per si sola.
settings-method-failed = { $method } no l'ha pogut instal·lar: { $reason }. S'ha provat: { $command }
settings-path-added = Carpeta afegida al PATH: { $path } ({ $before } -> { $after } entrades).
settings-path-already = La carpeta { $path } ja estava al PATH (entrades { $before }).
settings-path-restart = Tanqueu la sessió i torneu a entrar perquè els programes que ja estan oberts ho vegin.
settings-path-failed = No s'ha pogut afegir { $path } al PATH: { $reason }
settings-model-no-engine = Els models viuen a la carpeta models del motor whisper.cpp, de manera que el motor és el primer: feu servir el botó de dalt.
settings-discovery-started = Descobrint les capacitats del model...
settings-discovery-done = Models { $models }, { $confirmed } amb una capacitat confirmada.
settings-discovery-failed = S'ha desat el proveïdor, però no s'han pogut descobrir les seves capacitats: { $reason }
settings-discovery-no-key = S'ha desat el proveïdor. No hi ha cap clau per descobrir les seves capacitats.
settings-chain-title = Model de cadena per habilitat
settings-chain-capability = Habilitat
settings-chain-capability-name = Habilitat en cadena
settings-chain-add = Afegiu un model a la cadena { $capability }
settings-chain-add-empty = No s'han descobert models per a aquesta habilitat. Configureu un proveïdor amb Ctrl+1.
settings-chain-empty = Encara no hi ha cap model a la cadena { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mou { $model } de { $provider } cap amunt, prioritat { $position }
settings-chain-down = Mou { $model } de { $provider } cap avall, prioritat { $position }
settings-chain-remove = Traieu { $model } de { $provider } de la cadena
settings-chain-capability-changed = Habilitat: { $capability }
settings-chain-model-added = { $model } afegit a la cadena { $capability }
settings-chain-model-removed = { $model } eliminat de la cadena
settings-chain-default-model = m
settings-provider-added-cleared = S'ha afegit el proveïdor { $id }. Formulari esborrat.
settings-chain-list-name = Models de la cadena { $capability }.
settings-chain-row-accessible = Model { $model }, proveïdor { $provider }, prioritat { $position }
settings-saved-reloaded = Desat. El servei ja està utilitzant la nova configuració (revisió { $revision }).
settings-saved-without-service = Desat. El servei no s'està executant; utilitzarà aquesta configuració quan s'iniciï.
settings-saved-not-applied = S'ha desat, però el servei no l'ha aplicat: { $reason }
settings-chain-add-complete = Tots els models descoberts que poden fer-ho ja estan a la cadena. Traieu-ne un per canviar-lo.
transcribe-dialog-title = Transcriure els mitjans
transcribe-dialog-language = Idioma d'àudio
transcribe-action = Transcriure
cancel = Cancel·la
settings-api-key-add = Afegeix clau
settings-api-key-manage = Gestiona la clau
settings-api-key-create = Crear
settings-api-key-replace = Substituïu
settings-api-key-close = Tancar
settings-api-key-dialog-title = Clau de l'API
settings-api-key-target-env = Es crearà la variable d'entorn { $name }
settings-api-key-target-store = Es desarà a la botiga del sistema com a { $name }
settings-api-key-present = Ja hi ha una clau a { $where }
settings-api-key-absent = No hi ha cap clau a { $where }
settings-api-key-needs-name = Doneu primer un nom a la credencial
settings-api-key-deleted = S'ha suprimit la clau
settings-api-key-restart = Reinicieu el servei perquè el vegi
settings-api-key-not-needed = Aquest proveïdor no utilitza cap clau
