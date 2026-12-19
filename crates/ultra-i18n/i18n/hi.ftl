# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Hindi (hi).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other) y en hindi esa estructura es la correcta (CLDR: one, other), así que no queda ninguna forma pendiente.

app-name = Ultra Captions
app-description = एक सुलभ उपशीर्षक संपादक, जो स्थानीय Whisper से स्वचालित ट्रांसक्रिप्शन और कीबोर्ड से समय तय करने की सुविधा जोड़ता है। सुलभ सॉफ़्टवेयर की Ultra श्रृंखला का हिस्सा।

status-ready = तैयार।
status-loaded = लोड किया गया: { $file }
status-mark-start = { $time } पर शुरुआत चिह्नित की गई।
status-mark-snapped = कट को निकटतम शब्द पर ले जाया गया: { $time }
status-mark-snapped-start = प्रारंभ को { $time } पर चिह्नित किया गया (शब्द किनारा)
status-mark-snapped-end = अंत को { $time } पर चिह्नित किया गया (शब्द किनारा)
status-word-no-fallback = शब्द-स्तरीय ट्रांसक्रिप्शन का कोई बाहरी विकल्प नहीं है। यदि Groq उपलब्ध नहीं है, तो बिना शब्द समय के ट्रांसक्रिप्शन किया जाएगा।
status-mark-end = { $time } पर अंत चिह्नित किया गया।
status-transcribing = ट्रांसक्राइबिंग - लंबी फ़ाइलों के लिए इसमें कुछ समय लग सकता है...
status-transcription-failed = ट्रांसक्रिप्शन विफल: { $error }

status-transcription-done = { $count ->
    [one] ट्रांसक्रिप्शन पूरा: { $count_text } पंक्ति। समय जाँचें और ज़रूरत के मुताबिक ठीक करें।
   *[other] ट्रांसक्रिप्शन पूरा: { $count_text } पंक्तियाँ। समय जाँचें और ज़रूरत के मुताबिक ठीक करें।
}

status-imported = { $count ->
    [one] { $file } से { $count_text } पंक्ति आयात की गई।
   *[other] { $file } से { $count_text } पंक्तियाँ आयात की गईं।
}

status-exported = { $count ->
    [one] { $file } में { $count_text } पंक्ति निर्यात की गई।
   *[other] { $file } में { $count_text } पंक्तियाँ निर्यात की गईं।
}

status-exported-without-words = शब्द-स्तरीय चिह्न { $format } प्रारूप में सहेजे नहीं जाते हैं।



error-whisper-not-found = व्हिस्पर इंजन नहीं मिला. इसे स्थानीय घटकों में सेटिंग्स विंडो से डाउनलोड किया जा सकता है; यह whisper.cpp है, पायथन संस्करण नहीं। प्रोजेक्ट पेज: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper की प्रक्रिया शुरू नहीं हो सकी।
error-whisper-no-output = Whisper खत्म हुआ, लेकिन कोई .srt फ़ाइल नहीं बनी।
error-open-media = फ़ाइल नहीं खोली जा सकी: { $error }

toolbar-open-media = मीडिया खोलें...
toolbar-open-media-help = मीडिया फ़ाइल खोलें
toolbar-transcribe = मीडिया प्रतिलेखन
toolbar-transcribe-help = मीडिया फ़ाइल को ट्रांसक्राइब करें
toolbar-import-subtitles = उपशीर्षक आयात करें
toolbar-import-subtitles-help = एक उपशीर्षक फ़ाइल आयात करें
toolbar-export-subtitles = उपशीर्षक निर्यात करें
toolbar-export-subtitles-help = उपशीर्षक को किसी फ़ाइल में निर्यात करें
toolbar-new-line = नई पंक्ति (Ctrl+N)
toolbar-new-line-help = नई उपशीर्षक पंक्ति जोड़ें
toolbar-delete-line = पंक्ति हटाएँ
toolbar-delete-line-help = चयनित उपशीर्षक पंक्ति हटाएँ

list-captions = उपशीर्षक पंक्तियाँ
column-start = शुरुआत
column-end = अंत
column-text = पाठ

caption-row-label = { $total } का { $number }: { $start } से { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } का { $number }: { $start } - { $end } { $text }
list-empty-line = खाली पंक्ति
list-line-shortened = { $text }…

words-show = शब्द दिखाओ
words-hide = शब्द छिपाएँ
words-count = { $count } शब्द
words-line = { $text } ({ $start }-{ $end })
words-announce = पंक्ति के शब्द { $number }: { $words }
words-hidden = शब्द छुपे हुए
words-none = इस पंक्ति में कोई शब्द नहीं है.

frame-label = वीडियो फ़्रेम
frame-label-state = { $label }: { $state }
frame-previous = पिछला फ़्रेम
frame-next = अगला फ़्रेम
frame-position = फ़्रेम { $number }, { $time } पर
frame-playing = वीडियो चल रहा है
frame-paused = वीडियो { $time } पर रुका हुआ है

timeline-label = प्लेबैक स्थिति
timeline-position = { $duration } का { $position }
timeline-position-only = स्थिति { $position }

frame-describe = फ़्रेम का वर्णन करें
frame-description = { $time } पर फ़्रेम: { $description }
section-media = मिडिया
section-frame = चौखटा
section-edit = संपादन
section-translation = अनुवाद
translation-language = लक्ष्य भाषा: { $language }
translation-tone = टोन: { $tone }
translation-tone-formal = औपचारिक
translation-tone-informal = अनौपचारिक
translation-tone-neutral = तटस्थ
translation-tone-tecnico = तकनीकी
translation-tone-literario = साहित्यिक
translation-glossary = शब्दों की शब्दावली, प्रति पंक्ति एक, पद के रूप में: अनुवाद
translation-requirements = अनुवाद के लिए कस्टम आवश्यकताएँ
translation-button = सभी पंक्तियों का { $language } में अनुवाद करें
translation-progress = अनुवाद की प्रगति
translation-progress-text = अनुवाद, { $total } का बैच { $done }
translation-empty = अभी तक अनुवाद करने के लिए कोई पंक्तियाँ नहीं हैं।
status-translating = अनुवाद हो रहा है...
status-translation-done = अनुवाद समाप्त: { $translated } पंक्तियों का अनुवाद, { $failed } विफल।
status-translation-failed = अनुवाद विफल: { $error }
status-no-translation-route = कोई अनुवाद मॉडल कॉन्फ़िगर नहीं किया गया है. उन्हें सेटिंग्स, अनुभाग 3 में सेट करें।
list-row-translation-failed = { $text } (अअनुवादित)
frame-hint = { $frame }. तीर: एक फ्रेम को हिलाएं। नियंत्रण डी: इसका वर्णन करें।
frame-no-vision = कोई दृष्टि प्रदाता कॉन्फ़िगर नहीं है।
status-focus-failed = फोकस उस अनुभाग पर नहीं गया.
status-describing = फ़्रेम का वर्णन...

detail-selected-line = चयनित पंक्ति
detail-text-label = पाठ:
detail-text-help = चयनित पंक्ति का उपशीर्षक पाठ
detail-start-label = शुरुआत:
detail-end-label = अंत:

mark-start = वर्तमान स्थिति पर शुरुआत चिह्नित करें ( [ )
mark-start-help = वर्तमान प्लेबैक स्थिति पर शुरुआत का समय चिह्नित करें
mark-end = वर्तमान स्थिति पर अंत चिह्नित करें ( ] )
mark-end-help = वर्तमान प्लेबैक स्थिति पर अंत का समय चिह्नित करें

play-pause = चलाएँ / रोकें (स्पेस)
play-pause-help = प्लेबैक चलाएँ या रोकें
playback-position = प्लेबैक स्थिति

dialog-filter-media = मीडिया फ़ाइलें
dialog-filter-subtitles = उपशीर्षक फ़ाइलें
dialog-filter-all = सभी फ़ाइलें
dialog-format = प्रारूप
dialog-save-as = { $format } के रूप में सहेजें

close = बंद करें

language-announce = भाषा: { $language }
language-switch = इंटरफ़ेस को { $language } में बदलें
menu-settings = सेटिंग्स
menu-interface-language = इंटरफ़ेस भाषा: { $language }
menu-bar-name = सेटिंग्स मेनू
status-label = स्थिति

settings-title = AI प्रदाता
settings-base-url = बेस URL
settings-api-key = API कुंजी
settings-test-connection = कनेक्शन जाँचें
settings-testing = कनेक्शन जाँचा जा रहा है...
settings-test-done = पूरा हुआ
settings-test-failed = विफल
settings-connection-ok = कनेक्शन सफल। उपलब्ध मॉडल: { $count }
settings-connection-error = त्रुटि: { $reason }
settings-api-key-from-env = पर्यावरण चर { $name } का उपयोग हो रहा है
settings-api-key-save = सिस्टम कीरिंग में सहेजें
settings-api-key-forget = सिस्टम कीरिंग से हटाएँ
settings-api-key-stored = सिस्टम कीरिंग में सहेजा गया
settings-model = मॉडल
settings-provider-local-whisper = स्थानीय Whisper (कुंजी की ज़रूरत नहीं)
settings-save = सेटिंग्स सहेजें
settings-hint = स्थानीय Whisper इस्तेमाल करने के लिए पता खाली छोड़ दें।
status-settings-saved = सेटिंग्स सहेजी गईं।
status-line-count = { $count ->
    [one] { $count_text } उपशीर्षक पंक्ति
   *[other] { $count_text } उपशीर्षक पंक्तियाँ
}
error-missing-key = रिमोट प्रदाता के लिए API कुंजी चाहिए।
error-settings = सेटिंग्स सहेजी नहीं जा सकीं: { $error }
error-no-media = कोई मीडिया फ़ाइल खुली नहीं है।

media-info = { $file } की मीडिया जानकारी
media-duration = अवधि: { $duration }
media-no-duration = अवधि: अज्ञात
media-audio = ऑडियो: { $channels } चैनल, { $rate } Hz
media-no-audio = कोई ऑडियो ट्रैक नहीं
media-has-video = वीडियो ट्रैक: मौजूद
media-no-video = वीडियो ट्रैक: अनुपस्थित

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. प्रदाता जोड़ें
settings-section-providers = 2. कॉन्फ़िगर किए गए प्रदाता
settings-section-chains = 3. प्रदाता श्रृंखलाएँ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = अनुभाग: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } में से { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = उपलब्ध
settings-add-pending = पहले आवश्यक फ़ील्ड भरें
# El selector de modelos y su estado.
settings-model-selector = Whisper मॉडल
settings-model-pending = { $name }: डाउनलोड बाकी है
settings-model-downloading-name = { $name }: डाउनलोड हो रहा है... { $percent } %
settings-model-ready = { $name }: उपयोग के लिए तैयार
settings-model-delete = मॉडल { $name } हटाएँ
settings-model-deleted = मॉडल { $name } हटा दिया गया
settings-model-delete-failed = मॉडल हटाया नहीं जा सका: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper मॉडल






settings-providers = प्रदाता
settings-provider = प्रदाता
settings-identifier = पहचानकर्ता
settings-name = नाम
settings-api-flavour = API बोली
settings-credential-kind = क्रेडेंशियल का प्रकार
settings-credential-env = पर्यावरण चर
settings-credential-keyring = सिस्टम कीरिंग
settings-credential-none = कोई नहीं (स्थानीय सेवा)
settings-credential-name = चर या कीरिंग प्रविष्टि का नाम
settings-credential-missing = क्रेडेंशियल का नाम गुम है।
settings-capabilities = क्षमताएँ
settings-add-provider = प्रदाता जोड़ें
settings-edit = संपादित करें
settings-remove = हटाएँ
settings-remove-confirm = प्रदाता { $name } हटाएँ?
settings-cancel = रद्द करें
settings-remove-yes = हाँ, हटाएँ
settings-remove-no = नहीं
settings-move-up = ऊपर ले जाएँ
settings-move-down = नीचे ले जाएँ
settings-add-to-chain = श्रृंखला में जोड़ें
settings-no-chain = कोई श्रृंखला नहीं: अभी कोई इसे सेवा नहीं देता
settings-ready = तैयार
settings-unavailable = उपलब्ध नहीं: { $reason }
settings-status = सेटिंग्स की स्थिति
settings-saved = सेटिंग्स सहेजी गईं।
settings-provider-saved = प्रदाता सहेजा गया।
settings-provider-removed = प्रदाता हटाया गया।
settings-done = हो गया।
# ── Componentes locales ────────────────────
settings-local-components = स्थानीय घटक
settings-local-intro = इस पृष्ठ का सब कुछ आपके अपने फ़ोल्डर में डाउनलोड होता है। सिस्टम में कुछ भी इंस्टॉल नहीं होता।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ऑडियो और वीडियो संसाधित करने के लिए FFmpeg ज़रूरी है। इसके बिना ऐप वीडियो फ़ाइलों का लेखन नहीं कर सकता।
settings-ffmpeg-install = FFmpeg जाँचें या इंस्टॉल करें
settings-ffmpeg-installed = { $path } में इंस्टॉल
settings-ffmpeg-missing = नहीं मिला
settings-ffmpeg-downloading = डाउनलोड हो रहा है...
settings-ffmpeg-progress = डाउनलोड हो रहा है: { $percent } %
settings-ffmpeg-unpacking = खोला जा रहा है...
settings-whisper-engine = Whisper इंजन
settings-whisper-help = इंजन शामिल नहीं है. इसे नीचे दिए गए बटन से डाउनलोड करें, या https://github.com/ggml-org/whisper.cpp से अपने हाथ सेwhisper.cpp इंस्टॉल करें। एप्लिकेशन अपने आप ही व्हिस्पर-सीएलआई ढूंढ लेता है: PATH पर, एप्लिकेशन के बगल में, या जहां यह पहले से ही कॉन्फ़िगर किया गया था।
settings-whisper-download = whisper.cpp जांचें या डाउनलोड करें
settings-models = GGML मॉडल
settings-model-download = डाउनलोड करें
settings-model-cached = कैश में
settings-model-downloading = डाउनलोड हो रहा है...
settings-tree-announce = अनुभाग वृक्ष: { $section }
settings-tree-focus-failed = फ़ोकस को सेक्शन ट्री पर नहीं ले जाया जा सका.
settings-method-title = इसे कैसे इंस्टॉल करें
settings-method-ask = स्थापना विधि चुनें:
settings-method-download = प्रत्यक्षत: डाउनलोड
settings-method-install = स्थापित करना
settings-method-none = कोई भी इंस्टॉल किया गया टूल यह नहीं जानता कि इसे अपने आप कैसे करना है।
settings-method-failed = { $method } इसे स्थापित नहीं कर सका: { $reason }. इसने कोशिश की: { $command }
settings-path-added = पथ में फ़ोल्डर जोड़ा गया: { $path } ({ $before } -> { $after } प्रविष्टियाँ)।
settings-path-already = फ़ोल्डर { $path } पहले से ही PATH ({ $before } प्रविष्टियाँ) पर था।
settings-path-restart = साइन आउट करें और वापस आएं ताकि जो प्रोग्राम पहले से खुले हैं वे इसे देख सकें।
settings-path-failed = { $path } को पथ में नहीं जोड़ा जा सका: { $reason }
settings-model-no-engine = मॉडल व्हिस्पर.सीपीपी इंजन के मॉडल फ़ोल्डर में रहते हैं, इसलिए इंजन पहले आता है: ऊपर दिए गए बटन का उपयोग करें।
settings-discovery-started = मॉडल क्षमताओं की खोज...
settings-discovery-done = { $models } मॉडल, { $confirmed } एक पुष्ट क्षमता के साथ।
settings-discovery-failed = प्रदाता ने सहेजा, लेकिन इसकी क्षमताओं की खोज नहीं की जा सकी: { $reason }
settings-discovery-no-key = प्रदाता सहेजा गया. इसकी क्षमताओं को खोजने की कोई कुंजी नहीं है।
settings-chain-title = कौशल द्वारा मॉडल श्रृंखला
settings-chain-capability = कौशल
settings-chain-capability-name = श्रृंखला कौशल
settings-chain-add = { $capability } श्रृंखला में एक मॉडल जोड़ें
settings-chain-add-empty = इस कौशल के लिए कोई मॉडल नहीं खोजा गया। किसी प्रदाता को Ctrl+1 में कॉन्फ़िगर करें.
settings-chain-empty = { $capability } श्रृंखला में अभी तक कोई मॉडल नहीं है।
settings-chain-row = { $model } - { $provider }
settings-chain-up = { $provider } के { $model } को ऊपर ले जाएं, प्राथमिकता { $position }
settings-chain-down = { $provider } के { $model } को नीचे ले जाएं, प्राथमिकता { $position }
settings-chain-remove = श्रृंखला से { $provider } में से { $model } निकालें
settings-chain-capability-changed = कौशल: { $capability }
settings-chain-model-added = { $model } को { $capability } श्रृंखला में जोड़ा गया
settings-chain-model-removed = { $model } को श्रृंखला से हटा दिया गया
settings-chain-default-model = ड
settings-provider-added-cleared = प्रदाता { $id } जोड़ा गया। फॉर्म क्लियर हो गया.
settings-chain-list-name = { $capability } श्रृंखला में मॉडल
settings-chain-row-accessible = मॉडल { $model }, प्रदाता { $provider }, प्राथमिकता { $position }
settings-saved-reloaded = सहेजा गया. सेवा पहले से ही नए कॉन्फ़िगरेशन (संशोधन { $revision }) का उपयोग कर रही है।
settings-saved-without-service = सहेजा गया. सेवा नहीं चल रही है; प्रारंभ होने पर यह इस कॉन्फ़िगरेशन का उपयोग करेगा.
settings-saved-not-applied = सहेजा गया, लेकिन सेवा ने इसे लागू नहीं किया: { $reason }
settings-chain-add-complete = प्रत्येक खोजा गया मॉडल जो ऐसा कर सकता है वह पहले से ही श्रृंखला में है। इसे बदलने के लिए एक को हटाएँ.
transcribe-dialog-title = मीडिया को प्रतिलेखित करें
transcribe-dialog-language = ऑडियो भाषा
transcribe-action = लिप्यंतरित
cancel = रद्द करना
settings-api-key-add = कुंजी जोड़ें
settings-api-key-manage = कुंजी प्रबंधित करें
settings-api-key-create = बनाएं
settings-api-key-replace = प्रतिस्थापित करें
settings-api-key-close = बंद करना
settings-api-key-dialog-title = एपीआई कुंजी
settings-api-key-target-env = पर्यावरण चर { $name } बनाया जाएगा
settings-api-key-target-store = इसे सिस्टम स्टोर में { $name } के रूप में सहेजा जाएगा
settings-api-key-present = { $where } में पहले से ही एक कुंजी मौजूद है
settings-api-key-absent = { $where } में कोई कुंजी नहीं है
settings-api-key-needs-name = पहले क्रेडेंशियल को एक नाम दें
settings-api-key-deleted = कुंजी हटा दी गई
settings-api-key-restart = सेवा को पुनः आरंभ करें ताकि वह इसे देख सके
settings-api-key-not-needed = यह प्रदाता किसी कुंजी का उपयोग नहीं करता है
