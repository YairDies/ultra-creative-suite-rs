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
status-mark-end = { $time } కి ముగింపు గుర్తించబడింది.
status-transcribing = Whisper తో ట్రాన్స్‌క్రైబ్ అవుతోంది — పెద్ద ఫైళ్లలో సమయం పట్టవచ్చు…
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

error-whisper-not-found = Whisper కనుగొనబడలేదు. దీనితో ఇన్స్టాల్ చేయండి: pip install openai-whisper (Python మరియు ffmpeg అవసరం).
error-whisper-start = Whisper ప్రక్రియను ప్రారంభించలేకపోయాము.
error-whisper-no-output = Whisper పూర్తయింది, కానీ .srt ఫైల్ సృష్టించబడలేదు.
error-open-media = ఫైల్ తెరవలేకపోయాము: { $error }

toolbar-open-media = మీడియా తెరవండి...
toolbar-open-media-help = మీడియా ఫైల్ తెరవండి
toolbar-transcribe = Whisper తో ట్రాన్స్‌క్రైబ్ చేయండి
toolbar-transcribe-help = Whisper తో మీడియాను ట్రాన్స్‌క్రైబ్ చేయండి
toolbar-import-srt = .srt దిగుమతి
toolbar-import-srt-help = SRT ఫైల్ దిగుమతి చేయండి
toolbar-export-srt = .srt ఎగుమతి
toolbar-export-srt-help = SRT ఫైల్ ఎగుమతి చేయండి
toolbar-new-line = కొత్త పంక్తి (Ctrl+N)
toolbar-new-line-help = కొత్త సబ్‌టైటిల్ పంక్తి జోడించండి
toolbar-delete-line = పంక్తిని తొలగించండి
toolbar-delete-line-help = ఎంచుకున్న సబ్‌టైటిల్ పంక్తిని తొలగించండి

list-captions = సబ్‌టైటిల్ పంక్తులు
column-start = ప్రారంభం
column-end = ముగింపు
column-text = వచనం

caption-row-label = { $start } నుండి { $end } వరకు: { $text }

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
dialog-filter-srt = SubRip సబ్‌టైటిల్స్
dialog-filter-all = అన్ని ఫైళ్లు

about = గురించి
about-window-title = Ultra Captions గురించి
about-close = గురించి విండోను మూసివేయండి
close = మూసివేయండి
about-created-by = రూపొందించినవారు: Demir Ajvazi
about-version = సంస్కరణ 0.1 (ప్రారంభ నిర్మాణం)
about-description = ప్రవేశించగలిగే సబ్‌టైటిల్ ఎడిటర్: Whisper తో స్వయంచాలక ట్రాన్స్‌క్రిప్షన్ మరియు కీబోర్డ్ నుండి సమయ నిర్ణయం. Ultra ప్రవేశించగలిగే ప్రోగ్రాముల కుటుంబంలో భాగం.
about-copyright = © 2026 Demir Ajvazi
about-license = లైసెన్స్: GPL-3.0

language-announce = భాష: { $language }
language-switch = ఇంటర్‌ఫేస్‌ను { $language } కి మార్చండి
status-label = స్థితి

support-title = ఈ ప్రాజెక్ట్‌కు ఎలా మద్దతు ఇవ్వాలి
support-open-kofi = Ko-fi తెరవండి
support-open-sponsors = GitHub Sponsors తెరవండి
support-copy-account = బ్యాంక్ ఖాతా నంబర్‌ను కాపీ చేయండి
support-intro = { $app } ఉచితం మరియు ఉచితంగానే ఉంటుంది. ఇది మీకు సహాయపడితే, అభివృద్ధికి మద్దతు ఇవ్వాలనుకుంటే, మూడు మార్గాలు ఉన్నాయి. మీ మద్దతు మొత్తం Ultra కుటుంబానికి వెళ్తుంది, ఈ ప్రోగ్రామ్‌కు మాత్రమే కాదు.
support-kofi = 1. KO-FI లో కార్డుతో (ఖాతా అవసరం లేదు — సులభమైనది)
    https://ko-fi.com/ultracreativesuite
    Ko-fi తెరవండి నొక్కి, మొత్తాన్ని నమోదు చేసి, Donate నొక్కి, మీ కార్డుతో (Visa లేదా Mastercard, క్రెడిట్ లేదా డెబిట్) లేదా PayPal తో చెల్లించండి. ఖాతా అవసరం లేదు.
support-sponsors = 2. GITHUB SPONSORS (నెలవారీ లేదా ఒకసారి)
    https://github.com/sponsors/demirajvazi10-max
    GitHub ఖాతా ఉన్నవారికి (లేదా తెరవాలనుకునేవారికి — ఉచితం). సాధారణ కార్డుతో చెల్లింపు, PayPal అవసరం లేదు. GitHub Sponsors తెరవండి నొక్కి, సైన్ ఇన్ చేసి, నెలవారీ మొత్తం లేదా ఒకసారి చెల్లింపు ఎంచుకుని, కార్డు వివరాలను నమోదు చేసి నిర్ధారించండి (బ్యాంక్ దాని యాప్‌లో లేదా SMS కోడ్‌తో నిర్ధారణ కోరవచ్చు). నెలవారీ మద్దతును GitHub సెట్టింగ్‌లలో ఎప్పుడైనా ఆపవచ్చు (Settings > Billing and licensing).
support-bank = 3. సెర్బియా నుండి బ్యాంక్ బదిలీ
    స్వీకర్త: Demir Ajvazi
    ఖాతా: 265-0000006185877-28
    బ్యాంక్: Raiffeisen banka
    ఉద్దేశ్యం: Donation for Ultra apps
    దేశీయ బదిలీల కోసం; అంతర్జాతీయ (SWIFT) బదిలీలలో రుసుము చిన్న విరాళం కంటే ఎక్కువ ఉంటుంది, కాబట్టి విదేశాల నుండి Ko-fi మంచి ఎంపిక.
support-thanks = ఉచితంగా కూడా సహాయం చేయవచ్చు: ప్రోగ్రామ్ గురించి ఇతరులకు చెప్పండి, సమస్యలను తెలియజేయండి, లేదా GitHub లో ప్రాజెక్ట్‌కు నక్షత్రం ఇవ్వండి. ధన్యవాదాలు!
status-account-copied = ఖాతా నంబర్ కాపీ అయింది: { $account }

settings-title = AI ప్రదాతలు
settings-base-url = ఆధార URL
settings-api-key = API కీ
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