# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Welsh (cy).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# REVISIÓN NATIVA RECOMENDADA: la terminología de interfaz es la mejor que pude sostener, y el
# galés es la lengua con más categorías de plural del proyecto.
#
# Las SEIS formas del galés (zero/one/two/few/many/other) están escritas, y las seis dicen lo
# mismo a propósito: el galés usa el SINGULAR del sustantivo detrás de un numeral, así que
# «1 llinell», «2 llinell», «3 llinell», «6 llinell», «11 llinell» —el plural «llinellau» se
# emplea cuando no hay número delante, y en estos mensajes siempre lo hay—. Escribirlas igual no
# es descuido: es lo que pide la gramática, y así queda dicho aquí para quien lo lea.

app-name = Ultra Captions
app-description = Golygydd is-deitlau hygyrch sy'n cyfuno trawsgrifio awtomatig â Whisper lleol a gosod amser o'r bysellfwrdd. Rhan o deulu Ultra o feddalwedd hygyrch.

status-ready = Barod.
status-loaded = Wedi llwytho: { $file }
status-mark-start = Dechrau wedi'i nodi am { $time }.
status-mark-snapped = Symudwyd y toriad i'r gair agosaf: { $time }
status-mark-snapped-start = Cychwyn wedi'i nodi yn { $time } (ymyl gair)
status-mark-snapped-end = Diwedd wedi'i nodi yn { $time } (ymyl gair)
status-word-no-fallback = Nid oes gan drawsgrifiad ar lefel gair unrhyw ddewis allanol. Os nad yw Groq ar gael, defnyddir trawsgrifiad heb amserau geiriau.
status-mark-end = Diwedd wedi'i nodi am { $time }.
status-transcribing = Trawsgrifio - gall hyn gymryd amser i ffeiliau hirach...
status-transcription-failed = Methodd y trawsgrifio: { $error }

status-transcription-done = { $count ->
    [zero] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
    [one] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
    [two] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
    [few] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
    [many] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
   *[other] Trawsgrifio wedi gorffen: { $count_text } llinell. Gwiriwch yr amseroedd a'u cywiro os oes angen.
}

status-imported = { $count ->
    [zero] { $count_text } llinell wedi'i mewnforio o { $file }.
    [one] { $count_text } llinell wedi'i mewnforio o { $file }.
    [two] { $count_text } llinell wedi'i mewnforio o { $file }.
    [few] { $count_text } llinell wedi'i mewnforio o { $file }.
    [many] { $count_text } llinell wedi'i mewnforio o { $file }.
   *[other] { $count_text } llinell wedi'i mewnforio o { $file }.
}

status-exported = { $count ->
    [zero] { $count_text } llinell wedi'i hallforio i { $file }.
    [one] { $count_text } llinell wedi'i hallforio i { $file }.
    [two] { $count_text } llinell wedi'i hallforio i { $file }.
    [few] { $count_text } llinell wedi'i hallforio i { $file }.
    [many] { $count_text } llinell wedi'i hallforio i { $file }.
   *[other] { $count_text } llinell wedi'i hallforio i { $file }.
}

status-exported-without-words = Nid yw marciau lefel gair yn cael eu cadw yn y fformat { $format }.



error-whisper-not-found = Ni chanfuwyd Whisper. Gosodwch ef gyda: pip install openai-whisper (mae angen Python a ffmpeg).
error-whisper-start = Nid oedd modd cychwyn proses Whisper.
error-whisper-no-output = Gorffennodd Whisper, ond ni chrëwyd ffeil .srt.
error-open-media = Nid oedd modd agor y ffeil: { $error }

toolbar-open-media = Agor cyfrwng...
toolbar-open-media-help = Agor ffeil cyfrwng
toolbar-transcribe = Trawsgrifio cyfryngau
toolbar-transcribe-help = Trawsgrifio'r ffeil cyfryngau
toolbar-import-subtitles = Mewnforio isdeitlau
toolbar-import-subtitles-help = Mewnforio ffeil is-deitl
toolbar-export-subtitles = Allforio isdeitlau
toolbar-export-subtitles-help = Allforio'r isdeitlau i ffeil
toolbar-new-line = Llinell newydd (Ctrl+N)
toolbar-new-line-help = Ychwanegu llinell is-deitl newydd
toolbar-delete-line = Dileu'r llinell
toolbar-delete-line-help = Dileu'r llinell is-deitl a ddewiswyd

list-captions = Llinellau is-deitl
column-start = Dechrau
column-end = Diwedd
column-text = Testun

caption-row-label = { $number } o { $total }: { $start } i { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Llinell wag
list-line-shortened = { $text }…

words-show = Dangos geiriau
words-hide = Cuddio geiriau
words-count = { $count } geiriau
words-line = { $text } ({ $start }–{ $end })
words-announce = Geiriau llinell { $number }: { $words }
words-hidden = Geiriau cudd
words-none = Nid oes gan y llinell hon eiriau.

frame-label = Ffrâm fideo
frame-label-state = { $label }: { $state }
frame-previous = Ffrâm flaenorol
frame-next = Ffrâm nesaf
frame-position = Ffrâm { $number }, am { $time }
frame-playing = Mae'r fideo yn chwarae
frame-paused = Mae'r fideo yn cael ei seibio yn { $time }

timeline-label = Safle chwarae
timeline-position = { $position } o { $duration }
timeline-position-only = Swydd { $position }

frame-describe = Disgrifio'r ffrâm
frame-description = Ffrâm am { $time }: { $description }
frame-no-vision = Nid oes darparwr gweledigaeth wedi'i ffurfweddu.
status-describing = Disgrifio'r ffrâm...

detail-selected-line = Y llinell a ddewiswyd
detail-text-label = Testun:
detail-text-help = Testun is-deitl y llinell a ddewiswyd
detail-start-label = Dechrau:
detail-end-label = Diwedd:

mark-start = Nodi'r dechrau yn y safle presennol ( [ )
mark-start-help = Nodi amser y dechrau yn y safle chwarae presennol
mark-end = Nodi'r diwedd yn y safle presennol ( ] )
mark-end-help = Nodi amser y diwedd yn y safle chwarae presennol

play-pause = Chwarae / Saib (Bwlch)
play-pause-help = Chwarae neu oedi
playback-position = Safle chwarae

dialog-filter-media = Ffeiliau cyfrwng
dialog-filter-subtitles = Ffeiliau is-deitl
dialog-filter-all = Pob ffeil
dialog-format = Fformat
dialog-save-as = Arbedwch fel { $format }

about = Ynghylch
about-window-title = Ynghylch Ultra Captions
about-close = Cau'r ffenestr Ynghylch
close = Cau
about-created-by = Crëwyd gan Demir Ajvazi
about-version = Fersiwn 0.1 (fframwaith cynnar)
about-description = Golygydd is-deitlau hygyrch: trawsgrifio awtomatig â Whisper a gosod amser o'r bysellfwrdd. Rhan o deulu Ultra o raglenni hygyrch.
about-copyright = © 2026 Demir Ajvazi
about-license = Trwydded: GPL-3.0

language-announce = Iaith: { $language }
language-switch = Newid y rhyngwyneb i { $language }
status-label = Statws

support-title = Sut i gefnogi'r prosiect hwn
support-open-kofi = Agor Ko-fi
support-open-sponsors = Agor GitHub Sponsors
support-copy-account = Copïo rhif y cyfrif banc
support-intro = Mae { $app } yn rhad ac am ddim ac yn aros felly. Os yw'n helpu, ac os hoffech gefnogi'r datblygiad, mae tair ffordd. Mae eich cefnogaeth yn mynd i deulu Ultra cyfan, nid yn unig y rhaglen hon.
support-kofi = 1. Â CHARD AR KO-FI (does dim angen cyfrif — yr hawsaf)
    https://ko-fi.com/ultracreativesuite
    Pwyswch Agor Ko-fi, nodwch swm, pwyswch Donate a thalwch â'ch cerdyn (Visa neu Mastercard, credyd neu ddebyd) neu drwy PayPal. Does dim angen cyfrif.
support-sponsors = 2. GITHUB SPONSORS (misol neu unwaith)
    https://github.com/sponsors/demirajvazi10-max
    Ar gyfer y rhai sydd â chyfrif GitHub (neu eisiau un — mae'n rhad ac am ddim). Telir â cherdyn arferol, heb PayPal. Pwyswch Agor GitHub Sponsors, mewngofnodwch, dewiswch swm misol neu daliad unwaith, nodwch fanylion y cerdyn a chadarnhewch (efallai y bydd eich banc yn gofyn am gadarnhad yn ei ap neu gyda chod SMS). Gellir stopio'r gefnogaeth fisol ar unrhyw adeg yng ngosodiadau GitHub (Settings > Billing and licensing).
support-bank = 3. TROSGLWYDIAD BANC O SERBIA
    Derbynnydd: Demir Ajvazi
    Cyfrif: 265-0000006185877-28
    Banc: Raiffeisen banka
    Pwrpas: Donation for Ultra apps
    Ar gyfer trosglwyddiadau cartref; mae trosglwyddiadau rhyngwladol (SWIFT) yn aml yn costio mwy mewn ffioedd nag y mae rhodd fach yn werth, felly o dramor Ko-fi yw'r dewis gwell.
support-thanks = Gallwch helpu am ddim hefyd: dywedwch wrth eraill am y rhaglen, adroddwch broblemau neu rhowch seren i'r prosiect ar GitHub. Diolch!
status-account-copied = Copïwyd rhif y cyfrif: { $account }

settings-title = Darparwyr AI
settings-base-url = URL sylfaenol
settings-api-key = Allwedd API
settings-test-connection = Profi'r cysylltiad
settings-testing = Wrthi'n profi'r cysylltiad...
settings-test-done = Wedi'i gwblhau
settings-test-failed = Wedi methu
settings-connection-ok = Cysylltiad yn llwyddiannus. Modelau ar gael: { $count }
settings-connection-error = Gwall: { $reason }
settings-api-key-from-env = Yn defnyddio'r newidyn amgylchedd { $name }
settings-api-key-save = Cadw yng nghylch allweddi'r system
settings-api-key-forget = Dileu o gylch allweddi'r system
settings-api-key-stored = Wedi'i gadw yng nghylch allweddi'r system
settings-model = Model
settings-provider-local-whisper = Whisper lleol (does dim angen allwedd)
settings-save = Cadw'r gosodiadau
settings-hint = Gadewch y cyfeiriad yn wag i ddefnyddio Whisper lleol.
status-settings-saved = Gosodiadau wedi'u cadw.
status-line-count = { $count ->
    [zero] { $count_text } llinell is-deitl
    [one] { $count_text } llinell is-deitl
    [two] { $count_text } llinell is-deitl
    [few] { $count_text } llinell is-deitl
    [many] { $count_text } llinell is-deitl
   *[other] { $count_text } llinell is-deitl
}
error-missing-key = Mae darparwr o bell angen allwedd API.
error-settings = Nid oedd modd cadw'r gosodiadau: { $error }
error-no-media = Nid oes ffeil cyfrwng ar agor.

media-info = Gwybodaeth cyfrwng ar gyfer { $file }
media-duration = Hyd: { $duration }
media-no-duration = Hyd: anhysbys
media-audio = Sain: { $channels } sianel ar { $rate } Hz
media-no-audio = Dim trac sain
media-has-video = Trac fideo: oes
media-no-video = Trac fideo: does dim

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ychwanegu darparwr
settings-section-providers = 2. Darparwyr wedi'u gosod
settings-section-chains = 3. Cadwyni darparwyr
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Adran: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } o { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ar gael
settings-add-pending = llenwch y meysydd gorfodol yn gyntaf
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: yn aros i lwytho
settings-model-downloading-name = { $name }: yn llwytho... { $percent } %
settings-model-ready = { $name }: yn barod i'w ddefnyddio
settings-model-delete = Dileu'r model { $name }
settings-model-deleted = Model { $name } wedi'i ddileu
settings-model-delete-failed = Methwyd dileu'r model: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelau Whisper






settings-providers = Darparwyr
settings-provider = Darparwr
settings-identifier = Dynodwr
settings-name = Enw
settings-api-flavour = Tafodiaith API
settings-credential-kind = Math o gymhwyster
settings-credential-env = Newidyn amgylchedd
settings-credential-keyring = Cylch allweddi'r system
settings-credential-none = Dim (gwasanaeth lleol)
settings-credential-name = Enw'r newidyn neu gofnod y cylch allweddi
settings-credential-missing = Mae enw'r cymhwyster ar goll.
settings-capabilities = Galluoedd
settings-add-provider = Ychwanegu darparwr
settings-edit = Golygu
settings-remove = Dileu
settings-remove-confirm = Dileu'r darparwr { $name }?
settings-cancel = Canslo
settings-remove-yes = Ie, dileu
settings-remove-no = Na
settings-move-up = Symud i fyny
settings-move-down = Symud i lawr
settings-add-to-chain = Ychwanegu at y gadwyn
settings-no-chain = Dim cadwyn: nid oes neb yn ei gwasanaethu eto
settings-ready = Barod
settings-unavailable = Ddim ar gael: { $reason }
settings-status = Statws y gosodiadau
settings-saved = Gosodiadau wedi'u cadw.
settings-provider-saved = Darparwr wedi'i gadw.
settings-provider-removed = Darparwr wedi'i ddileu.
settings-done = Gorffennwyd.
# ── Componentes locales ────────────────────
settings-local-components = Cydrannau lleol
settings-local-intro = Mae popeth ar y dudalen hon yn cael ei lwytho i lawr i'ch ffolder eich hun. Nid oes unrhyw beth yn cael ei osod yn y system.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Mae angen FFmpeg i brosesu sain a fideo. Hebddi, ni all y rhaglen drawsgrifio ffeiliau fideo.
settings-ffmpeg-install = Gwirio neu osod FFmpeg
settings-ffmpeg-installed = Wedi'i osod yn { $path }
settings-ffmpeg-missing = Heb ei ganfod
settings-ffmpeg-downloading = Yn llwytho i lawr...
settings-ffmpeg-progress = Yn llwytho i lawr: { $percent } %
settings-ffmpeg-unpacking = Yn dadbacio...
settings-whisper-engine = Peiriant Whisper
settings-whisper-path = Llwybr i'r ffeil weithredadwy
settings-whisper-browse = Pori...
settings-whisper-help = Nid yw'r peiriant yn cael ei gynnwys. Gosodwch whisper.cpp o becyn eich dosbarthiad neu o'i dudalen ryddhau, yna dewiswch y ffeil weithredadwy yma.
settings-models = Modelau GGML
settings-model-download = Llwytho i lawr
settings-model-cached = Yn y storfa
settings-model-downloading = Yn llwytho i lawr...
settings-discovery-started = Darganfod galluoedd model...
settings-discovery-done = Modelau { $models }, { $confirmed } gyda gallu wedi'i gadarnhau.
settings-discovery-failed = Darparwr wedi'i arbed, ond ni ellid darganfod ei alluoedd: { $reason }
settings-discovery-no-key = Darparwr wedi'i gadw. Nid oes unrhyw allwedd i ddarganfod ei alluoedd gyda.
settings-chain-title = Model cadwyn yn ôl sgil
settings-chain-capability = Sgil
settings-chain-capability-name = Sgil cadwyn
settings-chain-add = Ychwanegu model i'r gadwyn { $capability }
settings-chain-add-empty = Ni ddarganfuwyd unrhyw fodelau ar gyfer y sgil hwn. Ffurfweddu darparwr yn Ctrl+1.
settings-chain-empty = Dim model yn y gadwyn { $capability } eto.
settings-chain-row = { $model }—{ $provider }
settings-chain-up = Symud { $model } o { $provider } i fyny, blaenoriaeth { $position }
settings-chain-down = Symud { $model } o { $provider } i lawr, blaenoriaeth { $position }
settings-chain-remove = Tynnwch { $model } o { $provider } o'r gadwyn
settings-chain-capability-changed = Sgil: { $capability }
settings-chain-model-added = Ychwanegodd { $model } at y gadwyn { $capability }
settings-chain-model-removed = { $model } tynnu oddi ar y gadwyn
settings-chain-default-model = m
settings-provider-added-cleared = Ychwanegodd y darparwr { $id }. Ffurflen wedi'i chlirio.
settings-chain-list-name = Modelau yn y gadwyn { $capability }
settings-chain-row-accessible = Model { $model }, darparwr { $provider }, blaenoriaeth { $position }
settings-saved-reloaded = Cadwedig. Mae'r gwasanaeth eisoes yn defnyddio'r ffurfweddiad newydd (adolygiad { $revision }).
settings-saved-without-service = Cadwedig. Nid yw'r gwasanaeth yn rhedeg; bydd yn defnyddio'r cyfluniad hwn pan fydd yn dechrau.
settings-saved-not-applied = Wedi'i gadw, ond ni wnaeth y gwasanaeth ei gymhwyso: { $reason }
settings-chain-add-complete = Mae pob model a ddarganfuwyd a all wneud hyn eisoes yn y gadwyn. Tynnwch un i'w newid.
transcribe-dialog-title = Trawsgrifio'r cyfryngau
transcribe-dialog-language = Iaith sain
transcribe-action = Trawsgrifio
cancel = Canslo
settings-api-key-add = Ychwanegu allwedd
settings-api-key-manage = Rheoli allwedd
settings-api-key-create = Creu
settings-api-key-replace = Amnewid
settings-api-key-close = Cau
settings-api-key-dialog-title = Allwedd API
settings-api-key-target-env = Bydd y newidyn amgylchedd { $name } yn cael ei greu
settings-api-key-target-store = Bydd yn cael ei gadw yn y storfa system fel { $name }
settings-api-key-present = Mae allwedd eisoes yn { $where }
settings-api-key-absent = Nid oes allwedd yn { $where }
settings-api-key-needs-name = Rhowch enw i'r tystlythyr yn gyntaf
settings-api-key-deleted = Allwedd wedi'i dileu
settings-api-key-restart = Ailgychwyn y gwasanaeth fel ei fod yn ei weld
settings-api-key-not-needed = Nid yw'r darparwr hwn yn defnyddio allwedd
