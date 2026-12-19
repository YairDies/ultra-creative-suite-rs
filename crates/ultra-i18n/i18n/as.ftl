# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Assamese (as).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El asamés no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = এখন সুলভ উপশিৰোনাম সম্পাদক, যিয়ে স্থানীয় Whisper ৰ সৈতে স্বয়ংক্ৰিয় ট্ৰেন্সক্ৰিপশন আৰু কীবৰ্ডৰ জৰিয়তে সময় নিৰ্ধাৰণ একত্ৰিত কৰে। Ultra সুলভ প্ৰগ্ৰামৰ পৰিয়ালৰ অংশ।

status-ready = প্ৰস্তুত।
status-loaded = লোড হৈছে: { $file }
status-mark-start = { $time } ত আৰম্ভণি চিহ্নিত কৰা হৈছে।
status-mark-snapped = কাটক নিকটতম শব্দলৈ স্থানান্তৰ কৰা হৈছে: { $time }
status-mark-snapped-start = { $time } (শব্দৰ প্ৰান্ত)ত চিহ্নিত কৰা আৰম্ভ কৰক
status-mark-snapped-end = { $time } (শব্দৰ প্ৰান্ত) ত শেষ চিহ্নিত কৰা হৈছে
status-word-no-fallback = শব্দ-স্তৰীয় প্ৰতিলিপিৰ কোনো বাহ্যিক বিকল্প নাই। যদি Groq উপলব্ধ নহয়, শব্দৰ সময় অবিহনে প্ৰতিলিপি কৰা হ'ব।
status-mark-end = { $time } ত সমাপ্তি চিহ্নিত কৰা হৈছে।
status-transcribing = লিপিবদ্ধ কৰা — এইটোৱে দীঘলীয়া ফাইলসমূহৰ বাবে কিছু সময় ল'ব পাৰে...
status-transcription-failed = ট্ৰেন্সক্ৰিপশন ব্যৰ্থ: { $error }

status-transcription-done = { $count ->
    [one] ট্ৰেন্সক্ৰিপশন সম্পূৰ্ণ: { $count_text } শাৰী। সময় পৰীক্ষা কৰি প্ৰয়োজন হ'লে শুধৰাই ল'ব।
   *[other] ট্ৰেন্সক্ৰিপশন সম্পূৰ্ণ: { $count_text } শাৰী। সময় পৰীক্ষা কৰি প্ৰয়োজন হ'লে শুধৰাই ল'ব।
}

status-imported = { $count ->
    [one] { $file } ৰ পৰা { $count_text } শাৰী আমদানি কৰা হৈছে।
   *[other] { $file } ৰ পৰা { $count_text } শাৰী আমদানি কৰা হৈছে।
}

status-exported = { $count ->
    [one] { $file } লৈ { $count_text } শাৰী ৰপ্তানি কৰা হৈছে।
   *[other] { $file } লৈ { $count_text } শাৰী ৰপ্তানি কৰা হৈছে।
}

status-exported-without-words = শব্দ-স্তৰৰ চিহ্নসমূহ { $format } বিন্যাসত সংৰক্ষণ কৰা নহয়।



error-whisper-not-found = ফুচফুচাই কোৱা ইঞ্জিন পোৱা নগ’ল। ইয়াক ছেটিংছ উইণ্ড'ৰ পৰা ডাউনলোড কৰিব পাৰি, স্থানীয় উপাদানসমূহত; এইটো whisper.cpp, পাইথন সংস্কৰণ নহয় । প্ৰকল্পৰ পৃষ্ঠা: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper প্ৰক্ৰিয়া আৰম্ভ কৰিব পৰা নগ'ল।
error-whisper-no-output = Whisper শেষ হ'ল, কিন্তু কোনো .srt ফাইল নহ'ল।
error-open-media = ফাইল খুলিব পৰা নগ'ল: { $error }

toolbar-open-media = মিডিয়া খোলক...
toolbar-open-media-help = মিডিয়া ফাইল খোলক
toolbar-transcribe = মাধ্যম লিপিবদ্ধ কৰক
toolbar-transcribe-help = মাধ্যম ফাইলটো লিপিবদ্ধ কৰক
toolbar-import-subtitles = উপশিৰোনামা আমদানি কৰক
toolbar-import-subtitles-help = এটা উপশিৰোনামা ফাইল আমদানি কৰক
toolbar-export-subtitles = উপশিৰোনামা ৰপ্তানি কৰক
toolbar-export-subtitles-help = উপশিৰোনামাসমূহ এটা ফাইললৈ ৰপ্তানি কৰক
toolbar-new-line = নতুন শাৰী (Ctrl+N)
toolbar-new-line-help = নতুন উপশিৰোনাম শাৰী যোগ কৰক
toolbar-delete-line = শাৰী মচক
toolbar-delete-line-help = বাছনি কৰা উপশিৰোনাম শাৰী মচক

list-captions = উপশিৰোনাম শাৰী
column-start = আৰম্ভ
column-end = সমাপ্তি
column-text = পাঠ্য

caption-row-label = { $total } ৰ { $number }: { $start } ৰ পৰা { $end }: { $text } লৈ

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } ৰ { $number }: { $start } – { $end } { $text }
list-empty-line = খালী লাইন
list-line-shortened = { $text }…

words-show = শব্দ দেখুৱাওক
words-hide = শব্দ লুকুৱাই ৰাখক
words-count = { $count } শব্দ
words-line = { $text } ({ $start }–{ $end })
words-announce = শাৰীৰ শব্দ { $number }: { $words }
words-hidden = লুকাই থকা শব্দ
words-none = এই শাৰীটোৰ কোনো শব্দ নাই।

frame-label = ভিডিঅ' ফ্ৰেম
frame-label-state = { $label }: { $state }
frame-previous = পূৰ্বৰ ফ্ৰেম
frame-next = পৰৱৰ্তী ফ্ৰেম
frame-position = ফ্ৰেম { $number }, { $time }
frame-playing = ভিডিঅ'টো বাজি আছে
frame-paused = ভিডিঅ'টো { $time } ত থমকি ৰ'ল

timeline-label = প্লেবেক অৱস্থান
timeline-position = { $duration } ৰ { $position }
timeline-position-only = স্থান { $position }

frame-describe = ফ্ৰেমৰ বৰ্ণনা কৰা
frame-description = { $time } ত ফ্ৰেম: { $description }
section-media = মিডিয়া
section-frame = ফ্ৰেম
section-edit = সম্পাদনা কৰা
section-translation = অনুবাদ
translation-language = লক্ষ্য ভাষা: { $language }
translation-tone = সুৰ: { $tone }
translation-tone-formal = আনুষ্ঠানিক
translation-tone-informal = অনানুষ্ঠানিক
translation-tone-neutral = নিৰপেক্ষ
translation-tone-tecnico = কাৰিকৰী
translation-tone-literario = সাহিত্যিক
translation-glossary = শব্দৰ শব্দকোষ, প্ৰতি শাৰীত এটাকৈ, পদ হিচাপে: অনুবাদ
translation-requirements = অনুবাদৰ বাবে স্বনিৰ্বাচিত প্ৰয়োজনীয়তা
translation-button = সকলো শাৰী { $language } লৈ অনুবাদ কৰক।
translation-progress = অনুবাদৰ অগ্ৰগতি
translation-progress-text = অনুবাদ কৰি আছে, { $total } ৰ { $done } বেচ
translation-empty = অনুবাদ কৰিবলৈ এতিয়াও কোনো শাৰী নাই।
status-translating = অনুবাদ...
status-translation-done = অনুবাদ সমাপ্ত: { $translated } শাৰীসমূহ অনুবাদ কৰা হৈছে, { $failed } বিফল।
status-translation-failed = অনুবাদ বিফল হ'ল: { $error }
status-no-translation-route = কোনো অনুবাদ আৰ্হি বিন্যাস কৰা হোৱা নাই। সংহতিসমূহ, অংশ 3 ত সিহতক সংহতি কৰক।
list-row-translation-failed = { $text } (অনুবাদিত)
frame-hint = { $frame }. কাঁড় চিহ্ন: এটা ফ্ৰেম লৰচৰ কৰক। নিয়ন্ত্ৰণ D: ইয়াৰ বৰ্ণনা কৰা।
frame-no-vision = কোনো দৃষ্টি প্ৰদানকাৰী বিন্যাস কৰা হোৱা নাই।
status-focus-failed = ফোকাচ সেই অংশলৈ যোৱা নাছিল।
status-describing = ফ্রেম বর্ণনা...

detail-selected-line = বাছনি কৰা শাৰী
detail-text-label = পাঠ্য:
detail-text-help = বাছনি কৰা শাৰীৰ উপশিৰোনাম পাঠ্য
detail-start-label = আৰম্ভ:
detail-end-label = সমাপ্তি:

mark-start = বৰ্তমান স্থানত আৰম্ভণি চিহ্নিত কৰক ( [ )
mark-start-help = বৰ্তমান প্লেবেক স্থানত আৰম্ভণিৰ সময় চিহ্নিত কৰক
mark-end = বৰ্তমান স্থানত সমাপ্তি চিহ্নিত কৰক ( ] )
mark-end-help = বৰ্তমান প্লেবেক স্থানত সমাপ্তিৰ সময় চিহ্নিত কৰক

play-pause = চলাওক / বিৰতি (স্পেচ)
play-pause-help = চলাওক বা বিৰতি দিয়ক
playback-position = প্লেবেক স্থান

dialog-filter-media = মিডিয়া ফাইল
dialog-filter-subtitles = উপশিৰোনামা ফাইলসমূহ
dialog-filter-all = সকলো ফাইল
dialog-format = বিন্যাস
dialog-save-as = { $format } হিচাপে সংৰক্ষণ কৰক

close = বন্ধ কৰক

language-announce = ভাষা: { $language }
language-switch = ইন্টাৰফেচ { $language } লৈ সলনি কৰক
menu-settings = ছেটিংছ
menu-interface-language = আন্তঃপৃষ্ঠ ভাষা: { $language }
menu-bar-name = ছেটিংছ মেনু
status-label = অৱস্থা

settings-title = AI যোগানকৰ্তা
settings-base-url = ভিত্তি URL
settings-api-key = API কী
settings-test-connection = সংযোগ পৰীক্ষা কৰক
settings-testing = সংযোগ পৰীক্ষা কৰা হৈছে...
settings-test-done = সম্পূৰ্ণ
settings-test-failed = বিফল
settings-connection-ok = সংযোগ সফল। উপলব্ধ মডেল: { $count }
settings-connection-error = ত্ৰুটি: { $reason }
settings-api-key-from-env = পৰিৱেশ চলক { $name } ব্যৱহাৰ কৰা হৈছে
settings-api-key-save = চিস্টেম কীৰিংত সংৰক্ষণ কৰক
settings-api-key-forget = চিস্টেম কীৰিঙৰ পৰা আঁতৰাওক
settings-api-key-stored = চিস্টেম কীৰিংত সংৰক্ষিত
settings-model = মডেল
settings-provider-local-whisper = স্থানীয় Whisper (কীৰ প্ৰয়োজন নাই)
settings-save = ছেটিংছ সংৰক্ষণ কৰক
settings-hint = স্থানীয় Whisper ব্যৱহাৰ কৰিবলৈ ঠিকনাটো খালী ৰাখক।
status-settings-saved = ছেটিংছ সংৰক্ষিত।
status-line-count = { $count ->
    [one] { $count_text } উপশিৰোনাম শাৰী
   *[other] { $count_text } উপশিৰোনাম শাৰী
}
error-missing-key = দূৰৱৰ্তী যোগানকৰ্তাৰ API কী লাগে।
error-settings = ছেটিংছ সংৰক্ষণ কৰিব পৰা নগ'ল: { $error }
error-no-media = কোনো মিডিয়া ফাইল খোলা নাই।

media-info = { $file } ৰ মিডিয়া তথ্য
media-duration = সময়: { $duration }
media-no-duration = সময়: অজ্ঞাত
media-audio = অডিছ: { $channels } চেনেল, { $rate } Hz
media-no-audio = কোনো অডিছ ট্ৰেক নাই
media-has-video = ভিডিঅ' ট্ৰেক: আছে
media-no-video = ভিডিঅ' ট্ৰেক: নাই

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. যোগানকৰ্তা যোগ কৰক
settings-section-providers = 2. কনফিগাৰ কৰা যোগানকৰ্তা
settings-section-chains = 3. যোগানকৰ্তাৰ শৃংখলা
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = শাখা: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } ৰ পৰা { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = উপলব্ধ
settings-add-pending = প্ৰথমে প্ৰয়োজনীয় ক্ষেত্ৰবোৰ পূৰণ কৰক
# El selector de modelos y su estado.
settings-model-selector = Whisper মডেল
settings-model-pending = { $name }: ডাউনলোড বাকী আছে
settings-model-downloading-name = { $name }: ডাউনলোড কৰি আছে... { $percent } %
settings-model-ready = { $name }: ব্যৱহাৰৰ বাবে সাজু
settings-model-delete = মডেল { $name } আঁতৰাওক
settings-model-deleted = মডেল { $name } আঁতৰোৱা হৈছে
settings-model-delete-failed = মডেলটো আঁতৰাব পৰা নগ'ল: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper মডেল






settings-providers = যোগানকৰ্তাসমূহ
settings-provider = যোগানকৰ্তা
settings-identifier = চিনাক্তকৰ্তা
settings-name = নাম
settings-api-flavour = API উপভাষা
settings-credential-kind = প্ৰমাণপত্ৰৰ প্ৰকাৰ
settings-credential-env = পৰিৱেশ চলক
settings-credential-keyring = চিস্টেম কীৰিং
settings-credential-none = একো নাই (স্থানীয় সেৱা)
settings-credential-name = চলক বা কীৰিং প্ৰৱিষ্টিৰ নাম
settings-credential-missing = প্ৰমাণপত্ৰৰ নাম অনুপস্থিত।
settings-capabilities = সামৰ্থ্য
settings-add-provider = যোগানকৰ্তা যোগ কৰক
settings-edit = সম্পাদনা কৰক
settings-remove = আঁতৰাওক
settings-remove-confirm = যোগানকৰ্তা { $name } আঁতৰাব?
settings-cancel = বাতিল কৰক
settings-remove-yes = হয়, আঁতৰাওক
settings-remove-no = নহয়
settings-move-up = ওপৰলৈ লৈ যাওক
settings-move-down = তললৈ লৈ যাওক
settings-add-to-chain = শৃংখলাত যোগ কৰক
settings-no-chain = শৃংখলা নাই: এতিয়ালৈকে কোনোৱে সেৱা নকৰে
settings-ready = সাজু
settings-unavailable = উপলব্ধ নহয়: { $reason }
settings-status = সংৰূপণৰ অৱস্থা
settings-saved = সংৰূপণ সংৰক্ষণ কৰা হ'ল।
settings-provider-saved = যোগানকৰ্তা সংৰক্ষণ কৰা হ'ল।
settings-provider-removed = যোগানকৰ্তা আঁতৰোৱা হ'ল।
settings-done = সম্পন্ন।
# ── Componentes locales ────────────────────
settings-local-components = স্থানীয় উপাদান
settings-local-intro = এই পৃষ্ঠাৰ সকলো আপোনাৰ নিজৰ ফোল্ডাৰলৈ ডাউনলোড হয়। চিস্টেমত একো ইনষ্টল নহয়।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = অডিঅʼ আৰু ভিডিঅʼ প্ৰক্ৰিয়া কৰিবলৈ FFmpeg লাগে। ইয়াৰ অবিহনে এপ্লিকেশনে ভিডিঅʼ ফাইল ট্ৰান্সক্ৰাইব কৰিব নোৱাৰে।
settings-ffmpeg-install = FFmpeg পৰীক্ষা কৰক বা ইনষ্টল কৰক
settings-ffmpeg-installed = { $path } ত ইনষ্টল কৰা হৈছে
settings-ffmpeg-missing = পোৱা নগʼল
settings-ffmpeg-downloading = ডাউনলোড কৰি আছে...
settings-ffmpeg-progress = ডাউনলোড কৰি আছে: { $percent } %
settings-ffmpeg-unpacking = আনজিপ কৰি আছে...
settings-whisper-engine = Whisper ইঞ্জিন
settings-whisper-help = ইঞ্জিনটো অন্তৰ্ভুক্ত কৰা হোৱা নাই। তলৰ বুটামৰ সৈতে ইয়াক ডাউনলোড কৰক, বা https://github.com/ggml-org/whisper.cpp ৰ পৰা হাতেৰে whisper.cpp ইনষ্টল কৰক। এপ্লিকেচনে নিজেই whisper-cli বিচাৰি পায়: PATH ত, এপ্লিকেচনৰ কাষত, বা য'ত ইয়াক ইতিমধ্যে বিন্যাস কৰা হৈছিল।
settings-whisper-download = whisper.cpp পৰীক্ষা বা ডাউনলোড কৰক
settings-models = GGML মডেল
settings-model-download = ডাউনলোড কৰক
settings-model-cached = কেশত আছে
settings-model-downloading = ডাউনলোড কৰি আছে...
settings-tree-announce = অংশ গছ: { $section }
settings-tree-focus-failed = ফোকাচক ছেকচন গছলৈ লৈ যাব পৰা নগ'ল।
settings-method-title = কেনেকৈ ইনষ্টল কৰিব
settings-method-ask = সংস্থাপন পদ্ধতি নিৰ্ব্বাচন কৰক:
settings-method-download = ডাইৰেক্ট ডাউনলোড
settings-method-install = স্থাপন কৰা
settings-method-none = কোনো ইনষ্টল কৰা সঁজুলিয়ে নিজাববীয়াকৈ এইটো কেনেকৈ কৰিব লাগে নাজানে।
settings-method-failed = { $method } ইয়াক সংস্থাপন কৰিব পৰা নাছিল: { $reason } । ই চেষ্টা কৰিলে: { $command }
settings-path-added = PATH ত যোগ কৰা ফোল্ডাৰ: { $path } ({ $before } -> { $after } প্ৰৱেশসমূহ)।
settings-path-already = { $path } ফোল্ডাৰ ইতিমধ্যে PATH ত আছিল ({ $before } প্ৰবিষ্টসমূহ)।
settings-path-restart = চাইন আউট আৰু বেক ইন যাতে ইতিমধ্যে খোলা প্ৰগ্ৰেমসমূহে ইয়াক দেখে।
settings-path-failed = PATH: { $reason } ত { $path } যোগ কৰিব পৰা নগ'ল
settings-model-no-engine = মডেলবোৰ whisper.cpp ইঞ্জিনৰ models ফোল্ডাৰত থাকে, গতিকে ইঞ্জিনটোৱেই প্ৰথম: ওপৰৰ বুটামটো ব্যৱহাৰ কৰক।
settings-discovery-started = মডেল ক্ষমতা আৱিষ্কাৰ...
settings-discovery-done = { $models } মডেলসমূহ, এটা নিশ্চিত ক্ষমতাৰ সৈতে { $confirmed }।
settings-discovery-failed = প্ৰদানকাৰী সংৰক্ষণ কৰা হৈছে, কিন্তু ইয়াৰ ক্ষমতাসমূহ আৱিষ্কাৰ কৰিব পৰা নগ'ল: { $reason }
settings-discovery-no-key = প্ৰদানকাৰী সংৰক্ষণ কৰা হৈছে। ইয়াৰ সামৰ্থ্য আৱিষ্কাৰ কৰিবলৈ কোনো চাবি নাই।
settings-chain-title = দক্ষতাৰ দ্বাৰা শৃংখল আৰ্হি
settings-chain-capability = দক্ষতা
settings-chain-capability-name = শৃংখলাবদ্ধ দক্ষতা
settings-chain-add = { $capability } শৃংখলত এটা মডেল যোগ কৰক
settings-chain-add-empty = এই দক্ষতাৰ বাবে কোনো মডেল আৱিষ্কাৰ কৰা হোৱা নাই। Ctrl+1 ত এটা প্ৰদানকাৰী বিন্যাস কৰক ।
settings-chain-empty = { $capability } শৃংখলত এতিয়াও কোনো মডেল নাই।
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } ৰ { $model } ওপৰলৈ লৈ যাওক, অগ্ৰাধিকাৰ { $position }
settings-chain-down = { $provider } ৰ { $model } তললৈ লৈ যাওক, অগ্ৰাধিকাৰ { $position }
settings-chain-remove = শৃংখলৰ পৰা { $provider } ৰ { $model } আঁতৰাওক
settings-chain-capability-changed = দক্ষতা: { $capability }
settings-chain-model-added = { $model } { $capability } শৃংখলত যোগ কৰা হৈছে
settings-chain-model-removed = { $model } শৃংখলৰ পৰা আঁতৰাই দিয়া হৈছে
settings-chain-default-model = অ
settings-provider-added-cleared = প্ৰদানকাৰী { $id } যোগ কৰা হৈছে। ফৰ্ম ক্লিয়াৰ কৰা হৈছে।
settings-chain-list-name = { $capability } শৃংখলত মডেল
settings-chain-row-accessible = মডেল { $model }, প্ৰদানকাৰী { $provider }, অগ্ৰাধিকাৰ { $position }
settings-saved-reloaded = সংৰক্ষণ কৰা হৈছে। সেৱাই ইতিমধ্যে নতুন বিন্যাস ব্যৱহাৰ কৰি আছে (পুনৰীক্ষণ { $revision })।
settings-saved-without-service = সংৰক্ষণ কৰা হৈছে। সেৱা চলি থকা নাই; ই এই বিন্যাস ব্যৱহাৰ কৰিব যেতিয়া ই আৰম্ভ হয় ।
settings-saved-not-applied = সংৰক্ষণ কৰা হৈছে, কিন্তু সেৱাই ইয়াক প্ৰয়োগ কৰা নাছিল: { $reason }
settings-chain-add-complete = এই কাম কৰিব পৰা প্ৰতিটো আৱিষ্কৃত মডেল ইতিমধ্যে শৃংখলটোত আছে। সলনি কৰিবলৈ এটা আঁতৰাই পেলাওক।
transcribe-dialog-title = সংবাদ মাধ্যমৰ লিপিবদ্ধ কৰক
transcribe-dialog-language = অডিঅ' ভাষা
transcribe-action = লিপিবদ্ধ কৰক
cancel = বাতিল কৰক
settings-api-key-add = চাবি যোগ কৰক
settings-api-key-manage = চাবি পৰিচালনা কৰক
settings-api-key-create = সৃষ্টি কৰা
settings-api-key-replace = প্ৰৰ্তিস্থাপন কৰা
settings-api-key-close = বন্ধ
settings-api-key-dialog-title = এপিআই কি'
settings-api-key-target-env = পৰিৱেশ চলক { $name } সৃষ্টি কৰা হ'ব
settings-api-key-target-store = ইয়াক চিস্টেম ষ্ট'ৰত { $name } হিচাপে সংৰক্ষণ কৰা হব
settings-api-key-present = ইতিমধ্যে { $where } ত এটা চাবি আছে
settings-api-key-absent = { $where } ত কোনো চাবি নাই
settings-api-key-needs-name = প্ৰথমে প্ৰমাণপত্ৰক এটা নাম দিয়ক
settings-api-key-deleted = কী মচি পেলোৱা হৈছে
settings-api-key-restart = সেৱা পুনৰাৰম্ভ কৰক যাতে ই ইয়াক দেখা পায়
settings-api-key-not-needed = এই প্ৰদানকাৰীয়ে এটা চাবি ব্যৱহাৰ নকৰে
