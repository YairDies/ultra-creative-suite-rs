# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Marathi (mr).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El maratí no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = प्रवेशयोग्य उपशीर्षक संपादक, जो स्थानिक Whisper सह स्वयंचलित लिप्यंतरण आणि कीबोर्डवरून वेळ निश्चित करणे एकत्र करतो. Ultra प्रवेशयोग्य सॉफ्टवेअर कुटुंबाचा भाग.

status-ready = तयार.
status-loaded = लोड झाले: { $file }
status-mark-start = { $time } वाजता सुरुवात चिन्हांकित केली.
status-mark-snapped = कट जवळच्या शब्दावर हलवला: { $time }
status-mark-snapped-start = { $time } वर चिन्हांकित प्रारंभ (शब्द धार)
status-mark-snapped-end = { $time } (शब्द धार) वर समाप्त चिन्हांकित
status-word-no-fallback = शब्द-स्तरीय लिप्यंतराला कोणताही बाह्य पर्याय नाही. Groq उपलब्ध नसल्यास शब्दांच्या वेळांशिवाय लिप्यंतर केले जाईल.
status-mark-end = { $time } वाजता शेवट चिन्हांकित केला.
status-transcribing = लिप्यंतरण — यास जास्त फायलींसाठी थोडा वेळ लागू शकतो...
status-transcription-failed = लिप्यंतरण अयशस्वी: { $error }

status-transcription-done = { $count ->
    [one] लिप्यंतरण पूर्ण: { $count_text } ओळ. वेळ तपासा आणि आवश्यक असल्यास दुरुस्त करा.
   *[other] लिप्यंतरण पूर्ण: { $count_text } ओळ. वेळ तपासा आणि आवश्यक असल्यास दुरुस्त करा.
}

status-imported = { $count ->
    [one] { $file } मधून { $count_text } ओळ आयात केली.
   *[other] { $file } मधून { $count_text } ओळ आयात केली.
}

status-exported = { $count ->
    [one] { $file } मध्ये { $count_text } ओळ निर्यात केली.
   *[other] { $file } मध्ये { $count_text } ओळ निर्यात केली.
}

status-exported-without-words = शब्द-स्तरीय गुण { $format } फॉरमॅटमध्ये सेव्ह केलेले नाहीत.



error-whisper-not-found = व्हिस्पर इंजिन सापडले नाही. हे सेटिंग्ज विंडोमधून स्थानिक घटकांमध्ये डाउनलोड केले जाऊ शकते; हे whisper.cpp आहे, Python आवृत्ती नाही. प्रकल्प पृष्ठ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper प्रक्रिया सुरू करता आली नाही.
error-whisper-no-output = Whisper संपले, पण .srt फाइल तयार झाली नाही.
error-open-media = फाइल उघडता आली नाही: { $error }

toolbar-open-media = मीडिया उघडा...
toolbar-open-media-help = मीडिया फाइल उघडा
toolbar-transcribe = मीडिया लिप्यंतरण
toolbar-transcribe-help = मीडिया फाईल लिप्यंतरण करा
toolbar-import-subtitles = उपशीर्षके आयात करा
toolbar-import-subtitles-help = उपशीर्षक फाइल आयात करा
toolbar-export-subtitles = उपशीर्षके निर्यात करा
toolbar-export-subtitles-help = फाईलमध्ये उपशीर्षके निर्यात करा
toolbar-new-line = नवीन ओळ (Ctrl+N)
toolbar-new-line-help = नवीन उपशीर्षक ओळ जोडा
toolbar-delete-line = ओळ हटवा
toolbar-delete-line-help = निवडलेली उपशीर्षक ओळ हटवा

list-captions = उपशीर्षक ओळी
column-start = सुरुवात
column-end = शेवट
column-text = मजकूर

caption-row-label = { $total } पैकी { $number }: { $start } ते { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } पैकी { $number }: { $start } – { $end } { $text }
list-empty-line = रिकामी ओळ
list-line-shortened = { $text }…

words-show = शब्द दाखवा
words-hide = शब्द लपवा
words-count = { $count } शब्द
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } ओळीचे शब्द: { $words }
words-hidden = शब्द लपलेले
words-none = या ओळीत शब्द नाहीत.

frame-label = व्हिडिओ फ्रेम
frame-label-state = { $label }: { $state }
frame-previous = मागील फ्रेम
frame-next = पुढील फ्रेम
frame-position = फ्रेम { $number }, { $time }
frame-playing = व्हिडिओ प्ले होत आहे
frame-paused = व्हिडिओ { $time } वर थांबवला आहे

timeline-label = प्लेबॅक स्थिती
timeline-position = { $duration } चा { $position }
timeline-position-only = स्थिती { $position }

frame-describe = फ्रेमचे वर्णन करा
frame-description = { $time } येथे फ्रेम: { $description }
section-media = मीडिया
section-frame = फ्रेम
section-edit = संपादन
section-translation = भाषांतर
translation-language = लक्ष्य भाषा: { $language }
translation-tone = टोन: { $tone }
translation-tone-formal = औपचारिक
translation-tone-informal = अनौपचारिक
translation-tone-neutral = तटस्थ
translation-tone-tecnico = तांत्रिक
translation-tone-literario = साहित्यिक
translation-glossary = अटींचा शब्दकोष, प्रति ओळ एक, शब्द म्हणून: अनुवाद
translation-requirements = भाषांतरासाठी सानुकूल आवश्यकता
translation-button = सर्व ओळींचे { $language } मध्ये भाषांतर करा
translation-progress = भाषांतराची प्रगती
translation-progress-text = भाषांतर करत आहे, बॅच { $total } पैकी { $done }
translation-empty = भाषांतर करण्यासाठी अद्याप कोणत्याही ओळी नाहीत.
status-translating = भाषांतर करत आहे...
status-translation-done = भाषांतर पूर्ण झाले: { $translated } ओळी अनुवादित, { $failed } अयशस्वी.
status-translation-failed = भाषांतर अयशस्वी: { $error }
status-no-translation-route = कोणतेही भाषांतर मॉडेल कॉन्फिगर केलेले नाहीत. त्यांना सेटिंग्ज, विभाग 3 मध्ये सेट करा.
list-row-translation-failed = { $text } (अनुवाद न केलेले)
frame-hint = { $frame }. बाण: एक फ्रेम हलवा. नियंत्रण डी: त्याचे वर्णन करा.
frame-no-vision = कोणताही दृष्टी प्रदाता कॉन्फिगर केलेला नाही.
status-focus-failed = फोकस त्या विभागाकडे गेला नाही.
status-describing = फ्रेमचे वर्णन करत आहे...

detail-selected-line = निवडलेली ओळ
detail-text-label = मजकूर:
detail-text-help = निवडलेल्या ओळीचा उपशीर्षक मजकूर
detail-start-label = सुरुवात:
detail-end-label = शेवट:

mark-start = सध्याच्या स्थानावर सुरुवात चिन्हांकित करा ( [ )
mark-start-help = सध्याच्या प्लेबॅक स्थानावर सुरुवातीची वेळ चिन्हांकित करा
mark-end = सध्याच्या स्थानावर शेवट चिन्हांकित करा ( ] )
mark-end-help = सध्याच्या प्लेबॅक स्थानावर शेवटची वेळ चिन्हांकित करा

play-pause = चालवा / थांबवा (स्पेस)
play-pause-help = चालवा किंवा थांबवा
playback-position = प्लेबॅक स्थान

dialog-filter-media = मीडिया फाइल्स
dialog-filter-subtitles = उपशीर्षक फाइल्स
dialog-filter-all = सर्व फाइल्स
dialog-format = स्वरूप
dialog-save-as = { $format } म्हणून सेव्ह करा

close = बंद करा

language-announce = भाषा: { $language }
language-switch = इंटरफेस { $language } वर बदला
menu-settings = सेटिंग्ज
menu-interface-language = इंटरफेस भाषा: { $language }
menu-bar-name = सेटिंग्ज मेनू
status-label = स्थिती

settings-title = AI पुरवठादार
settings-base-url = मूळ URL
settings-api-key = API की
settings-test-connection = कनेक्शन तपासा
settings-testing = कनेक्शन तपासले जात आहे...
settings-test-done = पूर्ण
settings-test-failed = अयशस्वी
settings-connection-ok = कनेक्शन यशस्वी. उपलब्ध मॉडेल: { $count }
settings-connection-error = त्रुटी: { $reason }
settings-api-key-from-env = पर्यावरण चल { $name } वापरला जात आहे
settings-api-key-save = सिस्टम कीरिंगमध्ये जतन करा
settings-api-key-forget = सिस्टम कीरिंगमधून काढा
settings-api-key-stored = सिस्टम कीरिंगमध्ये जतन केले
settings-model = मॉडेल
settings-provider-local-whisper = स्थानिक Whisper (की लागत नाही)
settings-save = सेटिंग्ज जतन करा
settings-hint = स्थानिक Whisper वापरण्यासाठी पत्ता रिकामा ठेवा.
status-settings-saved = सेटिंग्ज जतन झाल्या.
status-line-count = { $count ->
    [one] { $count_text } उपशीर्षक ओळ
   *[other] { $count_text } उपशीर्षक ओळ
}
error-missing-key = दूरस्थ पुरवठादाराला API की लागते.
error-settings = सेटिंग्ज जतन करता आल्या नाहीत: { $error }
error-no-media = कोणतीही मीडिया फाइल उघडलेली नाही.

media-info = { $file } ची मीडिया माहिती
media-duration = कालावधी: { $duration }
media-no-duration = कालावधी: अज्ञात
media-audio = ऑडिओ: { $channels } चॅनेल, { $rate } Hz
media-no-audio = ऑडिओ ट्रॅक नाही
media-has-video = व्हिडिओ ट्रॅक: आहे
media-no-video = व्हिडिओ ट्रॅक: नाही

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. पुरवठादार जोडा
settings-section-providers = 2. कॉन्फिगर केलेले पुरवठादार
settings-section-chains = 3. पुरवठादार साखळ्या
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = विभाग: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } पैकी { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = उपलब्ध
settings-add-pending = आधी आवश्यक फील्ड भरा
# El selector de modelos y su estado.
settings-model-selector = Whisper मॉडेल
settings-model-pending = { $name }: डाउनलोड प्रतीक्षेत
settings-model-downloading-name = { $name }: डाउनलोड होत आहे... { $percent } %
settings-model-ready = { $name }: वापरण्यास तयार
settings-model-delete = मॉडेल { $name } काढा
settings-model-deleted = मॉडेल { $name } काढले
settings-model-delete-failed = मॉडेल काढता आले नाही: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper मॉडेल्स






settings-providers = पुरवठादार
settings-provider = पुरवठादार
settings-identifier = ओळखकर्ता
settings-name = नाव
settings-api-flavour = API बोली
settings-credential-kind = क्रेडेन्शियलचा प्रकार
settings-credential-env = पर्यावरण चल
settings-credential-keyring = सिस्टम कीरिंग
settings-credential-none = काहीही नाही (स्थानिक सेवा)
settings-credential-name = चल किंवा कीरिंग नोंदीचे नाव
settings-credential-missing = क्रेडेन्शियलचे नाव गहाळ आहे.
settings-capabilities = क्षमता
settings-add-provider = पुरवठादार जोडा
settings-edit = संपादित करा
settings-remove = काढा
settings-remove-confirm = पुरवठादार { $name } काढायचा?
settings-cancel = रद्द करा
settings-remove-yes = होय, काढा
settings-remove-no = नाही
settings-move-up = वर हलवा
settings-move-down = खाली हलवा
settings-add-to-chain = साखळीत जोडा
settings-no-chain = साखळी नाही: अजून कोणी सेवा देत नाही
settings-ready = तयार
settings-unavailable = उपलब्ध नाही: { $reason }
settings-status = सेटिंग्जची स्थिती
settings-saved = सेटिंग्ज जतन केल्या.
settings-provider-saved = पुरवठादार जतन केला.
settings-provider-removed = पुरवठादार काढला.
settings-done = झाले.
# ── Componentes locales ────────────────────
settings-local-components = स्थानिक घटक
settings-local-intro = या पानावरील सर्व काही तुमच्या स्वतःच्या फोल्डरमध्ये डाउनलोड होते. सिस्टमवर काहीही इन्स्टॉल होत नाही.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ऑडिओ आणि व्हिडिओ प्रक्रिया करण्यासाठी FFmpeg आवश्यक आहे. त्याशिवाय ॲप्लिकेशन व्हिडिओ फाइल्सचे लेखन करू शकत नाही.
settings-ffmpeg-install = FFmpeg तपासा किंवा इन्स्टॉल करा
settings-ffmpeg-installed = { $path } मध्ये इन्स्टॉल केले
settings-ffmpeg-missing = सापडले नाही
settings-ffmpeg-downloading = डाउनलोड होत आहे...
settings-ffmpeg-progress = डाउनलोड होत आहे: { $percent } %
settings-ffmpeg-unpacking = उघडत आहे...
settings-whisper-engine = Whisper इंजिन
settings-whisper-help = इंजिन समाविष्ट नाही. खालील बटणासह ते डाउनलोड करा किंवा https://github.com/ggml-org/whisper.cpp वरून whisper.cpp हाताने स्थापित करा. ॲप्लिकेशन स्वतःहून whisper-cli शोधते: PATH वर, ऍप्लिकेशनच्या पुढे, किंवा जिथे ते आधीच कॉन्फिगर केले होते.
settings-whisper-download = whisper.cpp तपासा किंवा डाउनलोड करा
settings-models = GGML मॉडेल्स
settings-model-download = डाउनलोड करा
settings-model-cached = कॅशमध्ये
settings-model-downloading = डाउनलोड होत आहे...
settings-tree-announce = विभागांचे झाड: { $section }
settings-tree-focus-failed = सेक्शन ट्रीकडे फोकस हलवू शकलो नाही.
settings-method-title = ते कसे स्थापित करावे
settings-method-ask = स्थापना पद्धत निवडा:
settings-method-download = थेट डाउनलोड
settings-method-install = स्थापित करा
settings-method-none = कोणत्याही स्थापित साधनाला हे स्वतः कसे करायचे हे माहित नाही.
settings-method-failed = { $method } ते स्थापित करू शकले नाही: { $reason }. हे प्रयत्न केले: { $command }
settings-path-added = PATH मध्ये फोल्डर जोडले: { $path } ({ $before } -> { $after } नोंदी).
settings-path-already = { $path } फोल्डर आधीपासूनच PATH वर होते ({ $before } नोंदी).
settings-path-restart = साइन आउट करा आणि परत इन करा जेणेकरून आधीच उघडलेले प्रोग्राम ते पाहू शकतील.
settings-path-failed = PATH मध्ये { $path } जोडू शकलो नाही: { $reason }
settings-model-no-engine = मॉडेल whisper.cpp इंजिनच्या मॉडेल फोल्डरमध्ये राहतात, म्हणून इंजिन प्रथम येते: वरील बटण वापरा.
settings-discovery-started = मॉडेल क्षमता शोधत आहे...
settings-discovery-done = { $models } मॉडेल, { $confirmed } पुष्टी क्षमतेसह.
settings-discovery-failed = प्रदाता जतन केला, परंतु त्याची क्षमता शोधली जाऊ शकली नाही: { $reason }
settings-discovery-no-key = प्रदाता जतन केला. त्याच्या क्षमता शोधण्यासाठी कोणतीही किल्ली नाही.
settings-chain-title = कौशल्यानुसार मॉडेल साखळी
settings-chain-capability = कौशल्य
settings-chain-capability-name = साखळी कौशल्य
settings-chain-add = { $capability } चेनमध्ये मॉडेल जोडा
settings-chain-add-empty = या कौशल्यासाठी कोणतेही मॉडेल सापडले नाहीत. Ctrl+1 मध्ये प्रदाता कॉन्फिगर करा.
settings-chain-empty = { $capability } चेनमध्ये अद्याप कोणतेही मॉडेल नाही.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } पैकी { $model } वर हलवा, प्राधान्य { $position }
settings-chain-down = { $provider } पैकी { $model } खाली हलवा, प्राधान्य { $position }
settings-chain-remove = { $provider } चे { $model } चेनमधून काढा
settings-chain-capability-changed = कौशल्य: { $capability }
settings-chain-model-added = { $model } { $capability } साखळीत जोडले
settings-chain-model-removed = { $model } साखळीतून काढले
settings-chain-default-model = ड
settings-provider-added-cleared = प्रदाता { $id } जोडले. फॉर्म साफ केला.
settings-chain-list-name = { $capability } साखळीतील मॉडेल
settings-chain-row-accessible = मॉडेल { $model }, प्रदाता { $provider }, प्राधान्य { $position }
settings-saved-reloaded = जतन केले. सेवा आधीच नवीन कॉन्फिगरेशन (पुनरावृत्ती { $revision }) वापरत आहे.
settings-saved-without-service = जतन केले. सेवा चालू नाही; जेव्हा ते सुरू होईल तेव्हा हे कॉन्फिगरेशन वापरेल.
settings-saved-not-applied = जतन केले, परंतु सेवेने ते लागू केले नाही: { $reason }
settings-chain-add-complete = हे करू शकणारे प्रत्येक शोधलेले मॉडेल आधीपासूनच साखळीत आहे. ते बदलण्यासाठी एक काढा.
transcribe-dialog-title = मीडियाचे नक्कल करा
transcribe-dialog-language = ऑडिओ भाषा
transcribe-action = नक्कल करा
cancel = रद्द करा
settings-api-key-add = की जोडा
settings-api-key-manage = की व्यवस्थापित करा
settings-api-key-create = तयार करा
settings-api-key-replace = बदला
settings-api-key-close = बंद करा
settings-api-key-dialog-title = API की
settings-api-key-target-env = पर्यावरण व्हेरिएबल { $name } तयार केले जाईल
settings-api-key-target-store = ते सिस्टम स्टोअरमध्ये { $name } म्हणून जतन केले जाईल
settings-api-key-present = { $where } मध्ये आधीपासूनच एक की आहे
settings-api-key-absent = { $where } मध्ये कोणतीही कळ नाही
settings-api-key-needs-name = क्रेडेन्शियलला प्रथम नाव द्या
settings-api-key-deleted = की हटवली
settings-api-key-restart = सेवा रीस्टार्ट करा म्हणजे ती दिसेल
settings-api-key-not-needed = हा प्रदाता की वापरत नाही
