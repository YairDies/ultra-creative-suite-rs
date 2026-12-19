# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Icelandic (is).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en islandés (CLDR: one, other).

app-name = Ultra Captions
app-description = Aðgengilegur textaritill fyrir skjátexta sem sameinar sjálfvirka umritun með staðbundnu Whisper og tímasetningu frá lyklaborðinu. Hluti af Ultra-fjölskyldunni af aðgengilegum hugbúnaði.

status-ready = Tilbúið.
status-loaded = Hlaðið: { $file }
status-mark-start = Upphaf merkt á { $time }.
status-mark-snapped = Klipping færð að næsta orði: { $time }
status-mark-snapped-start = Byrja merkt á { $time } (orðbrún)
status-mark-snapped-end = Endi merktur við { $time } (orðbrún)
status-word-no-fallback = Umritun á orðastigi hefur engan utanaðkomandi varamöguleika. Ef Groq er ekki tiltækt verður umritun notuð án orðatíma.
status-mark-end = Lok merkt á { $time }.
status-transcribing = Umritun - þetta getur tekið smá stund fyrir lengri skrár...
status-transcription-failed = Umritun mistókst: { $error }

status-transcription-done = { $count ->
    [one] Umritun lokið: { $count_text } lína. Athugaðu tímasetninguna og lagaðu ef þarf.
   *[other] Umritun lokið: { $count_text } línur. Athugaðu tímasetninguna og lagaðu ef þarf.
}

status-imported = { $count ->
    [one] { $count_text } lína flutt inn úr { $file }.
   *[other] { $count_text } línur fluttar inn úr { $file }.
}

status-exported = { $count ->
    [one] { $count_text } lína flutt út í { $file }.
   *[other] { $count_text } línur fluttar út í { $file }.
}

status-exported-without-words = Merki á orðstigi eru ekki vistuð á { $format } sniði.



error-whisper-not-found = Whisper vél fannst ekki. Það er hægt að hlaða því niður úr stillingaglugganum, í staðbundnum hlutum; þetta er whisper.cpp, ekki Python útgáfan. Verkefnasíða: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Ekki tókst að ræsa Whisper-ferlið.
error-whisper-no-output = Whisper kláraðist en bjó ekki til .srt-skrá.
error-open-media = Ekki tókst að opna skrána: { $error }

toolbar-open-media = Opna miðil...
toolbar-open-media-help = Opna miðilsskrá
toolbar-transcribe = Umrita fjölmiðla
toolbar-transcribe-help = Skrifaðu upp fjölmiðlaskrána
toolbar-import-subtitles = Flytja inn texta
toolbar-import-subtitles-help = Flytja inn textaskrá
toolbar-export-subtitles = Flytja út texta
toolbar-export-subtitles-help = Flyttu út textana í skrá
toolbar-new-line = Ný lína (Ctrl+N)
toolbar-new-line-help = Bæta við nýrri skjátextalínu
toolbar-delete-line = Eyða línu
toolbar-delete-line-help = Eyða völdu skjátextalínunni

list-captions = Skjátextalínur
column-start = Upphaf
column-end = Lok
column-text = Texti

caption-row-label = { $number } af { $total }: { $start } til { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } af { $total }: { $start } – { $end } { $text }
list-empty-line = Tóm lína
list-line-shortened = { $text }…

words-show = Sýndu orð
words-hide = Fela orð
words-count = { $count } orð
words-line = { $text } ({ $start }–{ $end })
words-announce = Línuorð { $number }: { $words }
words-hidden = Orð falin
words-none = Þessi lína á ekki orð.

frame-label = Myndarammi
frame-label-state = { $label }: { $state }
frame-previous = Fyrri rammi
frame-next = Næsti rammi
frame-position = Rammi { $number }, kl. { $time }
frame-playing = Myndbandið er í spilun
frame-paused = Hlé er gert á myndbandinu á { $time }

timeline-label = Afspilunarstaða
timeline-position = { $position } af { $duration }
timeline-position-only = Staða { $position }

frame-describe = Lýsa ramma
frame-description = Rammi kl. { $time }: { $description }
section-media = Fjölmiðlar
section-frame = Rammi
section-edit = Klippingu
section-translation = Þýðing
translation-language = Markmál: { $language }
translation-tone = Tónn: { $tone }
translation-tone-formal = Formlegt
translation-tone-informal = Óformlegt
translation-tone-neutral = Hlutlaus
translation-tone-tecnico = Tæknilegt
translation-tone-literario = Bókmenntalegt
translation-glossary = Orðalisti yfir hugtök, eitt í hverri línu, sem hugtak: þýðing
translation-requirements = Sérsniðnar kröfur fyrir þýðinguna
translation-button = Þýddu allar línur í { $language }
translation-progress = Þýðingarframfarir
translation-progress-text = Þýðing, lota { $done } af { $total }
translation-empty = Það eru engar línur til að þýða ennþá.
status-translating = Þýðir...
status-translation-done = Þýðingu lokið: { $translated } línur þýddar, { $failed } mistókst.
status-translation-failed = Þýðingin mistókst: { $error }
status-no-translation-route = Engin þýðingarlíkön eru stillt. Settu þau upp í Stillingar, kafla 3.
list-row-translation-failed = { $text } (óþýtt)
frame-hint = { $frame }. Örvar: Færðu einn ramma. Control D: lýstu því.
frame-no-vision = Ekkert sjónveitu er stillt.
status-focus-failed = Fókus færðist ekki í þann hluta.
status-describing = Lýsir rammanum...

detail-selected-line = Valin lína
detail-text-label = Texti:
detail-text-help = Skjátexti valinnar línu
detail-start-label = Upphaf:
detail-end-label = Lok:

mark-start = Merkja upphaf á núverandi stað ( [ )
mark-start-help = Merkja upphafstíma á núverandi spilunarstað
mark-end = Merkja lok á núverandi stað ( ] )
mark-end-help = Merkja lokatíma á núverandi spilunarstað

play-pause = Spila / Hlé (Bilslá)
play-pause-help = Spila eða setja á hlé
playback-position = Spilunarstaða

dialog-filter-media = Miðilsskrár
dialog-filter-subtitles = Textaskrár
dialog-filter-all = Allar skrár
dialog-format = Snið
dialog-save-as = Vista sem { $format }

close = Loka

language-announce = Tungumál: { $language }
language-switch = Skipta viðmótinu yfir í { $language }
menu-settings = Stillingar
menu-interface-language = Tungumál viðmóts: { $language }
menu-bar-name = Stillingarvalmynd
status-label = Staða

settings-title = AI-þjónustuaðilar
settings-base-url = Grunn-URL
settings-api-key = API-lykill
settings-test-connection = Prófa tengingu
settings-testing = Prófa tengingu...
settings-test-done = Lokið
settings-test-failed = Mistókst
settings-connection-ok = Tenging tókst. Líkön í boði: { $count }
settings-connection-error = Villa: { $reason }
settings-api-key-from-env = Notar umhverfisbreytuna { $name }
settings-api-key-save = Vista í lyklakippu kerfisins
settings-api-key-forget = Eyða úr lyklakippu kerfisins
settings-api-key-stored = Vistað í lyklakippu kerfisins
settings-model = Líkan
settings-provider-local-whisper = Staðbundið Whisper (enginn lykill þarf)
settings-save = Vista stillingar
settings-hint = Skildu slóðina eftir tóma til að nota staðbundið Whisper.
status-settings-saved = Stillingar vistaðar.
status-line-count = { $count ->
    [one] { $count_text } skjátextalína
   *[other] { $count_text } skjátextalínur
}
error-missing-key = Fjarlægur þjónustuaðili þarf API-lykil.
error-settings = Ekki tókst að vista stillingarnar: { $error }
error-no-media = Engin miðilsskrá er opin.

media-info = Miðilsupplýsingar fyrir { $file }
media-duration = Lengd: { $duration }
media-no-duration = Lengd: óþekkt
media-audio = Hljóð: { $channels } rásir við { $rate } Hz
media-no-audio = Ekkert hljóðrás
media-has-video = Myndrás: til staðar
media-no-video = Myndrás: ekki til staðar

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Bæta við þjónustuaðila
settings-section-providers = 2. Uppsettir þjónustuaðilar
settings-section-chains = 3. Þjónustukeðjur
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Hluti: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } af { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = í boði
settings-add-pending = fylltu fyrst út skyldureitina
# El selector de modelos y su estado.
settings-model-selector = Whisper-líkan
settings-model-pending = { $name }: bíður niðurhals
settings-model-downloading-name = { $name }: sæki... { $percent } %
settings-model-ready = { $name }: tilbúið til notkunar
settings-model-delete = Fjarlægja líkanið { $name }
settings-model-deleted = Líkaninu { $name } fjarlægt
settings-model-delete-failed = Ekki tókst að fjarlægja líkanið: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-líkön






settings-providers = Þjónustuaðilar
settings-provider = Þjónustuaðili
settings-identifier = Auðkenni
settings-name = Heiti
settings-api-flavour = API-mállýska
settings-credential-kind = Tegund auðkenningargagna
settings-credential-env = Umhverfisbreyta
settings-credential-keyring = Lyklakippa kerfisins
settings-credential-none = Ekkert (staðbundin þjónusta)
settings-credential-name = Heiti breytu eða lyklakippufærslu
settings-credential-missing = Heiti auðkenningargagna vantar.
settings-capabilities = Geta
settings-add-provider = Bæta við þjónustuaðila
settings-edit = Breyta
settings-remove = Fjarlægja
settings-remove-confirm = Fjarlægja þjónustuaðilann { $name }?
settings-cancel = Hætta við
settings-remove-yes = Já, fjarlægja
settings-remove-no = Nei
settings-move-up = Færa upp
settings-move-down = Færa niður
settings-add-to-chain = Bæta við keðju
settings-no-chain = Engin keðja: enginn þjónar henni enn
settings-ready = Tilbúið
settings-unavailable = Ekki tiltækt: { $reason }
settings-status = Staða stillinga
settings-saved = Stillingar vistaðar.
settings-provider-saved = Þjónustuaðili vistaður.
settings-provider-removed = Þjónustuaðila fjarlægt.
settings-done = Lokið.
# ── Componentes locales ────────────────────
settings-local-components = Staðbundnar einingar
settings-local-intro = Allt á þessari síðu er sótt í þína eigin möppu. Ekkert er sett upp í kerfinu.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg þarf til að vinna hljóð og myndband. Án þess getur forritið ekki skrifað upp myndbandsskrár.
settings-ffmpeg-install = Athuga eða setja upp FFmpeg
settings-ffmpeg-installed = Uppsett í { $path }
settings-ffmpeg-missing = Fannst ekki
settings-ffmpeg-downloading = Sæki...
settings-ffmpeg-progress = Sæki: { $percent } %
settings-ffmpeg-unpacking = Afþjappa...
settings-whisper-engine = Whisper-vél
settings-whisper-help = Vélin fylgir ekki. Sæktu það með hnappnum hér að neðan, eða settu upp whisper.cpp með höndunum frá https://github.com/ggml-org/whisper.cpp. Forritið finnur whisper-cli af sjálfu sér: á PATH, við hliðina á forritinu eða þar sem það var þegar stillt.
settings-whisper-download = Athugaðu eða halaðu niður whisper.cpp
settings-models = GGML-líkön
settings-model-download = Sækja
settings-model-cached = Í skyndiminni
settings-model-downloading = Sæki...
settings-tree-announce = Hlutatré: { $section }
settings-tree-focus-failed = Gat ekki fært fókusinn á hlutatréð.
settings-method-title = Hvernig á að setja það upp
settings-method-ask = Veldu uppsetningaraðferðina:
settings-method-download = Beint niðurhal
settings-method-install = Settu upp
settings-method-none = Ekkert uppsett tól veit hvernig á að gera þetta á eigin spýtur.
settings-method-failed = { $method } gat ekki sett það upp: { $reason }. Það reyndi: { $command }
settings-path-added = Möppu bætt við PATH: { $path } ({ $before } -> { $after } færslur).
settings-path-already = Mappan { $path } var þegar á PATH ({ $before } færslur).
settings-path-restart = Skráðu þig út og aftur inn svo forritin sem þegar eru opin sjá það.
settings-path-failed = Gat ekki bætt { $path } við PATH: { $reason }
settings-model-no-engine = Módelin búa í möppunni módel í whisper.cpp vélinni, þannig að vélin kemur fyrst: notaðu hnappinn hér að ofan.
settings-discovery-started = Uppgötvaðu módelgetu...
settings-discovery-done = { $models } módel, { $confirmed } með staðfesta getu.
settings-discovery-failed = Þjónustuveitan vistað, en ekki var hægt að finna möguleika hans: { $reason }
settings-discovery-no-key = Þjónustuveitan vistað. Það er enginn lykill til að uppgötva getu þess með.
settings-chain-title = Módelkeðja eftir kunnáttu
settings-chain-capability = Færni
settings-chain-capability-name = Keðjukunnátta
settings-chain-add = Bættu líkani við { $capability } keðjuna
settings-chain-add-empty = Engar gerðir fundust fyrir þessa færni. Stilltu þjónustuveitu í Ctrl+1.
settings-chain-empty = Engin gerð í { $capability } keðjunni ennþá.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Færðu { $model } af { $provider } upp, forgang { $position }
settings-chain-down = Færðu { $model } af { $provider } niður, forgang { $position }
settings-chain-remove = Fjarlægðu { $model } af { $provider } úr keðjunni
settings-chain-capability-changed = Færni: { $capability }
settings-chain-model-added = { $model } bættist við { $capability } keðjuna
settings-chain-model-removed = { $model } fjarlægður úr keðjunni
settings-chain-default-model = s
settings-provider-added-cleared = Þjónustuveitan { $id } bætt við. Eyðublað hreinsað.
settings-chain-list-name = Líkön í { $capability } keðjunni
settings-chain-row-accessible = Gerð { $model }, veitandi { $provider }, forgangur { $position }
settings-saved-reloaded = Vistað. Þjónustan er nú þegar að nota nýju stillingarnar (endurskoðun { $revision }).
settings-saved-without-service = Vistað. Þjónustan er ekki í gangi; það mun nota þessa stillingu þegar það byrjar.
settings-saved-not-applied = Vistað, en þjónustan notaði hana ekki: { $reason }
settings-chain-add-complete = Sérhver uppgötvuð módel sem getur gert þetta er nú þegar í keðjunni. Fjarlægðu einn til að breyta því.
transcribe-dialog-title = Skrifaðu upp fjölmiðla
transcribe-dialog-language = Hljóð tungumál
transcribe-action = Afrita
cancel = Hætta við
settings-api-key-add = Bæta við lykli
settings-api-key-manage = Stjórna lykli
settings-api-key-create = Búa til
settings-api-key-replace = Skipta um
settings-api-key-close = Loka
settings-api-key-dialog-title = API lykill
settings-api-key-target-env = Umhverfisbreytan { $name } verður búin til
settings-api-key-target-store = Það verður vistað í kerfisversluninni sem { $name }
settings-api-key-present = Það er nú þegar lykill í { $where }
settings-api-key-absent = Það er enginn lykill í { $where }
settings-api-key-needs-name = Gefðu skilríkjunum nafn fyrst
settings-api-key-deleted = Lykill eytt
settings-api-key-restart = Endurræstu þjónustuna svo hún sjái hana
settings-api-key-not-needed = Þessi veitandi notar ekki lykil
