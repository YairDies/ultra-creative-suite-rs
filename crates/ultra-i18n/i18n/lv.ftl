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
status-mark-end = Beigas atzīmētas { $time }.
status-transcribing = Notiek transkribēšana ar Whisper — garos failos tas var aizņemt laiku…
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

error-whisper-not-found = Whisper nav atrasts. Instalē to ar: pip install openai-whisper (nepieciešams Python un ffmpeg).
error-whisper-start = Neizdevās palaist Whisper procesu.
error-whisper-no-output = Whisper pabeidza darbu, bet neizveidoja .srt failu.
error-open-media = Neizdevās atvērt failu: { $error }

toolbar-open-media = Atvērt mediju...
toolbar-open-media-help = Atvērt mediju failu
toolbar-transcribe = Transkribēt ar Whisper
toolbar-transcribe-help = Transkribēt mediju ar Whisper
toolbar-import-srt = Importēt .srt
toolbar-import-srt-help = Importēt SRT failu
toolbar-export-srt = Eksportēt .srt
toolbar-export-srt-help = Eksportēt SRT failu
toolbar-new-line = Jauna rinda (Ctrl+N)
toolbar-new-line-help = Pievienot jaunu subtitru rindu
toolbar-delete-line = Dzēst rindu
toolbar-delete-line-help = Dzēst atlasīto subtitru rindu

list-captions = Subtitru rindas
column-start = Sākums
column-end = Beigas
column-text = Teksts

caption-row-label = no { $start } līdz { $end }: { $text }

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
dialog-filter-srt = SubRip subtitri
dialog-filter-all = Visi faili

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
# PENDIENTE DE TRADUCIR. Estas claves están en inglés a propósito: el traductor
# recurre al inglés cuando falta una clave, y la prueba de paridad exige que todos
# los idiomas tengan las mismas. Se traducen por tandas.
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
settings-done = Done.