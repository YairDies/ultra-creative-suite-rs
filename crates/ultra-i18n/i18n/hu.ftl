# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Hungarian (hu).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El húngaro tiene two formas (one/other), pero tras un numeral el sustantivo va en singular, así
# que las dos ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan
# los mismos mensajes.

app-name = Ultra Captions
app-description = Akadálymentes felirat-szerkesztő, amely a helyi Whisperrel végzett automatikus átírást ötvözi a billentyűzetes időzítés-állítással. Az akadálymentes Ultra programsalád része.

status-ready = Kész.
status-loaded = Betöltve: { $file }
status-mark-start = Kezdet megjelölve: { $time }.
status-mark-snapped = A vágás a legközelebbi szóhoz került: { $time }
status-mark-snapped-start = Kezdete { $time } (szóél)
status-mark-snapped-end = A vége { $time } (szóél)
status-word-no-fallback = A szó szintű átírásnak nincs külső tartaléka. Ha a Groq nem érhető el, az átírás szóidőpontok nélkül történik.
status-mark-end = Vége megjelölve: { $time }.
status-transcribing = Átírás – ez hosszabb fájlok esetén eltarthat egy ideig...
status-transcription-failed = Az átírás nem sikerült: { $error }

status-transcription-done = { $count ->
    [one] Az átírás elkészült: { $count_text } sor. Ellenőrizze, és szükség esetén igazítsa az időzítést.
   *[other] Az átírás elkészült: { $count_text } sor. Ellenőrizze, és szükség esetén igazítsa az időzítést.
}

status-imported = { $count ->
    [one] { $count_text } sor importálva a következőből: { $file }.
   *[other] { $count_text } sor importálva a következőből: { $file }.
}

status-exported = { $count ->
    [one] { $count_text } sor exportálva ide: { $file }.
   *[other] { $count_text } sor exportálva ide: { $file }.
}

status-exported-without-words = A szószintű jelölések nem { $format } formátumban kerülnek mentésre.



error-whisper-not-found = Suttogó motor nem található. Letölthető a beállítások ablakból, a Helyi összetevőkből; ez a whisper.cpp, nem a Python verzió. A projekt oldala: https://github.com/ggml-org/whisper.cpp
error-whisper-start = A Whisper folyamatot nem sikerült elindítani.
error-whisper-no-output = A Whisper befejeződött, de nem készített .srt fájlt.
error-open-media = A fájlt nem sikerült megnyitni: { $error }

toolbar-open-media = Média megnyitása...
toolbar-open-media-help = Médiafájl megnyitása
toolbar-transcribe = Média átírása
toolbar-transcribe-help = Írja át a médiafájlt
toolbar-import-subtitles = Feliratok importálása
toolbar-import-subtitles-help = Feliratfájl importálása
toolbar-export-subtitles = Feliratok exportálása
toolbar-export-subtitles-help = Exportálja a feliratokat egy fájlba
toolbar-new-line = Új sor (Ctrl+N)
toolbar-new-line-help = Új feliratsor hozzáadása
toolbar-delete-line = Sor törlése
toolbar-delete-line-help = A kijelölt feliratsor törlése

list-captions = Feliratsorok
column-start = Kezdet
column-end = Vége
column-text = Szöveg

caption-row-label = { $number }/{ $total }: { $start }–{ $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number }/{ $total }: { $start } – { $end } { $text }
list-empty-line = Üres sor
list-line-shortened = { $text }…

words-show = Szavak megjelenítése
words-hide = Szavak elrejtése
words-count = { $count } szavak
words-line = { $text } ({ $start }–{ $end })
words-announce = A { $number } sor szavai: { $words }
words-hidden = Elrejtett szavak
words-none = Ennek a sornak nincsenek szavak.

frame-label = Videokocka
frame-label-state = { $label }: { $state }
frame-previous = Előző kocka
frame-next = Következő kocka
frame-position = Kocka: { $number }, idő: { $time }
frame-playing = A videó lejátszása folyamatban van
frame-paused = A videó szünetel a { $time } időpontban

timeline-label = Lejátszási pozíció
timeline-position = { $position } vagy { $duration }
timeline-position-only = { $position } pozíció

frame-describe = Kocka leírása
frame-description = Kocka: { $time } – { $description }
section-media = Média
section-frame = Keret
section-edit = Szerkesztés
section-translation = Fordítás
translation-language = Célnyelv: { $language }
translation-tone = Hang: { $tone }
translation-tone-formal = Hivatalos
translation-tone-informal = Informális
translation-tone-neutral = Semleges
translation-tone-tecnico = Műszaki
translation-tone-literario = Irodalmi
translation-glossary = Fogalmak szójegyzéke, soronként egy, mint kifejezés: fordítás
translation-requirements = Egyedi követelmények a fordításhoz
translation-button = Fordítsa le az összes sort { $language }-re
translation-progress = A fordítás folyamata
translation-progress-text = Fordítás, { $total }/{ $done } tétel
translation-empty = Még nincsenek lefordítandó sorok.
status-translating = Fordítás...
status-translation-done = A fordítás kész: { $translated } sor lefordítva, { $failed } sikertelen.
status-translation-failed = A fordítás nem sikerült: { $error }
status-no-translation-route = Nincsenek konfigurálva fordítási modellek. Állítsa be őket a Beállítások 3. szakaszában.
list-row-translation-failed = { $text } (fordítás nélkül)
frame-hint = { $frame }. Nyilak: mozgasson egy keretet. Control D: írja le.
frame-no-vision = Nincs beállítva látásszolgáltató.
status-focus-failed = A fókusz nem arra a részre helyeződött át.
status-describing = A keret leírása...

detail-selected-line = Kijelölt sor
detail-text-label = Szöveg:
detail-text-help = A kijelölt sor feliratszövege
detail-start-label = Kezdet:
detail-end-label = Vége:

mark-start = Kezdet megjelölése az aktuális pozíción ( [ )
mark-start-help = A kezdés idejének megjelölése az aktuális lejátszási pozíción
mark-end = Vége megjelölése az aktuális pozíción ( ] )
mark-end-help = A befejezés idejének megjelölése az aktuális lejátszási pozíción

play-pause = Lejátszás / Szünet (Szóköz)
play-pause-help = Lejátszás vagy szünet
playback-position = Lejátszási pozíció

dialog-filter-media = Médiafájlok
dialog-filter-subtitles = Feliratfájlok
dialog-filter-all = Minden fájl
dialog-format = Formátum
dialog-save-as = Mentés { $format } néven

close = Bezárás

language-announce = Nyelv: { $language }
language-switch = A felület átváltása erre: { $language }
menu-settings = Beállítások elemre
menu-interface-language = Interfész nyelve: { $language }
menu-bar-name = Beállítások menü
status-label = Állapot

settings-title = AI-szolgáltatók
settings-base-url = Alap URL
settings-api-key = API-kulcs
settings-test-connection = Kapcsolat tesztelése
settings-testing = Kapcsolat tesztelése...
settings-test-done = Befejezve
settings-test-failed = Sikertelen
settings-connection-ok = A kapcsolat sikeres. Elérhető modellek: { $count }
settings-connection-error = Hiba: { $reason }
settings-api-key-from-env = A(z) { $name } környezeti változó használatban
settings-api-key-save = Mentés a rendszer kulcstárba
settings-api-key-forget = Törlés a rendszer kulcstárból
settings-api-key-stored = Elmentve a rendszer kulcstárba
settings-model = Modell
settings-provider-local-whisper = Helyi Whisper (nem kell kulcs)
settings-save = Beállítások mentése
settings-hint = Hagyja üresen a címet a helyi Whisper használatához.
status-settings-saved = Beállítások mentve.
status-line-count = { $count ->
    [one] { $count_text } feliratsor
   *[other] { $count_text } feliratsor
}
error-missing-key = A távoli szolgáltatónak API-kulcs kell.
error-settings = A beállításokat nem sikerült menteni: { $error }
error-no-media = Nincs megnyitott médiafájl.

media-info = Médiaadatok: { $file }
media-duration = Hossz: { $duration }
media-no-duration = Hossz: ismeretlen
media-audio = Hang: { $channels } csatorna, { $rate } Hz
media-no-audio = Nincs hangsáv
media-has-video = Videosáv: van
media-no-video = Videosáv: nincs

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Szolgáltató hozzáadása
settings-section-providers = 2. Beállított szolgáltatók
settings-section-chains = 3. Szolgáltatói láncok
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Szakasz: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = elérhető
settings-add-pending = előbb töltse ki a kötelező mezőket
# El selector de modelos y su estado.
settings-model-selector = Whisper modell
settings-model-pending = { $name }: letöltésre vár
settings-model-downloading-name = { $name }: letöltés... { $percent } %
settings-model-ready = { $name }: használatra kész
settings-model-delete = { $name } modell eltávolítása
settings-model-deleted = { $name } modell eltávolítva
settings-model-delete-failed = A modellt nem sikerült eltávolítani: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modellek






settings-providers = Szolgáltatók
settings-provider = Szolgáltató
settings-identifier = Azonosító
settings-name = Név
settings-api-flavour = API-dialektus
settings-credential-kind = Hitelesítő adat típusa
settings-credential-env = Környezeti változó
settings-credential-keyring = Rendszer kulcstár
settings-credential-none = Nincs (helyi szolgáltatás)
settings-credential-name = A változó vagy a kulcstár-bejegyzés neve
settings-credential-missing = Hiányzik a hitelesítő adat neve.
settings-capabilities = Képességek
settings-add-provider = Szolgáltató hozzáadása
settings-edit = Szerkesztés
settings-remove = Eltávolítás
settings-remove-confirm = Eltávolítja a(z) { $name } szolgáltatót?
settings-cancel = Mégse
settings-remove-yes = Igen, eltávolítás
settings-remove-no = Nem
settings-move-up = Mozgatás felfelé
settings-move-down = Mozgatás lefelé
settings-add-to-chain = Hozzáadás a lánchoz
settings-no-chain = Nincs lánc: még senki nem szolgálja ki
settings-ready = Kész
settings-unavailable = Nem érhető el: { $reason }
settings-status = A beállítások állapota
settings-saved = A beállítások mentve.
settings-provider-saved = A szolgáltató mentve.
settings-provider-removed = A szolgáltató eltávolítva.
settings-done = Kész.
# ── Componentes locales ────────────────────
settings-local-components = Helyi összetevők
settings-local-intro = Az ezen az oldalon lévő minden a saját mappájába töltődik le. A rendszerbe semmi sem települ.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Az FFmpeg a hang és a videó feldolgozásához kell. Nélküle az alkalmazás nem tud videófájlokat átírni szöveggé.
settings-ffmpeg-install = FFmpeg ellenőrzése vagy telepítése
settings-ffmpeg-installed = Telepítve itt: { $path }
settings-ffmpeg-missing = Nem található
settings-ffmpeg-downloading = Letöltés...
settings-ffmpeg-progress = Letöltés: { $percent } %
settings-ffmpeg-unpacking = Kicsomagolás...
settings-whisper-engine = Whisper motor
settings-whisper-help = A motor nincs benne. Töltse le az alábbi gombbal, vagy telepítse kézzel a whisper.cpp-t a https://github.com/ggml-org/whisper.cpp webhelyről. Az alkalmazás magától megtalálja a whisper-cli-t: a PATH-on, az alkalmazás mellett, vagy ott, ahol már be van állítva.
settings-whisper-download = Ellenőrizze vagy töltse le a whisper.cpp fájlt
settings-models = GGML modellek
settings-model-download = Letöltés
settings-model-cached = Gyorsítótárban
settings-model-downloading = Letöltés...
settings-tree-announce = Metszetfa: { $section }
settings-tree-focus-failed = Nem sikerült áthelyezni a fókuszt a szakaszfára.
settings-method-title = Hogyan kell telepíteni
settings-method-ask = Válassza ki a telepítési módot:
settings-method-download = Közvetlen letöltés
settings-method-install = Telepítés
settings-method-none = Egy telepített eszköz sem tudja, hogyan kell ezt egyedül megtenni.
settings-method-failed = A { $method } nem tudta telepíteni: { $reason }. Kipróbálta: { $command }
settings-path-added = Mappa hozzáadva a PATH-hoz: { $path } ({ $before } -> { $after } bejegyzések).
settings-path-already = A { $path } mappa már a PATH-on volt ({ $before } bejegyzések).
settings-path-restart = Jelentkezzen ki, majd jelentkezzen be, hogy a már megnyitott programok láthassák.
settings-path-failed = A { $path } nem adható hozzá a PATH-hoz: { $reason }
settings-model-no-engine = A modellek a whisper.cpp motor modellek mappájában élnek, tehát a motor az első: használja a fenti gombot.
settings-discovery-started = A modell képességeinek felfedezése...
settings-discovery-done = { $models } modellek, { $confirmed } megerősített képességgel.
settings-discovery-failed = A szolgáltató mentve, de képességei nem fedezhetők fel: { $reason }
settings-discovery-no-key = A szolgáltató elmentve. Nincs kulcs a képességeinek felfedezéséhez.
settings-chain-title = Modelllánc ügyesség szerint
settings-chain-capability = Ügyesség
settings-chain-capability-name = Lánc készség
settings-chain-add = Adjon hozzá egy modellt a { $capability } lánchoz
settings-chain-add-empty = Nem találtak modellt ehhez a képességhez. Állítson be egy szolgáltatót a Ctrl+1 billentyűkombinációval.
settings-chain-empty = A { $capability } láncban még nincs modell.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mozgassa a { $model }/{ $provider } { $model }-et felfelé, prioritás: { $position }
settings-chain-down = Mozgassa a { $model }/{ $provider } { $model }-et lefelé, prioritás: { $position }
settings-chain-remove = Távolítsa el a { $provider } { $model } elemét a láncról
settings-chain-capability-changed = Képesség: { $capability }
settings-chain-model-added = { $model } hozzáadva a { $capability } lánchoz
settings-chain-model-removed = { $model } eltávolítva a láncból
settings-chain-default-model = a
settings-provider-added-cleared = A { $id } szolgáltató hozzáadva. Űrlap törölve.
settings-chain-list-name = Modellek a { $capability } láncban
settings-chain-row-accessible = Modell { $model }, szolgáltató { $provider }, prioritás { $position }
settings-saved-reloaded = Mentve. A szolgáltatás már az új konfigurációt használja (revízió: { $revision }).
settings-saved-without-service = Mentve. A szolgáltatás nem fut; ezt a konfigurációt fogja használni, amikor elindul.
settings-saved-not-applied = Mentve, de a szolgáltatás nem alkalmazta: { $reason }
settings-chain-add-complete = Minden felfedezett modell, amely képes erre, már benne van a láncban. A módosításhoz távolítsa el az egyiket.
transcribe-dialog-title = Írja át a médiát
transcribe-dialog-language = Hang nyelve
transcribe-action = Lemásol
cancel = Mégsem
settings-api-key-add = Kulcs hozzáadása
settings-api-key-manage = Kulcs kezelése
settings-api-key-create = Teremt
settings-api-key-replace = Cserélje ki
settings-api-key-close = Közeli
settings-api-key-dialog-title = API kulcs
settings-api-key-target-env = Létrejön a { $name } környezeti változó
settings-api-key-target-store = A rendszer { $name } néven menti a rendszertárolóba
settings-api-key-present = A { $where }-ben már van kulcs
settings-api-key-absent = A { $where }-ben nincs kulcs
settings-api-key-needs-name = Először adjon nevet a hitelesítő adatoknak
settings-api-key-deleted = Kulcs törölve
settings-api-key-restart = Indítsa újra a szolgáltatást, hogy lássa
settings-api-key-not-needed = Ez a szolgáltató nem használ kulcsot
