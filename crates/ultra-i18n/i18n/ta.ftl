# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Tamil (ta).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El tamil no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = அணுகக்கூடிய வசன வரி தொகுப்பான்; உள்ளூர் Whisper கொண்ட தானியங்கி படியெடுப்பையும் விசைப்பலகையிலிருந்து நேரம் அமைப்பதையும் இணைக்கிறது. Ultra அணுகக்கூடிய மென்பொருள் குடும்பத்தின் ஒரு பகுதி.

status-ready = தயார்.
status-loaded = ஏற்றப்பட்டது: { $file }
status-mark-start = { $time } இல் தொடக்கம் குறிக்கப்பட்டது.
status-mark-snapped = வெட்டு அருகிலுள்ள சொல்லுக்கு நகர்த்தப்பட்டது: { $time }
status-mark-snapped-start = தொடக்கம் { $time } இல் குறிக்கப்பட்டது (வார்த்தை விளிம்பு)
status-mark-snapped-end = முடிவு { $time } இல் குறிக்கப்பட்டது (சொல் விளிம்பு)
status-word-no-fallback = சொல்-நிலை படியெடுப்புக்கு வெளிப்புற மாற்று இல்லை. Groq கிடைக்கவில்லை என்றால், சொல் நேரங்கள் இல்லாமல் படியெடுக்கப்படும்.
status-mark-end = { $time } இல் முடிவு குறிக்கப்பட்டது.
status-transcribing = டிரான்ஸ்கிரிப்ட் - நீண்ட கோப்புகளுக்கு சிறிது நேரம் ஆகலாம்...
status-transcription-failed = படியெடுப்பு தோல்வியடைந்தது: { $error }

status-transcription-done = { $count ->
    [one] படியெடுப்பு முடிந்தது: { $count_text } வரி. நேரங்களைச் சரிபார்த்து தேவைப்பட்டால் சரிசெய்யவும்.
   *[other] படியெடுப்பு முடிந்தது: { $count_text } வரி. நேரங்களைச் சரிபார்த்து தேவைப்பட்டால் சரிசெய்யவும்.
}

status-imported = { $count ->
    [one] { $file } இலிருந்து { $count_text } வரி இறக்குமதி செய்யப்பட்டது.
   *[other] { $file } இலிருந்து { $count_text } வரி இறக்குமதி செய்யப்பட்டது.
}

status-exported = { $count ->
    [one] { $file } க்கு { $count_text } வரி ஏற்றுமதி செய்யப்பட்டது.
   *[other] { $file } க்கு { $count_text } வரி ஏற்றுமதி செய்யப்பட்டது.
}

status-exported-without-words = வார்த்தை நிலை மதிப்பெண்கள் { $format } வடிவத்தில் சேமிக்கப்படவில்லை.



error-whisper-not-found = Whisper கிடைக்கவில்லை. இதன்மூலம் நிறுவவும்: pip install openai-whisper (Python மற்றும் ffmpeg தேவை).
error-whisper-start = Whisper செயல்முறையைத் தொடங்க முடியவில்லை.
error-whisper-no-output = Whisper முடிந்தது, ஆனால் .srt கோப்பு உருவாக்கப்படவில்லை.
error-open-media = கோப்பைத் திறக்க முடியவில்லை: { $error }

toolbar-open-media = ஊடகத்தைத் திற...
toolbar-open-media-help = ஊடகக் கோப்பைத் திற
toolbar-transcribe = மீடியாவை எழுது
toolbar-transcribe-help = மீடியா கோப்பை படியெடுக்கவும்
toolbar-import-subtitles = வசன வரிகளை இறக்குமதி செய்யவும்
toolbar-import-subtitles-help = வசன கோப்பை இறக்குமதி செய்யவும்
toolbar-export-subtitles = உபதலைப்புகளை ஏற்றுமதி செய்யவும்
toolbar-export-subtitles-help = ஒரு கோப்பிற்கு வசனங்களை ஏற்றுமதி செய்யவும்
toolbar-new-line = புதிய வரி (Ctrl+N)
toolbar-new-line-help = புதிய வசன வரியைச் சேர்
toolbar-delete-line = வரியை நீக்கு
toolbar-delete-line-help = தேர்ந்தெடுத்த வசன வரியை நீக்கு

list-captions = வசன வரிகள்
column-start = தொடக்கம்
column-end = முடிவு
column-text = உரை

caption-row-label = { $total } இன் { $number }: { $start } முதல் { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = வெற்று வரி
list-line-shortened = { $text }…

words-show = வார்த்தைகளைக் காட்டு
words-hide = வார்த்தைகளை மறை
words-count = { $count } வார்த்தைகள்
words-line = { $text } ({ $start }–{ $end })
words-announce = வரி வார்த்தைகள் { $number }: { $words }
words-hidden = வார்த்தைகள் மறைக்கப்பட்டுள்ளன
words-none = இந்த வரியில் வார்த்தைகள் இல்லை.

frame-label = வீடியோ சட்டகம்
frame-label-state = { $label }: { $state }
frame-previous = முந்தைய சட்டகம்
frame-next = அடுத்த சட்டகம்
frame-position = சட்டகம் { $number }, { $time }
frame-playing = வீடியோ இயங்குகிறது
frame-paused = { $time } இல் வீடியோ இடைநிறுத்தப்பட்டது

timeline-label = பின்னணி நிலை
timeline-position = { $duration } இன் { $position }
timeline-position-only = நிலை { $position }

frame-describe = சட்டத்தை விவரிக்கவும்
frame-description = { $time } இல் சட்டகம்: { $description }
frame-no-vision = பார்வை வழங்குநர் எதுவும் உள்ளமைக்கப்படவில்லை.
status-describing = சட்டத்தை விவரிக்கிறது...

detail-selected-line = தேர்ந்தெடுத்த வரி
detail-text-label = உரை:
detail-text-help = தேர்ந்தெடுத்த வரியின் வசன உரை
detail-start-label = தொடக்கம்:
detail-end-label = முடிவு:

mark-start = தற்போதைய இடத்தில் தொடக்கத்தைக் குறி ( [ )
mark-start-help = தற்போதைய இயக்க நிலையில் தொடக்க நேரத்தைக் குறி
mark-end = தற்போதைய இடத்தில் முடிவைக் குறி ( ] )
mark-end-help = தற்போதைய இயக்க நிலையில் முடிவு நேரத்தைக் குறி

play-pause = இயக்கு / இடைநிறுத்து (இடைவெளி)
play-pause-help = இயக்கு அல்லது இடைநிறுத்து
playback-position = இயக்க நிலை

dialog-filter-media = ஊடகக் கோப்புகள்
dialog-filter-subtitles = வசன கோப்புகள்
dialog-filter-all = அனைத்து கோப்புகள்
dialog-format = வடிவம்
dialog-save-as = { $format } ஆக சேமிக்கவும்

about = பற்றி
about-window-title = Ultra Captions பற்றி
about-close = பற்றி சாளரத்தை மூடு
close = மூடு
about-created-by = உருவாக்கியவர்: Demir Ajvazi
about-version = பதிப்பு 0.1 (ஆரம்ப வடிவம்)
about-description = அணுகக்கூடிய வசன வரி தொகுப்பான்: Whisper மூலம் தானியங்கி படியெடுப்பு மற்றும் விசைப்பலகையிலிருந்து நேர அமைப்பு. Ultra அணுகக்கூடிய நிரல்கள் குடும்பத்தின் ஒரு பகுதி.
about-copyright = © 2026 Demir Ajvazi
about-license = உரிமம்: GPL-3.0

language-announce = மொழி: { $language }
language-switch = இடைமுகத்தை { $language } க்கு மாற்று
status-label = நிலை

support-title = இந்த திட்டத்தை எப்படி ஆதரிக்கலாம்
support-open-kofi = Ko-fi திற
support-open-sponsors = GitHub Sponsors திற
support-copy-account = வங்கிக் கணக்கு எண்ணை நகலெடு
support-intro = { $app } இலவசம், இலவசமாகவே இருக்கும். அது உங்களுக்கு உதவினால், வளர்ச்சியை ஆதரிக்க விரும்பினால், மூன்று வழிகள் உள்ளன. உங்கள் ஆதரவு முழு Ultra குடும்பத்திற்கும் செல்கிறது, இந்த நிரலுக்கு மட்டுமல்ல.
support-kofi = 1. KO-FI இல் அட்டை மூலம் (கணக்கு தேவையில்லை — எளிதானது)
    https://ko-fi.com/ultracreativesuite
    Ko-fi திற என்பதை அழுத்தி, தொகையை உள்ளிட்டு, Donate அழுத்தி, உங்கள் அட்டையில் (Visa அல்லது Mastercard, கடன் அல்லது பற்று) அல்லது PayPal மூலம் செலுத்துங்கள். கணக்கு தேவையில்லை.
support-sponsors = 2. GITHUB SPONSORS (மாதம் அல்லது ஒருமுறை)
    https://github.com/sponsors/demirajvazi10-max
    GitHub கணக்கு உள்ளவர்களுக்கு (அல்லது தொடங்க விரும்புவோருக்கு — இலவசம்). சாதாரண அட்டையில் பணம் செலுத்தப்படும், PayPal தேவையில்லை. GitHub Sponsors திற என்பதை அழுத்தி, உள்நுழைந்து, மாதத் தொகை அல்லது ஒருமுறை பணம் தேர்ந்தெடுத்து, அட்டை விவரங்களை உள்ளிட்டு உறுதிப்படுத்துங்கள் (வங்கி அதன் செயலியில் அல்லது SMS குறியீட்டில் உறுதிப்படுத்தல் கேட்கலாம்). மாத ஆதரவை GitHub அமைப்புகளில் எப்போது வேண்டுமானாலும் நிறுத்தலாம் (Settings > Billing and licensing).
support-bank = 3. செர்பியாவிலிருந்து வங்கிப் பணப்பரிமாற்றம்
    பெறுநர்: Demir Ajvazi
    கணக்கு: 265-0000006185877-28
    வங்கி: Raiffeisen banka
    நோக்கம்: Donation for Ultra apps
    உள்நாட்டு பணப்பரிமாற்றங்களுக்கு; சர்வதேச (SWIFT) பரிமாற்றங்களில் கட்டணம் சிறிய நன்கொடையை விட அதிகமாக இருக்கும், எனவே வெளிநாட்டிலிருந்து Ko-fi சிறந்த தேர்வு.
support-thanks = இலவசமாகவும் உதவலாம்: நிரலைப் பற்றி மற்றவர்களிடம் சொல்லுங்கள், சிக்கல்களைத் தெரிவியுங்கள், அல்லது GitHub இல் திட்டத்திற்கு நட்சத்திரம் கொடுங்கள். நன்றி!
status-account-copied = கணக்கு எண் நகலெடுக்கப்பட்டது: { $account }

settings-title = AI வழங்குநர்கள்
settings-base-url = அடிப்படை URL
settings-api-key = API விசை
settings-test-connection = இணைப்பைச் சோதி
settings-testing = இணைப்பு சோதிக்கப்படுகிறது...
settings-test-done = முடிந்தது
settings-test-failed = தோல்வி
settings-connection-ok = இணைப்பு வெற்றி. கிடைக்கும் மாதிரிகள்: { $count }
settings-connection-error = பிழை: { $reason }
settings-api-key-from-env = சூழல் மாறி { $name } பயன்படுத்தப்படுகிறது
settings-api-key-save = கணினி விசை வளையத்தில் சேமி
settings-api-key-forget = கணினி விசை வளையத்திலிருந்து நீக்கு
settings-api-key-stored = கணினி விசை வளையத்தில் சேமிக்கப்பட்டது
settings-model = மாதிரி
settings-provider-local-whisper = உள்ளூர் Whisper (விசை தேவையில்லை)
settings-save = அமைப்புகளைச் சேமி
settings-hint = உள்ளூர் Whisper பயன்படுத்த முகவரியை காலியாக விடுங்கள்.
status-settings-saved = அமைப்புகள் சேமிக்கப்பட்டன.
status-line-count = { $count ->
    [one] { $count_text } வசன வரி
   *[other] { $count_text } வசன வரி
}
error-missing-key = தொலை வழங்குநருக்கு API விசை தேவை.
error-settings = அமைப்புகளைச் சேமிக்க முடியவில்லை: { $error }
error-no-media = எந்த ஊடகக் கோப்பும் திறக்கப்படவில்லை.

media-info = { $file } இன் ஊடகத் தகவல்
media-duration = கால அளவு: { $duration }
media-no-duration = கால அளவு: தெரியவில்லை
media-audio = ஒலி: { $rate } Hz இல் { $channels } சேனல்
media-no-audio = ஒலித் தடம் இல்லை
media-has-video = ஒளித் தடம்: உள்ளது
media-no-video = ஒளித் தடம்: இல்லை

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. வழங்குநரைச் சேர்
settings-section-providers = 2. அமைக்கப்பட்ட வழங்குநர்கள்
settings-section-chains = 3. வழங்குநர் சங்கிலிகள்
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = பிரிவு: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } இல் { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = கிடைக்கிறது
settings-add-pending = முதலில் தேவையான புலங்களை நிரப்புங்கள்
# El selector de modelos y su estado.
settings-model-selector = Whisper மாதிரி
settings-model-pending = { $name }: பதிவிறக்கம் நிலுவையில்
settings-model-downloading-name = { $name }: பதிவிறக்குகிறது... { $percent } %
settings-model-ready = { $name }: பயன்படுத்தத் தயார்
settings-model-delete = மாதிரி { $name } ஐ நீக்கு
settings-model-deleted = மாதிரி { $name } நீக்கப்பட்டது
settings-model-delete-failed = மாதிரியை நீக்க முடியவில்லை: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper மாதிரிகள்






settings-providers = வழங்குநர்கள்
settings-provider = வழங்குநர்
settings-identifier = அடையாளங்காட்டி
settings-name = பெயர்
settings-api-flavour = API வட்டார வழக்கு
settings-credential-kind = சான்று வகை
settings-credential-env = சூழல் மாறி
settings-credential-keyring = கணினி விசை வளையம்
settings-credential-none = எதுவுமில்லை (உள்ளூர் சேவை)
settings-credential-name = மாறி அல்லது விசை வளையப் பதிவின் பெயர்
settings-credential-missing = சான்றின் பெயர் இல்லை.
settings-capabilities = திறன்கள்
settings-add-provider = வழங்குநரைச் சேர்
settings-edit = திருத்து
settings-remove = நீக்கு
settings-remove-confirm = வழங்குநர் { $name } ஐ நீக்கவா?
settings-cancel = ரத்துசெய்
settings-remove-yes = ஆம், நீக்கு
settings-remove-no = இல்லை
settings-move-up = மேலே நகர்த்து
settings-move-down = கீழே நகர்த்து
settings-add-to-chain = சங்கிலியில் சேர்
settings-no-chain = சங்கிலி இல்லை: இதுவரை யாரும் வழங்கவில்லை
settings-ready = தயார்
settings-unavailable = கிடைக்கவில்லை: { $reason }
settings-status = அமைப்புகளின் நிலை
settings-saved = அமைப்புகள் சேமிக்கப்பட்டன.
settings-provider-saved = வழங்குநர் சேமிக்கப்பட்டார்.
settings-provider-removed = வழங்குநர் நீக்கப்பட்டார்.
settings-done = முடிந்தது.
# ── Componentes locales ────────────────────
settings-local-components = உள்ளூர் கூறுகள்
settings-local-intro = இந்தப் பக்கத்தில் உள்ள அனைத்தும் உங்கள் சொந்த கோப்புறையில் பதிவிறக்கப்படும். கணினியில் எதுவும் நிறுவப்படாது.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ஒலி மற்றும் காணொலியைச் செயலாக்க FFmpeg தேவை. அது இல்லாமல் பயன்பாடு காணொலிக் கோப்புகளை எழுத்தாக்க முடியாது.
settings-ffmpeg-install = FFmpeg சரிபார்க்கவும் அல்லது நிறுவவும்
settings-ffmpeg-installed = { $path } இல் நிறுவப்பட்டது
settings-ffmpeg-missing = கிடைக்கவில்லை
settings-ffmpeg-downloading = பதிவிறக்குகிறது...
settings-ffmpeg-progress = பதிவிறக்குகிறது: { $percent } %
settings-ffmpeg-unpacking = திறக்கிறது...
settings-whisper-engine = Whisper இயந்திரம்
settings-whisper-path = இயக்கக்கூடிய கோப்பின் பாதை
settings-whisper-browse = உலாவு...
settings-whisper-help = இயந்திரம் சேர்க்கப்படவில்லை. உங்கள் வழங்கலின் தொகுப்பிலிருந்து அல்லது அதன் வெளியீட்டுப் பக்கத்திலிருந்து whisper.cpp நிறுவி, பின்னர் இங்கே இயக்கக்கூடிய கோப்பைத் தேர்ந்தெடுக்கவும்.
settings-models = GGML மாதிரிகள்
settings-model-download = பதிவிறக்கு
settings-model-cached = தற்காலிகச் சேமிப்பில்
settings-model-downloading = பதிவிறக்குகிறது...
settings-discovery-started = மாதிரி திறன்களைக் கண்டறிதல்...
settings-discovery-done = { $models } மாதிரிகள், { $confirmed } உறுதிப்படுத்தப்பட்ட திறனுடன்.
settings-discovery-failed = வழங்குநர் சேமிக்கப்பட்டார், ஆனால் அதன் திறன்களைக் கண்டறிய முடியவில்லை: { $reason }
settings-discovery-no-key = வழங்குநர் சேமிக்கப்பட்டார். அதன் திறன்களை கண்டறிய எந்த திறவுகோலும் இல்லை.
settings-chain-title = திறமை மூலம் மாதிரி சங்கிலி
settings-chain-capability = திறமை
settings-chain-capability-name = சங்கிலித் திறன்
settings-chain-add = { $capability } சங்கிலியில் ஒரு மாதிரியைச் சேர்க்கவும்
settings-chain-add-empty = இந்த திறமைக்கான மாதிரிகள் எதுவும் கண்டுபிடிக்கப்படவில்லை. Ctrl+1 இல் வழங்குநரை உள்ளமைக்கவும்.
settings-chain-empty = { $capability } சங்கிலியில் இதுவரை எந்த மாதிரியும் இல்லை.
settings-chain-row = { $model } - { $provider }
settings-chain-up = { $provider } இன் { $model } ஐ மேலே நகர்த்தவும், முன்னுரிமை { $position }
settings-chain-down = { $provider } இன் { $model } கீழே நகர்த்தவும், முன்னுரிமை { $position }
settings-chain-remove = சங்கிலியிலிருந்து { $provider } இன் { $model } ஐ அகற்றவும்
settings-chain-capability-changed = திறன்: { $capability }
settings-chain-model-added = { $model } { $capability } சங்கிலியில் சேர்க்கப்பட்டது
settings-chain-model-removed = { $model } சங்கிலியிலிருந்து அகற்றப்பட்டது
settings-chain-default-model = இ
settings-provider-added-cleared = வழங்குநர் { $id } சேர்க்கப்பட்டது. படிவம் அழிக்கப்பட்டது.
settings-chain-list-name = { $capability } சங்கிலியில் மாதிரிகள்
settings-chain-row-accessible = மாதிரி { $model }, வழங்குநர்{ $provider }, முன்னுரிமை{ $position }
settings-saved-reloaded = சேமிக்கப்பட்டது. சேவை ஏற்கனவே புதிய உள்ளமைவைப் பயன்படுத்துகிறது (திருத்தம் { $revision }).
settings-saved-without-service = சேமிக்கப்பட்டது. சேவை இயங்கவில்லை; அது தொடங்கும் போது இந்த கட்டமைப்பைப் பயன்படுத்தும்.
settings-saved-not-applied = சேமிக்கப்பட்டது, ஆனால் சேவை அதைப் பயன்படுத்தவில்லை: { $reason }
settings-chain-add-complete = இதைச் செய்யக்கூடிய ஒவ்வொரு கண்டுபிடிக்கப்பட்ட மாதிரியும் ஏற்கனவே சங்கிலியில் உள்ளது. அதை மாற்ற ஒன்றை அகற்றவும்.
transcribe-dialog-title = மீடியாவைப் படியெடுக்கவும்
transcribe-dialog-language = ஆடியோ மொழி
transcribe-action = படியெடுக்கவும்
cancel = ரத்து செய்
settings-api-key-add = விசையைச் சேர்க்கவும்
settings-api-key-manage = விசையை நிர்வகி
settings-api-key-create = உருவாக்கு
settings-api-key-replace = மாற்றவும்
settings-api-key-close = மூடு
settings-api-key-dialog-title = API விசை
settings-api-key-target-env = சூழல் மாறி { $name } உருவாக்கப்படும்
settings-api-key-target-store = இது { $name } என கணினி அங்காடியில் சேமிக்கப்படும்
settings-api-key-present = { $where } இல் ஏற்கனவே ஒரு விசை உள்ளது
settings-api-key-absent = { $where } இல் விசை இல்லை
settings-api-key-needs-name = நற்சான்றிதழுக்கு முதலில் ஒரு பெயரைக் கொடுங்கள்
settings-api-key-deleted = விசை நீக்கப்பட்டது
settings-api-key-restart = சேவையை மறுதொடக்கம் செய்யுங்கள், அது பார்க்கிறது
settings-api-key-not-needed = இந்த வழங்குநர் விசையைப் பயன்படுத்துவதில்லை
