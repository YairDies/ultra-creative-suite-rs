# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Estonian (et).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El estonio tiene one/other, pero tras un numeral va el partitivo singular, así que las dos
# ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan los mismos
# mensajes.

app-name = Ultra Captions
app-description = Juurdepääsetav subtiitrite redaktor, mis ühendab automaatse transkribeerimise kohaliku Whisperiga ja aja seadmise klaviatuurilt. Osa Ultra juurdepääsetavate programmide perest.

status-ready = Valmis.
status-loaded = Laaditud: { $file }
status-mark-start = Algus märgitud kohas { $time }.
status-mark-snapped = Lõige viidud lähima sõna juurde: { $time }
status-mark-snapped-start = Algus on märgitud { $time } (sõna serv)
status-mark-snapped-end = Lõpp tähistatud punktiga { $time } (sõna serv)
status-word-no-fallback = Sõnatasemelisel transkribeerimisel pole välist varuvõimalust. Kui Groq pole saadaval, kasutatakse transkribeerimist ilma sõnade aegadeta.
status-mark-end = Lõpp märgitud kohas { $time }.
status-transcribing = Transkribeerimine – pikemate failide puhul võib see veidi aega võtta...
status-transcription-failed = Transkribeerimine ebaõnnestus: { $error }

status-transcription-done = { $count ->
    [one] Transkribeerimine valmis: { $count_text } rida. Kontrolli ajastust ja vajadusel paranda.
   *[other] Transkribeerimine valmis: { $count_text } rida. Kontrolli ajastust ja vajadusel paranda.
}

status-imported = { $count ->
    [one] { $count_text } rida imporditud failist { $file }.
   *[other] { $count_text } rida imporditud failist { $file }.
}

status-exported = { $count ->
    [one] { $count_text } rida eksporditud faili { $file }.
   *[other] { $count_text } rida eksporditud faili { $file }.
}

status-exported-without-words = Sõnataseme märke ei salvestata vormingus { $format }.



error-whisper-not-found = Sosina mootorit ei leitud. Selle saab alla laadida seadete aknast Kohalikud komponendid; see on whisper.cpp, mitte Pythoni versioon. Projekti leht: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisperi protsessi ei õnnestunud käivitada.
error-whisper-no-output = Whisper lõpetas, aga ei loonud .srt-faili.
error-open-media = Faili ei õnnestunud avada: { $error }

toolbar-open-media = Ava meedia...
toolbar-open-media-help = Ava meediafail
toolbar-transcribe = Transkribeeri meedia
toolbar-transcribe-help = Transkribeeri meediumifail
toolbar-import-subtitles = Importige subtiitrid
toolbar-import-subtitles-help = Importige subtiitrite fail
toolbar-export-subtitles = Ekspordi subtiitrid
toolbar-export-subtitles-help = Subtiitrite eksportimine faili
toolbar-new-line = Uus rida (Ctrl+N)
toolbar-new-line-help = Lisa uus subtiitri rida
toolbar-delete-line = Kustuta rida
toolbar-delete-line-help = Kustuta valitud subtiitri rida

list-captions = Subtiitri read
column-start = Algus
column-end = Lõpp
column-text = Tekst

caption-row-label = { $number } või { $total }: { $start } kuni { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } või { $total }: { $start } – { $end } { $text }
list-empty-line = Tühi rida
list-line-shortened = { $text }…

words-show = Näita sõnu
words-hide = Peida sõnad
words-count = { $count } sõnad
words-line = { $text } ({ $start }–{ $end })
words-announce = Rea sõnad { $number }: { $words }
words-hidden = Sõnad peidetud
words-none = Sellel real pole sõnu.

frame-label = Videokaader
frame-label-state = { $label }: { $state }
frame-previous = Eelmine kaader
frame-next = Järgmine kaader
frame-position = Kaader { $number }, kell { $time }
frame-playing = Videot esitatakse
frame-paused = Video on peatatud ajal { $time }

timeline-label = Taasesituse asend
timeline-position = { $position } või { $duration }
timeline-position-only = Asend { $position }

frame-describe = Kirjelda kaadrit
frame-description = Kaader kell { $time }: { $description }
section-media = Meedia
section-frame = Raam
section-edit = Redigeerimine
section-translation = Tõlge
translation-language = Sihtkeel: { $language }
translation-tone = Toon: { $tone }
translation-tone-formal = Ametlik
translation-tone-informal = Mitteametlik
translation-tone-neutral = Neutraalne
translation-tone-tecnico = Tehniline
translation-tone-literario = Kirjanduslik
translation-glossary = Terminite sõnastik, üks rea kohta, terminina: tõlge
translation-requirements = Kohandatud nõuded tõlkele
translation-button = Tõlgi kõik read { $language } keelde
translation-progress = Tõlke edenemine
translation-progress-text = Tõlkimine, partii { $done }/{ $total }
translation-empty = Tõlkimiseks pole veel ridu.
status-translating = Tõlkimine...
status-translation-done = Tõlge lõpetatud: tõlgitud { $translated } rida, { $failed } ebaõnnestus.
status-translation-failed = Tõlge ebaõnnestus: { $error }
status-no-translation-route = Tõlkemudeleid pole konfigureeritud. Seadistage need jaotises Seaded jaotises 3.
list-row-translation-failed = { $text } (tõlkimata)
frame-hint = { $frame }. Nooled: liigutage ühte kaadrit. Kontroll D: kirjelda seda.
frame-no-vision = Nägemisteenuse pakkujat pole seadistatud.
status-focus-failed = Fookus ei liikunud sellele lõigule.
status-describing = Raami kirjeldamine...

detail-selected-line = Valitud rida
detail-text-label = Tekst:
detail-text-help = Valitud rea subtiitri tekst
detail-start-label = Algus:
detail-end-label = Lõpp:

mark-start = Märgi algus praeguses kohas ( [ )
mark-start-help = Märgi algusaeg praeguses esituse kohas
mark-end = Märgi lõpp praeguses kohas ( ] )
mark-end-help = Märgi lõpuaeg praeguses esituse kohas

play-pause = Esita / Paus (Tühik)
play-pause-help = Esita või peata esitus
playback-position = Esituse koht

dialog-filter-media = Meediafailid
dialog-filter-subtitles = Subtiitrite failid
dialog-filter-all = Kõik failid
dialog-format = Vorming
dialog-save-as = Salvesta kui { $format }

close = Sulge

language-announce = Keel: { $language }
language-switch = Vaheta liides keelele { $language }
menu-settings = Seaded
menu-interface-language = Liidese keel: { $language }
menu-bar-name = Seadete menüü
status-label = Olek

settings-title = AI-teenusepakkujad
settings-base-url = Baas-URL
settings-api-key = API-võti
settings-test-connection = Testi ühendust
settings-testing = Ühenduse testimine...
settings-test-done = Valmis
settings-test-failed = Ebaõnnestus
settings-connection-ok = Ühendus õnnestus. Saadaolevad mudelid: { $count }
settings-connection-error = Viga: { $reason }
settings-api-key-from-env = Kasutatakse keskkonnamuutujat { $name }
settings-api-key-save = Salvesta süsteemsesse võtmerõngasse
settings-api-key-forget = Eemalda süsteemsest võtmerõngast
settings-api-key-stored = Salvestatud süsteemsesse võtmerõngasse
settings-model = Mudel
settings-provider-local-whisper = Kohalik Whisper (võtit pole vaja)
settings-save = Salvesta seaded
settings-hint = Jäta aadress tühjaks, et kasutada kohalikku Whisperit.
status-settings-saved = Seaded salvestatud.
status-line-count = { $count ->
    [one] { $count_text } subtiitri rida
   *[other] { $count_text } subtiitri rida
}
error-missing-key = Kaugteenusepakkuja vajab API-võtit.
error-settings = Seadeid ei õnnestunud salvestada: { $error }
error-no-media = Ühtegi meediafaili pole avatud.

media-info = Meediateave: { $file }
media-duration = Kestus: { $duration }
media-no-duration = Kestus: teadmata
media-audio = Heli: { $channels } kanalit sagedusel { $rate } Hz
media-no-audio = Helirida puudub
media-has-video = Videorada: on
media-no-video = Videorada: puudub

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Lisa teenusepakkuja
settings-section-providers = 2. Seadistatud teenusepakkujad
settings-section-chains = 3. Teenusepakkujate ahelad
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Jaotis: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = saadaval
settings-add-pending = täitke esmalt kohustuslikud väljad
# El selector de modelos y su estado.
settings-model-selector = Whisperi mudel
settings-model-pending = { $name }: ootab allalaadimist
settings-model-downloading-name = { $name }: allalaadimine... { $percent } %
settings-model-ready = { $name }: kasutamiseks valmis
settings-model-delete = Eemalda mudel { $name }
settings-model-deleted = Mudel { $name } eemaldatud
settings-model-delete-failed = Mudelit ei õnnestunud eemaldada: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisperi mudelid






settings-providers = Teenusepakkujad
settings-provider = Teenusepakkuja
settings-identifier = Identifikaator
settings-name = Nimi
settings-api-flavour = API dialekt
settings-credential-kind = Mandaadi tüüp
settings-credential-env = Keskkonnamuutuja
settings-credential-keyring = Süsteemne võtmerõngas
settings-credential-none = Puudub (kohalik teenus)
settings-credential-name = Muutuja või võtmerõnga kirje nimi
settings-credential-missing = Mandaadi nimi puudub.
settings-capabilities = Võimalused
settings-add-provider = Lisa teenusepakkuja
settings-edit = Muuda
settings-remove = Eemalda
settings-remove-confirm = Eemaldada teenusepakkuja { $name }?
settings-cancel = Loobu
settings-remove-yes = Jah, eemalda
settings-remove-no = Ei
settings-move-up = Liiguta üles
settings-move-down = Liiguta alla
settings-add-to-chain = Lisa ahelasse
settings-no-chain = Ahelat pole: veel ei teeninda seda keegi
settings-ready = Valmis
settings-unavailable = Pole saadaval: { $reason }
settings-status = Seadete olek
settings-saved = Seaded on salvestatud.
settings-provider-saved = Teenusepakkuja on salvestatud.
settings-provider-removed = Teenusepakkuja on eemaldatud.
settings-done = Valmis.
# ── Componentes locales ────────────────────
settings-local-components = Kohalikud komponendid
settings-local-intro = Kõik sellel lehel laaditakse alla teie enda kausta. Süsteemi midagi ei installita.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg on vajalik heli ja video töötlemiseks. Ilma selleta ei saa rakendus videofaile transkribeerida.
settings-ffmpeg-install = Kontrolli või installi FFmpeg
settings-ffmpeg-installed = Installitud asukohta { $path }
settings-ffmpeg-missing = Ei leitud
settings-ffmpeg-downloading = Allalaadimine...
settings-ffmpeg-progress = Allalaadimine: { $percent } %
settings-ffmpeg-unpacking = Lahtipakkimine...
settings-whisper-engine = Whisperi mootor
settings-whisper-help = Mootor ei kuulu komplekti. Laadige see alla alloleva nupuga või installige whisper.cpp käsitsi saidilt https://github.com/ggml-org/whisper.cpp. Rakendus leiab whisper-cli ise: PATH-lt, rakenduse kõrvalt või sealt, kus see oli juba konfigureeritud.
settings-whisper-download = Kontrollige või laadige alla whisper.cpp
settings-models = GGML-mudelid
settings-model-download = Laadi alla
settings-model-cached = Vahemälus
settings-model-downloading = Allalaadimine...
settings-tree-announce = Sektsioonide puu: { $section }
settings-tree-focus-failed = Fookust ei saanud jaotiste puule liigutada.
settings-method-title = Kuidas seda installida
settings-method-ask = Valige installimisviis:
settings-method-download = Otsene allalaadimine
settings-method-install = Installige
settings-method-none = Ükski installitud tööriist ei tea, kuidas seda üksi teha.
settings-method-failed = { $method } ei saanud seda installida: { $reason }. See proovis: { $command }
settings-path-added = Teele PATH lisatud kaust: { $path } ({ $before } -> { $after } kirjed).
settings-path-already = Kaust { $path } oli juba teel PATH ({ $before } kirjed).
settings-path-restart = Logige välja ja uuesti sisse, et juba avatud programmid seda näeksid.
settings-path-failed = { $path } ei saanud teele PATH lisada: { $reason }
settings-model-no-engine = Mudelid asuvad whisper.cpp mootori mudelite kaustas, nii et mootor on esikohal: kasutage ülal olevat nuppu.
settings-discovery-started = Mudeli võimaluste avastamine...
settings-discovery-done = { $models } mudelid, { $confirmed } kinnitatud võimekusega.
settings-discovery-failed = Pakkuja salvestati, kuid selle võimalusi ei õnnestunud tuvastada: { $reason }
settings-discovery-no-key = Pakkuja salvestatud. Puudub võti, mille abil selle võimeid avastada.
settings-chain-title = Mudelkett oskuste järgi
settings-chain-capability = Oskus
settings-chain-capability-name = Keti oskus
settings-chain-add = Lisage { $capability } ketti mudel
settings-chain-add-empty = Selle oskuse jaoks ei leitud ühtegi mudelit. Pakkuja seadistamine klahvikombinatsiooniga Ctrl+1.
settings-chain-empty = { $capability } ketis pole veel ühtegi mudelit.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Liigutage { $model } või { $provider } üles, prioriteet { $position }
settings-chain-down = Liigutage { $model } või { $provider } alla, prioriteet { $position }
settings-chain-remove = Eemaldage { $model } ja { $provider } ketist
settings-chain-capability-changed = Oskus: { $capability }
settings-chain-model-added = { $model } lisati { $capability } ketti
settings-chain-model-removed = { $model } keti küljest eemaldatud
settings-chain-default-model = v
settings-provider-added-cleared = Lisatud on teenusepakkuja { $id }. Vorm tühjendatud.
settings-chain-list-name = Mudelid ahelas { $capability }
settings-chain-row-accessible = Mudel { $model }, pakkuja { $provider }, prioriteet { $position }
settings-saved-reloaded = Salvestatud. Teenus kasutab juba uut konfiguratsiooni (redaktsioon { $revision }).
settings-saved-without-service = Salvestatud. Teenus ei tööta; see kasutab seda konfiguratsiooni käivitamisel.
settings-saved-not-applied = Salvestatud, kuid teenus seda ei rakendanud: { $reason }
settings-chain-add-complete = Iga avastatud mudel, mis seda suudab, on juba ahelas. Selle muutmiseks eemaldage üks.
transcribe-dialog-title = Transkribeeri meedia
transcribe-dialog-language = Heli keel
transcribe-action = Transkribeerimine
cancel = Tühista
settings-api-key-add = Lisa võti
settings-api-key-manage = Võtme haldamine
settings-api-key-create = Loo
settings-api-key-replace = Asenda
settings-api-key-close = Sule
settings-api-key-dialog-title = API võti
settings-api-key-target-env = Luuakse keskkonnamuutuja { $name }
settings-api-key-target-store = See salvestatakse süsteemipoodi nimega { $name }
settings-api-key-present = { $where }-is on võti juba olemas
settings-api-key-absent = { $where }-is pole võtit
settings-api-key-needs-name = Esmalt andke mandaadile nimi
settings-api-key-deleted = Võti kustutatud
settings-api-key-restart = Taaskäivitage teenus, et see seda näeks
settings-api-key-not-needed = See pakkuja ei kasuta võtit
