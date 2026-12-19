# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Slovenian (sl).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/two/few/other. El esloveno conserva el DUAL: «1 vrstica», «2 vrstici»,
# «3 vrstice», «5 vrstic». De 5 en adelante el sustantivo va en genitivo plural, como confirma
# la gramática eslovena (Wikipedia, Slovene numerals: «from 5 onwards ... the following noun is
# put in the genitive plural»). En ejecución se ve 1, 3 y 1234; la rama [two] del dual está
# escrita con criterio y no vista funcionar.

app-name = Ultra Captions
app-description = Dostopen urejevalnik podnapisov, ki združuje samodejno prepisovanje z lokalnim Whisperjem in nastavljanje časa s tipkovnico. Del družine Ultra dostopnih programov.

status-ready = Pripravljeno.
status-loaded = Naloženo: { $file }
status-mark-start = Začetek označen ob { $time }.
status-mark-snapped = Rez je premaknjen na najbližjo besedo: { $time }
status-mark-snapped-start = Začetek označen pri { $time } (rob besede)
status-mark-snapped-end = Konec označen pri { $time } (rob besede)
status-word-no-fallback = Prepis na ravni besed nima zunanje zamenjave. Če Groq ni na voljo, bo prepis izveden brez časov besed.
status-mark-end = Konec označen ob { $time }.
status-transcribing = Prepisovanje — to lahko traja nekaj časa za daljše datoteke ...
status-transcription-failed = Prepisovanje ni uspelo: { $error }

status-transcription-done = { $count ->
    [one] Prepisovanje je končano: { $count_text } vrstica. Preveri čase in jih po potrebi popravi.
    [two] Prepisovanje je končano: { $count_text } vrstici. Preveri čase in jih po potrebi popravi.
    [few] Prepisovanje je končano: { $count_text } vrstice. Preveri čase in jih po potrebi popravi.
   *[other] Prepisovanje je končano: { $count_text } vrstic. Preveri čase in jih po potrebi popravi.
}

status-imported = { $count ->
    [one] Uvožena { $count_text } vrstica iz { $file }.
    [two] Uvoženi { $count_text } vrstici iz { $file }.
    [few] Uvožene { $count_text } vrstice iz { $file }.
   *[other] Uvoženih { $count_text } vrstic iz { $file }.
}

status-exported = { $count ->
    [one] Izvožena { $count_text } vrstica v { $file }.
    [two] Izvoženi { $count_text } vrstici v { $file }.
    [few] Izvožene { $count_text } vrstice v { $file }.
   *[other] Izvoženih { $count_text } vrstic v { $file }.
}

status-exported-without-words = Besedne oznake se ne shranijo v formatu { $format }.



error-whisper-not-found = Motorja Whisper ni bilo mogoče najti. Prenesete ga lahko iz okna z nastavitvami v lokalnih komponentah; to je whisper.cpp, ne različica Python. Stran projekta: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Postopka Whisper ni bilo mogoče zagnati.
error-whisper-no-output = Whisper se je končal, a ni ustvaril datoteke .srt.
error-open-media = Datoteke ni bilo mogoče odpreti: { $error }

toolbar-open-media = Odpri medij...
toolbar-open-media-help = Odpri medijsko datoteko
toolbar-transcribe = Prepis medijev
toolbar-transcribe-help = Prepišite predstavnostno datoteko
toolbar-import-subtitles = Uvoz podnapisov
toolbar-import-subtitles-help = Uvozite datoteko s podnapisi
toolbar-export-subtitles = Izvozi podnapise
toolbar-export-subtitles-help = Izvozite podnapise v datoteko
toolbar-new-line = Nova vrstica (Ctrl+N)
toolbar-new-line-help = Dodaj novo vrstico podnapisov
toolbar-delete-line = Izbriši vrstico
toolbar-delete-line-help = Izbriši izbrano vrstico podnapisov

list-captions = Vrstice podnapisov
column-start = Začetek
column-end = Konec
column-text = Besedilo

caption-row-label = { $number } od { $total }: { $start } do { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } od { $total }: { $start } – { $end } { $text }
list-empty-line = Prazna vrstica
list-line-shortened = { $text }…

words-show = Pokaži besede
words-hide = Skrij besede
words-count = { $count } besede
words-line = { $text } ({ $start }–{ $end })
words-announce = Besede vrstice { $number }: { $words }
words-hidden = Besede skrite
words-none = Ta vrstica nima besed.

frame-label = Sličica videa
frame-label-state = { $label }: { $state }
frame-previous = Prejšnja sličica
frame-next = Naslednja sličica
frame-position = Sličica { $number }, ob { $time }
frame-playing = Video se predvaja
frame-paused = Video je zaustavljen na { $time }

timeline-label = Položaj predvajanja
timeline-position = { $position } od { $duration }
timeline-position-only = Položaj { $position }

frame-describe = Opiši sličico
frame-description = Sličica ob { $time }: { $description }
section-media = Mediji
section-frame = Okvir
section-edit = Urejanje
section-translation = Prevajanje
translation-language = Ciljni jezik: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formalno
translation-tone-informal = Neformalno
translation-tone-neutral = Nevtralno
translation-tone-tecnico = Tehnični
translation-tone-literario = Literarni
translation-glossary = Glosar izrazov, po eden v vrstico, kot izraz: prevod
translation-requirements = Zahteve po meri za prevod
translation-button = Prevedite vse vrstice v { $language }
translation-progress = Napredek prevoda
translation-progress-text = Prevajanje, serija { $done } od { $total }
translation-empty = Ni še nobene vrstice za prevod.
status-translating = Prevajanje ...
status-translation-done = Prevod končan: { $translated } vrstic prevedenih, { $failed } neuspešnih.
status-translation-failed = Prevod ni uspel: { $error }
status-no-translation-route = Konfiguriran ni noben model prevajanja. Nastavite jih v razdelku 3 v nastavitvah.
list-row-translation-failed = { $text } (neprevedeno)
frame-hint = { $frame }. Puščice: premik za en okvir. Nadzor D: opišite ga.
frame-no-vision = Noben ponudnik vida ni nastavljen.
status-focus-failed = Fokus se ni premaknil na ta del.
status-describing = Opis okvirja...

detail-selected-line = Izbrana vrstica
detail-text-label = Besedilo:
detail-text-help = Besedilo podnapisov izbrane vrstice
detail-start-label = Začetek:
detail-end-label = Konec:

mark-start = Označi začetek na trenutnem položaju ( [ )
mark-start-help = Označi začetni čas na trenutnem položaju predvajanja
mark-end = Označi konec na trenutnem položaju ( ] )
mark-end-help = Označi končni čas na trenutnem položaju predvajanja

play-pause = Predvajaj / Premor (Preslednica)
play-pause-help = Predvajaj ali ustavi
playback-position = Položaj predvajanja

dialog-filter-media = Medijske datoteke
dialog-filter-subtitles = Datoteke s podnapisi
dialog-filter-all = Vse datoteke
dialog-format = Oblika
dialog-save-as = Shrani kot { $format }

close = Zapri

language-announce = Jezik: { $language }
language-switch = Preklopi vmesnik na { $language }
menu-settings = nastavitve
menu-interface-language = Jezik vmesnika: { $language }
menu-bar-name = Meni z nastavitvami
status-label = Stanje

settings-title = Ponudniki AI
settings-base-url = Osnovni URL
settings-api-key = Ključ API
settings-test-connection = Preveri povezavo
settings-testing = Preverjanje povezave...
settings-test-done = Končano
settings-test-failed = Ni uspelo
settings-connection-ok = Povezava je uspela. Razpoložljivi modeli: { $count }
settings-connection-error = Napaka: { $reason }
settings-api-key-from-env = Uporablja se okoljska spremenljivka { $name }
settings-api-key-save = Shrani v sistemski snop ključev
settings-api-key-forget = Odstrani iz sistemskega snopa ključev
settings-api-key-stored = Shranjeno v sistemskem snopu ključev
settings-model = Model
settings-provider-local-whisper = Lokalni Whisper (ključ ni potreben)
settings-save = Shrani nastavitve
settings-hint = Pusti naslov prazen za uporabo lokalnega Whisperja.
status-settings-saved = Nastavitve so shranjene.
status-line-count = { $count ->
    [one] { $count_text } vrstica podnapisov
    [two] { $count_text } vrstici podnapisov
    [few] { $count_text } vrstice podnapisov
   *[other] { $count_text } vrstic podnapisov
}
error-missing-key = Oddaljeni ponudnik potrebuje ključ API.
error-settings = Nastavitev ni bilo mogoče shraniti: { $error }
error-no-media = Nobena medijska datoteka ni odprta.

media-info = Podatki o mediju za { $file }
media-duration = Trajanje: { $duration }
media-no-duration = Trajanje: neznano
media-audio = Zvok: { $channels } kanalov pri { $rate } Hz
media-no-audio = Ni zvočnega posnetka
media-has-video = Video posnetek: obstaja
media-no-video = Video posnetka ni

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Dodaj ponudnika
settings-section-providers = 2. Nastavljeni ponudniki
settings-section-chains = 3. Verige ponudnikov
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Razdelek: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } od { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = na voljo
settings-add-pending = najprej izpolnite obvezna polja
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: čaka na prenos
settings-model-downloading-name = { $name }: prenašanje... { $percent } %
settings-model-ready = { $name }: pripravljen za uporabo
settings-model-delete = Odstrani model { $name }
settings-model-deleted = Model { $name } odstranjen
settings-model-delete-failed = Modela ni bilo mogoče odstraniti: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modeli Whisper






settings-providers = Ponudniki
settings-provider = Ponudnik
settings-identifier = Identifikator
settings-name = Ime
settings-api-flavour = Narečje API
settings-credential-kind = Vrsta poverilnic
settings-credential-env = Okoljska spremenljivka
settings-credential-keyring = Sistemski snop ključev
settings-credential-none = Noben (lokalna storitev)
settings-credential-name = Ime spremenljivke ali vnosa v snopu ključev
settings-credential-missing = Manjka ime poverilnic.
settings-capabilities = Zmožnosti
settings-add-provider = Dodaj ponudnika
settings-edit = Uredi
settings-remove = Odstrani
settings-remove-confirm = Odstraniti ponudnika { $name }?
settings-cancel = Prekliči
settings-remove-yes = Da, odstrani
settings-remove-no = Ne
settings-move-up = Premakni gor
settings-move-down = Premakni dol
settings-add-to-chain = Dodaj v verigo
settings-no-chain = Ni verige: nihče je še ne streže
settings-ready = Pripravljeno
settings-unavailable = Ni na voljo: { $reason }
settings-status = Stanje nastavitev
settings-saved = Nastavitve shranjene.
settings-provider-saved = Ponudnik shranjen.
settings-provider-removed = Ponudnik odstranjen.
settings-done = Končano.
# ── Componentes locales ────────────────────
settings-local-components = Lokalne komponente
settings-local-intro = Vse na tej strani se prenese v vašo lastno mapo. V sistem se ne namesti nič.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potreben za obdelavo zvoka in videa. Brez njega aplikacija ne more prepisati video datotek.
settings-ffmpeg-install = Preveri ali namesti FFmpeg
settings-ffmpeg-installed = Nameščeno v { $path }
settings-ffmpeg-missing = Ni najdeno
settings-ffmpeg-downloading = Prenašanje...
settings-ffmpeg-progress = Prenašanje: { $percent } %
settings-ffmpeg-unpacking = Razširjanje...
settings-whisper-engine = Pogon Whisper
settings-whisper-help = Motor ni priložen. Prenesite ga s spodnjim gumbom ali ročno namestite whisper.cpp s https://github.com/ggml-org/whisper.cpp. Aplikacija najde whisper-cli sama: na PATH, poleg aplikacije ali kjer je že konfigurirana.
settings-whisper-download = Preverite ali prenesite whisper.cpp
settings-models = Modeli GGML
settings-model-download = Prenesi
settings-model-cached = V predpomnilniku
settings-model-downloading = Prenašanje...
settings-tree-announce = Drevo razdelkov: { $section }
settings-tree-focus-failed = Fokusa ni bilo mogoče premakniti na drevo razdelkov.
settings-method-title = Kako ga namestiti
settings-method-ask = Izberite način namestitve:
settings-method-download = Neposredni prenos
settings-method-install = Namestite
settings-method-none = Nobeno nameščeno orodje ne ve, kako to narediti samo.
settings-method-failed = { $method } ga ni mogel namestiti: { $reason }. Poskusilo je: { $command }
settings-path-added = Mapa dodana na PATH: { $path } ({ $before } -> { $after } vnosi).
settings-path-already = Mapa { $path } je že bila na POTI (vnosi { $before }).
settings-path-restart = Odjavite se in se znova prijavite, da ga vidijo že odprti programi.
settings-path-failed = { $path } ni bilo mogoče dodati v PATH: { $reason }
settings-model-no-engine = Modeli živijo v mapi modelov motorja whisper.cpp, zato je motor na prvem mestu: uporabite zgornji gumb.
settings-discovery-started = Odkrivanje zmogljivosti modela ...
settings-discovery-done = Modeli { $models }, { $confirmed } s potrjeno zmogljivostjo.
settings-discovery-failed = Ponudnik je shranjen, vendar njegovih zmogljivosti ni bilo mogoče odkriti: { $reason }
settings-discovery-no-key = Ponudnik shranjen. Ni ključa, s katerim bi odkrili njegove zmožnosti.
settings-chain-title = Model verige po spretnosti
settings-chain-capability = Spretnost
settings-chain-capability-name = Verižna spretnost
settings-chain-add = Dodajte model v verigo { $capability }
settings-chain-add-empty = Za to veščino ni bil odkrit noben model. Konfigurirajte ponudnika v Ctrl+1.
settings-chain-empty = V verigi { $capability } še ni nobenega modela.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Premakni { $model } od { $provider } navzgor, prednost { $position }
settings-chain-down = Premakni { $model } od { $provider } navzdol, prednost { $position }
settings-chain-remove = Odstranite { $model } od { $provider } iz verige
settings-chain-capability-changed = Spretnost: { $capability }
settings-chain-model-added = { $model } dodan v verigo { $capability }
settings-chain-model-removed = { $model } odstranjen iz verige
settings-chain-default-model = p
settings-provider-added-cleared = Dodan ponudnik { $id }. Obrazec počiščen.
settings-chain-list-name = Modeli v verigi { $capability }.
settings-chain-row-accessible = Model { $model }, ponudnik { $provider }, prednost { $position }
settings-saved-reloaded = Shranjeno. Storitev že uporablja novo konfiguracijo (revizija { $revision }).
settings-saved-without-service = Shranjeno. Storitev ne deluje; ob zagonu bo uporabil to konfiguracijo.
settings-saved-not-applied = Shranjeno, vendar ga storitev ni uporabila: { $reason }
settings-chain-add-complete = Vsak odkrit model, ki to zmore, je že v verigi. Odstranite eno, da jo spremenite.
transcribe-dialog-title = Transkribirajte medije
transcribe-dialog-language = Avdio jezik
transcribe-action = Prepis
cancel = Prekliči
settings-api-key-add = Dodaj ključ
settings-api-key-manage = Upravljanje ključa
settings-api-key-create = Ustvari
settings-api-key-replace = Zamenjaj
settings-api-key-close = Zapri
settings-api-key-dialog-title = API ključ
settings-api-key-target-env = Ustvarjena bo spremenljivka okolja { $name }
settings-api-key-target-store = V sistemsko shrambo bo shranjen kot { $name }
settings-api-key-present = V { $where } že obstaja ključ
settings-api-key-absent = V { $where } ni ključa
settings-api-key-needs-name = Najprej poimenujte poverilnico
settings-api-key-deleted = Ključ izbrisan
settings-api-key-restart = Znova zaženite storitev, da jo vidi
settings-api-key-not-needed = Ta ponudnik ne uporablja ključa
