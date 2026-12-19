# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Amharic (am).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en amárico (CLDR: one, other).

app-name = Ultra Captions
app-description = ተደራሽ የንዑስ ጽሑፍ አርታዒ፤ በአካባቢው Whisper የሚደረግን ራስ-ሰር ግልባጭ ከቁልፍ ሰሌዳ የጊዜ ማስተካከያ ጋር ያዋህዳል። የUltra ተደራሽ ፕሮግራሞች ቤተሰብ አካል።

status-ready = ዝግጁ።
status-loaded = ተጭኗል: { $file }
status-mark-start = መጀመሪያ በ{ $time } ምልክት ተደርጓል።
status-mark-snapped = ቁርጥራጩ ወደ ቅርቡ ቃል ተዛውሯል: { $time }
status-mark-snapped-start = በ { $time } (የቃላት ጠርዝ) ላይ ምልክት የተደረገበት ጀምር
status-mark-snapped-end = መጨረሻ በ{ $time } (የቃላት ጠርዝ) ላይ ምልክት ተደርጎበታል
status-word-no-fallback = በቃል ደረጃ ትራንስክሪፕሽን የውጭ ምትክ የለውም። Groq ካልተገኘ በቃላት ጊዜ ያለ ትራንስክሪፕሽን ይደረጋል።
status-mark-end = መጨረሻ በ{ $time } ምልክት ተደርጓል።
status-transcribing = በመገልበጥ ላይ - ይህ ለረጅም ፋይሎች ጊዜ ሊወስድ ይችላል...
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

status-exported-without-words = የቃል ደረጃ ምልክቶች በ{ $format } ቅርጸት አይቀመጡም።



error-whisper-not-found = የሹክሹክታ ሞተር አልተገኘም። ከቅንብሮች መስኮቱ ሊወርድ ይችላል, በአካባቢያዊ አካላት ውስጥ; ይህ whisper.cpp ነው፣ የፓይዘን ስሪት አይደለም። የፕሮጀክት ገጽ፡ https://github.com/ggml-org/whisper.cpp
error-whisper-start = የWhisper ሂደት ሊጀመር አልቻለም።
error-whisper-no-output = Whisper ተጠናቅቋል፣ ግን ምንም .srt ፋይል አልተፈጠረም።
error-open-media = ፋይሉ ሊከፈት አልቻለም: { $error }

toolbar-open-media = ሚዲያ ክፈት...
toolbar-open-media-help = የሚዲያ ፋይል ክፈት
toolbar-transcribe = ሚዲያ ገልብጥ
toolbar-transcribe-help = የሚዲያ ፋይሉን ገልብጥ
toolbar-import-subtitles = የትርጉም ጽሑፎችን አስመጣ
toolbar-import-subtitles-help = የትርጉም ጽሑፍ ፋይል አስመጣ
toolbar-export-subtitles = የትርጉም ጽሑፎችን ወደ ውጭ ላክ
toolbar-export-subtitles-help = የትርጉም ጽሁፎቹን ወደ ፋይል ይላኩ።
toolbar-new-line = አዲስ መስመር (Ctrl+N)
toolbar-new-line-help = አዲስ የንዑስ ጽሑፍ መስመር ጨምር
toolbar-delete-line = መስመሩን ሰርዝ
toolbar-delete-line-help = የተመረጠውን የንዑስ ጽሑፍ መስመር ሰርዝ

list-captions = የንዑስ ጽሑፍ መስመሮች
column-start = መጀመሪያ
column-end = መጨረሻ
column-text = ጽሑፍ

caption-row-label = { $number } የ { $total }: { $start } ወደ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } የ{ $total }፡ { $start } – { $end } { $text }
list-empty-line = ባዶ መስመር
list-line-shortened = { $text }…

words-show = ቃላትን አሳይ
words-hide = ቃላትን ደብቅ
words-count = { $count } ቃላት
words-line = { $text } ({ $start }–{ $end })
words-announce = የመስመር { $number } ቃላት: { $words }
words-hidden = የተደበቁ ቃላት
words-none = ይህ መስመር ምንም ቃላት የለውም.

frame-label = የቪዲዮ ፍሬም
frame-label-state = { $label }: { $state }
frame-previous = የቀድሞ ፍሬም
frame-next = ቀጣይ ፍሬም
frame-position = ፍሬም { $number }, { $time }
frame-playing = ቪዲዮው እየተጫወተ ነው።
frame-paused = ቪዲዮው በ{ $time } ላይ ባለበት ቆሟል

timeline-label = የመልሶ ማጫወት አቀማመጥ
timeline-position = { $position } የ { $duration }
timeline-position-only = ቦታ { $position }

frame-describe = ክፈፉን ይግለጹ
frame-description = ፍሬም በ{ $time }፡ { $description }
section-media = ሚዲያ
section-frame = ፍሬም
section-edit = ማረም
section-translation = ትርጉም
translation-language = የዒላማ ቋንቋ: { $language }
translation-tone = ድምጽ፡ { $tone }
translation-tone-formal = መደበኛ
translation-tone-informal = መደበኛ ያልሆነ
translation-tone-neutral = ገለልተኛ
translation-tone-tecnico = ቴክኒካል
translation-tone-literario = ስነ-ጽሑፍ
translation-glossary = የቃላት መዝገበ ቃላት፣ በመስመር አንድ፣ እንደ ቃል፡ ትርጉም
translation-requirements = ለትርጉሙ ብጁ መስፈርቶች
translation-button = ሁሉንም መስመሮች ወደ { $language } መተርጎም
translation-progress = የትርጉም ሂደት
translation-progress-text = መተርጎም፣ ባች { $done } ከ{ $total }
translation-empty = እስካሁን የሚተረጎሙ መስመሮች የሉም።
status-translating = በመተርጎም ላይ...
status-translation-done = ትርጉም አልቋል፡ { $translated } መስመሮች ተተርጉመዋል፣ { $failed } አልተሳካም።
status-translation-failed = ትርጉሙ አልተሳካም፡ { $error }
status-no-translation-route = ምንም የተዋቀሩ የትርጉም ሞዴሎች የሉም። በቅንብሮች ክፍል 3 ውስጥ ያዋቅሯቸው።
list-row-translation-failed = { $text } (ያልተተረጎመ)
frame-hint = { $frame }. ቀስቶች፡ አንድ ፍሬም ያንቀሳቅሱ። መቆጣጠሪያ D: ይግለጹ.
frame-no-vision = ምንም የእይታ አገልግሎት አቅራቢ አልተዋቀረም።
status-focus-failed = ትኩረት ወደዚያ ክፍል አልሄደም።
status-describing = ፍሬሙን በመግለጽ ላይ...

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
dialog-filter-subtitles = የትርጉም ጽሑፎች ፋይሎች
dialog-filter-all = ሁሉም ፋይሎች
dialog-format = ቅርጸት
dialog-save-as = እንደ { $format } አስቀምጥ

close = ዝጋ

language-announce = ቋንቋ: { $language }
language-switch = ገጽታውን ወደ { $language } ቀይር
menu-settings = ቅንብሮች
menu-interface-language = የበይነገጽ ቋንቋ፡ { $language }
menu-bar-name = የቅንብሮች ምናሌ
status-label = ሁኔታ

settings-title = የAI አቅራቢዎች
settings-base-url = መሠረታዊ URL
settings-api-key = API ቁልፍ
settings-test-connection = ግንኙነቱን ይፈትኑ
settings-testing = ግንኙነቱ እየተፈተነ ነው...
settings-test-done = ተጠናቅቋል
settings-test-failed = አልተሳካም
settings-connection-ok = ግንኙነት ተሳክቷል። የሚገኙ ሞዴሎች: { $count }
settings-connection-error = ስህተት: { $reason }
settings-api-key-from-env = የአካባቢ ተለዋዋጭ { $name } እየተጠቀመ ነው
settings-api-key-save = በስርዓት ቁልፍ ቀለበት ውስጥ አስቀምጥ
settings-api-key-forget = ከስርዓት ቁልፍ ቀለበት አስወግድ
settings-api-key-stored = በስርዓት ቁልፍ ቀለበት ውስጥ ተቀምጧል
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. አቅራቢ አክል
settings-section-providers = 2. የተዋቀሩ አቅራቢዎች
settings-section-chains = 3. የአቅራቢ ሰንሰለቶች
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ክፍል፦ { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } ከ { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ይገኛል
settings-add-pending = መጀመሪያ አስፈላጊዎቹን መስኮች ይሙሉ
# El selector de modelos y su estado.
settings-model-selector = የWhisper ሞዴል
settings-model-pending = { $name }፦ ማውረድ በመጠባበቅ ላይ
settings-model-downloading-name = { $name }፦ በማውረድ ላይ... { $percent } %
settings-model-ready = { $name }፦ ለመጠቀም ዝግጁ
settings-model-delete = ሞዴል { $name } አስወግድ
settings-model-deleted = ሞዴል { $name } ተወግዷል
settings-model-delete-failed = ሞዴሉን ማስወገድ አልተቻለም፦ { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. የWhisper ሞዴሎች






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
settings-remove-confirm = አቅራቢውን { $name } ያስወግዱ?
settings-cancel = ሰርዝ
settings-remove-yes = አዎ፣ አስወግድ
settings-remove-no = አይ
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
settings-whisper-help = ሞተሩ አልተካተተም. ከታች ባለው ቁልፍ ያውርዱት ወይም whisper.cppን በእጅ ከ https://github.com/ggml-org/whisper.cpp ይጫኑ። አፕሊኬሽኑ በራሱ ሹክሹክታ-ክሊን ያገኛል፡ በ PATH ላይ፣ ከመተግበሪያው ቀጥሎ ወይም አስቀድሞ የተዋቀረበት ቦታ።
settings-whisper-download = whisper.cpp ን ይመልከቱ ወይም ያውርዱ
settings-models = የGGML ሞዴሎች
settings-model-download = አውርድ
settings-model-cached = በመሸጎጫ ውስጥ
settings-model-downloading = በማውረድ ላይ...
settings-tree-announce = ክፍሎች ዛፍ: { $section }
settings-tree-focus-failed = ትኩረቱን ወደ ክፍሎች ዛፍ መውሰድ አልተቻለም።
settings-method-title = እንዴት እንደሚጫን
settings-method-ask = የመጫኛ ዘዴን ይምረጡ:
settings-method-download = ቀጥታ ማውረድ
settings-method-install = ጫን
settings-method-none = ምንም የተጫነ መሳሪያ ይህን በራሱ እንዴት እንደሚሰራ አያውቅም.
settings-method-failed = { $method } ሊጭነው አልቻለም፡ { $reason }። ሞክሯል፡ { $command }
settings-path-added = አቃፊ ወደ PATH ታክሏል፡ { $path } ({ $before } -> { $after } ግቤቶች)።
settings-path-already = አቃፊ { $path } አስቀድሞ PATH ላይ ነበር ({ $before } ግቤቶች)።
settings-path-restart = አስቀድመው የተከፈቱ ፕሮግራሞች እንዲያዩት ዘግተው ይውጡ እና ይመለሱ።
settings-path-failed = { $path }ን ወደ PATH፡ { $reason } ማከል አልተቻለም
settings-model-no-engine = ሞዴሎቹ የሚኖሩት በwhisper.cpp ሞተር ሞዴሎች አቃፊ ውስጥ ነው, ስለዚህ ሞተሩ መጀመሪያ ይመጣል: ከላይ ያለውን አዝራር ይጠቀሙ.
settings-discovery-started = የሞዴል ችሎታዎችን በማግኘት ላይ...
settings-discovery-done = { $models } ሞዴሎች፣ { $confirmed } ከተረጋገጠ አቅም ጋር።
settings-discovery-failed = አቅራቢ ተቀምጧል፣ ነገር ግን አቅሞቹ ሊገኙ አልቻሉም፡ { $reason }
settings-discovery-no-key = አቅራቢ ተቀምጧል። አቅሙን ለማወቅ ምንም ቁልፍ የለም።
settings-chain-title = ሞዴል ሰንሰለት በችሎታ
settings-chain-capability = ችሎታ
settings-chain-capability-name = ሰንሰለት ችሎታ
settings-chain-add = ሞዴል ወደ { $capability } ሰንሰለት ያክሉ
settings-chain-add-empty = ለዚህ ችሎታ ምንም ሞዴሎች አልተገኙም። በCtrl+1 ውስጥ አቅራቢን ያዋቅሩ።
settings-chain-empty = በ{ $capability } ሰንሰለት ውስጥ እስካሁን ሞዴል የለም።
settings-chain-row = { $model } - { $provider }
settings-chain-up = { $model } የ{ $provider } ወደ ላይ አንቀሳቅስ፣ ቅድሚያ { $position }
settings-chain-down = { $model } የ{ $provider } ወደ ታች ያንቀሳቅሱ፣ ቅድሚያ { $position }
settings-chain-remove = { $model } የ { $provider } ሰንሰለትን ያስወግዱ
settings-chain-capability-changed = ችሎታ፡ { $capability }
settings-chain-model-added = { $model } ወደ { $capability } ሰንሰለት ታክሏል።
settings-chain-model-removed = { $model } ከሰንሰለቱ ተወግዷል
settings-chain-default-model = ነ
settings-provider-added-cleared = አቅራቢ { $id } ታክሏል። ቅጽ ጸድቷል።
settings-chain-row-accessible = ሞዴል { $model }፣ አቅራቢ { $provider }፣ ቅድሚያ %{ $position }
settings-chain-list-name = በ { $capability } ሰንሰለት ውስጥ ያሉ ሞዴሎች
settings-saved-reloaded = ተቀምጧል። አገልግሎቱ አስቀድሞ አዲሱን ውቅር (ክለሳ { $revision }) እየተጠቀመ ነው።
settings-saved-without-service = ተቀምጧል። አገልግሎቱ እየሰራ አይደለም; ሲጀመር ይህንን ውቅር ይጠቀማል።
settings-saved-not-applied = ተቀምጧል፣ ግን አገልግሎቱ አልተጠቀመበትም፡ { $reason }
settings-chain-add-complete = ይህንን ማድረግ የሚችል እያንዳንዱ የተገኘ ሞዴል ቀድሞውኑ በሰንሰለት ውስጥ ነው. እሱን ለመቀየር አንዱን ያስወግዱት።
transcribe-dialog-title = ሚዲያውን ገልብጥ
transcribe-dialog-language = የድምጽ ቋንቋ
transcribe-action = ገልብጥ
cancel = ሰርዝ
settings-api-key-add = ቁልፍ ያክሉ
settings-api-key-manage = ቁልፍን ተቆጣጠር
settings-api-key-create = ፍጠር
settings-api-key-replace = ተካ
settings-api-key-close = ገጠመ
settings-api-key-dialog-title = የኤፒአይ ቁልፍ
settings-api-key-target-env = የአካባቢ ተለዋዋጭ { $name } ይፈጠራል።
settings-api-key-target-store = እንደ { $name } በስርዓት ማከማቻ ውስጥ ይቀመጣል
settings-api-key-present = በ { $where } ውስጥ አስቀድሞ ቁልፍ አለ።
settings-api-key-absent = በ { $where } ውስጥ ምንም ቁልፍ የለም።
settings-api-key-needs-name = መጀመሪያ የምስክር ወረቀቱን ስም ይስጡት።
settings-api-key-deleted = ቁልፍ ተሰርዟል።
settings-api-key-restart = አገልግሎቱን እንዲያየው እንደገና ያስጀምሩት።
settings-api-key-not-needed = ይህ አቅራቢ ቁልፍ አይጠቀምም።
