# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Odia (or).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El odia no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = ସୁଲଭ ସବଟାଇଟଲ ସମ୍ପାଦକ, ଯାହା ସ୍ଥାନୀୟ Whisper ସହିତ ସ୍ୱଚାଳିତ ଟ୍ରାନ୍ସକ୍ରିପସନ ଏବଂ କୀବୋର୍ଡରୁ ସମୟ ନିର୍ଧାରଣକୁ ଏକତ୍ର କରେ। Ultra ସୁଲଭ ସଫ୍ଟୱେର ପରିବାରର ଅଂଶ।

status-ready = ପ୍ରସ୍ତୁତ।
status-loaded = ଲୋଡ ହେଲା: { $file }
status-mark-start = { $time } ରେ ଆରମ୍ଭ ଚିହ୍ନିତ ହେଲା।
status-mark-snapped = କଟକୁ ନିକଟତମ ଶବ୍ଦକୁ ନିଆଗଲା: { $time }
status-mark-snapped-start = { $time } (ଶବ୍ଦ ଧାର) ରେ ଚିହ୍ନିତ ଆରମ୍ଭ କରନ୍ତୁ |
status-mark-snapped-end = { $time } (ଶବ୍ଦ ଧାର) ରେ ଶେଷ ଚିହ୍ନିତ |
status-word-no-fallback = ଶବ୍ଦ-ସ୍ତରୀୟ ଟ୍ରାନ୍ସକ୍ରିପ୍ସନର କୌଣସି ବାହ୍ୟ ବିକଳ୍ପ ନାହିଁ। ଯଦି Groq ଉପଲବ୍ଧ ନାହିଁ, ଶବ୍ଦ ସମୟ ବିନା ଟ୍ରାନ୍ସକ୍ରିପ୍ସନ କରାଯିବ।
status-mark-end = { $time } ରେ ଶେଷ ଚିହ୍ନିତ ହେଲା।
status-transcribing = ଟ୍ରାନ୍ସକ୍ରିପସନ୍ - ଲମ୍ବା ଫାଇଲ୍ ପାଇଁ ଏହା କିଛି ସମୟ ନେଇପାରେ ...
status-transcription-failed = ଟ୍ରାନ୍ସକ୍ରିପସନ ବିଫଳ ହେଲା: { $error }

status-transcription-done = { $count ->
    [one] ଟ୍ରାନ୍ସକ୍ରିପସନ ସମ୍ପୂର୍ଣ୍ଣ: { $count_text } ଧାଡ଼ି। ସମୟ ଯାଞ୍ଚ କରନ୍ତୁ ଏବଂ ଆବଶ୍ୟକ ହେଲେ ସଂଶୋଧନ କରନ୍ତୁ।
   *[other] ଟ୍ରାନ୍ସକ୍ରିପସନ ସମ୍ପୂର୍ଣ୍ଣ: { $count_text } ଧାଡ଼ି। ସମୟ ଯାଞ୍ଚ କରନ୍ତୁ ଏବଂ ଆବଶ୍ୟକ ହେଲେ ସଂଶୋଧନ କରନ୍ତୁ।
}

status-imported = { $count ->
    [one] { $file } ରୁ { $count_text } ଧାଡ଼ି ଆମଦାନୀ ହେଲା।
   *[other] { $file } ରୁ { $count_text } ଧାଡ଼ି ଆମଦାନୀ ହେଲା।
}

status-exported = { $count ->
    [one] { $file } କୁ { $count_text } ଧାଡ଼ି ରପ୍ତାନି ହେଲା।
   *[other] { $file } କୁ { $count_text } ଧାଡ଼ି ରପ୍ତାନି ହେଲା।
}

status-exported-without-words = ୱାର୍ଡ ସ୍ତରୀୟ ଚିହ୍ନଗୁଡିକ { $format } ଫର୍ମାଟରେ ସଞ୍ଚୟ ହୋଇନାହିଁ |



error-whisper-not-found = Whisper ମିଳିଲା ନାହିଁ। ଏହିପରି ସ୍ଥାପନ କରନ୍ତୁ: pip install openai-whisper (Python ଏବଂ ffmpeg ଆବଶ୍ୟକ)।
error-whisper-start = Whisper ପ୍ରକ୍ରିୟା ଆରମ୍ଭ କରିବାକୁ ସମ୍ଭବ ହେଲା ନାହିଁ।
error-whisper-no-output = Whisper ଶେଷ ହେଲା, କିନ୍ତୁ .srt ଫାଇଲ ତିଆରି ହେଲା ନାହିଁ।
error-open-media = ଫାଇଲ ଖୋଲିବାକୁ ସମ୍ଭବ ହେଲା ନାହିଁ: { $error }

toolbar-open-media = ମିଡିଆ ଖୋଲନ୍ତୁ...
toolbar-open-media-help = ମିଡିଆ ଫାଇଲ ଖୋଲନ୍ତୁ
toolbar-transcribe = ମିଡିଆ ଟ୍ରାନ୍ସକ୍ରିପ୍ କରନ୍ତୁ |
toolbar-transcribe-help = ମିଡିଆ ଫାଇଲ୍ ଟ୍ରାନ୍ସକ୍ରିପ୍ କରନ୍ତୁ |
toolbar-import-subtitles = ଉପ ଆଖ୍ୟାଗୁଡିକ ଆମଦାନି କରନ୍ତୁ |
toolbar-import-subtitles-help = ଏକ ସବ୍ଟାଇଟ୍ ଫାଇଲ୍ ଆମଦାନୀ କରନ୍ତୁ |
toolbar-export-subtitles = ସବ୍ଟାଇଟ୍ ରପ୍ତାନି କରନ୍ତୁ |
toolbar-export-subtitles-help = ଏକ ଫାଇଲ୍ କୁ ସବ୍ଟାଇଟ୍ ରପ୍ତାନି କରନ୍ତୁ |
toolbar-new-line = ନୂଆ ଧାଡ଼ି (Ctrl+N)
toolbar-new-line-help = ନୂଆ ସବଟାଇଟଲ ଧାଡ଼ି ଯୋଡ଼ନ୍ତୁ
toolbar-delete-line = ଧାଡ଼ି ବିଲୋପ କରନ୍ତୁ
toolbar-delete-line-help = ଚୟନିତ ସବଟାଇଟଲ ଧାଡ଼ି ବିଲୋପ କରନ୍ତୁ

list-captions = ସବଟାଇଟଲ ଧାଡ଼ି
column-start = ଆରମ୍ଭ
column-end = ଶେଷ
column-text = ପାଠ

caption-row-label = { $total } ର { $number }: { $start } ରୁ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = ଖାଲି ରେଖା |
list-line-shortened = { $text }…

words-show = ଶବ୍ଦ ଦେଖାନ୍ତୁ |
words-hide = ଶବ୍ଦ ଲୁଚାନ୍ତୁ |
words-count = { $count } ଶବ୍ଦ |
words-line = { $text } ({ $start } - { $end })
words-announce = ଧାଡିର ଶବ୍ଦ { $number }: { $words } |
words-hidden = ଶବ୍ଦ ଲୁକ୍କାୟିତ |
words-none = ଏହି ଧାଡିରେ କ words ଣସି ଶବ୍ଦ ନାହିଁ |

frame-label = ଭିଡିଓ ଫ୍ରେମ୍ |
frame-label-state = { $label }: { $state }
frame-previous = ପୂର୍ବ ଫ୍ରେମ୍
frame-next = ପରବର୍ତ୍ତୀ ଫ୍ରେମ୍ |
frame-position = ଫ୍ରେମ୍  | { $number }, { $time }
frame-playing = ଭିଡିଓଟି ଖେଳୁଛି |
frame-paused = ଭିଡିଓଟି { $time } ରେ ଅଟକି ଯାଇଛି |

timeline-label = ପ୍ଲେକ୍ ସ୍ଥିତି |
timeline-position = { $duration } ର { $position } |
timeline-position-only = ଅବସ୍ଥାନ { $position } |

frame-describe = ଫ୍ରେମ୍ ବର୍ଣ୍ଣନା କର |
frame-description = { $time } ରେ ଫ୍ରେମ୍: { $description } |
frame-no-vision = କ vision ଣସି ଦର୍ଶନ ପ୍ରଦାନକାରୀ ବିନ୍ୟାସିତ ନୁହଁନ୍ତି |
status-describing = ଫ୍ରେମ୍ ବର୍ଣ୍ଣନା ...

detail-selected-line = ଚୟନିତ ଧାଡ଼ି
detail-text-label = ପାଠ:
detail-text-help = ଚୟନିତ ଧାଡ଼ିର ସବଟାଇଟଲ ପାଠ
detail-start-label = ଆରମ୍ଭ:
detail-end-label = ଶେଷ:

mark-start = ବର୍ତ୍ତମାନ ସ୍ଥାନରେ ଆରମ୍ଭ ଚିହ୍ନିତ କରନ୍ତୁ ( [ )
mark-start-help = ବର୍ତ୍ତମାନ ପ୍ଲେବ୍ୟାକ ସ୍ଥାନରେ ଆରମ୍ଭ ସମୟ ଚିହ୍ନିତ କରନ୍ତୁ
mark-end = ବର୍ତ୍ତମାନ ସ୍ଥାନରେ ଶେଷ ଚିହ୍ନିତ କରନ୍ତୁ ( ] )
mark-end-help = ବର୍ତ୍ତମାନ ପ୍ଲେବ୍ୟାକ ସ୍ଥାନରେ ଶେଷ ସମୟ ଚିହ୍ନିତ କରନ୍ତୁ

play-pause = ଚଲାନ୍ତୁ / ବିରାମ (ସ୍ପେସ)
play-pause-help = ଚଲାନ୍ତୁ କିମ୍ବା ବିରାମ ଦିଅନ୍ତୁ
playback-position = ପ୍ଲେବ୍ୟାକ ସ୍ଥାନ

dialog-filter-media = ମିଡିଆ ଫାଇଲ
dialog-filter-subtitles = ସବ୍ଟାଇଟ୍ ଫାଇଲ୍ |
dialog-filter-all = ସମସ୍ତ ଫାଇଲ
dialog-format = ଫର୍ମାଟ୍ |
dialog-save-as = { $format } ଭାବରେ ସଞ୍ଚୟ କରନ୍ତୁ |

about = ବିଷୟରେ
about-window-title = Ultra Captions ବିଷୟରେ
about-close = ବିଷୟରେ ୱିଣ୍ଡୋ ବନ୍ଦ କରନ୍ତୁ
close = ବନ୍ଦ କରନ୍ତୁ
about-created-by = ନିର୍ମାତା: Demir Ajvazi
about-version = ସଂସ୍କରଣ 0.1 (ପ୍ରାରମ୍ଭିକ ଢାଞ୍ଚା)
about-description = ସୁଲଭ ସବଟାଇଟଲ ସମ୍ପାଦକ: Whisper ସହିତ ସ୍ୱଚାଳିତ ଟ୍ରାନ୍ସକ୍ରିପସନ ଏବଂ କୀବୋର୍ଡରୁ ସମୟ ନିର୍ଧାରଣ। Ultra ସୁଲଭ କାର୍ଯ୍ୟକ୍ରମ ପରିବାରର ଅଂଶ।
about-copyright = © 2026 Demir Ajvazi
about-license = ଲାଇସେନ୍ସ: GPL-3.0

language-announce = ଭାଷା: { $language }
language-switch = ଇଣ୍ଟରଫେସ { $language } କୁ ବଦଳାନ୍ତୁ
status-label = ସ୍ଥିତି

support-title = ଏହି ପ୍ରକଳ୍ପକୁ କିପରି ସମର୍ଥନ କରିବେ
support-open-kofi = Ko-fi ଖୋଲନ୍ତୁ
support-open-sponsors = GitHub Sponsors ଖୋଲନ୍ତୁ
support-copy-account = ବ୍ୟାଙ୍କ ଖାତା ନମ୍ବର କପି କରନ୍ତୁ
support-intro = { $app } ମାଗଣା ଏବଂ ମାଗଣା ରହିବ। ଯଦି ଏହା ଆପଣଙ୍କୁ ସାହାଯ୍ୟ କରେ ଏବଂ ଆପଣ ବିକାଶକୁ ସମର୍ଥନ କରିବାକୁ ଚାହାନ୍ତି, ତିନୋଟି ଉପାୟ ଅଛି। ଆପଣଙ୍କ ସମର୍ଥନ ସମଗ୍ର Ultra ପରିବାରକୁ ଯାଏ, କେବଳ ଏହି କାର୍ଯ୍ୟକ୍ରମକୁ ନୁହେଁ।
support-kofi = 1. KO-FI ରେ କାର୍ଡ ସହିତ (ଖାତା ଦରକାର ନାହିଁ — ସବୁଠାରୁ ସହଜ)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ଖୋଲନ୍ତୁ ଦବାନ୍ତୁ, ରାଶି ଲେଖନ୍ତୁ, Donate ଦବାନ୍ତୁ ଏବଂ ଆପଣଙ୍କ କାର୍ଡ (Visa କିମ୍ବା Mastercard, କ୍ରେଡିଟ କିମ୍ବା ଡେବିଟ) କିମ୍ବା PayPal ରେ ଦେୟ କରନ୍ତୁ। ଖାତା ଦରକାର ନାହିଁ।
support-sponsors = 2. GITHUB SPONSORS (ମାସିକ କିମ୍ବା ଥରେ)
    https://github.com/sponsors/demirajvazi10-max
    GitHub ଖାତା ଥିବା ଲୋକଙ୍କ ପାଇଁ (କିମ୍ବା ଖୋଲିବାକୁ ଚାହୁଁଥିବା ଲୋକଙ୍କ ପାଇଁ — ମାଗଣା)। ସାଧାରଣ କାର୍ଡରେ ଦେୟ ହୁଏ, PayPal ଦରକାର ନାହିଁ। GitHub Sponsors ଖୋଲନ୍ତୁ ଦବାନ୍ତୁ, ସାଇନ ଇନ କରନ୍ତୁ, ମାସିକ ରାଶି କିମ୍ବା ଥରେ ଦେୟ ବାଛନ୍ତୁ, କାର୍ଡର ସୂଚନା ଦିଅନ୍ତୁ ଏବଂ ନିଶ୍ଚିତ କରନ୍ତୁ (ଆପଣଙ୍କ ବ୍ୟାଙ୍କ ଏହାର ଆପରେ କିମ୍ବା SMS କୋଡରେ ନିଶ୍ଚିତକରଣ ମାଗିପାରେ)। ମାସିକ ସମର୍ଥନ GitHub ସେଟିଂସରେ ଯେକୌଣସି ସମୟରେ ବନ୍ଦ କରାଯାଇପାରିବ (Settings > Billing and licensing)।
support-bank = 3. ସର୍ବିଆରୁ ବ୍ୟାଙ୍କ ଟ୍ରାନ୍ସଫର
    ପ୍ରାପ୍ତକର୍ତ୍ତା: Demir Ajvazi
    ଖାତା: 265-0000006185877-28
    ବ୍ୟାଙ୍କ: Raiffeisen banka
    ଉଦ୍ଦେଶ୍ୟ: Donation for Ultra apps
    ଘରୋଇ ଟ୍ରାନ୍ସଫର ପାଇଁ; ଆନ୍ତର୍ଜାତୀୟ (SWIFT) ଟ୍ରାନ୍ସଫରରେ ଶୁଳ୍କ ଛୋଟ ଦାନଠାରୁ ଅଧିକ ହୁଏ, ତେଣୁ ବିଦେଶରୁ Ko-fi ଭଲ ବିକଳ୍ପ।
support-thanks = ମାଗଣାରେ ମଧ୍ୟ ସାହାଯ୍ୟ କରିପାରିବେ: କାର୍ଯ୍ୟକ୍ରମ ବିଷୟରେ ଅନ୍ୟମାନଙ୍କୁ କୁହନ୍ତୁ, ସମସ୍ୟା ଜଣାନ୍ତୁ କିମ୍ବା GitHub ରେ ପ୍ରକଳ୍ପକୁ ତାରା ଦିଅନ୍ତୁ। ଧନ୍ୟବାଦ!
status-account-copied = ଖାତା ନମ୍ବର କପି ହେଲା: { $account }

settings-title = AI ଯୋଗାଣକର୍ତ୍ତା
settings-base-url = ମୂଳ URL
settings-api-key = API କୀ
settings-test-connection = ସଂଯୋଗ ଯାଞ୍ଚ କରନ୍ତୁ
settings-testing = ସଂଯୋଗ ଯାଞ୍ଚ ହେଉଛି...
settings-test-done = ସମ୍ପୂର୍ଣ୍ଣ
settings-test-failed = ବିଫଳ
settings-connection-ok = ସଂଯୋଗ ସଫଳ। ଉପଲବ୍ଧ ମଡେଲ: { $count }
settings-connection-error = ତ୍ରୁଟି: { $reason }
settings-api-key-from-env = ପରିବେଶ ଚଳ { $name } ବ୍ୟବହୃତ ହେଉଛି
settings-api-key-save = ସିଷ୍ଟମ କୀରିଂରେ ସଞ୍ଚୟ କରନ୍ତୁ
settings-api-key-forget = ସିଷ୍ଟମ କୀରିଂରୁ ହଟାନ୍ତୁ
settings-api-key-stored = ସିଷ୍ଟମ କୀରିଂରେ ସଞ୍ଚିତ
settings-model = ମଡେଲ
settings-provider-local-whisper = ସ୍ଥାନୀୟ Whisper (କୀ ଦରକାର ନାହିଁ)
settings-save = ସେଟିଂସ ସଞ୍ଚୟ କରନ୍ତୁ
settings-hint = ସ୍ଥାନୀୟ Whisper ବ୍ୟବହାର କରିବାକୁ ଠିକଣା ଖାଲି ରଖନ୍ତୁ।
status-settings-saved = ସେଟିଂସ ସଞ୍ଚିତ ହେଲା।
status-line-count = { $count ->
    [one] { $count_text } ସବଟାଇଟଲ ଧାଡ଼ି
   *[other] { $count_text } ସବଟାଇଟଲ ଧାଡ଼ି
}
error-missing-key = ଦୂର ଯୋଗାଣକର୍ତ୍ତାକୁ API କୀ ଦରକାର।
error-settings = ସେଟିଂସ ସଞ୍ଚୟ କରିବାକୁ ସମ୍ଭବ ହେଲା ନାହିଁ: { $error }
error-no-media = କୌଣସି ମିଡିଆ ଫାଇଲ ଖୋଲା ନାହିଁ।

media-info = { $file } ର ମିଡିଆ ସୂଚନା
media-duration = ଅବଧି: { $duration }
media-no-duration = ଅବଧି: ଅଜ୍ଞାତ
media-audio = ଅଡିଓ: { $channels } ଚ୍ୟାନେଲ, { $rate } Hz
media-no-audio = ଅଡିଓ ଟ୍ରାକ ନାହିଁ
media-has-video = ଭିଡିଓ ଟ୍ରାକ: ଅଛି
media-no-video = ଭିଡିଓ ଟ୍ରାକ: ନାହିଁ

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ଯୋଗାଣକର୍ତ୍ତା ଯୋଡ଼ନ୍ତୁ
settings-section-providers = 2. ବିନ୍ୟାସିତ ଯୋଗାଣକର୍ତ୍ତାମାନେ
settings-section-chains = 3. ଯୋଗାଣକର୍ତ୍ତା ଶୃଙ୍ଖଳା
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ବିଭାଗ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } ମଧ୍ୟରୁ { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ଉପଲବ୍ଧ
settings-add-pending = ପ୍ରଥମେ ଆବଶ୍ୟକ କ୍ଷେତ୍ର ପୂରଣ କରନ୍ତୁ
# El selector de modelos y su estado.
settings-model-selector = Whisper ମଡେଲ
settings-model-pending = { $name }: ଡାଉନଲୋଡ଼ ବାକି ଅଛି
settings-model-downloading-name = { $name }: ଡାଉନଲୋଡ଼ ହେଉଛି... { $percent } %
settings-model-ready = { $name }: ବ୍ୟବହାର ପାଇଁ ପ୍ରସ୍ତୁତ
settings-model-delete = ମଡେଲ { $name } ବାହାର କରନ୍ତୁ
settings-model-deleted = ମଡେଲ { $name } ବାହାର କରାଯାଇଛି
settings-model-delete-failed = ମଡେଲ ବାହାର କରାଯାଇପାରିଲା ନାହିଁ: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper ମଡେଲ






settings-providers = ଯୋଗାଣକର୍ତ୍ତାମାନେ
settings-provider = ଯୋଗାଣକର୍ତ୍ତା
settings-identifier = ପରିଚାୟକ
settings-name = ନାମ
settings-api-flavour = API ଉପଭାଷା
settings-credential-kind = ପ୍ରମାଣପତ୍ର ପ୍ରକାର
settings-credential-env = ପରିବେଶ ଚର
settings-credential-keyring = ସିଷ୍ଟମ କୀରିଂ
settings-credential-none = କିଛି ନାହିଁ (ସ୍ଥାନୀୟ ସେବା)
settings-credential-name = ଚର କିମ୍ବା କୀରିଂ ପ୍ରବେଶର ନାମ
settings-credential-missing = ପ୍ରମାଣପତ୍ରର ନାମ ନାହିଁ।
settings-capabilities = ସାମର୍ଥ୍ୟ
settings-add-provider = ଯୋଗାଣକର୍ତ୍ତା ଯୋଡ଼ନ୍ତୁ
settings-edit = ସମ୍ପାଦନ କରନ୍ତୁ
settings-remove = ବାହାର କରନ୍ତୁ
settings-remove-confirm = ଯୋଗାଣକର୍ତ୍ତା { $name } ହଟାଇବେ?
settings-cancel = ବାତିଲ କରନ୍ତୁ
settings-remove-yes = ହଁ, ହଟାନ୍ତୁ
settings-remove-no = ନା
settings-move-up = ଉପରକୁ ଘୁଞ୍ଚାନ୍ତୁ
settings-move-down = ତଳକୁ ଘୁଞ୍ଚାନ୍ତୁ
settings-add-to-chain = ଶୃଙ୍ଖଳରେ ଯୋଡ଼ନ୍ତୁ
settings-no-chain = ଶୃଙ୍ଖଳ ନାହିଁ: ଏପର୍ଯ୍ୟନ୍ତ କେହି ସେବା ଦେଉନାହିଁ
settings-ready = ପ୍ରସ୍ତୁତ
settings-unavailable = ଉପଲବ୍ଧ ନାହିଁ: { $reason }
settings-status = ସେଟିଂସର ସ୍ଥିତି
settings-saved = ସେଟିଂସ ସଞ୍ଚିତ ହେଲା।
settings-provider-saved = ଯୋଗାଣକର୍ତ୍ତା ସଞ୍ଚିତ ହେଲା।
settings-provider-removed = ଯୋଗାଣକର୍ତ୍ତା ବାହାର କରାଗଲା।
settings-done = ସମ୍ପୂର୍ଣ୍ଣ।
# ── Componentes locales ────────────────────
settings-local-components = ସ୍ଥାନୀୟ ଉପାଦାନ
settings-local-intro = ଏହି ପୃଷ୍ଠାର ସବୁକିଛି ଆପଣଙ୍କ ନିଜ ଫୋଲ୍ଡରକୁ ଡାଉନଲୋଡ଼ ହୁଏ। ସିଷ୍ଟମରେ କିଛି ଇନଷ୍ଟଲ ହୁଏ ନାହିଁ।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ଅଡିଓ ଓ ଭିଡିଓ ପ୍ରକ୍ରିୟା କରିବାକୁ FFmpeg ଦରକାର। ଏହା ବିନା ଆପଣ ଭିଡିଓ ଫାଇଲ ଲେଖିପାରିବ ନାହିଁ।
settings-ffmpeg-install = FFmpeg ଯାଞ୍ଚ କରନ୍ତୁ କିମ୍ବା ଇନଷ୍ଟଲ କରନ୍ତୁ
settings-ffmpeg-installed = { $path } ରେ ଇନଷ୍ଟଲ ହୋଇଛି
settings-ffmpeg-missing = ମିଳିଲା ନାହିଁ
settings-ffmpeg-downloading = ଡାଉନଲୋଡ଼ ହେଉଛି...
settings-ffmpeg-progress = ଡାଉନଲୋଡ଼ ହେଉଛି: { $percent } %
settings-ffmpeg-unpacking = ଖୋଲାଯାଉଛି...
settings-whisper-engine = Whisper ଇଞ୍ଜିନ
settings-whisper-path = ଚଳନୀୟ ଫାଇଲକୁ ପଥ
settings-whisper-browse = ବ୍ରାଉଜ କରନ୍ତୁ...
settings-whisper-help = ଇଞ୍ଜିନ ସହିତ ଆସେ ନାହିଁ। whisper.cpp ଆପଣଙ୍କ ବିତରଣର ପ୍ୟାକେଜରୁ କିମ୍ବା ଏହାର ରିଲିଜ ପୃଷ୍ଠାରୁ ଇନଷ୍ଟଲ କରନ୍ତୁ, ତାପରେ ଏଠାରେ ଚଳନୀୟ ଫାଇଲ ବାଛନ୍ତୁ।
settings-models = GGML ମଡେଲ
settings-model-download = ଡାଉନଲୋଡ଼ କରନ୍ତୁ
settings-model-cached = କ୍ୟାସରେ ଅଛି
settings-model-downloading = ଡାଉନଲୋଡ଼ ହେଉଛି...
settings-discovery-started = ମଡେଲ କ୍ଷମତା ଆବିଷ୍କାର ...
settings-discovery-done = ଏକ ନିଶ୍ଚିତ କ୍ଷମତା ସହିତ { $models } ମଡେଲ, { $confirmed } |
settings-discovery-failed = ପ୍ରଦାନକାରୀ ସଞ୍ଚୟ ହୋଇଥିଲେ ମଧ୍ୟ ଏହାର ସାମର୍ଥ୍ୟ ଆବିଷ୍କୃତ ହୋଇପାରିଲା ନାହିଁ: { $reason } |
settings-discovery-no-key = ପ୍ରଦାନକାରୀ ସଞ୍ଚୟ ହୋଇଛି | ଏହାର ସାମର୍ଥ୍ୟ ଆବିଷ୍କାର କରିବାର କ key ଣସି ଚାବି ନାହିଁ |
settings-chain-title = ଦକ୍ଷତା ଦ୍ୱାରା ମଡେଲ୍ ଶୃଙ୍ଖଳା |
settings-chain-capability = ଦକ୍ଷତା |
settings-chain-capability-name = ଶୃଙ୍ଖଳା ଦକ୍ଷତା |
settings-chain-add = { $capability } ଶୃଙ୍ଖଳରେ ଏକ ମଡେଲ୍ ଯୋଡନ୍ତୁ |
settings-chain-add-empty = ଏହି କ ill ଶଳ ପାଇଁ କ models ଣସି ମଡେଲ୍ ଆବିଷ୍କୃତ ହୋଇନାହିଁ | Ctrl + 1 ରେ ଏକ ପ୍ରଦାନକାରୀକୁ ବିନ୍ୟାସ କରନ୍ତୁ |
settings-chain-empty = { $capability } ଶୃଙ୍ଖଳରେ ଏପର୍ଯ୍ୟନ୍ତ କ model ଣସି ମଡେଲ୍ ନାହିଁ |
settings-chain-row = { $model } - { $provider } |
settings-chain-up = { $provider } ର { $model } କୁ ଘୁଞ୍ଚାନ୍ତୁ, ପ୍ରାଥମିକତା { $position } |
settings-chain-down = { $provider } ର { $model } କୁ ଘୁଞ୍ଚାନ୍ତୁ, ପ୍ରାଥମିକତା { $position } |
settings-chain-remove = { $provider } ର { $model } କୁ ଶୃଙ୍ଖଳରୁ ବାହାର କରନ୍ତୁ |
settings-chain-capability-changed = ଦକ୍ଷତା: { $capability } |
settings-chain-model-added = { $model } { $capability } ଶୃଙ୍ଖଳରେ ଯୋଗ କରାଯାଇଛି |
settings-chain-model-removed = { $model } ଶୃଙ୍ଖଳରୁ ଅପସାରିତ |
settings-chain-default-model = ଡ
settings-provider-added-cleared = ପ୍ରଦାନକାରୀ { $id } ଯୋଗ କରାଯାଇଛି | ଫର୍ମ ସଫା ହେଲା |
settings-chain-list-name = { $capability } ଶୃଙ୍ଖଳରେ ମଡେଲଗୁଡିକ |
settings-chain-row-accessible = ମଡେଲ୍ { $model }, ପ୍ରଦାନକାରୀ { $provider }, ପ୍ରାଥମିକତା { $position } |
settings-saved-reloaded = ସଞ୍ଚୟ ହୋଇଛି | ସେବାଟି ପୂର୍ବରୁ ନୂତନ ସଂରଚନା (ସଂଶୋଧନ { $revision }) ବ୍ୟବହାର କରୁଛି |
settings-saved-without-service = ସଞ୍ଚୟ ହୋଇଛି | ସେବା ଚାଲୁ ନାହିଁ; ଏହା ଆରମ୍ଭ ହେବାବେଳେ ଏହା ଏହି ସଂରଚନାକୁ ବ୍ୟବହାର କରିବ |
settings-saved-not-applied = ସଞ୍ଚୟ ହୋଇଛି, କିନ୍ତୁ ସେବା ଏହାକୁ ପ୍ରୟୋଗ କରିନାହିଁ: { $reason } |
settings-chain-add-complete = ପ୍ରତ୍ୟେକ ଆବିଷ୍କୃତ ମଡେଲ୍ ଯାହା ଏହା କରିପାରିବ ତାହା ପୂର୍ବରୁ ଶୃଙ୍ଖଳରେ ଅଛି | ଏହାକୁ ପରିବର୍ତ୍ତନ କରିବାକୁ ଗୋଟିଏ ଅପସାରଣ କରନ୍ତୁ |
transcribe-dialog-title = ଗଣମାଧ୍ୟମକୁ ଟ୍ରାନ୍ସକ୍ରିପ୍ କରନ୍ତୁ |
transcribe-dialog-language = ଅଡିଓ ଭାଷା |
transcribe-action = ଟ୍ରାନ୍ସକ୍ରିପସନ୍ କରନ୍ତୁ |
cancel = ବାତିଲ୍ କରନ୍ତୁ |
settings-api-key-add = ଚାବି ଯୋଡନ୍ତୁ |
settings-api-key-manage = ଚାବି ପରିଚାଳନା କରନ୍ତୁ |
settings-api-key-create = ସୃଷ୍ଟି କରନ୍ତୁ |
settings-api-key-replace = ବଦଳାନ୍ତୁ |
settings-api-key-close = ବନ୍ଦ
settings-api-key-dialog-title = API କି
settings-api-key-target-env = ପରିବେଶ ଭେରିଏବଲ୍ { $name } ସୃଷ୍ଟି ହେବ |
settings-api-key-target-store = ଏହା ସିଷ୍ଟମ୍ ଷ୍ଟୋରରେ { $name } ଭାବରେ ସେଭ୍ ହେବ |
settings-api-key-present = { $where } ରେ ପୂର୍ବରୁ ଏକ ଚାବି ଅଛି |
settings-api-key-absent = { $where } ରେ କ key ଣସି ଚାବି ନାହିଁ |
settings-api-key-needs-name = ପରିଚୟପତ୍ରକୁ ପ୍ରଥମେ ଏକ ନାମ ଦିଅ |
settings-api-key-deleted = ଚାବି ବିଲୋପ ହେଲା |
settings-api-key-restart = ସେବାକୁ ପୁନ Rest ଆରମ୍ଭ କରନ୍ତୁ ତେଣୁ ଏହା ଏହାକୁ ଦେଖେ |
settings-api-key-not-needed = ଏହି ପ୍ରଦାନକାରୀ ଏକ ଚାବି ବ୍ୟବହାର କରନ୍ତି ନାହିଁ |
