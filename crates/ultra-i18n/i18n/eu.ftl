# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Basque (eu).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El euskera tiene one/other, pero tras un numeral el sustantivo no cambia de forma, así que las
# dos ramas dicen lo mismo; se conserva la estructura por coherencia entre idiomas.

app-name = Ultra Captions
app-description = Azpititulu editore eskuragarria: Whisper lokalarekin transkripzio automatikoa eta teklatu bidezko denbora-doikuntza uztartzen ditu. Ultra software eskuragarrien familiaren parte da.

status-ready = Prest.
status-loaded = Kargatuta: { $file }
status-mark-start = Hasiera { $time }(e)an markatu da.
status-mark-snapped = Ebakia hurbileneko hitzera eraman da: { $time }
status-mark-snapped-start = Hasiera { $time }-n markatuta (hitzen ertza)
status-mark-snapped-end = Amaiera { $time }-n markatuta (hitzaren ertza)
status-word-no-fallback = Hitz mailako transkripzioak ez du kanpoko ordezkoa. Groq erabilgarri ez badago, transkripzioa hitzen denborarik gabe egingo da.
status-mark-end = Amaiera { $time }(e)an markatu da.
status-transcribing = Transkribatzen: denbora pixka bat behar izan dezake fitxategi luzeagoetarako...
status-transcription-failed = Transkripzioak huts egin du: { $error }

status-transcription-done = { $count ->
    [one] Transkripzioa amaituta: { $count_text } lerro. Egiaztatu denborak eta behar izanez gero zuzendu.
   *[other] Transkripzioa amaituta: { $count_text } lerro. Egiaztatu denborak eta behar izanez gero zuzendu.
}

status-imported = { $count ->
    [one] { $count_text } lerro inportatu dira { $file } fitxategitik.
   *[other] { $count_text } lerro inportatu dira { $file } fitxategitik.
}

status-exported = { $count ->
    [one] { $count_text } lerro esportatu dira { $file } fitxategira.
   *[other] { $count_text } lerro esportatu dira { $file } fitxategira.
}

status-exported-without-words = Hitz-mailako markak ez dira { $format } formatuan gordetzen.



error-whisper-not-found = Ez da Whisper aurkitu. Instalatu honela: pip install openai-whisper (Python eta ffmpeg behar dira).
error-whisper-start = Ezin izan da Whisper prozesua abiarazi.
error-whisper-no-output = Whisper amaitu da, baina ez du .srt fitxategirik sortu.
error-open-media = Ezin izan da fitxategia ireki: { $error }

toolbar-open-media = Ireki multimedia...
toolbar-open-media-help = Ireki multimedia fitxategia
toolbar-transcribe = Hedabideak transkribatu
toolbar-transcribe-help = Transkribatu multimedia fitxategia
toolbar-import-subtitles = Inportatu azpitituluak
toolbar-import-subtitles-help = Inportatu azpititulu fitxategi bat
toolbar-export-subtitles = Esportatu azpitituluak
toolbar-export-subtitles-help = Esportatu azpitituluak fitxategi batera
toolbar-new-line = Lerro berria (Ctrl+N)
toolbar-new-line-help = Gehitu azpititulu-lerro berria
toolbar-delete-line = Ezabatu lerroa
toolbar-delete-line-help = Ezabatu hautatutako azpititulu-lerroa

list-captions = Azpititulu-lerroak
column-start = Hasiera
column-end = Amaiera
column-text = Testua

caption-row-label = { $number } { $total }: { $start } { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Lerro hutsa
list-line-shortened = { $text }…

words-show = Erakutsi hitzak
words-hide = Ezkutatu hitzak
words-count = { $count } hitzak
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } lerroko hitzak: { $words }
words-hidden = Hitzak ezkutuan
words-none = Lerro honek ez du hitzik.

frame-label = Bideo-fotograma
frame-label-state = { $label }: { $state }
frame-previous = Aurreko fotograma
frame-next = Hurrengo fotograma
frame-position = Fotograma { $number }, { $time }
frame-playing = Bideoa erreproduzitzen ari da
frame-paused = Bideoa pausatuta dago { $time } helbidean

timeline-label = Erreprodukzio-posizioa
timeline-position = { $position } { $duration }
timeline-position-only = { $position } postua

frame-describe = Deskribatu fotograma
frame-description = Fotograma { $time }(e)an: { $description }
frame-no-vision = Ez dago ikusmen hornitzailerik konfiguratuta.
status-describing = Markoa deskribatzen...

detail-selected-line = Hautatutako lerroa
detail-text-label = Testua:
detail-text-help = Hautatutako lerroaren azpititulu-testua
detail-start-label = Hasiera:
detail-end-label = Amaiera:

mark-start = Markatu hasiera uneko posizioan ( [ )
mark-start-help = Markatu hasierako denbora uneko erreprodukzio-posizioan
mark-end = Markatu amaiera uneko posizioan ( ] )
mark-end-help = Markatu amaierako denbora uneko erreprodukzio-posizioan

play-pause = Erreproduzitu / Pausatu (Zuriunea)
play-pause-help = Erreproduzitu edo pausatu
playback-position = Erreprodukzio-posizioa

dialog-filter-media = Multimedia fitxategiak
dialog-filter-subtitles = Azpitituluen fitxategiak
dialog-filter-all = Fitxategi guztiak
dialog-format = Formatua
dialog-save-as = Gorde { $format } gisa

about = Honi buruz
about-window-title = Ultra Captions-i buruz
about-close = Itxi Honi buruz leihoa
close = Itxi
about-created-by = Sortzailea: Demir Ajvazi
about-version = 0.1 bertsioa (hasierako eskema)
about-description = Azpititulu editore eskuragarria: transkripzio automatikoa Whisper-ekin eta denbora-doikuntza teklatu bidez. Ultra programa eskuragarrien familiaren parte da.
about-copyright = © 2026 Demir Ajvazi
about-license = Lizentzia: GPL-3.0

language-announce = Hizkuntza: { $language }
language-switch = Aldatu interfazea { $language } hizkuntzara
status-label = Egoera

support-title = Nola lagundu proiektu hau
support-open-kofi = Ireki Ko-fi
support-open-sponsors = Ireki GitHub Sponsors
support-copy-account = Kopiatu banku-kontuaren zenbakia
support-intro = { $app } doakoa da eta doakoa izaten jarraituko du. Lagungarria bazaizu eta garapena lagundu nahi baduzu, hiru bide daude. Zure laguntza Ultra familia osora doa, ez programa honetara bakarrik.
support-kofi = 1. TXARTELAREKIN KO-FI-N (konturik ez da behar — errazena)
    https://ko-fi.com/ultracreativesuite
    Sakatu Ireki Ko-fi, idatzi zenbatekoa, sakatu Donate eta ordaindu txartelarekin (Visa edo Mastercard, kreditua edo debitua) edo PayPal bidez. Ez da konturik behar.
support-sponsors = 2. GITHUB SPONSORS (hilekoa edo behin bakarrekoa)
    https://github.com/sponsors/demirajvazi10-max
    GitHub kontua dutenentzat (edo ireki nahi dutenentzat — doakoa da). Ordainketa txartel arruntarekin egiten da, PayPal behar gabe. Sakatu Ireki GitHub Sponsors, hasi saioa, aukeratu hileko zenbatekoa edo ordainketa bakarra, sartu txartelaren datuak eta berretsi (bankuak berrespena eska dezake bere aplikazioan edo SMS kode baten bidez). Hileko laguntza edozein unetan eten daiteke GitHub-en ezarpenetan (Settings > Billing and licensing).
support-bank = 3. BANKU TRANSFERENTZIA SERBIATIK
    Hartzailea: Demir Ajvazi
    Kontua: 265-0000006185877-28
    Bankua: Raiffeisen banka
    Xedea: Donation for Ultra apps
    Barne transferentzietarako pentsatuta; nazioarteko (SWIFT) transferentziek komisioetan donazio txiki batek baino gehiago kostatzen dute sarritan, beraz atzerritik Ko-fi da aukera hobea.
support-thanks = Doan ere lagun dezakezu: hitz egin besteei programari buruz, jakinarazi arazoak edo eman proiektuari izar bat GitHub-en. Eskerrik asko!
status-account-copied = Kontu-zenbakia kopiatu da: { $account }

settings-title = AI hornitzaileak
settings-base-url = Oinarrizko URLa
settings-api-key = API gakoa
settings-test-connection = Probatu konexioa
settings-testing = Konexioa probatzen ari da...
settings-test-done = Osatuta
settings-test-failed = Huts egin du
settings-connection-ok = Konexioak ondo egin du. Erabilgarri dauden modeloak: { $count }
settings-connection-error = Errorea: { $reason }
settings-api-key-from-env = { $name } ingurune-aldagaia erabiltzen ari da
settings-api-key-save = Gorde sistemaren gako-sortan
settings-api-key-forget = Kendu sistemaren gako-sortatik
settings-api-key-stored = Sistemaren gako-sortan gorderik
settings-model = Modeloa
settings-provider-local-whisper = Whisper lokala (gakorik ez da behar)
settings-save = Gorde ezarpenak
settings-hint = Utzi helbidea hutsik Whisper lokala erabiltzeko.
status-settings-saved = Ezarpenak gorde dira.
status-line-count = { $count ->
    [one] { $count_text } azpititulu-lerro
   *[other] { $count_text } azpititulu-lerro
}
error-missing-key = Urrutiko hornitzaileak API gakoa behar du.
error-settings = Ezin izan dira ezarpenak gorde: { $error }
error-no-media = Ez dago multimedia fitxategirik irekita.

media-info = { $file } fitxategiaren multimedia-informazioa
media-duration = Iraupena: { $duration }
media-no-duration = Iraupena: ezezaguna
media-audio = Audioa: { $channels } kanal { $rate } Hz-an
media-no-audio = Ez dago audio-pistarik
media-has-video = Bideo-pista: badago
media-no-video = Bideo-pista: ez dago

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Gehitu hornitzaile bat
settings-section-providers = 2. Konfiguratutako hornitzaileak
settings-section-chains = 3. Hornitzaile-kateak
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Atala: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = erabilgarri
settings-add-pending = bete lehenago nahitaezko eremuak
# El selector de modelos y su estado.
settings-model-selector = Whisper modeloa
settings-model-pending = { $name }: deskargaren zain
settings-model-downloading-name = { $name }: deskargatzen... { $percent } %
settings-model-ready = { $name }: erabiltzeko prest
settings-model-delete = Kendu { $name } modeloa
settings-model-deleted = { $name } modeloa kenduta
settings-model-delete-failed = Ezin izan da modeloa kendu: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modeloak






settings-providers = Hornitzaileak
settings-provider = Hornitzailea
settings-identifier = Identifikatzailea
settings-name = Izena
settings-api-flavour = API dialektoa
settings-credential-kind = Kredentzial mota
settings-credential-env = Ingurune-aldagaia
settings-credential-keyring = Sistemaren gako-sorta
settings-credential-none = Bat ere ez (tokiko zerbitzua)
settings-credential-name = Aldagaiaren edo gako-sartzearen izena
settings-credential-missing = Kredentzialaren izena falta da.
settings-capabilities = Gaitasunak
settings-add-provider = Gehitu hornitzailea
settings-edit = Editatu
settings-remove = Kendu
settings-remove-confirm = { $name } hornitzailea kendu?
settings-cancel = Ezeztatu
settings-remove-yes = Bai, kendu
settings-remove-no = Ez
settings-move-up = Eraman gora
settings-move-down = Eraman behera
settings-add-to-chain = Gehitu kateari
settings-no-chain = Katerik ez: inork ez du oraindik zerbitzatzen
settings-ready = Prest
settings-unavailable = Ez dago erabilgarri: { $reason }
settings-status = Konfigurazioaren egoera
settings-saved = Konfigurazioa gorde da.
settings-provider-saved = Hornitzailea gorde da.
settings-provider-removed = Hornitzailea kendu da.
settings-done = Eginda.
# ── Componentes locales ────────────────────
settings-local-components = Tokiko osagaiak
settings-local-intro = Orri honetako guztia zure karpetara deskargatzen da. Ez da ezer sisteman instalatzen.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg behar da audioa eta bideoa prozesatzeko. Hura gabe, aplikazioak ezin ditu bideo-fitxategiak transkribatu.
settings-ffmpeg-install = Egiaztatu edo instalatu FFmpeg
settings-ffmpeg-installed = { $path } karpetan instalatuta
settings-ffmpeg-missing = Ez da aurkitu
settings-ffmpeg-downloading = Deskargatzen...
settings-ffmpeg-progress = Deskargatzen: { $percent } %
settings-ffmpeg-unpacking = Erauzten...
settings-whisper-engine = Whisper motorra
settings-whisper-path = Exekutagarriaren bidea
settings-whisper-browse = Arakatu...
settings-whisper-help = Motorra ez dago barne. Instalatu whisper.cpp zure banaketaren paketetik edo haren bertsio-orritik, eta aukeratu exekutagarria hemen.
settings-models = GGML modeloak
settings-model-download = Deskargatu
settings-model-cached = Cachean
settings-model-downloading = Deskargatzen...
settings-discovery-started = Ereduen gaitasunak deskubritzen...
settings-discovery-done = { $models } modeloak, { $confirmed } gaitasuna baieztatuta.
settings-discovery-failed = Hornitzailea gorde da, baina ezin izan dira aurkitu bere gaitasunak: { $reason }
settings-discovery-no-key = Hornitzailea gorde da. Ez dago bere gaitasunak ezagutzeko gakorik.
settings-chain-title = Trebetasunaren araberako kate eredua
settings-chain-capability = Trebetasuna
settings-chain-capability-name = Katearen trebetasuna
settings-chain-add = Gehitu eredu bat { $capability } katean
settings-chain-add-empty = Ez da aurkitu trebetasun honetarako eredurik. Konfiguratu hornitzaile bat Ctrl+1-en.
settings-chain-empty = { $capability } katean oraindik ez dago modelorik.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Eraman gora { $model } { $provider }, lehentasuna { $position }
settings-chain-down = Mugitu { $model }-ren { $provider } behera, lehentasuna { $position }
settings-chain-remove = Kendu { $provider }-ren { $model } katetik
settings-chain-capability-changed = Trebetasuna: { $capability }
settings-chain-model-added = { $model } { $capability } katean gehitu da
settings-chain-model-removed = { $model } katetik kenduta
settings-chain-default-model = e
settings-provider-added-cleared = { $id } hornitzailea gehitu da. Inprimakia garbitu da.
settings-chain-list-name = { $capability } kateko ereduak
settings-chain-row-accessible = { $model } eredua, { $provider } hornitzailea, lehentasuna { $position }
settings-saved-reloaded = Gorde. Zerbitzua dagoeneko konfigurazio berria erabiltzen ari da ({ $revision } berrikuspena).
settings-saved-without-service = Gorde. Zerbitzua ez dago martxan; abiaraztean erabiliko du konfigurazio hori.
settings-saved-not-applied = Gorde, baina zerbitzuak ez du aplikatu: { $reason }
settings-chain-add-complete = Hori egin dezakeen aurkitutako eredu bakoitza katean dago jada. Kendu bat aldatzeko.
transcribe-dialog-title = Hedabideak transkribatu
transcribe-dialog-language = Audio hizkuntza
transcribe-action = Transkribatu
cancel = Utzi
settings-api-key-add = Gehitu gakoa
settings-api-key-manage = Kudeatu gakoa
settings-api-key-create = Sortu
settings-api-key-replace = Ordezkatu
settings-api-key-close = Itxi
settings-api-key-dialog-title = API gakoa
settings-api-key-target-env = { $name } ingurune-aldagaia sortuko da
settings-api-key-target-store = Sistema dendan gordeko da { $name } gisa
settings-api-key-present = Dagoeneko gako bat dago { $where }-en
settings-api-key-absent = Ez dago gakorik { $where }-n
settings-api-key-needs-name = Eman izena lehenik kredentzialari
settings-api-key-deleted = Gakoa ezabatu da
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = Hornitzaile honek ez du gakorik erabiltzen
