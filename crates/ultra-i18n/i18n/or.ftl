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
status-mark-end = { $time } ରେ ଶେଷ ଚିହ୍ନିତ ହେଲା।
status-transcribing = Whisper ସହିତ ଟ୍ରାନ୍ସକ୍ରାଇବ ହେଉଛି — ବଡ଼ ଫାଇଲରେ ସମୟ ଲାଗିପାରେ…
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

error-whisper-not-found = Whisper ମିଳିଲା ନାହିଁ। ଏହିପରି ସ୍ଥାପନ କରନ୍ତୁ: pip install openai-whisper (Python ଏବଂ ffmpeg ଆବଶ୍ୟକ)।
error-whisper-start = Whisper ପ୍ରକ୍ରିୟା ଆରମ୍ଭ କରିବାକୁ ସମ୍ଭବ ହେଲା ନାହିଁ।
error-whisper-no-output = Whisper ଶେଷ ହେଲା, କିନ୍ତୁ .srt ଫାଇଲ ତିଆରି ହେଲା ନାହିଁ।
error-open-media = ଫାଇଲ ଖୋଲିବାକୁ ସମ୍ଭବ ହେଲା ନାହିଁ: { $error }

toolbar-open-media = ମିଡିଆ ଖୋଲନ୍ତୁ...
toolbar-open-media-help = ମିଡିଆ ଫାଇଲ ଖୋଲନ୍ତୁ
toolbar-transcribe = Whisper ସହିତ ଟ୍ରାନ୍ସକ୍ରାଇବ କରନ୍ତୁ
toolbar-transcribe-help = Whisper ସହିତ ମିଡିଆ ଟ୍ରାନ୍ସକ୍ରାଇବ କରନ୍ତୁ
toolbar-import-srt = .srt ଆମଦାନୀ କରନ୍ତୁ
toolbar-import-srt-help = SRT ଫାଇଲ ଆମଦାନୀ କରନ୍ତୁ
toolbar-export-srt = .srt ରପ୍ତାନି କରନ୍ତୁ
toolbar-export-srt-help = SRT ଫାଇଲ ରପ୍ତାନି କରନ୍ତୁ
toolbar-new-line = ନୂଆ ଧାଡ଼ି (Ctrl+N)
toolbar-new-line-help = ନୂଆ ସବଟାଇଟଲ ଧାଡ଼ି ଯୋଡ଼ନ୍ତୁ
toolbar-delete-line = ଧାଡ଼ି ବିଲୋପ କରନ୍ତୁ
toolbar-delete-line-help = ଚୟନିତ ସବଟାଇଟଲ ଧାଡ଼ି ବିଲୋପ କରନ୍ତୁ

list-captions = ସବଟାଇଟଲ ଧାଡ଼ି
column-start = ଆରମ୍ଭ
column-end = ଶେଷ
column-text = ପାଠ

caption-row-label = { $start } ରୁ { $end } ପର୍ଯ୍ୟନ୍ତ: { $text }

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
dialog-filter-srt = SubRip ସବଟାଇଟଲ
dialog-filter-all = ସମସ୍ତ ଫାଇଲ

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