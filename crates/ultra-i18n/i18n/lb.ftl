# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Luxembourgish (lb).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en luxemburgués (CLDR: one, other).

app-name = Ultra Captions
app-description = En zougänglechen Ënnertitel-Editeur, deen automatesch Transkriptioun mat lokalem Whisper a Zäitsetze vun der Tastatur kombinéiert. Deel vun der Ultra-Famill vun zougänglecher Software.

status-ready = Bereet.
status-loaded = Gelueden: { $file }
status-mark-start = Ufank markéiert um { $time }.
status-mark-snapped = De Schnëtt op dat noost Wuert geréckelt: { $time }
status-mark-snapped-start = Start markéiert bei { $time } (Wuertrand)
status-mark-snapped-end = Enn markéiert bei { $time } (Wuertrand)
status-word-no-fallback = D'Wortniveau-Transkriptioun huet keng extern Alternativ. Wann Groq net disponibel ass, gëtt d'Transkriptioun ouni Wuertzäiten gemaach.
status-mark-end = Enn markéiert um { $time }.
status-transcribing = Transkriptioun - dëst kann eng Zäit daueren fir méi laang Dateien ...
status-transcription-failed = D'Transkriptioun ass feelgeschlo: { $error }

status-transcription-done = { $count ->
    [one] Transkriptioun fäerdeg: { $count_text } Zeil. Kontrolléier d'Zäiten a korrigéier se wann néideg.
   *[other] Transkriptioun fäerdeg: { $count_text } Zeilen. Kontrolléier d'Zäiten a korrigéier se wann néideg.
}

status-imported = { $count ->
    [one] { $count_text } Zeil importéiert vun { $file }.
   *[other] { $count_text } Zeilen importéiert vun { $file }.
}

status-exported = { $count ->
    [one] { $count_text } Zeil exportéiert op { $file }.
   *[other] { $count_text } Zeilen exportéiert op { $file }.
}

status-exported-without-words = Word-Niveau Marken ginn net am { $format } Format gespäichert.



error-whisper-not-found = Whisper Motor net fonnt. Et kann aus der Astellungsfenster erofgeluede ginn, a Lokal Komponenten; dëst ass whisper.cpp, net d'Python Versioun. Projet Säit: https://github.com/ggml-org/whisper.cpp
error-whisper-start = De Whisper-Prozess konnt net gestart ginn.
error-whisper-no-output = Whisper ass fäerdeg, huet awer keng .srt-Datei erstallt.
error-open-media = D'Datei konnt net opgemaach ginn: { $error }

toolbar-open-media = Medien opmaachen...
toolbar-open-media-help = Mediendatei opmaachen
toolbar-transcribe = Transkribéieren Medien
toolbar-transcribe-help = Transkriptioun vun der Mediendatei
toolbar-import-subtitles = Import Ënnertitelen
toolbar-import-subtitles-help = Importéiert eng Ënnertiteldatei
toolbar-export-subtitles = Export Ënnertitelen
toolbar-export-subtitles-help = Export den Ënnertitelen op eng Datei
toolbar-new-line = Nei Zeil (Ctrl+N)
toolbar-new-line-help = Eng nei Ënnertitelzeil derbäisetzen
toolbar-delete-line = Zeil läschen
toolbar-delete-line-help = Déi ausgewielt Ënnertitelzeil läschen

list-captions = Ënnertitelzeilen
column-start = Ufank
column-end = Enn
column-text = Text

caption-row-label = { $number } vun { $total }: { $start } zu { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } vun { $total }: { $start } – { $end } { $text }
list-empty-line = Leer Zeil
list-line-shortened = { $text }…

words-show = Wierder weisen
words-hide = Wierder verstoppen
words-count = { $count } Wierder
words-line = { $text } ({ $start }–{ $end })
words-announce = Wierder vun Linn { $number }: { $words }
words-hidden = Wierder verstoppt
words-none = Dës Linn huet keng Wierder.

frame-label = Video-Frame
frame-label-state = { $label }: { $state }
frame-previous = Vireg Frame
frame-next = Nächste Frame
frame-position = Frame { $number }, um { $time }
frame-playing = De Video spillt
frame-paused = De Video ass op { $time } gestoppt

timeline-label = Playback Positioun
timeline-position = { $position } vun { $duration }
timeline-position-only = Positioun { $position }

frame-describe = Frame beschreiwen
frame-description = Frame um { $time }: { $description }
section-media = Medien
section-frame = Kader
section-edit = Redaktioun
section-translation = Iwwersetzung
translation-language = Zilsprooch: { $language }
translation-tone = Toun: { $tone }
translation-tone-formal = Formell
translation-tone-informal = Informell
translation-tone-neutral = Neutral
translation-tone-tecnico = Technesch
translation-tone-literario = literaresch
translation-glossary = Glossar vun Begrëffer, eng pro Zeil, als Begrëff: Iwwersetzung
translation-requirements = Benotzerdefinéiert Ufuerderunge fir d'Iwwersetzung
translation-button = Iwwersetzt all Linnen op { $language }
translation-progress = Iwwersetzung Fortschrëtter
translation-progress-text = Iwwersetzung, Batch { $done } vun { $total }
translation-empty = Et gi nach keng Zeilen ze iwwersetzen.
status-translating = Iwwersetzen ...
status-translation-done = Iwwersetzung fäerdeg: { $translated } Zeilen iwwersat, { $failed } gescheitert.
status-translation-failed = D'Iwwersetzung ass gescheitert: { $error }
status-no-translation-route = Et gi keng Iwwersetzungsmodeller konfiguréiert. Setzt se an Astellungen op, Sektioun 3.
list-row-translation-failed = { $text } (net iwwersat)
frame-hint = { $frame }. Pfeile: réckelen ee Frame. Kontroll D: beschreiwen et.
frame-no-vision = Et ass kee Vision-Provider ageriicht.
status-focus-failed = De Fokus ass net op dës Sektioun geplënnert.
status-describing = De Frame beschreiwen ...

detail-selected-line = Ausgewielt Zeil
detail-text-label = Text:
detail-text-help = Ënnertiteltext vun der ausgewielter Zeil
detail-start-label = Ufank:
detail-end-label = Enn:

mark-start = Ufank op der aktueller Positioun markéieren ( [ )
mark-start-help = Ufankszäit op der aktueller Ofspillpositioun markéieren
mark-end = Enn op der aktueller Positioun markéieren ( ] )
mark-end-help = Endzäit op der aktueller Ofspillpositioun markéieren

play-pause = Ofspillen / Paus (Espace)
play-pause-help = Ofspillen oder pauséieren
playback-position = Ofspillpositioun

dialog-filter-media = Mediendateien
dialog-filter-subtitles = Ënnertitel Dateien
dialog-filter-all = All Dateien
dialog-format = Format
dialog-save-as = Späicheren als { $format }

close = Zoumaachen

language-announce = Sprooch: { $language }
language-switch = D'Interface op { $language } ëmstellen
menu-settings = Astellungen
menu-interface-language = Interface Sprooch: { $language }
menu-bar-name = Astellungsmenü
status-label = Status

settings-title = AI-Ubidder
settings-base-url = Basis-URL
settings-api-key = API-Schlëssel
settings-test-connection = Verbindung testen
settings-testing = D'Verbindung gëtt getest...
settings-test-done = Fäerdeg
settings-test-failed = Feelgeschloen
settings-connection-ok = Verbindung erfollegräich. Disponibel Modeller: { $count }
settings-connection-error = Feeler: { $reason }
settings-api-key-from-env = D'Ëmweltvariabel { $name } gëtt benotzt
settings-api-key-save = Am Systemschlësselring späicheren
settings-api-key-forget = Aus dem Systemschlësselring läschen
settings-api-key-stored = Am Systemschlësselring gespäichert
settings-model = Modell
settings-provider-local-whisper = Lokale Whisper (kee Schlëssel néideg)
settings-save = Astellungen späicheren
settings-hint = Loosst d'Adress eidel fir lokale Whisper ze benotzen.
status-settings-saved = Astellungen gespäichert.
status-line-count = { $count ->
    [one] { $count_text } Ënnertitelzeil
   *[other] { $count_text } Ënnertitelzeilen
}
error-missing-key = En externen Ubidder brauch en API-Schlëssel.
error-settings = D'Astellungen konnten net gespäichert ginn: { $error }
error-no-media = Et ass keng Mediendatei opgemaach.

media-info = Medieninformatioun fir { $file }
media-duration = Dauer: { $duration }
media-no-duration = Dauer: onbekannt
media-audio = Audio: { $channels } Kanäl bei { $rate } Hz
media-no-audio = Keng Audiospur
media-has-video = Videospur: hei
media-no-video = Videospur: net hei

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ubidder bäisetzen
settings-section-providers = 2. Konfiguréiert Ubidder
settings-section-chains = 3. Ubidder-Ketten
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Beräich: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } vu { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = verfügbar
settings-add-pending = fëllt fir d'éischt déi néideg Felder aus
# El selector de modelos y su estado.
settings-model-selector = Whisper-Modell
settings-model-pending = { $name }: waart op den Eroflueden
settings-model-downloading-name = { $name }: gëtt erofgelueden... { $percent } %
settings-model-ready = { $name }: prett ze benotzen
settings-model-delete = Modell { $name } ewechhuelen
settings-model-deleted = Modell { $name } ewechgeholl
settings-model-delete-failed = De Modell konnt net ewechgeholl ginn: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-Modeller






settings-providers = Ubidder
settings-provider = Ubidder
settings-identifier = Identifiant
settings-name = Numm
settings-api-flavour = API-Dialekt
settings-credential-kind = Typ vun Umellungsdonnéeën
settings-credential-env = Ëmfeldvariabel
settings-credential-keyring = Systemschlësselring
settings-credential-none = Keng (lokal Service)
settings-credential-name = Numm vun der Variabel oder vum Schlësselring-Antrag
settings-credential-missing = Den Numm vun den Umellungsdonnéeë feelt.
settings-capabilities = Fähegkeeten
settings-add-provider = Ubidder bäisetzen
settings-edit = Änneren
settings-remove = Ewechhuelen
settings-remove-confirm = Den Ubidder { $name } ewechhuelen?
settings-cancel = Ofbriechen
settings-remove-yes = Jo, ewechhuelen
settings-remove-no = Nee
settings-move-up = No uewen réckelen
settings-move-down = No ënnen réckelen
settings-add-to-chain = Bei d'Kette bäisetzen
settings-no-chain = Keng Kette: nach bedéngt se keen
settings-ready = Bereet
settings-unavailable = Net verfügbar: { $reason }
settings-status = Status vun den Astellungen
settings-saved = Astellungen gespäichert.
settings-provider-saved = Ubidder gespäichert.
settings-provider-removed = Ubidder ewechgeholl.
settings-done = Fäerdeg.
# ── Componentes locales ────────────────────
settings-local-components = Lokal Komponenten
settings-local-intro = Alles op dëser Säit gëtt an Ären eegenen Dossier erofgelueden. Am System gëtt näischt installéiert.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg gëtt gebraucht fir Audio a Video ze verschaffen. Ouni et kann d'Applikatioun keng Videofichieren transkribéieren.
settings-ffmpeg-install = FFmpeg nokucken oder installéieren
settings-ffmpeg-installed = Installéiert an { $path }
settings-ffmpeg-missing = Net fonnt
settings-ffmpeg-downloading = Gëtt erofgelueden...
settings-ffmpeg-progress = Gëtt erofgelueden: { $percent } %
settings-ffmpeg-unpacking = Gëtt ausgepackt...
settings-whisper-engine = Whisper-Motor
settings-whisper-help = De Motor ass net abegraff. Luet et erof mam Knäppchen hei ënnen, oder installéiert whisper.cpp mat der Hand vun https://github.com/ggml-org/whisper.cpp. D'Applikatioun fënnt Whisper-Cli vu sech selwer: um PATH, nieft der Applikatioun, oder wou se scho konfiguréiert war.
settings-whisper-download = Check oder download whisper.cpp
settings-models = GGML-Modeller
settings-model-download = Eroflueden
settings-model-cached = Am Cache
settings-model-downloading = Gëtt erofgelueden...
settings-tree-announce = Sektiounen Bam: { $section }
settings-tree-focus-failed = Konnt de Fokus net op de Sektiounsbam réckelen.
settings-method-title = Wéi et ze installéieren
settings-method-ask = Wielt d'Installatiounsmethod:
settings-method-download = Direkten Download
settings-method-install = Installéieren
settings-method-none = Keen installéiert Tool weess wéi dat eleng ze maachen.
settings-method-failed = { $method } konnt et net installéieren: { $reason }. Et probéiert: { $command }
settings-path-added = Dossier dobäi op de PATH: { $path } ({ $before } -> { $after } Entréen).
settings-path-already = Den Dossier { $path } war schonn um PATH ({ $before } Entréen).
settings-path-restart = Mellt Iech un an zréck an sou datt d'Programmer déi scho op sinn et gesinn.
settings-path-failed = Konnt { $path } net op de PATH addéieren: { $reason }
settings-model-no-engine = D'Modeller liewen am Models Dossier vum whisper.cpp Motor, sou datt de Motor als éischt kënnt: benotzt de Knäppchen uewen.
settings-discovery-started = Entdeckt Modellfäegkeeten ...
settings-discovery-done = { $models } Modeller, { $confirmed } mat enger bestätegt Fäegkeet.
settings-discovery-failed = Provider gespäichert, awer seng Fäegkeeten konnten net entdeckt ginn: { $reason }
settings-discovery-no-key = Provider gespäichert. Et gëtt kee Schlëssel fir seng Fäegkeeten ze entdecken.
settings-chain-title = Modell Kette duerch Fäegkeet
settings-chain-capability = Fäegkeet
settings-chain-capability-name = Kette Fäegkeet
settings-chain-add = Füügt e Modell an d'{ $capability } Kette
settings-chain-add-empty = Keng Modeller fir dës Fäegkeet entdeckt. Konfiguréiert e Provider an Ctrl+1.
settings-chain-empty = Kee Modell an der { $capability } Kette nach.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Beweegt { $model } vun { $provider } erop, Prioritéit { $position }
settings-chain-down = Beweegt { $model } vun { $provider } erof, Prioritéit { $position }
settings-chain-remove = Ewechzehuelen { $model } vun { $provider } aus der Kette
settings-chain-capability-changed = Fäegkeet: { $capability }
settings-chain-model-added = { $model } der { $capability } Kette dobäi
settings-chain-model-removed = { $model } aus der Kette geläscht
settings-chain-default-model = S
settings-provider-added-cleared = Provider { $id } dobäi. Form geläscht.
settings-chain-list-name = Modeller an der { $capability } Kette
settings-chain-row-accessible = Modell { $model }, Provider { $provider }, Prioritéit { $position }
settings-saved-reloaded = Gespäichert. De Service benotzt schonn déi nei Konfiguratioun (Versioun { $revision }).
settings-saved-without-service = Gespäichert. De Service leeft net; et wäert dës Konfiguratioun benotzen wann se ufänkt.
settings-saved-not-applied = Gespäichert, awer de Service huet et net ugewannt: { $reason }
settings-chain-add-complete = All entdeckte Modell deen dat maache kann ass schonn an der Kette. Ewechzehuelen engem et ze änneren.
transcribe-dialog-title = Transkriptioun vun de Medien
transcribe-dialog-language = Audio Sprooch
transcribe-action = Transkriptioun
cancel = Ofbriechen
settings-api-key-add = Füügt Schlëssel
settings-api-key-manage = Schlëssel verwalten
settings-api-key-create = Schafen
settings-api-key-replace = Ersetzen
settings-api-key-close = Zoumaachen
settings-api-key-dialog-title = API Schlëssel
settings-api-key-target-env = D'Ëmweltvariabel { $name } gëtt erstallt
settings-api-key-target-store = Et gëtt am System Store als { $name } gespäichert
settings-api-key-present = Et gëtt schonn e Schlëssel an { $where }
settings-api-key-absent = Et gëtt kee Schlëssel an { $where }
settings-api-key-needs-name = Gitt d'Umeldungsinformatioun en Numm fir d'éischt
settings-api-key-deleted = Schlëssel geläscht
settings-api-key-restart = Restart de Service sou datt et et gesäit
settings-api-key-not-needed = Dëse Provider benotzt kee Schlëssel
