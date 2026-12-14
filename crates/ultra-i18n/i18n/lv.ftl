# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Latvian (lv).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: zero/one/other, las tres formas del letón. La rama [zero] cubre el 0 y
# los acabados en 0 y el 11-19, que en letón piden genitivo plural: «0 rindu», «10 rindu»,
# «11 rindu». Con 1 va «rinda» y con 2-9 «rindas».
# Nota: con la comprobación de esta aplicación solo puedo ver 1, 3 y 1234 en ejecución, así que
# la rama [zero] está escrita con criterio pero no vista funcionar.
app-name = Ultra Captions
app-description = Pieejams subtitru redaktors, kas apvieno automātisku transkripciju ar vietējo Whisper un laika iestatīšanu no tastatūras. Daļa no Ultra pieejamās programmatūras saimes.

status-ready = Gatavs.
status-loaded = Ielādēts: { $file }
status-mark-start = Sākums atzīmēts { $time }.
status-mark-snapped = Griezums pārvietots uz tuvāko vārdu: { $time }
status-mark-snapped-start = Sākums atzīmēts ar { $time } (vārda mala)
status-mark-snapped-end = Beigas atzīmētas ar { $time } (vārda mala)
status-word-no-fallback = Vārdu līmeņa transkribēšanai nav ārējas rezerves. Ja Groq nav pieejams, transkribēšana notiks bez vārdu laikiem.
status-mark-end = Beigas atzīmētas { $time }.
status-transcribing = Transkribēšana — garākiem failiem tas var aizņemt kādu laiku...
status-transcription-failed = Transkribēšana neizdevās: { $error }

status-transcription-done = { $count ->
    [zero] Transkribēšana pabeigta: { $count_text } rindu. Pārbaudi laikus un vajadzības gadījumā izlabo.
    [one] Transkribēšana pabeigta: { $count_text } rinda. Pārbaudi laikus un vajadzības gadījumā izlabo.
   *[other] Transkribēšana pabeigta: { $count_text } rindas. Pārbaudi laikus un vajadzības gadījumā izlabo.
}

status-imported = { $count ->
    [zero] { $file } importētas { $count_text } rindu.
    [one] { $file } importēta { $count_text } rinda.
   *[other] { $file } importētas { $count_text } rindas.
}

status-exported = { $count ->
    [zero] { $file } eksportētas { $count_text } rindu.
    [one] { $file } eksportēta { $count_text } rinda.
   *[other] { $file } eksportētas { $count_text } rindas.
}

status-exported-without-words = Vārda līmeņa atzīmes netiek saglabātas formātā { $format }.



error-whisper-not-found = Whisper nav atrasts. Instalē to ar: pip install openai-whisper (nepieciešams Python un ffmpeg).
error-whisper-start = Neizdevās palaist Whisper procesu.
error-whisper-no-output = Whisper pabeidza darbu, bet neizveidoja .srt failu.
error-open-media = Neizdevās atvērt failu: { $error }

toolbar-open-media = Atvērt mediju...
toolbar-open-media-help = Atvērt mediju failu
toolbar-transcribe = Transkribēt multividi
toolbar-transcribe-help = Transkribējiet multivides failu
toolbar-import-subtitles = Importēt subtitrus
toolbar-import-subtitles-help = Importējiet subtitru failu
toolbar-export-subtitles = Eksportēt subtitrus
toolbar-export-subtitles-help = Eksportējiet subtitrus failā
toolbar-new-line = Jauna rinda (Ctrl+N)
toolbar-new-line-help = Pievienot jaunu subtitru rindu
toolbar-delete-line = Dzēst rindu
toolbar-delete-line-help = Dzēst atlasīto subtitru rindu

list-captions = Subtitru rindas
column-start = Sākums
column-end = Beigas
column-text = Teksts

caption-row-label = { $number } no { $total }: { $start } līdz { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Tukša rinda
list-line-shortened = { $text }…

words-show = Parādiet vārdus
words-hide = Slēpt vārdus
words-count = { $count } vārdi
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } rindas vārdi: { $words }
words-hidden = Vārdi paslēpti
words-none = Šajā rindā nav vārdu.

frame-label = Video kadrs
frame-label-state = { $label }: { $state }
frame-previous = Iepriekšējais kadrs
frame-next = Nākamais kadrs
frame-position = Kadrs { $number }, { $time }
frame-playing = Tiek atskaņots videoklips
frame-paused = Videoklips ir apturēts pie { $time }

timeline-label = Atskaņošanas pozīcija
timeline-position = { $position } no { $duration }
timeline-position-only = Pozīcija { $position }

frame-describe = Aprakstīt kadru
frame-description = Kadrs { $time }: { $description }
frame-no-vision = Nav konfigurēts neviena redzes pakalpojumu sniedzēja.
status-describing = Aprakstot rāmi...

detail-selected-line = Atlasītā rinda
detail-text-label = Teksts:
detail-text-help = Atlasītās rindas subtitru teksts
detail-start-label = Sākums:
detail-end-label = Beigas:

mark-start = Atzīmēt sākumu pašreizējā pozīcijā ( [ )
mark-start-help = Atzīmēt sākuma laiku pašreizējā atskaņošanas pozīcijā
mark-end = Atzīmēt beigas pašreizējā pozīcijā ( ] )
mark-end-help = Atzīmēt beigu laiku pašreizējā atskaņošanas pozīcijā

play-pause = Atskaņot / Pauze (Atstarpe)
play-pause-help = Atskaņot vai apturēt
playback-position = Atskaņošanas pozīcija

dialog-filter-media = Mediju faili
dialog-filter-subtitles = Subtitru faili
dialog-filter-all = Visi faili
dialog-format = Formāts
dialog-save-as = Saglabāt kā { $format }

about = Par programmu
about-window-title = Par Ultra Captions
about-close = Aizvērt logu Par programmu
close = Aizvērt
about-created-by = Izveidoja Demir Ajvazi
about-version = Versija 0.1 (agrīns karkass)
about-description = Pieejams subtitru redaktors: automātiska transkripcija ar Whisper un laika iestatīšana no tastatūras. Daļa no Ultra pieejamo programmu saimes.
about-copyright = © 2026 Demir Ajvazi
about-license = Licence: GPL-3.0

language-announce = Valoda: { $language }
language-switch = Pārslēgt saskarni uz { $language }
status-label = Statuss

support-title = Kā atbalstīt šo projektu
support-open-kofi = Atvērt Ko-fi
support-open-sponsors = Atvērt GitHub Sponsors
support-copy-account = Kopēt bankas konta numuru
support-intro = { $app } ir bezmaksas un tāds paliks. Ja tas tev palīdz un tu vēlies atbalstīt izstrādi, ir trīs veidi. Tavs atbalsts nonāk visai Ultra saimei, ne tikai šai programmai.
support-kofi = 1. AR KARTI KO-FI (konts nav nepieciešams — visvienkāršākais)
    https://ko-fi.com/ultracreativesuite
    Nospied Atvērt Ko-fi, ievadi summu, nospied Donate un samaksā ar savu karti (Visa vai Mastercard, kredīta vai debeta) vai ar PayPal. Konts nav nepieciešams.
support-sponsors = 2. GITHUB SPONSORS (ikmēneša vai vienreizējs)
    https://github.com/sponsors/demirajvazi10-max
    Tiem, kam ir GitHub konts (vai kas vēlas to izveidot — tas ir bezmaksas). Maksā ar parastu karti, PayPal nav nepieciešams. Nospied Atvērt GitHub Sponsors, piesakies, izvēlies ikmēneša summu vai vienreizēju maksājumu, ievadi kartes datus un apstiprini (banka var lūgt apstiprinājumu tās lietotnē vai ar SMS kodu). Ikmēneša atbalstu var pārtraukt jebkurā laikā GitHub iestatījumos (Settings > Billing and licensing).
support-bank = 3. BANKAS PĀRSKAITĪJUMS NO SERBIJAS
    Saņēmējs: Demir Ajvazi
    Konts: 265-0000006185877-28
    Banka: Raiffeisen banka
    Mērķis: Donation for Ultra apps
    Paredzēts iekšzemes pārskaitījumiem; starptautiskie (SWIFT) pārskaitījumi komisiju dēļ bieži maksā vairāk, nekā vērts neliels ziedojums, tāpēc no ārzemēm labāk izvēlēties Ko-fi.
support-thanks = Palīdzēt vari arī bez maksas: pastāsti par programmu citiem, ziņo par problēmām vai piešķir projektam zvaigzni GitHub. Paldies!
status-account-copied = Konta numurs nokopēts: { $account }

settings-title = AI pakalpojumu sniedzēji
settings-base-url = Pamata URL
settings-api-key = API atslēga
settings-test-connection = Pārbaudīt savienojumu
settings-testing = Notiek savienojuma pārbaude...
settings-test-done = Pabeigts
settings-test-failed = Neizdevās
settings-connection-ok = Savienojums izdevās. Pieejamie modeļi: { $count }
settings-connection-error = Kļūda: { $reason }
settings-api-key-from-env = Tiek izmantots vides mainīgais { $name }
settings-api-key-save = Saglabāt sistēmas atslēgu kopā
settings-api-key-forget = Noņemt no sistēmas atslēgu kopas
settings-api-key-stored = Saglabāts sistēmas atslēgu kopā
settings-model = Modelis
settings-provider-local-whisper = Vietējais Whisper (atslēga nav nepieciešama)
settings-save = Saglabāt iestatījumus
settings-hint = Atstāj adresi tukšu, lai izmantotu vietējo Whisper.
status-settings-saved = Iestatījumi saglabāti.
status-line-count = { $count ->
    [zero] { $count_text } subtitru rindu
    [one] { $count_text } subtitru rinda
   *[other] { $count_text } subtitru rindas
}
error-missing-key = Attālinātam pakalpojumu sniedzējam nepieciešama API atslēga.
error-settings = Iestatījumus neizdevās saglabāt: { $error }
error-no-media = Nav atvērts neviens mediju fails.

media-info = Mediju informācija par { $file }
media-duration = Ilgums: { $duration }
media-no-duration = Ilgums: nezināms
media-audio = Audio: { $channels } kanāli ar { $rate } Hz
media-no-audio = Nav audio celiņa
media-has-video = Video celiņš: ir
media-no-video = Video celiņš: nav

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Pievienot pakalpojumu sniedzēju
settings-section-providers = 2. Iestatītie pakalpojumu sniedzēji
settings-section-chains = 3. Pakalpojumu sniedzēju ķēdes
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sadaļa: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } no { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = pieejams
settings-add-pending = vispirms aizpildiet obligātos laukus
# El selector de modelos y su estado.
settings-model-selector = Whisper modelis
settings-model-pending = { $name }: gaida lejupielādi
settings-model-downloading-name = { $name }: lejupielādē... { $percent } %
settings-model-ready = { $name }: gatavs lietošanai
settings-model-delete = Noņemt modeli { $name }
settings-model-deleted = Modelis { $name } noņemts
settings-model-delete-failed = Modeli neizdevās noņemt: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modeļi






settings-providers = Pakalpojumu sniedzēji
settings-provider = Pakalpojumu sniedzējs
settings-identifier = Identifikators
settings-name = Nosaukums
settings-api-flavour = API dialekts
settings-credential-kind = Akreditācijas datu veids
settings-credential-env = Vides mainīgais
settings-credential-keyring = Sistēmas atslēgu kopa
settings-credential-none = Nav (vietējs pakalpojums)
settings-credential-name = Mainīgā vai atslēgu kopas ieraksta nosaukums
settings-credential-missing = Trūkst akreditācijas datu nosaukuma.
settings-capabilities = Iespējas
settings-add-provider = Pievienot pakalpojumu sniedzēju
settings-edit = Rediģēt
settings-remove = Noņemt
settings-remove-confirm = Noņemt pakalpojumu sniedzēju { $name }?
settings-cancel = Atcelt
settings-remove-yes = Jā, noņemt
settings-remove-no = Nē
settings-move-up = Pārvietot uz augšu
settings-move-down = Pārvietot uz leju
settings-add-to-chain = Pievienot ķēdei
settings-no-chain = Nav ķēdes: to vēl neviens neapkalpo
settings-ready = Gatavs
settings-unavailable = Nav pieejams: { $reason }
settings-status = Iestatījumu stāvoklis
settings-saved = Iestatījumi saglabāti.
settings-provider-saved = Pakalpojumu sniedzējs saglabāts.
settings-provider-removed = Pakalpojumu sniedzējs noņemts.
settings-done = Gatavs.
# ── Componentes locales ────────────────────
settings-local-components = Vietējās sastāvdaļas
settings-local-intro = Viss šajā lapā tiek lejupielādēts tavā paša mapē. Sistēmā nekas netiek instalēts.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg ir vajadzīgs audio un video apstrādei. Bez tā lietotne nevar pārrakstīt video failus tekstā.
settings-ffmpeg-install = Pārbaudīt vai instalēt FFmpeg
settings-ffmpeg-installed = Instalēts mapē { $path }
settings-ffmpeg-missing = Nav atrasts
settings-ffmpeg-downloading = Lejupielādē...
settings-ffmpeg-progress = Lejupielādē: { $percent } %
settings-ffmpeg-unpacking = Atpakot...
settings-whisper-engine = Whisper dzinējs
settings-whisper-path = Ceļš uz izpildāmo failu
settings-whisper-browse = Pārlūkot...
settings-whisper-help = Dzinējs nav iekļauts. Instalē whisper.cpp no savas distribūcijas pakotnes vai tā laidienu lapas, un izvēlies izpildāmo failu šeit.
settings-models = GGML modeļi
settings-model-download = Lejupielādēt
# «Kešatmiņa» contrastado con el glosario letón de WordPress —que traduce «Opcode cache» como
# «Opkoda kešatmiņa»— y con opentran. No es un calco inventado: es la forma que usa el software.
settings-model-cached = Kešatmiņā
settings-model-downloading = Lejupielādē...
settings-discovery-started = Notiek modeļa iespēju atklāšana...
settings-discovery-done = { $models } modeļi, { $confirmed } ar apstiprinātu iespēju.
settings-discovery-failed = Pakalpojumu sniedzējs ir saglabāts, taču tā iespējas nevarēja atklāt: { $reason }
settings-discovery-no-key = Pakalpojumu sniedzējs ir saglabāts. Nav atslēgas, ar ko atklāt tās iespējas.
settings-chain-title = Modeļu ķēde pēc prasmes
settings-chain-capability = Prasme
settings-chain-capability-name = Ķēdes prasme
settings-chain-add = Pievienojiet modeli { $capability } ķēdei
settings-chain-add-empty = Šai prasmei nav atklāts neviens modelis. Konfigurējiet pakalpojumu sniedzēju, izmantojot taustiņu kombināciju Ctrl+1.
settings-chain-empty = { $capability } ķēdē vēl nav modeļa.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Pārvietot { $model } no { $provider } uz augšu, prioritāte { $position }
settings-chain-down = Pārvietot { $model } no { $provider } uz leju, prioritāte { $position }
settings-chain-remove = Noņemiet no ķēdes { $model } no { $provider }
settings-chain-capability-changed = Prasme: { $capability }
settings-chain-model-added = { $model } pievienots { $capability } ķēdei
settings-chain-model-removed = { $model } noņemts no ķēdes
settings-chain-default-model = n
settings-provider-added-cleared = Pievienots nodrošinātājs { $id }. Veidlapa notīrīta.
settings-chain-list-name = Modeļi ķēdē { $capability }
settings-chain-row-accessible = Modelis { $model }, nodrošinātājs { $provider }, prioritāte { $position }
settings-saved-reloaded = Saglabāts. Pakalpojums jau izmanto jauno konfigurāciju (pārskatīšana { $revision }).
settings-saved-without-service = Saglabāts. Pakalpojums nedarbojas; startējot, tā izmantos šo konfigurāciju.
settings-saved-not-applied = Saglabāts, bet pakalpojums to neizmantoja: { $reason }
settings-chain-add-complete = Katrs atklātais modelis, kas to spēj, jau ir ķēdē. Noņemiet vienu, lai to mainītu.
transcribe-dialog-title = Transkribēt medijus
transcribe-dialog-language = Audio valoda
transcribe-action = Transkribēt
cancel = Atcelt
settings-api-key-add = Pievienot atslēgu
settings-api-key-manage = Pārvaldīt atslēgu
settings-api-key-create = Izveidot
settings-api-key-replace = Aizstāt
settings-api-key-close = Aizvērt
settings-api-key-dialog-title = API atslēga
settings-api-key-target-env = Tiks izveidots vides mainīgais { $name }
settings-api-key-target-store = Tas tiks saglabāts sistēmas veikalā kā { $name }
settings-api-key-present = { $where } jau ir atslēga
settings-api-key-absent = { $where } nav atslēgas
settings-api-key-needs-name = Vispirms piešķiriet akreditācijas datiem nosaukumu
settings-api-key-deleted = Atslēga izdzēsta
settings-api-key-restart = Restartējiet pakalpojumu, lai tas to redzētu
settings-api-key-not-needed = Šis pakalpojumu sniedzējs neizmanto atslēgu
