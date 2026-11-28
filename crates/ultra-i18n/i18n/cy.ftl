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
status-mark-end = Diwedd wedi'i nodi am { $time }.
status-transcribing = Wrthi'n trawsgrifio â Whisper — gall gymryd amser ar ffeiliau hir…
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

error-whisper-not-found = Ni chanfuwyd Whisper. Gosodwch ef gyda: pip install openai-whisper (mae angen Python a ffmpeg).
error-whisper-start = Nid oedd modd cychwyn proses Whisper.
error-whisper-no-output = Gorffennodd Whisper, ond ni chrëwyd ffeil .srt.
error-open-media = Nid oedd modd agor y ffeil: { $error }

toolbar-open-media = Agor cyfrwng...
toolbar-open-media-help = Agor ffeil cyfrwng
toolbar-transcribe = Trawsgrifio â Whisper
toolbar-transcribe-help = Trawsgrifio cyfrwng â Whisper
toolbar-import-srt = Mewnforio .srt
toolbar-import-srt-help = Mewnforio ffeil SRT
toolbar-export-srt = Allforio .srt
toolbar-export-srt-help = Allforio ffeil SRT
toolbar-new-line = Llinell newydd (Ctrl+N)
toolbar-new-line-help = Ychwanegu llinell is-deitl newydd
toolbar-delete-line = Dileu'r llinell
toolbar-delete-line-help = Dileu'r llinell is-deitl a ddewiswyd

list-captions = Llinellau is-deitl
column-start = Dechrau
column-end = Diwedd
column-text = Testun

caption-row-label = o { $start } i { $end }: { $text }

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
dialog-filter-srt = Is-deitlau SubRip
dialog-filter-all = Pob ffeil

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

