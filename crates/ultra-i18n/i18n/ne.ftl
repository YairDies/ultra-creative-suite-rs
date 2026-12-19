# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Nepali (ne).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El nepalí no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = पहुँचयोग्य उपशीर्षक सम्पादक, जसले स्थानीय Whisper सँग स्वचालित ट्रान्स्क्रिप्शन र किबोर्डबाट समय निर्धारण जोड्छ। Ultra पहुँचयोग्य सफ्टवेयर परिवारको भाग।

status-ready = तयार।
status-loaded = लोड भयो: { $file }
status-mark-start = { $time } मा सुरुवात चिन्हित गरियो।
status-mark-snapped = कट नजिकको शब्दमा सारियो: { $time }
status-mark-snapped-start = { $time } मा चिन्ह लगाइएको सुरु गर्नुहोस् (शब्द किनारा)
status-mark-snapped-end = { $time } मा चिन्ह लगाइएको अन्त्य (शब्द किनारा)
status-word-no-fallback = शब्द-स्तरीय ट्रान्स्क्रिप्सनको कुनै बाह्य विकल्प छैन। यदि Groq उपलब्ध छैन भने शब्दको समय बिना ट्रान्स्क्रिप्सन गरिनेछ।
status-mark-end = { $time } मा अन्त्य चिन्हित गरियो।
status-transcribing = ट्रान्सक्राइब गर्दै - यसले लामो फाइलहरूको लागि केही समय लिन सक्छ...
status-transcription-failed = ट्रान्स्क्रिप्शन असफल भयो: { $error }

status-transcription-done = { $count ->
    [one] ट्रान्स्क्रिप्शन सम्पन्न: { $count_text } लाइन। समय जाँच्नुहोस् र आवश्यक भएमा सुधार्नुहोस्।
   *[other] ट्रान्स्क्रिप्शन सम्पन्न: { $count_text } लाइन। समय जाँच्नुहोस् र आवश्यक भएमा सुधार्नुहोस्।
}

status-imported = { $count ->
    [one] { $file } बाट { $count_text } लाइन आयात गरियो।
   *[other] { $file } बाट { $count_text } लाइन आयात गरियो।
}

status-exported = { $count ->
    [one] { $file } मा { $count_text } लाइन निर्यात गरियो।
   *[other] { $file } मा { $count_text } लाइन निर्यात गरियो।
}

status-exported-without-words = शब्द-स्तर अंकहरू { $format } ढाँचामा बचत गरिएका छैनन्।



error-whisper-not-found = व्हिस्पर इन्जिन फेला परेन। यसलाई स्थानीय कम्पोनेन्टहरूमा सेटिङ विन्डोबाट डाउनलोड गर्न सकिन्छ; यो whisper.cpp हो, Python संस्करण होइन। परियोजना पृष्ठ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper प्रक्रिया सुरु गर्न सकिएन।
error-whisper-no-output = Whisper सकियो, तर .srt फाइल बनेन।
error-open-media = फाइल खोल्न सकिएन: { $error }

toolbar-open-media = मिडिया खोल्नुहोस्...
toolbar-open-media-help = मिडिया फाइल खोल्नुहोस्
toolbar-transcribe = मिडिया ट्रान्सक्राइब गर्नुहोस्
toolbar-transcribe-help = मिडिया फाइल ट्रान्सक्राइब गर्नुहोस्
toolbar-import-subtitles = उपशीर्षकहरू आयात गर्नुहोस्
toolbar-import-subtitles-help = उपशीर्षक फाइल आयात गर्नुहोस्
toolbar-export-subtitles = उपशीर्षकहरू निर्यात गर्नुहोस्
toolbar-export-subtitles-help = फाइलमा उपशीर्षकहरू निर्यात गर्नुहोस्
toolbar-new-line = नयाँ लाइन (Ctrl+N)
toolbar-new-line-help = नयाँ उपशीर्षक लाइन थप्नुहोस्
toolbar-delete-line = लाइन मेट्नुहोस्
toolbar-delete-line-help = चयन गरिएको उपशीर्षक लाइन मेट्नुहोस्

list-captions = उपशीर्षक लाइनहरू
column-start = सुरुवात
column-end = अन्त्य
column-text = पाठ

caption-row-label = { $total } को { $number }: { $start } देखि { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } को { $number }: { $start } – { $end } { $text }
list-empty-line = खाली लाइन
list-line-shortened = { $text }…

words-show = शब्दहरू देखाउनुहोस्
words-hide = शब्दहरू लुकाउनुहोस्
words-count = { $count } शब्दहरू
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } लाइनका शब्दहरू: { $words }
words-hidden = शब्दहरू लुकेका छन्
words-none = यो लाइनमा कुनै शब्द छैन।

frame-label = भिडियो फ्रेम
frame-label-state = { $label }: { $state }
frame-previous = अघिल्लो फ्रेम
frame-next = अर्को फ्रेम
frame-position = फ्रेम { $number }, { $time }
frame-playing = भिडियो चलिरहेको छ
frame-paused = भिडियो { $time } मा पज गरिएको छ

timeline-label = प्लेब्याक स्थिति
timeline-position = { $duration } को { $position }
timeline-position-only = स्थिति { $position }

frame-describe = फ्रेमको वर्णन गर्नुहोस्
frame-description = { $time } मा फ्रेम: { $description }
section-media = मिडिया
section-frame = फ्रेम
section-edit = सम्पादन गर्दै
section-translation = अनुवाद
translation-language = लक्ष्य भाषा: { $language }
translation-tone = टोन: { $tone }
translation-tone-formal = औपचारिक
translation-tone-informal = अनौपचारिक
translation-tone-neutral = तटस्थ
translation-tone-tecnico = प्राविधिक
translation-tone-literario = साहित्यिक
translation-glossary = सर्तहरूको शब्दावली, प्रति पंक्ति एक, शब्दको रूपमा: अनुवाद
translation-requirements = अनुवादको लागि अनुकूलन आवश्यकताहरू
translation-button = सबै लाइनहरू { $language } मा अनुवाद गर्नुहोस्
translation-progress = अनुवाद प्रगति
translation-progress-text = अनुवाद गर्दै, { $total } को { $done } ब्याच
translation-empty = त्यहाँ अझै अनुवाद गर्न कुनै लाइनहरू छैनन्।
status-translating = अनुवाद गर्दै...
status-translation-done = अनुवाद समाप्त भयो: { $translated } लाइनहरू अनुवाद गरियो, { $failed } असफल भयो।
status-translation-failed = अनुवाद असफल भयो: { $error }
status-no-translation-route = त्यहाँ कुनै अनुवाद मोडेल कन्फिगर गरिएको छैन। तिनीहरूलाई सेटिङहरू, खण्ड 3 मा सेट अप गर्नुहोस्।
list-row-translation-failed = { $text } (अअनुवादित)
frame-hint = { $frame }। तीरहरू: एउटा फ्रेम सार्नुहोस्। नियन्त्रण D: वर्णन गर्नुहोस्।
frame-no-vision = कुनै दृष्टि प्रदायक कन्फिगर गरिएको छैन।
status-focus-failed = फोकस त्यो खण्डमा सारियो।
status-describing = फ्रेमको वर्णन गर्दै...

detail-selected-line = चयन गरिएको लाइन
detail-text-label = पाठ:
detail-text-help = चयन गरिएको लाइनको उपशीर्षक पाठ
detail-start-label = सुरुवात:
detail-end-label = अन्त्य:

mark-start = हालको स्थानमा सुरुवात चिन्हित गर्नुहोस् ( [ )
mark-start-help = हालको प्लेब्याक स्थानमा सुरुवातको समय चिन्हित गर्नुहोस्
mark-end = हालको स्थानमा अन्त्य चिन्हित गर्नुहोस् ( ] )
mark-end-help = हालको प्लेब्याक स्थानमा अन्त्यको समय चिन्हित गर्नुहोस्

play-pause = बजाउनुहोस् / रोक्नुहोस् (स्पेस)
play-pause-help = बजाउनुहोस् वा रोक्नुहोस्
playback-position = प्लेब्याक स्थान

dialog-filter-media = मिडिया फाइलहरू
dialog-filter-subtitles = उपशीर्षक फाइलहरू
dialog-filter-all = सबै फाइल
dialog-format = ढाँचा
dialog-save-as = { $format } को रूपमा बचत गर्नुहोस्

close = बन्द गर्नुहोस्

language-announce = भाषा: { $language }
language-switch = इन्टरफेस { $language } मा बदल्नुहोस्
menu-settings = सेटिङहरू
menu-interface-language = इन्टरफेस भाषा: { $language }
menu-bar-name = सेटिङ मेनु
status-label = स्थिति

settings-title = AI आपूर्तिकर्ता
settings-base-url = आधार URL
settings-api-key = API कुञ्जी
settings-test-connection = जडान जाँच्नुहोस्
settings-testing = जडान जाँचिँदैछ...
settings-test-done = सम्पन्न
settings-test-failed = असफल
settings-connection-ok = जडान सफल भयो। उपलब्ध मोडेल: { $count }
settings-connection-error = त्रुटि: { $reason }
settings-api-key-from-env = वातावरण चर { $name } प्रयोग भइरहेको छ
settings-api-key-save = प्रणाली किरिङमा सुरक्षित गर्नुहोस्
settings-api-key-forget = प्रणाली किरिङबाट हटाउनुहोस्
settings-api-key-stored = प्रणाली किरिङमा सुरक्षित गरियो
settings-model = मोडेल
settings-provider-local-whisper = स्थानीय Whisper (कुञ्जी चाहिँदैन)
settings-save = सेटिङ सुरक्षित गर्नुहोस्
settings-hint = स्थानीय Whisper प्रयोग गर्न ठेगाना खाली छोड्नुहोस्।
status-settings-saved = सेटिङ सुरक्षित भयो।
status-line-count = { $count ->
    [one] { $count_text } उपशीर्षक लाइन
   *[other] { $count_text } उपशीर्षक लाइन
}
error-missing-key = टाढाको आपूर्तिकर्तालाई API कुञ्जी चाहिन्छ।
error-settings = सेटिङ सुरक्षित गर्न सकिएन: { $error }
error-no-media = कुनै मिडिया फाइल खोलिएको छैन।

media-info = { $file } को मिडिया जानकारी
media-duration = अवधि: { $duration }
media-no-duration = अवधि: अज्ञात
media-audio = अडियो: { $channels } च्यानल, { $rate } Hz
media-no-audio = अडियो ट्र्याक छैन
media-has-video = भिडियो ट्र्याक: छ
media-no-video = भिडियो ट्र्याक: छैन

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. आपूर्तिकर्ता थप्नुहोस्
settings-section-providers = 2. कन्फिगर गरिएका आपूर्तिकर्ता
settings-section-chains = 3. आपूर्तिकर्ता शृंखलाहरू
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = खण्ड: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } मध्ये { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = उपलब्ध
settings-add-pending = पहिले आवश्यक फाँटहरू भर्नुहोस्
# El selector de modelos y su estado.
settings-model-selector = Whisper मोडेल
settings-model-pending = { $name }: डाउनलोड बाँकी छ
settings-model-downloading-name = { $name }: डाउनलोड हुँदैछ... { $percent } %
settings-model-ready = { $name }: प्रयोगका लागि तयार
settings-model-delete = मोडेल { $name } हटाउनुहोस्
settings-model-deleted = मोडेल { $name } हटाइयो
settings-model-delete-failed = मोडेल हटाउन सकिएन: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper मोडेलहरू






settings-providers = आपूर्तिकर्ता
settings-provider = आपूर्तिकर्ता
settings-identifier = पहिचानकर्ता
settings-name = नाम
settings-api-flavour = API बोली
settings-credential-kind = प्रमाणपत्रको प्रकार
settings-credential-env = वातावरण चर
settings-credential-keyring = प्रणाली किरिङ
settings-credential-none = कुनै पनि होइन (स्थानीय सेवा)
settings-credential-name = चर वा किरिङ प्रविष्टिको नाम
settings-credential-missing = प्रमाणपत्रको नाम हराइरहेको छ।
settings-capabilities = क्षमताहरू
settings-add-provider = आपूर्तिकर्ता थप्नुहोस्
settings-edit = सम्पादन गर्नुहोस्
settings-remove = हटाउनुहोस्
settings-remove-confirm = आपूर्तिकर्ता { $name } हटाउने हो?
settings-cancel = रद्द गर्नुहोस्
settings-remove-yes = हो, हटाउनुहोस्
settings-remove-no = होइन
settings-move-up = माथि सार्नुहोस्
settings-move-down = तल सार्नुहोस्
settings-add-to-chain = शृंखलामा थप्नुहोस्
settings-no-chain = शृंखला छैन: अझै कसैले सेवा दिइरहेको छैन
settings-ready = तयार
settings-unavailable = उपलब्ध छैन: { $reason }
settings-status = सेटिङको अवस्था
settings-saved = सेटिङ सुरक्षित गरियो।
settings-provider-saved = आपूर्तिकर्ता सुरक्षित गरियो।
settings-provider-removed = आपूर्तिकर्ता हटाइयो।
settings-done = सम्पन्न।
# ── Componentes locales ────────────────────
settings-local-components = स्थानीय घटक
settings-local-intro = यो पृष्ठमा भएको सबै कुरा तपाईंको आफ्नै फोल्डरमा डाउनलोड हुन्छ। प्रणालीमा केही पनि स्थापना हुँदैन।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = अडियो र भिडियो प्रशोधन गर्न FFmpeg चाहिन्छ। त्यो बिना अनुप्रयोगले भिडियो फाइलहरू लेख्न सक्दैन।
settings-ffmpeg-install = FFmpeg जाँच्नुहोस् वा स्थापना गर्नुहोस्
settings-ffmpeg-installed = { $path } मा स्थापित
settings-ffmpeg-missing = भेटिएन
settings-ffmpeg-downloading = डाउनलोड हुँदैछ...
settings-ffmpeg-progress = डाउनलोड हुँदैछ: { $percent } %
settings-ffmpeg-unpacking = खोलिँदैछ...
settings-whisper-engine = Whisper इन्जिन
settings-whisper-help = इन्जिन समावेश गरिएको छैन। यसलाई तलको बटनबाट डाउनलोड गर्नुहोस् वा https://github.com/ggml-org/whisper.cpp बाट हातले whisper.cpp स्थापना गर्नुहोस्। एप्लिकेसनले आफैले whisper-cli फेला पार्छ: PATH मा, अनुप्रयोगको छेउमा, वा जहाँ यो पहिले नै कन्फिगर गरिएको थियो।
settings-whisper-download = whisper.cpp जाँच गर्नुहोस् वा डाउनलोड गर्नुहोस्
settings-models = GGML मोडेलहरू
settings-model-download = डाउनलोड गर्नुहोस्
settings-model-cached = क्यासमा
settings-model-downloading = डाउनलोड हुँदैछ...
settings-tree-announce = खण्ड रूख: { $section }
settings-tree-focus-failed = फोकसलाई सेक्शन ट्रीमा सार्न सकेन।
settings-method-title = यसलाई कसरी स्थापना गर्ने
settings-method-ask = स्थापना विधि छान्नुहोस्:
settings-method-download = प्रत्यक्ष डाउनलोड
settings-method-install = स्थापना गर्नुहोस्
settings-method-none = कुनै पनि स्थापित उपकरणले यो कसरी गर्ने थाहा छैन।
settings-method-failed = { $method } ले यसलाई स्थापना गर्न सकेन: { $reason }। यो प्रयास गरियो: { $command }
settings-path-added = फोल्डर PATH मा थपियो: { $path } ({ $before } -> { $after } प्रविष्टिहरू)।
settings-path-already = फोल्डर { $path } पहिले नै PATH मा थियो ({ $before } प्रविष्टिहरू)।
settings-path-restart = साइन आउट गर्नुहोस् र फिर्ता इन गर्नुहोस् ताकि पहिले नै खुला भएका कार्यक्रमहरूले यसलाई हेर्नुहोस्।
settings-path-failed = { $path } लाई PATH मा थप्न सकिएन: { $reason }
settings-model-no-engine = मोडेलहरू whisper.cpp इन्जिनको मोडेल फोल्डरमा बस्छन्, त्यसैले इन्जिन पहिले आउँछ: माथिको बटन प्रयोग गर्नुहोस्।
settings-discovery-started = मोडेल क्षमताहरू पत्ता लगाउँदै...
settings-discovery-done = { $models } मोडेलहरू, { $confirmed } पुष्टि गरिएको क्षमताको साथ।
settings-discovery-failed = प्रदायक बचत गरियो, तर यसको क्षमताहरू पत्ता लगाउन सकिएन: { $reason }
settings-discovery-no-key = प्रदायक सुरक्षित गरियो। यसको क्षमताहरू पत्ता लगाउन कुनै कुञ्जी छैन।
settings-chain-title = कौशल द्वारा मोडेल श्रृंखला
settings-chain-capability = सीप
settings-chain-capability-name = चेन कौशल
settings-chain-add = { $capability } श्रृंखलामा मोडेल थप्नुहोस्
settings-chain-add-empty = यस सीपको लागि कुनै मोडेलहरू फेला परेनन्। Ctrl+1 मा प्रदायक कन्फिगर गर्नुहोस्।
settings-chain-empty = { $capability } श्रृंखलामा अहिलेसम्म कुनै मोडेल छैन।
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } को { $model } माथि सार्नुहोस्, प्राथमिकता { $position }
settings-chain-down = { $provider } को { $model } तल सार्नुहोस्, प्राथमिकता { $position }
settings-chain-remove = चेनबाट { $provider } को { $model } हटाउनुहोस्
settings-chain-capability-changed = सीप: { $capability }
settings-chain-model-added = { $model } { $capability } चेनमा थपियो
settings-chain-model-removed = { $model } चेनबाट हटाइयो
settings-chain-default-model = प
settings-provider-added-cleared = प्रदायक { $id } थपियो। फारम खाली गरियो।
settings-chain-list-name = { $capability } श्रृंखलामा मोडेलहरू
settings-chain-row-accessible = मोडेल { $model }, प्रदायक { $provider }, प्राथमिकता { $position }
settings-saved-reloaded = सुरक्षित गरियो। सेवाले पहिले नै नयाँ कन्फिगरेसन (संशोधन { $revision }) प्रयोग गरिरहेको छ।
settings-saved-without-service = सुरक्षित गरियो। सेवा चलिरहेको छैन; यसले यो कन्फिगरेसन प्रयोग गर्नेछ जब यो सुरु हुन्छ।
settings-saved-not-applied = बचत गरियो, तर सेवाले यसलाई लागू गरेन: { $reason }
settings-chain-add-complete = यो गर्न सक्ने हरेक आविष्कार गरिएको मोडेल पहिले नै श्रृंखलामा छ। यसलाई परिवर्तन गर्न एउटा हटाउनुहोस्।
transcribe-dialog-title = मिडिया ट्रान्सक्राइब गर्नुहोस्
transcribe-dialog-language = अडियो भाषा
transcribe-action = ट्रान्सक्राइब गर्नुहोस्
cancel = रद्द गर्नुहोस्
settings-api-key-add = कुञ्जी थप्नुहोस्
settings-api-key-manage = कुञ्जी प्रबन्ध गर्नुहोस्
settings-api-key-create = सिर्जना गर्नुहोस्
settings-api-key-replace = प्रतिस्थापन गर्नुहोस्
settings-api-key-close = बन्द गर्नुहोस्
settings-api-key-dialog-title = API कुञ्जी
settings-api-key-target-env = वातावरणीय चर { $name } सिर्जना गरिनेछ
settings-api-key-target-store = यसलाई { $name } को रूपमा प्रणाली स्टोरमा सुरक्षित गरिनेछ
settings-api-key-present = { $where } मा पहिले नै एउटा कुञ्जी छ
settings-api-key-absent = { $where } मा कुनै कुञ्जी छैन
settings-api-key-needs-name = प्रमाण पत्र पहिले नाम दिनुहोस्
settings-api-key-deleted = कुञ्जी मेटाइयो
settings-api-key-restart = सेवा पुन: सुरु गर्नुहोस् ताकि यसले यसलाई देख्छ
settings-api-key-not-needed = यो प्रदायकले कुञ्जी प्रयोग गर्दैन
