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



error-whisper-not-found = Whisper পাওয়া যায়নি। এটি এভাবে ইনস্টল করুন: pip install openai-whisper (Python ও ffmpeg দরকার)।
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
frame-no-vision = কোন দৃষ্টি প্রদানকারী কনফিগার করা হয় না.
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

about = সম্পর্কে
about-window-title = Ultra Captions সম্পর্কে
about-close = সম্পর্কে জানানোর উইন্ডো বন্ধ করুন
close = বন্ধ করুন
about-created-by = তৈরি করেছেন: Demir Ajvazi
about-version = সংস্করণ 0.1 (প্রাথমিক কাঠামো)
about-description = একটি অ্যাক্সেসযোগ্য সাবটাইটেল সম্পাদক: Whisper দিয়ে স্বয়ংক্রিয় ট্রান্সক্রিপশন এবং কীবোর্ড দিয়ে সময় নির্ধারণ। অ্যাক্সেসযোগ্য প্রোগ্রামের Ultra পরিবারের অংশ।
about-copyright = © 2026 Demir Ajvazi
about-license = লাইসেন্স: GPL-3.0

language-announce = ভাষা: { $language }
language-switch = ইন্টারফেস { $language }-এ বদলান
status-label = অবস্থা

support-title = এই প্রকল্পকে কীভাবে সমর্থন করবেন
support-open-kofi = Ko-fi খুলুন
support-open-sponsors = GitHub Sponsors খুলুন
support-copy-account = ব্যাঙ্ক অ্যাকাউন্ট নম্বর কপি করুন
support-intro = { $app } বিনামূল্যে এবং বিনামূল্যেই থাকবে। এটি যদি আপনার কাজে লাগে এবং আপনি এর উন্নয়নে সাহায্য করতে চান, তিনটি উপায় আছে। আপনার সমর্থন গোটা Ultra পরিবারের জন্য, শুধু এই অ্যাপের জন্য নয়।
support-kofi = 1. KO-FI-তে কার্ড দিয়ে (অ্যাকাউন্ট লাগে না — সবচেয়ে সহজ)
    https://ko-fi.com/ultracreativesuite
    Ko-fi খুলুন চাপুন, টাকার পরিমাণ লিখুন, Donate চাপুন এবং আপনার কার্ড (Visa বা Mastercard, ক্রেডিট বা ডেবিট) অথবা PayPal দিয়ে পেমেন্ট করুন। অ্যাকাউন্ট খোলার দরকার নেই।
support-sponsors = 2. GITHUB SPONSORS (মাসিক বা এককালীন)
    https://github.com/sponsors/demirajvazi10-max
    যাঁদের GitHub অ্যাকাউন্ট আছে (বা খুলতে চান — এটি বিনামূল্যে) তাঁদের জন্য। সাধারণ কার্ড দিয়েই পেমেন্ট হয়, PayPal লাগে না। GitHub Sponsors খুলুন চাপুন, সাইন ইন করুন, মাসিক অঙ্ক বা এককালীন পেমেন্ট বেছে নিন, কার্ডের তথ্য দিন এবং নিশ্চিত করুন (আপনার ব্যাঙ্ক অ্যাপে বা SMS কোড দিয়ে নিশ্চিত করতে বলতে পারে)। মাসিক সমর্থন GitHub-এর সেটিংসে যেকোনো সময় বন্ধ করা যায় (Settings > Billing and licensing)।
support-bank = 3. সার্বিয়া থেকে ব্যাঙ্ক ট্রান্সফার
    প্রাপক: Demir Ajvazi
    অ্যাকাউন্ট: 265-0000006185877-28
    ব্যাঙ্ক: Raiffeisen banka
    উদ্দেশ্য: Donation for Ultra apps
    এটি দেশীয় ট্রান্সফারের জন্য; আন্তর্জাতিক (SWIFT) ট্রান্সফারে খরচ ছোট অনুদানের চেয়ে বেশি হয়ে যায়, তাই বিদেশ থেকে Ko-fi ভালো।
support-thanks = বিনামূল্যেও সাহায্য করতে পারেন: অ্যাপটির কথা অন্যদের বলুন, সমস্যা জানান, বা GitHub-এ প্রকল্পে স্টার দিন। ধন্যবাদ!
status-account-copied = অ্যাকাউন্ট নম্বর কপি করা হয়েছে: { $account }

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
settings-whisper-path = এক্সিকিউটেবলের পথ
settings-whisper-browse = ব্রাউজ করুন...
settings-whisper-help = ইঞ্জিনটি অন্তর্ভুক্ত নয়। whisper.cpp আপনার ডিস্ট্রিবিউশনের প্যাকেজ থেকে বা এর রিলিজ পৃষ্ঠা থেকে ইনস্টল করুন, তারপর এখানে এক্সিকিউটেবলটি বেছে নিন।
settings-models = GGML মডেল
settings-model-download = ডাউনলোড করুন
settings-model-cached = ক্যাশে আছে
settings-model-downloading = ডাউনলোড হচ্ছে...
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
