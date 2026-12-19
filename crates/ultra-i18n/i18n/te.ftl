# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Telugu (te).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El telugu no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = ప్రవేశించగలిగే సబ్‌టైటిల్ ఎడిటర్; స్థానిక Whisper తో స్వయంచాలక ట్రాన్స్‌క్రిప్షన్ మరియు కీబోర్డ్ నుండి సమయ నిర్ణయాన్ని కలుపుతుంది. Ultra ప్రవేశించగలిగే సాఫ్ట్‌వేర్ కుటుంబంలో భాగం.

status-ready = సిద్ధం.
status-loaded = లోడ్ అయింది: { $file }
status-mark-start = { $time } కి ప్రారంభం గుర్తించబడింది.
status-mark-snapped = కట్‌ను దగ్గరి పదానికి తరలించారు: { $time }
status-mark-snapped-start = ప్రారంభించు { $time } (పదం అంచు) వద్ద గుర్తించబడింది
status-mark-snapped-end = ముగింపు { $time } వద్ద గుర్తించబడింది (పదం అంచు)
status-word-no-fallback = పద-స్థాయి ట్రాన్స్‌క్రిప్షన్‌కు బాహ్య ప్రత్యామ్నాయం లేదు. Groq అందుబాటులో లేకపోతే, పదాల సమయాలు లేకుండా ట్రాన్స్‌క్రిప్షన్ చేయబడుతుంది.
status-mark-end = { $time } కి ముగింపు గుర్తించబడింది.
status-transcribing = లిప్యంతరీకరణ — ఇది ఎక్కువ ఫైల్‌ల కోసం కొంత సమయం పట్టవచ్చు...
status-transcription-failed = ట్రాన్స్‌క్రిప్షన్ విఫలమైంది: { $error }

status-transcription-done = { $count ->
    [one] ట్రాన్స్‌క్రిప్షన్ పూర్తయింది: { $count_text } పంక్తి. సమయాలను తనిఖీ చేసి అవసరమైతే సరిచేయండి.
   *[other] ట్రాన్స్‌క్రిప్షన్ పూర్తయింది: { $count_text } పంక్తి. సమయాలను తనిఖీ చేసి అవసరమైతే సరిచేయండి.
}

status-imported = { $count ->
    [one] { $file } నుండి { $count_text } పంక్తి దిగుమతి అయింది.
   *[other] { $file } నుండి { $count_text } పంక్తి దిగుమతి అయింది.
}

status-exported = { $count ->
    [one] { $file } కి { $count_text } పంక్తి ఎగుమతి అయింది.
   *[other] { $file } కి { $count_text } పంక్తి ఎగుమతి అయింది.
}

status-exported-without-words = పద-స్థాయి గుర్తులు { $format } ఆకృతిలో సేవ్ చేయబడవు.



error-whisper-not-found = విష్పర్ ఇంజిన్ కనుగొనబడలేదు. ఇది సెట్టింగ్‌ల విండో నుండి, స్థానిక భాగాలలో డౌన్‌లోడ్ చేసుకోవచ్చు; ఇది whisper.cpp, పైథాన్ వెర్షన్ కాదు. ప్రాజెక్ట్ పేజీ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper ప్రక్రియను ప్రారంభించలేకపోయాము.
error-whisper-no-output = Whisper పూర్తయింది, కానీ .srt ఫైల్ సృష్టించబడలేదు.
error-open-media = ఫైల్ తెరవలేకపోయాము: { $error }

toolbar-open-media = మీడియా తెరవండి...
toolbar-open-media-help = మీడియా ఫైల్ తెరవండి
toolbar-transcribe = మీడియాను లిప్యంతరీకరించండి
toolbar-transcribe-help = మీడియా ఫైల్‌ను లిప్యంతరీకరించండి
toolbar-import-subtitles = ఉపశీర్షికలను దిగుమతి చేయండి
toolbar-import-subtitles-help = ఉపశీర్షిక ఫైల్‌ను దిగుమతి చేయండి
toolbar-export-subtitles = ఉపశీర్షికలను ఎగుమతి చేయండి
toolbar-export-subtitles-help = ఉపశీర్షికలను ఫైల్‌కి ఎగుమతి చేయండి
toolbar-new-line = కొత్త పంక్తి (Ctrl+N)
toolbar-new-line-help = కొత్త సబ్‌టైటిల్ పంక్తి జోడించండి
toolbar-delete-line = పంక్తిని తొలగించండి
toolbar-delete-line-help = ఎంచుకున్న సబ్‌టైటిల్ పంక్తిని తొలగించండి

list-captions = సబ్‌టైటిల్ పంక్తులు
column-start = ప్రారంభం
column-end = ముగింపు
column-text = వచనం

caption-row-label = { $total } యొక్క { $number }: { $start } నుండి { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } యొక్క { $number }: { $start } – { $end } { $text }
list-empty-line = ఖాళీ లైన్
list-line-shortened = { $text }…

words-show = పదాలు చూపించు
words-hide = పదాలను దాచండి
words-count = { $count } పదాలు
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } లైన్ పదాలు: { $words }
words-hidden = పదాలు దాచబడ్డాయి
words-none = ఈ లైన్‌లో పదాలు లేవు.

frame-label = వీడియో ఫ్రేమ్
frame-label-state = { $label }: { $state }
frame-previous = మునుపటి ఫ్రేమ్
frame-next = తదుపరి ఫ్రేమ్
frame-position = ఫ్రేమ్ { $number }, { $time }
frame-playing = వీడియో ప్లే అవుతోంది
frame-paused = { $time } వద్ద వీడియో పాజ్ చేయబడింది

timeline-label = ప్లేబ్యాక్ స్థానం
timeline-position = { $duration } యొక్క { $position }
timeline-position-only = స్థానం { $position }

frame-describe = ఫ్రేమ్‌ను వివరించండి
frame-description = { $time } వద్ద ఫ్రేమ్: { $description }
section-media = మీడియా
section-frame = ఫ్రేమ్
section-edit = ఎడిటింగ్
section-translation = అనువాదం
translation-language = లక్ష్య భాష: { $language }
translation-tone = టోన్: { $tone }
translation-tone-formal = అధికారిక
translation-tone-informal = అనధికారిక
translation-tone-neutral = తటస్థ
translation-tone-tecnico = సాంకేతిక
translation-tone-literario = సాహిత్యం
translation-glossary = పదాల పదకోశం, పంక్తికి ఒకటి, పదంగా: అనువాదం
translation-requirements = అనువాదం కోసం అనుకూల అవసరాలు
translation-button = అన్ని లైన్లను { $language }లోకి అనువదించండి
translation-progress = అనువాద పురోగతి
translation-progress-text = అనువాదం, బ్యాచ్ { $total }లో { $done }
translation-empty = అనువదించడానికి ఇంకా పంక్తులు లేవు.
status-translating = అనువదిస్తోంది...
status-translation-done = అనువాదం పూర్తయింది: { $translated } పంక్తులు అనువదించబడ్డాయి, { $failed } విఫలమైంది.
status-translation-failed = అనువాదం విఫలమైంది: { $error }
status-no-translation-route = కాన్ఫిగర్ చేయబడిన అనువాద నమూనాలు ఏవీ లేవు. వాటిని సెట్టింగ్‌లు, విభాగం 3లో సెటప్ చేయండి.
list-row-translation-failed = { $text } (అనువదించబడలేదు)
frame-hint = { $frame }. బాణాలు: ఒక ఫ్రేమ్‌ను తరలించండి. నియంత్రణ D: దానిని వివరించండి.
frame-no-vision = విజన్ ప్రొవైడర్ ఏదీ కాన్ఫిగర్ చేయబడలేదు.
status-focus-failed = ఆ విభాగంపై దృష్టి కదలలేదు.
status-describing = ఫ్రేమ్‌ను వివరిస్తూ...

detail-selected-line = ఎంచుకున్న పంక్తి
detail-text-label = వచనం:
detail-text-help = ఎంచుకున్న పంక్తి యొక్క సబ్‌టైటిల్ వచనం
detail-start-label = ప్రారంభం:
detail-end-label = ముగింపు:

mark-start = ప్రస్తుత స్థానంలో ప్రారంభాన్ని గుర్తించండి ( [ )
mark-start-help = ప్రస్తుత ప్లేబ్యాక్ స్థానంలో ప్రారంభ సమయాన్ని గుర్తించండి
mark-end = ప్రస్తుత స్థానంలో ముగింపును గుర్తించండి ( ] )
mark-end-help = ప్రస్తుత ప్లేబ్యాక్ స్థానంలో ముగింపు సమయాన్ని గుర్తించండి

play-pause = ప్లే / విరామం (స్పేస్)
play-pause-help = ప్లే చేయండి లేదా విరామం ఇవ్వండి
playback-position = ప్లేబ్యాక్ స్థానం

dialog-filter-media = మీడియా ఫైళ్లు
dialog-filter-subtitles = ఉపశీర్షిక ఫైళ్లు
dialog-filter-all = అన్ని ఫైళ్లు
dialog-format = ఫార్మాట్
dialog-save-as = { $format }గా సేవ్ చేయండి

close = మూసివేయండి

language-announce = భాష: { $language }
language-switch = ఇంటర్‌ఫేస్‌ను { $language } కి మార్చండి
menu-settings = సెట్టింగ్‌లు
menu-interface-language = ఇంటర్‌ఫేస్ భాష: { $language }
menu-bar-name = సెట్టింగ్‌ల మెను
status-label = స్థితి

settings-title = AI ప్రదాతలు
settings-base-url = ఆధార URL
settings-api-key = API కీ
settings-test-connection = కనెక్షన్‌ను పరీక్షించండి
settings-testing = కనెక్షన్ పరీక్షించబడుతోంది...
settings-test-done = పూర్తయింది
settings-test-failed = విఫలమైంది
settings-connection-ok = కనెక్షన్ విజయవంతమైంది. అందుబాటులో ఉన్న మాదిరులు: { $count }
settings-connection-error = లోపం: { $reason }
settings-api-key-from-env = పర్యావరణ చరరాశి { $name } ఉపయోగించబడుతోంది
settings-api-key-save = సిస్టమ్ కీరింగ్‌లో సేవ్ చేయండి
settings-api-key-forget = సిస్టమ్ కీరింగ్ నుండి తీసివేయండి
settings-api-key-stored = సిస్టమ్ కీరింగ్‌లో సేవ్ చేయబడింది
settings-model = మాదిరి
settings-provider-local-whisper = స్థానిక Whisper (కీ అవసరం లేదు)
settings-save = సెట్టింగ్‌లను సేవ్ చేయండి
settings-hint = స్థానిక Whisper ఉపయోగించడానికి చిరునామాను ఖాళీగా ఉంచండి.
status-settings-saved = సెట్టింగ్‌లు సేవ్ అయ్యాయి.
status-line-count = { $count ->
    [one] { $count_text } సబ్‌టైటిల్ పంక్తి
   *[other] { $count_text } సబ్‌టైటిల్ పంక్తి
}
error-missing-key = దూర ప్రదాతకు API కీ అవసరం.
error-settings = సెట్టింగ్‌లను సేవ్ చేయలేకపోయాము: { $error }
error-no-media = ఏ మీడియా ఫైల్ తెరవబడలేదు.

media-info = { $file } యొక్క మీడియా సమాచారం
media-duration = వ్యవధి: { $duration }
media-no-duration = వ్యవధి: తెలియదు
media-audio = ఆడియో: { $rate } Hz వద్ద { $channels } ఛానెల్
media-no-audio = ఆడియో ట్రాక్ లేదు
media-has-video = వీడియో ట్రాక్: ఉంది
media-no-video = వీడియో ట్రాక్: లేదు

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ప్రదాతను జోడించు
settings-section-providers = 2. కాన్ఫిగర్ చేసిన ప్రదాతలు
settings-section-chains = 3. ప్రదాత గొలుసులు
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = విభాగం: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total }లో { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = అందుబాటులో
settings-add-pending = ముందుగా అవసరమైన ఫీల్డ్‌లను నింపండి
# El selector de modelos y su estado.
settings-model-selector = Whisper మాదిరి
settings-model-pending = { $name }: డౌన్‌లోడ్ పెండింగ్‌లో
settings-model-downloading-name = { $name }: డౌన్‌లోడ్ అవుతోంది... { $percent } %
settings-model-ready = { $name }: ఉపయోగించడానికి సిద్ధం
settings-model-delete = మాదిరి { $name }ను తీసివేయి
settings-model-deleted = మాదిరి { $name } తీసివేయబడింది
settings-model-delete-failed = మాదిరిని తీసివేయలేకపోయాం: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper మోడళ్లు






settings-providers = ప్రదాతలు
settings-provider = ప్రదాత
settings-identifier = గుర్తింపు
settings-name = పేరు
settings-api-flavour = API మాండలికం
settings-credential-kind = ఆధారాల రకం
settings-credential-env = పరిసర చరం
settings-credential-keyring = సిస్టమ్ కీరింగ్
settings-credential-none = ఏదీ లేదు (స్థానిక సేవ)
settings-credential-name = చరం లేదా కీరింగ్ నమోదు పేరు
settings-credential-missing = ఆధారాల పేరు లేదు.
settings-capabilities = సామర్థ్యాలు
settings-add-provider = ప్రదాతను జోడించు
settings-edit = సవరించు
settings-remove = తీసివేయి
settings-remove-confirm = ప్రదాత { $name }ను తీసివేయాలా?
settings-cancel = రద్దు చేయండి
settings-remove-yes = అవును, తీసివేయండి
settings-remove-no = కాదు
settings-move-up = పైకి జరుపు
settings-move-down = కిందకి జరుపు
settings-add-to-chain = గొలుసుకు జోడించు
settings-no-chain = గొలుసు లేదు: ఇంకా ఎవరూ సేవ చేయడం లేదు
settings-ready = సిద్ధం
settings-unavailable = అందుబాటులో లేదు: { $reason }
settings-status = సెట్టింగ్ల స్థితి
settings-saved = సెట్టింగ్లు సేవ్ అయ్యాయి.
settings-provider-saved = ప్రదాత సేవ్ అయ్యాడు.
settings-provider-removed = ప్రదాత తీసివేయబడ్డాడు.
settings-done = పూర్తయింది.
# ── Componentes locales ────────────────────
settings-local-components = స్థానిక భాగాలు
settings-local-intro = ఈ పేజీలోనిది అంతా మీ స్వంత ఫోల్డర్‌కు డౌన్‌లోడ్ అవుతుంది. సిస్టమ్‌లో ఏదీ ఇన్‌స్టాల్ కాదు.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ఆడియో, వీడియో ప్రాసెస్ చేయడానికి FFmpeg అవసరం. అది లేకుండా యాప్ వీడియో ఫైళ్లను ప్రతిలేఖనం చేయలేదు.
settings-ffmpeg-install = FFmpeg తనిఖీ చేయండి లేదా ఇన్‌స్టాల్ చేయండి
settings-ffmpeg-installed = { $path } లో ఇన్‌స్టాల్ చేయబడింది
settings-ffmpeg-missing = కనుగొనబడలేదు
settings-ffmpeg-downloading = డౌన్‌లోడ్ అవుతోంది...
settings-ffmpeg-progress = డౌన్‌లోడ్ అవుతోంది: { $percent } %
settings-ffmpeg-unpacking = తెరుస్తోంది...
settings-whisper-engine = Whisper ఇంజిన్
settings-whisper-help = ఇంజిన్ చేర్చబడలేదు. దిగువ బటన్‌తో దీన్ని డౌన్‌లోడ్ చేయండి లేదా https://github.com/ggml-org/whisper.cpp నుండి చేతితో whisper.cppని ఇన్‌స్టాల్ చేయండి. అప్లికేషన్ స్వయంగా whisper-cliని కనుగొంటుంది: PATHలో, అప్లికేషన్ పక్కన లేదా ఇది ఇప్పటికే కాన్ఫిగర్ చేయబడిన చోట.
settings-whisper-download = whisper.cppని తనిఖీ చేయండి లేదా డౌన్‌లోడ్ చేయండి
settings-models = GGML మోడళ్లు
settings-model-download = డౌన్‌లోడ్
settings-model-cached = కాష్‌లో ఉంది
settings-model-downloading = డౌన్‌లోడ్ అవుతోంది...
settings-tree-announce = విభాగాల చెట్టు: { $section }
settings-tree-focus-failed = ఫోకస్‌ని సెక్షన్‌ల ట్రీకి తరలించడం సాధ్యపడలేదు.
settings-method-title = దీన్ని ఎలా ఇన్‌స్టాల్ చేయాలి
settings-method-ask = సంస్థాపనా పద్ధతిని ఎంచుకోండి:
settings-method-download = డైరెక్ట్ డౌన్‌లోడ్
settings-method-install = ఇన్‌స్టాల్ చేయండి
settings-method-none = ఏ ఇన్‌స్టాల్ చేయబడిన సాధనం స్వంతంగా దీన్ని ఎలా చేయాలో తెలియదు.
settings-method-failed = { $method } దీన్ని ఇన్‌స్టాల్ చేయలేకపోయింది: { $reason }. ఇది ప్రయత్నించింది: { $command }
settings-path-added = ఫోల్డర్ PATHకి జోడించబడింది: { $path } ({ $before } -> { $after } ఎంట్రీలు).
settings-path-already = { $path } ఫోల్డర్ ఇప్పటికే PATHలో ఉంది ({ $before } ఎంట్రీలు).
settings-path-restart = ఇప్పటికే తెరిచిన ప్రోగ్రామ్‌లు దీన్ని చూసేందుకు సైన్ అవుట్ చేసి తిరిగి ఇన్ చేయండి.
settings-path-failed = { $path }ని PATHకి జోడించడం సాధ్యపడలేదు: { $reason }
settings-model-no-engine = మోడల్‌లు whisper.cpp ఇంజిన్ యొక్క మోడల్స్ ఫోల్డర్‌లో నివసిస్తాయి, కాబట్టి ఇంజిన్ మొదట వస్తుంది: పై బటన్‌ని ఉపయోగించండి.
settings-discovery-started = మోడల్ సామర్థ్యాలను కనుగొనడం...
settings-discovery-done = { $models } మోడల్‌లు, { $confirmed } ధృవీకరించబడిన సామర్థ్యంతో.
settings-discovery-failed = ప్రొవైడర్ సేవ్ చేయబడింది, కానీ దాని సామర్థ్యాలు కనుగొనబడలేదు: { $reason }
settings-discovery-no-key = ప్రొవైడర్ సేవ్ చేయబడింది. దాని సామర్థ్యాలను కనుగొనడానికి కీ లేదు.
settings-chain-title = నైపుణ్యం ద్వారా మోడల్ గొలుసు
settings-chain-capability = నైపుణ్యం
settings-chain-capability-name = చైన్ నైపుణ్యం
settings-chain-add = { $capability } చైన్‌కు మోడల్‌ను జోడించండి
settings-chain-add-empty = ఈ నైపుణ్యం కోసం నమూనాలు ఏవీ కనుగొనబడలేదు. Ctrl+1లో ప్రొవైడర్‌ను కాన్ఫిగర్ చేయండి.
settings-chain-empty = { $capability } చైన్‌లో ఇంకా మోడల్ లేదు.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } యొక్క { $model }ని పైకి తరలించు, ప్రాధాన్యత { $position }
settings-chain-down = { $provider } యొక్క { $model }ని క్రిందికి తరలించండి, ప్రాధాన్యత { $position }
settings-chain-remove = గొలుసు నుండి { $provider } యొక్క { $model }ని తీసివేయండి
settings-chain-capability-changed = నైపుణ్యం: { $capability }
settings-chain-model-added = { $model } { $capability } గొలుసుకు జోడించబడింది
settings-chain-model-removed = { $model } గొలుసు నుండి తీసివేయబడింది
settings-chain-default-model = డ
settings-provider-added-cleared = ప్రొవైడర్ { $id } జోడించబడింది. ఫారమ్ క్లియర్ చేయబడింది.
settings-chain-list-name = { $capability } గొలుసులోని నమూనాలు
settings-chain-row-accessible = మోడల్ { $model }, ప్రొవైడర్ { $provider }, ప్రాధాన్యత { $position }
settings-saved-reloaded = సేవ్ చేయబడింది. సేవ ఇప్పటికే కొత్త కాన్ఫిగరేషన్‌ని ఉపయోగిస్తోంది (రివిజన్ { $revision }).
settings-saved-without-service = సేవ్ చేయబడింది. సేవ అమలులో లేదు; ఇది ప్రారంభమైనప్పుడు ఈ కాన్ఫిగరేషన్‌ని ఉపయోగిస్తుంది.
settings-saved-not-applied = సేవ్ చేయబడింది, కానీ సేవ దీన్ని వర్తింపజేయలేదు: { $reason }
settings-chain-add-complete = దీన్ని చేయగల ప్రతి కనుగొనబడిన మోడల్ ఇప్పటికే గొలుసులో ఉంది. దాన్ని మార్చడానికి ఒకదాన్ని తీసివేయండి.
transcribe-dialog-title = మీడియాను లిప్యంతరీకరించండి
transcribe-dialog-language = ఆడియో భాష
transcribe-action = లిప్యంతరీకరణ
cancel = రద్దు చేయి
settings-api-key-add = కీని జోడించండి
settings-api-key-manage = కీని నిర్వహించండి
settings-api-key-create = సృష్టించు
settings-api-key-replace = భర్తీ చేయండి
settings-api-key-close = మూసివేయి
settings-api-key-dialog-title = API కీ
settings-api-key-target-env = ఎన్విరాన్మెంట్ వేరియబుల్ { $name } సృష్టించబడుతుంది
settings-api-key-target-store = ఇది సిస్టమ్ స్టోర్‌లో { $name }గా సేవ్ చేయబడుతుంది
settings-api-key-present = { $where }లో ఇప్పటికే కీ ఉంది
settings-api-key-absent = { $where }లో కీ లేదు
settings-api-key-needs-name = క్రెడెన్షియల్‌కు ముందుగా పేరు పెట్టండి
settings-api-key-deleted = కీ తొలగించబడింది
settings-api-key-restart = సేవను పునఃప్రారంభించండి, తద్వారా అది కనిపిస్తుంది
settings-api-key-not-needed = ఈ ప్రొవైడర్ కీని ఉపయోగించదు
