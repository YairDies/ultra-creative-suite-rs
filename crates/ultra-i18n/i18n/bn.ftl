# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Bangla (bn).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other) y en bengalí es la correcta (CLDR: one, other). Tras un numeral el sustantivo no cambia de forma, así que las dos ramas dicen lo mismo: es lo natural en bengalí, no un descuido.

app-name = Ultra Captions
app-description = একটি অ্যাক্সেসযোগ্য সাবটাইটেল সম্পাদক, যা স্থানীয় Whisper দিয়ে স্বয়ংক্রিয় ট্রান্সক্রিপশন এবং কীবোর্ড দিয়ে সময় নির্ধারণ একসাথে আনে। অ্যাক্সেসযোগ্য সফটওয়্যারের Ultra পরিবারের অংশ।

status-ready = প্রস্তুত।
status-loaded = লোড হয়েছে: { $file }
status-mark-start = { $time }-এ শুরু চিহ্নিত করা হয়েছে।
status-mark-snapped = কাটটি নিকটতম শব্দে সরানো হয়েছে: { $time }
status-mark-snapped-start = { $time } এ চিহ্নিত করা শুরু (শব্দ প্রান্ত)
status-mark-snapped-end = শেষ { $time } (শব্দ প্রান্ত) এ চিহ্নিত
status-word-no-fallback = শব্দ-স্তরের প্রতিলিপির কোনো বাহ্যিক বিকল্প নেই। Groq উপলব্ধ না থাকলে শব্দের সময় ছাড়া প্রতিলিপি করা হবে।
status-mark-end = { $time }-এ শেষ চিহ্নিত করা হয়েছে।
status-transcribing = ট্রান্সক্রাইব করা হচ্ছে - এটি দীর্ঘ ফাইলগুলির জন্য কিছু সময় নিতে পারে...
status-transcription-failed = ট্রান্সক্রিপশন ব্যর্থ: { $error }

status-transcription-done = { $count ->
    [one] ট্রান্সক্রিপশন সম্পূর্ণ: { $count_text }টি লাইন। সময় দেখে প্রয়োজনমতো ঠিক করুন।
   *[other] ট্রান্সক্রিপশন সম্পূর্ণ: { $count_text }টি লাইন। সময় দেখে প্রয়োজনমতো ঠিক করুন।
}

status-imported = { $count ->
    [one] { $file } থেকে { $count_text }টি লাইন ইমপোর্ট করা হয়েছে।
   *[other] { $file } থেকে { $count_text }টি লাইন ইমপোর্ট করা হয়েছে।
}

status-exported = { $count ->
    [one] { $file }-এ { $count_text }টি লাইন এক্সপোর্ট করা হয়েছে।
   *[other] { $file }-এ { $count_text }টি লাইন এক্সপোর্ট করা হয়েছে।
}

status-exported-without-words = শব্দ-স্তরের চিহ্নগুলি { $format } বিন্যাসে সংরক্ষিত হয় না।



error-whisper-not-found = হুইস্পার ইঞ্জিন পাওয়া যায়নি। এটি স্থানীয় উপাদানগুলিতে সেটিংস উইন্ডো থেকে ডাউনলোড করা যেতে পারে; এটি whisper.cpp, পাইথন সংস্করণ নয়। প্রকল্প পৃষ্ঠা: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper প্রক্রিয়া শুরু করা যায়নি।
error-whisper-no-output = Whisper শেষ হয়েছে, কিন্তু কোনো .srt ফাইল তৈরি হয়নি।
error-open-media = ফাইল খোলা যায়নি: { $error }

toolbar-open-media = মিডিয়া খুলুন...
toolbar-open-media-help = মিডিয়া ফাইল খুলুন
toolbar-transcribe = মিডিয়া প্রতিলিপি
toolbar-transcribe-help = মিডিয়া ফাইল প্রতিলিপি
toolbar-import-subtitles = সাবটাইটেল আমদানি করুন
toolbar-import-subtitles-help = একটি সাবটাইটেল ফাইল আমদানি করুন
toolbar-export-subtitles = সাবটাইটেল রপ্তানি করুন
toolbar-export-subtitles-help = একটি ফাইলে সাবটাইটেল রপ্তানি করুন
toolbar-new-line = নতুন লাইন (Ctrl+N)
toolbar-new-line-help = নতুন সাবটাইটেল লাইন যোগ করুন
toolbar-delete-line = লাইন মুছুন
toolbar-delete-line-help = নির্বাচিত সাবটাইটেল লাইন মুছুন

list-captions = সাবটাইটেল লাইন
column-start = শুরু
column-end = শেষ
column-text = টেক্সট

caption-row-label = { $total } এর { $number }: { $start } থেকে { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total }-এর { $number }: { $start } – { $end } { $text }
list-empty-line = খালি লাইন
list-line-shortened = { $text }…

words-show = শব্দ দেখান
words-hide = শব্দ লুকান
words-count = { $count } শব্দ
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } লাইনের শব্দ: { $words }
words-hidden = শব্দ লুকানো
words-none = এই লাইনে কোন শব্দ নেই।

frame-label = ভিডিও ফ্রেম
frame-label-state = { $label }: { $state }
frame-previous = আগের ফ্রেম
frame-next = পরবর্তী ফ্রেম
frame-position = ফ্রেম { $number }, { $time }
frame-playing = ভিডিও চলছে
frame-paused = ভিডিওটি { $time } এ বিরাম দেওয়া হয়েছে৷

timeline-label = প্লেব্যাক অবস্থান
timeline-position = { $duration } এর { $position }
timeline-position-only = অবস্থান { $position }

frame-describe = ফ্রেম বর্ণনা কর
frame-description = { $time } এ ফ্রেম: { $description }
section-media = মিডিয়া
section-frame = ফ্রেম
section-edit = সম্পাদনা
section-translation = অনুবাদ
translation-language = লক্ষ্য ভাষা: { $language }
translation-tone = টোন: { $tone }
translation-tone-formal = আনুষ্ঠানিক
translation-tone-informal = অনানুষ্ঠানিক
translation-tone-neutral = নিরপেক্ষ
translation-tone-tecnico = প্রযুক্তিগত
translation-tone-literario = সাহিত্যিক
translation-glossary = পদের শব্দকোষ, প্রতি লাইনে এক, পদ হিসাবে: অনুবাদ
translation-requirements = অনুবাদের জন্য কাস্টম প্রয়োজনীয়তা
translation-button = সব লাইন { $language } এ অনুবাদ করুন
translation-progress = অনুবাদের অগ্রগতি
translation-progress-text = অনুবাদ করা হচ্ছে, { $total } এর ব্যাচ { $done }
translation-empty = অনুবাদ করার জন্য এখনো কোনো লাইন নেই।
status-translating = অনুবাদ করা হচ্ছে...
status-translation-done = অনুবাদ সমাপ্ত: { $translated } লাইন অনুবাদ করা হয়েছে, { $failed } ব্যর্থ হয়েছে।
status-translation-failed = অনুবাদ ব্যর্থ হয়েছে: { $error }
status-no-translation-route = কনফিগার করা কোন অনুবাদ মডেল নেই। সেটিংস, বিভাগ 3-এ সেগুলি সেট আপ করুন৷
list-row-translation-failed = { $text } (অনুবাদিত)
frame-hint = { $frame }. তীর: এক ফ্রেম সরান। নিয়ন্ত্রণ ডি: এটি বর্ণনা করুন।
frame-no-vision = কোন দৃষ্টি প্রদানকারী কনফিগার করা হয় না.
status-focus-failed = ফোকাস সেই বিভাগে সরেনি।
status-describing = ফ্রেম বর্ণনা করা হচ্ছে...

detail-selected-line = নির্বাচিত লাইন
detail-text-label = টেক্সট:
detail-text-help = নির্বাচিত লাইনের সাবটাইটেল টেক্সট
detail-start-label = শুরু:
detail-end-label = শেষ:

mark-start = বর্তমান অবস্থানে শুরু চিহ্নিত করুন ( [ )
mark-start-help = বর্তমান প্লেব্যাক অবস্থানে শুরুর সময় চিহ্নিত করুন
mark-end = বর্তমান অবস্থানে শেষ চিহ্নিত করুন ( ] )
mark-end-help = বর্তমান প্লেব্যাক অবস্থানে শেষের সময় চিহ্নিত করুন

play-pause = চালান / বিরতি (স্পেস)
play-pause-help = প্লেব্যাক চালান বা বিরতি দিন
playback-position = প্লেব্যাকের অবস্থান

dialog-filter-media = মিডিয়া ফাইল
dialog-filter-subtitles = সাবটাইটেল ফাইল
dialog-filter-all = সব ফাইল
dialog-format = বিন্যাস
dialog-save-as = { $format } হিসাবে সংরক্ষণ করুন

close = বন্ধ করুন

language-announce = ভাষা: { $language }
language-switch = ইন্টারফেস { $language }-এ বদলান
menu-settings = সেটিংস
menu-interface-language = ইন্টারফেস ভাষা: { $language }
menu-bar-name = সেটিংস মেনু
status-label = অবস্থা

settings-title = AI প্রদানকারী
settings-base-url = বেস URL
settings-api-key = API কী
settings-test-connection = সংযোগ পরীক্ষা করুন
settings-testing = সংযোগ পরীক্ষা করা হচ্ছে...
settings-test-done = সম্পন্ন
settings-test-failed = ব্যর্থ
settings-connection-ok = সংযোগ সফল। উপলব্ধ মডেল: { $count }
settings-connection-error = ত্রুটি: { $reason }
settings-api-key-from-env = পরিবেশ চলক { $name } ব্যবহার করা হচ্ছে
settings-api-key-save = সিস্টেম কী-রিংয়ে সংরক্ষণ করুন
settings-api-key-forget = সিস্টেম কী-রিং থেকে সরান
settings-api-key-stored = সিস্টেম কী-রিংয়ে সংরক্ষিত
settings-model = মডেল
settings-provider-local-whisper = স্থানীয় Whisper (কী লাগে না)
settings-save = সেটিংস সংরক্ষণ করুন
settings-hint = স্থানীয় Whisper ব্যবহার করতে ঠিকানাটি খালি রাখুন।
status-settings-saved = সেটিংস সংরক্ষিত হয়েছে।
status-line-count = { $count ->
    [one] { $count_text }টি সাবটাইটেল লাইন
   *[other] { $count_text }টি সাবটাইটেল লাইন
}
error-missing-key = রিমোট প্রদানকারীর জন্য API কী দরকার।
error-settings = সেটিংস সংরক্ষণ করা যায়নি: { $error }
error-no-media = কোনো মিডিয়া ফাইল খোলা নেই।

media-info = { $file } এর মিডিয়া তথ্য
media-duration = দৈর্ঘ্য: { $duration }
media-no-duration = দৈর্ঘ্য: অজানা
media-audio = অডিও: { $channels } চ্যানেল, { $rate } Hz
media-no-audio = কোনো অডিও ট্র্যাক নেই
media-has-video = ভিডিও ট্র্যাক: আছে
media-no-video = ভিডিও ট্র্যাক: নেই

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. প্রদানকারী যোগ করুন
settings-section-providers = 2. কনফিগার করা প্রদানকারী
settings-section-chains = 3. প্রদানকারী শৃঙ্খল
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = বিভাগ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total }টির মধ্যে { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = উপলব্ধ
settings-add-pending = আগে আবশ্যক ক্ষেত্রগুলি পূরণ করুন
# El selector de modelos y su estado.
settings-model-selector = Whisper মডেল
settings-model-pending = { $name }: ডাউনলোড বাকি
settings-model-downloading-name = { $name }: ডাউনলোড হচ্ছে... { $percent } %
settings-model-ready = { $name }: ব্যবহারের জন্য প্রস্তুত
settings-model-delete = মডেল { $name } সরান
settings-model-deleted = মডেল { $name } সরানো হয়েছে
settings-model-delete-failed = মডেল সরানো যায়নি: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper মডেল






settings-providers = প্রদানকারী
settings-provider = প্রদানকারী
settings-identifier = শনাক্তকারী
settings-name = নাম
settings-api-flavour = API উপভাষা
settings-credential-kind = প্রমাণপত্রের ধরন
settings-credential-env = পরিবেশ চলক
settings-credential-keyring = সিস্টেম কী-রিং
settings-credential-none = কোনোটিই নয় (স্থানীয় সেবা)
settings-credential-name = চলক বা কী-রিং এন্ট্রির নাম
settings-credential-missing = প্রমাণপত্রের নাম অনুপস্থিত।
settings-capabilities = সামর্থ্য
settings-add-provider = প্রদানকারী যোগ করুন
settings-edit = সম্পাদনা করুন
settings-remove = সরান
settings-remove-confirm = প্রদানকারী { $name } সরাবেন?
settings-cancel = বাতিল করুন
settings-remove-yes = হ্যাঁ, সরান
settings-remove-no = না
settings-move-up = উপরে সরান
settings-move-down = নিচে সরান
settings-add-to-chain = শৃঙ্খলে যোগ করুন
settings-no-chain = শৃঙ্খল নেই: এখনও কেউ পরিবেশন করছে না
settings-ready = প্রস্তুত
settings-unavailable = উপলব্ধ নয়: { $reason }
settings-status = কনফিগারেশনের অবস্থা
settings-saved = কনফিগারেশন সংরক্ষিত হয়েছে।
settings-provider-saved = প্রদানকারী সংরক্ষিত হয়েছে।
settings-provider-removed = প্রদানকারী সরানো হয়েছে।
settings-done = সম্পন্ন।
# ── Componentes locales ────────────────────
settings-local-components = স্থানীয় উপাদান
settings-local-intro = এই পাতার সবকিছু আপনার নিজের ফোল্ডারে ডাউনলোড হয়। সিস্টেমে কিছু ইনস্টল হয় না।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = অডিও ও ভিডিও প্রক্রিয়া করতে FFmpeg দরকার। এটি ছাড়া অ্যাপ্লিকেশন ভিডিও ফাইল ট্রান্সক্রাইব করতে পারবে না।
settings-ffmpeg-install = FFmpeg যাচাই করুন বা ইনস্টল করুন
settings-ffmpeg-installed = { $path } এ ইনস্টল করা আছে
settings-ffmpeg-missing = পাওয়া যায়নি
settings-ffmpeg-downloading = ডাউনলোড হচ্ছে...
settings-ffmpeg-progress = ডাউনলোড হচ্ছে: { $percent } %
settings-ffmpeg-unpacking = আনজিপ হচ্ছে...
settings-whisper-engine = Whisper ইঞ্জিন
settings-whisper-help = ইঞ্জিন অন্তর্ভুক্ত করা হয় না. নীচের বোতামটি দিয়ে এটি ডাউনলোড করুন বা https://github.com/ggml-org/whisper.cpp থেকে হাত দিয়ে whisper.cpp ইনস্টল করুন৷ অ্যাপ্লিকেশনটি নিজেই whisper-cli খুঁজে পায়: PATH-এ, অ্যাপ্লিকেশনের পাশে, বা যেখানে এটি ইতিমধ্যেই কনফিগার করা হয়েছে৷
settings-whisper-download = whisper.cpp চেক করুন বা ডাউনলোড করুন
settings-models = GGML মডেল
settings-model-download = ডাউনলোড করুন
settings-model-cached = ক্যাশে আছে
settings-model-downloading = ডাউনলোড হচ্ছে...
settings-tree-announce = বিভাগ গাছ: { $section }
settings-tree-focus-failed = বিভাগ গাছে ফোকাস সরানো যায়নি.
settings-method-title = কিভাবে ইন্সটল করবেন
settings-method-ask = ইনস্টলেশন পদ্ধতি নির্বাচন করুন:
settings-method-download = সরাসরি ডাউনলোড
settings-method-install = ইনস্টল করুন
settings-method-none = কোন ইনস্টল করা টুল নিজে থেকে কিভাবে এটি করতে জানে না।
settings-method-failed = { $method } এটি ইনস্টল করতে পারেনি: { $reason }। এটি চেষ্টা করেছে: { $command }
settings-path-added = PATH-এ ফোল্ডার যোগ করা হয়েছে: { $path } ({ $before } -> { $after } এন্ট্রি)।
settings-path-already = { $path } ফোল্ডারটি ইতিমধ্যেই PATH-এ ছিল ({ $before } এন্ট্রি)৷
settings-path-restart = সাইন আউট করুন এবং ফিরে আসুন যাতে ইতিমধ্যে খোলা প্রোগ্রামগুলি এটি দেখতে পায়।
settings-path-failed = PATH-এ { $path } যোগ করা যায়নি: { $reason }
settings-model-no-engine = মডেলগুলি whisper.cpp ইঞ্জিনের মডেল ফোল্ডারে থাকে, তাই ইঞ্জিনটি প্রথমে আসে: উপরের বোতামটি ব্যবহার করুন৷
settings-discovery-started = মডেলের ক্ষমতা আবিষ্কার করা হচ্ছে...
settings-discovery-done = { $models } মডেল, { $confirmed } নিশ্চিত ক্ষমতা সহ।
settings-discovery-failed = প্রদানকারী সংরক্ষণ করা হয়েছে, কিন্তু এর ক্ষমতা আবিষ্কার করা যায়নি: { $reason }
settings-discovery-no-key = প্রদানকারী সংরক্ষিত. এর সাথে এর ক্ষমতা আবিষ্কার করার কোন চাবি নেই।
settings-chain-title = দক্ষতা দ্বারা মডেল চেইন
settings-chain-capability = দক্ষতা
settings-chain-capability-name = চেইন দক্ষতা
settings-chain-add = { $capability } চেইনে একটি মডেল যোগ করুন
settings-chain-add-empty = এই দক্ষতা জন্য কোন মডেল আবিষ্কৃত. Ctrl+1 এ একটি প্রদানকারী কনফিগার করুন।
settings-chain-empty = { $capability } চেইনে এখনও কোনো মডেল নেই।
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider }-এর { $model } উপরে সরান, অগ্রাধিকার { $position }
settings-chain-down = { $provider }-এর { $model } নীচে সরান, অগ্রাধিকার { $position }
settings-chain-remove = চেইন থেকে { $provider }-এর { $model } সরান
settings-chain-capability-changed = দক্ষতা: { $capability }
settings-chain-model-added = { $model } { $capability } চেইনে যোগ করা হয়েছে
settings-chain-model-removed = { $model } চেইন থেকে সরানো হয়েছে
settings-chain-default-model = ড
settings-provider-added-cleared = প্রদানকারী { $id } যোগ করা হয়েছে। ফর্ম সাফ করা হয়েছে।
settings-chain-list-name = { $capability } চেইনের মডেলগুলি৷
settings-chain-row-accessible = মডেল { $model }, প্রদানকারী { $provider }, অগ্রাধিকার { $position }
settings-saved-reloaded = সংরক্ষিত পরিষেবাটি ইতিমধ্যেই নতুন কনফিগারেশন (রিভিশন { $revision }) ব্যবহার করছে৷
settings-saved-without-service = সংরক্ষিত পরিষেবা চলছে না; এটি শুরু হলে এই কনফিগারেশনটি ব্যবহার করবে।
settings-saved-not-applied = সংরক্ষণ করা হয়েছে, কিন্তু পরিষেবাটি এটি প্রয়োগ করেনি: { $reason }
settings-chain-add-complete = এটি করতে পারে এমন প্রতিটি আবিষ্কৃত মডেল ইতিমধ্যে শৃঙ্খলে রয়েছে। এটি পরিবর্তন করতে একটি সরান.
transcribe-dialog-title = মিডিয়া প্রতিলিপি
transcribe-dialog-language = অডিও ভাষা
transcribe-action = প্রতিলিপি
cancel = বাতিল করুন
settings-api-key-add = কী যোগ করুন
settings-api-key-manage = কী পরিচালনা করুন
settings-api-key-create = তৈরি করুন
settings-api-key-replace = প্রতিস্থাপন করুন
settings-api-key-close = বন্ধ
settings-api-key-dialog-title = API কী
settings-api-key-target-env = পরিবেশ পরিবর্তনশীল { $name } তৈরি করা হবে
settings-api-key-target-store = এটি সিস্টেম স্টোরে { $name } হিসাবে সংরক্ষণ করা হবে৷
settings-api-key-present = { $where }-এ ইতিমধ্যেই একটি কী আছে
settings-api-key-absent = { $where }-এ কোন কী নেই
settings-api-key-needs-name = শংসাপত্রের প্রথমে একটি নাম দিন
settings-api-key-deleted = কী মুছে ফেলা হয়েছে
settings-api-key-restart = পরিষেবাটি পুনরায় চালু করুন যাতে এটি দেখতে পায়
settings-api-key-not-needed = এই প্রদানকারী একটি কী ব্যবহার করে না
