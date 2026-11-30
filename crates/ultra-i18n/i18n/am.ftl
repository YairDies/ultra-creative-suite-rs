# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Amharic (am).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en amárico (CLDR: one, other).

app-name = Ultra Captions
app-description = ተደራሽ የንዑስ ጽሑፍ አርታዒ፤ በአካባቢው Whisper የሚደረግን ራስ-ሰር ግልባጭ ከቁልፍ ሰሌዳ የጊዜ ማስተካከያ ጋር ያዋህዳል። የUltra ተደራሽ ፕሮግራሞች ቤተሰብ አካል።

status-ready = ዝግጁ።
status-loaded = ተጭኗል: { $file }
status-mark-start = መጀመሪያ በ{ $time } ምልክት ተደርጓል።
status-mark-snapped = Cut moved to the nearest word: { $time }
status-word-no-fallback = Word-level transcription has no external fallback. If Groq is unavailable, transcription without word timings will be used.
status-mark-end = መጨረሻ በ{ $time } ምልክት ተደርጓል።
status-transcribing = በWhisper እየተገለበጠ ነው — ለረጅም ፋይሎች ጊዜ ሊወስድ ይችላል…
status-transcription-failed = ግልባጩ አልተሳካም: { $error }

status-transcription-done = { $count ->
    [one] ግልባጩ ተጠናቅቋል: { $count_text } መስመር። ጊዜያቱን ያረጋግጡ፣ አስፈላጊ ከሆነ ያስተካክሉ።
   *[other] ግልባጩ ተጠናቅቋል: { $count_text } መስመር። ጊዜያቱን ያረጋግጡ፣ አስፈላጊ ከሆነ ያስተካክሉ።
}

status-imported = { $count ->
    [one] ከ{ $file } { $count_text } መስመር ገብቷል።
   *[other] ከ{ $file } { $count_text } መስመር ገብቷል።
}

status-exported = { $count ->
    [one] ወደ { $file } { $count_text } መስመር ወጥቷል።
   *[other] ወደ { $file } { $count_text } መስመር ወጥቷል።
}

error-whisper-not-found = Whisper አልተገኘም። በዚህ ይጫኑት: pip install openai-whisper (Python እና ffmpeg ያስፈልጋሉ)።
error-whisper-start = የWhisper ሂደት ሊጀመር አልቻለም።
error-whisper-no-output = Whisper ተጠናቅቋል፣ ግን ምንም .srt ፋይል አልተፈጠረም።
error-open-media = ፋይሉ ሊከፈት አልቻለም: { $error }

toolbar-open-media = ሚዲያ ክፈት...
toolbar-open-media-help = የሚዲያ ፋይል ክፈት
toolbar-transcribe = በWhisper ግለጽ
toolbar-transcribe-help = ሚዲያውን በWhisper ግለጽ
toolbar-import-srt = .srt አስገባ
toolbar-import-srt-help = SRT ፋይል አስገባ
toolbar-export-srt = .srt አውጣ
toolbar-export-srt-help = SRT ፋይል አውጣ
toolbar-new-line = አዲስ መስመር (Ctrl+N)
toolbar-new-line-help = አዲስ የንዑስ ጽሑፍ መስመር ጨምር
toolbar-delete-line = መስመሩን ሰርዝ
toolbar-delete-line-help = የተመረጠውን የንዑስ ጽሑፍ መስመር ሰርዝ

list-captions = የንዑስ ጽሑፍ መስመሮች
column-start = መጀመሪያ
column-end = መጨረሻ
column-text = ጽሑፍ

caption-row-label = ከ{ $start } እስከ { $end }: { $text }

detail-selected-line = የተመረጠው መስመር
detail-text-label = ጽሑፍ:
detail-text-help = የተመረጠው መስመር የንዑስ ጽሑፍ ጽሑፍ
detail-start-label = መጀመሪያ:
detail-end-label = መጨረሻ:

mark-start = መጀመሪያውን በአሁኑ ቦታ ምልክት አድርግ ( [ )
mark-start-help = የመጀመሪያ ጊዜውን በአሁኑ የማጫወቻ ቦታ ምልክት አድርግ
mark-end = መጨረሻውን በአሁኑ ቦታ ምልክት አድርግ ( ] )
mark-end-help = የመጨረሻ ጊዜውን በአሁኑ የማጫወቻ ቦታ ምልክት አድርግ

play-pause = አጫውት / አቁም (ክፍተት)
play-pause-help = አጫውት ወይም አቁም
playback-position = የማጫወቻ ቦታ

dialog-filter-media = የሚዲያ ፋይሎች
dialog-filter-srt = የSubRip ንዑስ ጽሑፍ
dialog-filter-all = ሁሉም ፋይሎች

about = ስለ ፕሮግራሙ
about-window-title = ስለ Ultra Captions
about-close = የስለ ፕሮግራሙ መስኮቱን ዝጋ
close = ዝጋ
about-created-by = የተፈጠረው በDemir Ajvazi
about-version = ስሪት 0.1 (የመጀመሪያ ማዕቀፍ)
about-description = ተደራሽ የንዑስ ጽሑፍ አርታዒ: በWhisper ራስ-ሰር ግልባጭ እና በቁልፍ ሰሌዳ የጊዜ ማስተካከያ። የUltra ተደራሽ ፕሮግራሞች ቤተሰብ አካል።
about-copyright = © 2026 Demir Ajvazi
about-license = ፈቃድ: GPL-3.0

language-announce = ቋንቋ: { $language }
language-switch = ገጽታውን ወደ { $language } ቀይር
status-label = ሁኔታ

support-title = ይህን ፕሮጀክት እንዴት መደገፍ ይቻላል
support-open-kofi = Ko-fi ክፈት
support-open-sponsors = GitHub Sponsors ክፈት
support-copy-account = የባንክ ሂሳብ ቁጥር ቅዳ
support-intro = { $app } ነፃ ነው እና ነፃ ሆኖ ይቆያል። ከረዳዎት እና ልማቱን መደገፍ ከፈለጉ ሦስት መንገዶች አሉ። ድጋፍዎ ለዚህ ፕሮግራም ብቻ ሳይሆን ለጠቅላላው የUltra ቤተሰብ ነው።
support-kofi = 1. በKO-FI በካርድ (ሂሳብ አያስፈልግም — በጣም ቀላሉ)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ክፈት የሚለውን ይጫኑ፣ መጠን ይጻፉ፣ Donate የሚለውን ይጫኑ እና በካርድዎ (Visa ወይም Mastercard፣ ክሬዲት ወይም ዴቢት) ወይም በPayPal ይክፈሉ። ሂሳብ አያስፈልግም።
support-sponsors = 2. GITHUB SPONSORS (በየወሩ ወይም አንድ ጊዜ)
    https://github.com/sponsors/demirajvazi10-max
    የGitHub ሂሳብ ላላቸው (ወይም ለመክፈት ለሚፈልጉ — ነፃ ነው)። ክፍያው በተለመደ ካርድ ነው፣ PayPal አያስፈልግም። GitHub Sponsors ክፈት የሚለውን ይጫኑ፣ ይግቡ፣ ወርሃዊ መጠን ወይም የአንድ ጊዜ ክፍያ ይምረጡ፣ የካርድ መረጃዎን ያስገቡ እና ያረጋግጡ (ባንክዎ በመተግበሪያው ወይም በSMS ኮድ ማረጋገጫ ሊጠይቅ ይችላል)። ወርሃዊ ድጋፍን በማንኛውም ጊዜ በGitHub ቅንብሮች ማቆም ይቻላል (Settings > Billing and licensing)።
support-bank = 3. ከሰርቢያ በባንክ ዝውውር
    ተቀባይ: Demir Ajvazi
    ሂሳብ: 265-0000006185877-28
    ባንክ: Raiffeisen banka
    ዓላማ: Donation for Ultra apps
    ለአገር ውስጥ ዝውውሮች የተዘጋጀ ነው፤ ዓለም አቀፍ (SWIFT) ዝውውሮች በክፍያ ረገድ ከትንሽ ልገሳ የበለጠ ያስከፍላሉ፣ ስለዚህ ከውጭ አገር Ko-fi የተሻለ ምርጫ ነው።
support-thanks = በነፃም ማገዝ ይችላሉ: ስለ ፕሮግራሙ ለሌሎች ይንገሩ፣ ችግሮችን ያሳውቁ ወይም በGitHub ለፕሮጀክቱ ኮከብ ይስጡ። አመሰግናለሁ!
status-account-copied = የሂሳብ ቁጥር ተቀድቷል: { $account }

settings-title = የAI አቅራቢዎች
settings-base-url = መሠረታዊ URL
settings-api-key = API ቁልፍ
settings-test-connection = Test connection
settings-testing = Testing the connection...
settings-test-done = Completed
settings-test-failed = Failed
settings-connection-ok = Connection successful. Available models: { $count }
settings-connection-error = Error: { $reason }
settings-api-key-from-env = Using the environment variable { $name }
settings-api-key-save = Save in the keyring
settings-api-key-forget = Delete from the keyring
settings-api-key-stored = Saved in the keyring
settings-model = ሞዴል
settings-provider-local-whisper = የአካባቢ Whisper (ቁልፍ አያስፈልግም)
settings-save = ቅንብሮችን አስቀምጥ
settings-hint = የአካባቢ Whisper ለመጠቀም አድራሻውን ባዶ ይተዉት።
status-settings-saved = ቅንብሮች ተቀምጠዋል።
status-line-count = { $count ->
    [one] { $count_text } የንዑስ ጽሑፍ መስመር
   *[other] { $count_text } የንዑስ ጽሑፍ መስመር
}
error-missing-key = የርቀት አቅራቢ API ቁልፍ ይፈልጋል።
error-settings = ቅንብሮቹ ሊቀመጡ አልቻሉም: { $error }
error-no-media = ምንም የሚዲያ ፋይል አልተከፈተም።

media-info = የ{ $file } የሚዲያ መረጃ
media-duration = ቆይታ: { $duration }
media-no-duration = ቆይታ: ያልታወቀ
media-audio = ድምጽ: { $channels } ቻናሎች በ{ $rate } Hz
media-no-audio = ምንም የድምጽ ትራክ የለም
media-has-video = የቪዲዮ ትራክ: አለ
media-no-video = የቪዲዮ ትራክ: የለም

# ── Ventana de configuración del servicio de IA ──────────────────────────────
settings-providers = አቅራቢዎች
settings-provider = አቅራቢ
settings-identifier = መለያ
settings-name = ስም
settings-api-flavour = የAPI ቀበሌኛ
settings-credential-kind = የምስክርነት አይነት
settings-credential-env = የአካባቢ ተለዋዋጭ
settings-credential-keyring = የስርዓት ቁልፍ ቀለበት
settings-credential-none = ምንም (የአካባቢ አገልግሎት)
settings-credential-name = የተለዋዋጭ ወይም የቁልፍ ቀለበት መግቢያ ስም
settings-credential-missing = የምስክርነቱ ስም ጎድሏል።
settings-capabilities = ችሎታዎች
settings-add-provider = አቅራቢ አክል
settings-edit = አርትዕ
settings-remove = አስወግድ
settings-remove-confirm = Delete the provider { $name }?
settings-cancel = Cancel
settings-remove-yes = Yes, delete
settings-remove-no = No
settings-move-up = ወደ ላይ አንቀሳቅስ
settings-move-down = ወደ ታች አንቀሳቅስ
settings-add-to-chain = ወደ ሰንሰለት አክል
settings-no-chain = ሰንሰለት የለም፦ እስካሁን ማንም አያገለግለውም
settings-ready = ዝግጁ
settings-unavailable = አይገኝም፦ { $reason }
settings-status = የማዋቀሪያ ሁኔታ
settings-saved = ማዋቀሪያው ተቀምጧል።
settings-provider-saved = አቅራቢው ተቀምጧል።
settings-provider-removed = አቅራቢው ተወግዷል።
settings-done = ተጠናቅቋል።
# ── Componentes locales ────────────────────
settings-local-components = የአካባቢ ክፍሎች
settings-local-intro = በዚህ ገጽ ላይ ያለው ሁሉ ወደ እርስዎ አቃፊ ይወርዳል። በስርዓቱ ላይ ምንም አይጫንም።
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg ድምጽና ቪዲዮ ለማስኬድ ያስፈልጋል። ያለዚህ መተግበሪያው የቪዲዮ ፋይሎችን መቅዳት አይችልም።
settings-ffmpeg-install = FFmpeg ይመልከቱ ወይም ይጫኑ
settings-ffmpeg-installed = የተጫነው በ { $path }
settings-ffmpeg-missing = አልተገኘም
settings-ffmpeg-downloading = በማውረድ ላይ...
settings-ffmpeg-progress = በማውረድ ላይ፦ { $percent } %
settings-ffmpeg-unpacking = በመፍታት ላይ...
settings-whisper-engine = የWhisper ሞተር
settings-whisper-path = ወደ አስፈጻሚው መንገድ
settings-whisper-browse = ያስሱ...
settings-whisper-help = ሞተሩ አልተካተተም። whisper.cpp ከስርጭትዎ ጥቅል ወይም ከተለቀቁት ገጽ ይጫኑ፣ ከዚያ አስፈጻሚውን እዚህ ይምረጡ።
settings-models = የGGML ሞዴሎች
settings-model-download = አውርድ
settings-model-cached = በመሸጎጫ ውስጥ
settings-model-downloading = በማውረድ ላይ...

