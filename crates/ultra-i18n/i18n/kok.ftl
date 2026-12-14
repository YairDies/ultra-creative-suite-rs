# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Konkani (kok).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El konkani no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = स्थानिक Whisper कडेन स्वयंचलित उतारा आनी किबोर्डा वयल्यान वेळ थारावप एकठांय करपी सुलभ उपशीर्षक संपादक. Ultra सुलभ कार्यक्रमांच्या कुटुंबाचो भाग.

status-ready = तयार.
status-loaded = लोड जालां: { $file }
status-mark-start = { $time } वेळार सुरवात चिन्हांकित जाली.
status-mark-snapped = कट लागींच्या उतराक हालयलो: { $time }
status-mark-snapped-start = { $time } (शब्द धार) हांगा चिन्न केल्ली सुरवात
status-mark-snapped-end = { $time } (शब्द धार) हांगा चिन्न केल्लो शेवट
status-word-no-fallback = उतरा-पातळेच्या प्रतिलिपीक बाह्य पर्याय ना. Groq उपलब्ध नासताना उतरांच्या वेळांशिवाय प्रतिलिपी जातली.
status-mark-end = { $time } वेळार शेवट चिन्हांकित जालो.
status-transcribing = प्रतिलिपी करप — हाका चड वेळ फायलीं खातीर कांय वेळ लागूं येता...
status-transcription-failed = उतारा अपेस जालो: { $error }

status-transcription-done = { $count ->
    [one] उतारा पुराय जालो: { $count_text } ओळ. वेळ तपासात आनी गरज आसल्यार सुदारात.
   *[other] उतारा पुराय जालो: { $count_text } ओळ. वेळ तपासात आनी गरज आसल्यार सुदारात.
}

status-imported = { $count ->
    [one] { $file } कडेन { $count_text } ओळ आयात केली.
   *[other] { $file } कडेन { $count_text } ओळ आयात केली.
}

status-exported = { $count ->
    [one] { $file } कडे { $count_text } ओळ निर्यात केली.
   *[other] { $file } कडे { $count_text } ओळ निर्यात केली.
}

status-exported-without-words = शब्द पातळेचे चिन्न { $format } स्वरूपांत जतनाय घेतिल्ले नात.



error-whisper-not-found = Whisper मेळ्ळो ना. हाच्यान इन्स्टॉल करात: pip install openai-whisper (Python आनी ffmpeg जाय).
error-whisper-start = Whisper प्रक्रिया सुरू करूंक जाली ना.
error-whisper-no-output = Whisper पुराय जालो, पूण .srt फायल तयार जाली ना.
error-open-media = फायल उगडूंक जाली ना: { $error }

toolbar-open-media = मिडिया उगडात...
toolbar-open-media-help = मिडिया फायल उगडात
toolbar-transcribe = माध्यमांची प्रतिलिपी करप
toolbar-transcribe-help = मिडिया फायल लिपीबद्ध करात
toolbar-import-subtitles = उपशीर्षकां आयात करात
toolbar-import-subtitles-help = उपशीर्षक फायल आयात करात
toolbar-export-subtitles = उपशीर्षकां निर्यात करात
toolbar-export-subtitles-help = उपशीर्षकां फायलीन निर्यात करात
toolbar-new-line = नवी ओळ (Ctrl+N)
toolbar-new-line-help = नवी उपशीर्षक ओळ जोडात
toolbar-delete-line = ओळ काडात
toolbar-delete-line-help = निवडलली उपशीर्षक ओळ काडात

list-captions = उपशीर्षक ओळी
column-start = सुरवात
column-end = शेवट
column-text = मजकूर

caption-row-label = { $total } च्या { $number }: { $start } ते { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = रिती ओळ
list-line-shortened = { $text }…

words-show = शब्द दाखोवचें
words-hide = उतरां लिपोवप
words-count = { $count } शब्द
words-line = { $text } ({ $start }–{ $end })
words-announce = ओळीचे शब्द { $number }: { $words }
words-hidden = शब्द लिपलेले
words-none = हे ओळींत उतरां नात.

frame-label = व्हिडियो फ्रेम
frame-label-state = { $label }: { $state }
frame-previous = आदली चौकट
frame-next = फुडली चौकट
frame-position = फ्रेम  हें नांव { $number }, { $time }
frame-playing = व्हिडियो वाजत आसा
frame-paused = व्हिडियो { $time } हांगा थांबला

timeline-label = प्लेबॅक स्थिती
timeline-position = { $duration } च्या { $position }
timeline-position-only = { $position } हें स्थान

frame-describe = फ्रेमाचे वर्णन करात
frame-description = { $time } हांगा फ्रेम: { $description }
frame-no-vision = खंयचोच व्हिजन पुरवणदार संरचीत केल्लो ना.
status-describing = फ्रेमाचे वर्णन करतना...

detail-selected-line = निवडलली ओळ
detail-text-label = मजकूर:
detail-text-help = निवडलले ओळीचो उपशीर्षक मजकूर
detail-start-label = सुरवात:
detail-end-label = शेवट:

mark-start = सद्याच्या जाग्यार सुरवात चिन्हांकित करात ( [ )
mark-start-help = सद्याच्या प्लेबॅक जाग्यार सुरवातीचो वेळ चिन्हांकित करात
mark-end = सद्याच्या जाग्यार शेवट चिन्हांकित करात ( ] )
mark-end-help = सद्याच्या प्लेबॅक जाग्यार शेवटाचो वेळ चिन्हांकित करात

play-pause = चलयात / थांबयात (स्पेस)
play-pause-help = चलयात वा थांबयात
playback-position = प्लेबॅक जागो

dialog-filter-media = मिडिया फायली
dialog-filter-subtitles = उपशीर्षक फायली
dialog-filter-all = सगळ्यो फायली
dialog-format = स्वरूप
dialog-save-as = { $format } म्हणून जतनाय घेयात

about = विशीं
about-window-title = Ultra Captions विशीं
about-close = विशीं विंडो बंद करात
close = बंद करात
about-created-by = तयार केलो: Demir Ajvazi
about-version = आवृत्ती 0.1 (सुरवातीचो ढांचो)
about-description = सुलभ उपशीर्षक संपादक: Whisper कडेन स्वयंचलित उतारा आनी किबोर्डा वयल्यान वेळ थारावप. Ultra सुलभ कार्यक्रमांच्या कुटुंबाचो भाग.
about-copyright = © 2026 Demir Ajvazi
about-license = परवानो: GPL-3.0

language-announce = भास: { $language }
language-switch = इंटरफेस { $language } कडे बदलात
status-label = स्थिती

support-title = ह्या प्रकल्पाक कशे आदार दिवचो
support-open-kofi = Ko-fi उगडात
support-open-sponsors = GitHub Sponsors उगडात
support-copy-account = बँक खाते क्रमांक कॉपी करात
support-intro = { $app } फुकट आसा आनी फुकट उरतलो. तो तुमकां आदार करता जाल्यार आनी विकासाक आदार दिवचो आसल्यार, तीन मार्ग आसात. तुमचो आदार पुराय Ultra कुटुंबाक वता, फक्त ह्या कार्यक्रमाक न्हय.
support-kofi = 1. KO-FI चेर कार्डान (खातें जाय ना — सगळ्यांत सोपें)
    https://ko-fi.com/ultracreativesuite
    Ko-fi उगडात दाबात, रक्कम बरयात, Donate दाबात आनी तुमच्या कार्डान (Visa वा Mastercard, क्रेडिट वा डेबिट) वा PayPal कडेन पगार करात. खातें जाय ना.
support-sponsors = 2. GITHUB SPONSORS (म्हयन्याक वा एकदां)
    https://github.com/sponsors/demirajvazi10-max
    GitHub खातें आशिल्ल्यां खातीर (वा उगडूंक सोदपी खातीर — फुकट आसा). पगार सादारण कार्डान जाता, PayPal जाय ना. GitHub Sponsors उगडात दाबात, साइन इन करात, म्हयन्याची रक्कम वा एकदाच पगार निवडात, कार्डाची माहिती भरात आनी पुष्टी करात (तुमचो बँक ताच्या ॲपांत वा SMS कोडान पुष्टी मागूं येता). म्हयन्याचो आदार GitHub च्या सेटिंगांनी खंयच्या वेळारूय थांबोवं येता (Settings > Billing and licensing).
support-bank = 3. सर्बियांतल्यान बँक ट्रान्सफर
    घेवपी: Demir Ajvazi
    खातें: 265-0000006185877-28
    बँक: Raiffeisen banka
    हेतू: Donation for Ultra apps
    देशांतल्या ट्रान्सफरां खातीर; आंतरराष्ट्रीय (SWIFT) ट्रान्सफरांनी फी ल्हान देणगी परस चड जाता, देखून परदेशांतल्यान Ko-fi बरो पर्याय.
support-thanks = फुकटूय आदार करूं येता: कार्यक्रमाची माहिती हेरांक सांगात, समस्या कळयात, वा GitHub चेर प्रकल्पाक स्टार दियात. देव बरें करूं!
status-account-copied = खाते क्रमांक कॉपी जालो: { $account }

settings-title = AI पुरवपी
settings-base-url = मूळ URL
settings-api-key = API किल्ल
settings-test-connection = कनेक्शन तपासात
settings-testing = कनेक्शन तपासतात...
settings-test-done = पूर्ण जालें
settings-test-failed = अपयश आयलें
settings-connection-ok = कनेक्शन यशस्वी जालें. उपलब्ध मॉडेल: { $count }
settings-connection-error = त्रुटी: { $reason }
settings-api-key-from-env = पर्यावरण चल { $name } वापरतात
settings-api-key-save = सिस्टम कीरिंगांत सांबाळात
settings-api-key-forget = सिस्टम कीरिंगांतल्यान काडात
settings-api-key-stored = सिस्टम कीरिंगांत सांबाळ्ळें
settings-model = मॉडेल
settings-provider-local-whisper = थळावो Whisper (किल्ल जाय ना)
settings-save = सेटिंग्स सांबाळात
settings-hint = थळावो Whisper वापरपाक पत्तो रिकामो दवरात.
status-settings-saved = सेटिंग्स सांबाळ्ळ्यो.
status-line-count = { $count ->
    [one] { $count_text } उपशीर्षक ओळ
   *[other] { $count_text } उपशीर्षक ओळ
}
error-missing-key = पयसाच्या पुरवप्याक API किल्ल जाय.
error-settings = सेटिंग्स सांबाळूंक जाल्यो ना: { $error }
error-no-media = खंयचीय मिडिया फायल उगडूंक ना.

media-info = { $file } ची मिडिया माहिती
media-duration = कालावधी: { $duration }
media-no-duration = कालावधी: अज्ञात
media-audio = ऑडियो: { $channels } चॅनेल, { $rate } Hz
media-no-audio = ऑडियो ट्रॅक ना
media-has-video = व्हिडिओ ट्रॅक: आसा
media-no-video = व्हिडिओ ट्रॅक: ना

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. पुरवपी जोडात
settings-section-providers = 2. मांडिल्ले पुरवपी
settings-section-chains = 3. पुरवप्यांची सांखळी
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = विभाग: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } भितर { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = उपलब्ध
settings-add-pending = आदीं आवश्यक फील्ड भरात
# El selector de modelos y su estado.
settings-model-selector = Whisper मॉडेल
settings-model-pending = { $name }: डाउनलोड रावलां
settings-model-downloading-name = { $name }: डाउनलोड जाता... { $percent } %
settings-model-ready = { $name }: वापरपाक तयार
settings-model-delete = मॉडेल { $name } काडात
settings-model-deleted = मॉडेल { $name } काडलो
settings-model-delete-failed = मॉडेल काडूंक जमलो ना: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper मॉडेलां






settings-providers = पुरवपी
settings-provider = पुरवपी
settings-identifier = ओळखपत्र
settings-name = नाव
settings-api-flavour = API बोली
settings-credential-kind = क्रेडेन्शियलचो प्रकार
settings-credential-env = पर्यावरण चल
settings-credential-keyring = सिस्टम कीरिंग
settings-credential-none = कांय ना (स्थानिक सेवा)
settings-credential-name = चल वा कीरिंग नोंदीचें नाव
settings-credential-missing = क्रेडेन्शियलाचें नाव सोडलां.
settings-capabilities = क्षमता
settings-add-provider = पुरवपी जोडात
settings-edit = संपादन करात
settings-remove = काडात
settings-remove-confirm = पुरवपी { $name } काडचो?
settings-cancel = रद्द करात
settings-remove-yes = हय, काडात
settings-remove-no = न्हय
settings-move-up = वयर व्हरात
settings-move-down = सकयल व्हरात
settings-add-to-chain = सांखळेक जोडात
settings-no-chain = सांखळ ना: अजून कोणूच सेवा दिना
settings-ready = तयार
settings-unavailable = उपलब्ध ना: { $reason }
settings-status = सेटिंग्सची स्थिती
settings-saved = सेटिंग्स सांबाळ्ळ्यो.
settings-provider-saved = पुरवपी सांबाळ्ळो.
settings-provider-removed = पुरवपी काडलो.
settings-done = जालें.
# ── Componentes locales ────────────────────
settings-local-components = स्थानिक भाग
settings-local-intro = ह्या पानावरील सगळें तुमच्या स्वताच्या फोल्डरांत डाउनलोड जाता. सिस्टमांत कांयय इन्स्टॉल जायना.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ऑडिओ आनी व्हिडिओ प्रक्रिया करपाक FFmpeg जाय. तें नासताना ॲप्लिकेशन व्हिडिओ फायलींचें लेखन करूंक शकना.
settings-ffmpeg-install = FFmpeg तपासात वा इन्स्टॉल करात
settings-ffmpeg-installed = { $path } त इन्स्टॉल केलां
settings-ffmpeg-missing = सापडलें ना
settings-ffmpeg-downloading = डाउनलोड जाता...
settings-ffmpeg-progress = डाउनलोड जाता: { $percent } %
settings-ffmpeg-unpacking = उक्तावप जाता...
settings-whisper-engine = Whisper इंजिन
settings-whisper-path = एक्झिक्युटेबलाचो मार्ग
settings-whisper-browse = ब्राउझ करात...
settings-whisper-help = इंजिन आस्पाव ना. whisper.cpp तुमच्या वितरणाच्या पॅकेजांतल्यान वा ताच्या रिलीज पानारल्यान इन्स्टॉल करात, उपरांत हांगा एक्झिक्युटेबल निवडात.
settings-models = GGML मॉडेलां
settings-model-download = डाउनलोड करात
settings-model-cached = कॅशांत आसा
settings-model-downloading = डाउनलोड जाता...
settings-discovery-started = मॉडेल क्षमता सोदून काडप...
settings-discovery-done = { $models } मॉडेल, पुष्टी केल्ली क्षमता आशिल्ली { $confirmed }.
settings-discovery-failed = पुरवणदारान जतनाय घेतली, पूण ताची क्षमता सोदून काडूंक मेळ्ळी ना: { $reason }
settings-discovery-no-key = पुरवणदारान जतनाय घेतला. ताचीं क्षमता सोदून काडपाक कळ ना.
settings-chain-title = कुशळटाये प्रमाण साखळीचें आदर्श
settings-chain-capability = कौशल्य
settings-chain-capability-name = साखळी कुशळटाय
settings-chain-add = { $capability } साखळींत एक मॉडेल जोडचें
settings-chain-add-empty = हे कुशळटाये खातीर कसलेच मॉडेल सोदून काडले नात. Ctrl+1 त पुरवणदार संरचीत करात.
settings-chain-empty = { $capability } साखळींत अजून मॉडेल ना.
settings-chain-row = { $model } — { $provider } हें नांव
settings-chain-up = { $provider } चें { $model } वयर व्हरचें, प्राधान्य { $position }
settings-chain-down = { $provider } च्या { $model } सकयल व्हरचें, प्राधान्य { $position }
settings-chain-remove = साखळींतल्यान { $provider } चो { $model } काडून उडोवचो
settings-chain-capability-changed = कुशळटाय: { $capability }
settings-chain-model-added = { $model } हें { $capability } साखळींत जोडलां
settings-chain-model-removed = { $model } साखळींतल्यान काडून उडयलो
settings-chain-default-model = म
settings-provider-added-cleared = पुरवणदार { $id } जोडला. फॉर्म क्लियर जालो.
settings-chain-list-name = { $capability } साखळींतले मॉडेल
settings-chain-row-accessible = मॉडेल { $model }, पुरवणदार { $provider }, प्राधान्य { $position }
settings-saved-reloaded = जतनाय घेतल्या. सेवा पयलींच नवी संरचना (पुनरावलोकन { $revision }) वापरता.
settings-saved-without-service = जतनाय घेतल्या. सेवा चलना; तो सुरू जातकच ही संरचना वापरतलो.
settings-saved-not-applied = जतनाय केला, पूण सेवा लागू करूंक ना: { $reason }
settings-chain-add-complete = हें करपाक शकता अशें दरेक सोदून काडिल्लें मॉडेल पयलींच साखळींत आसा. तो बदलपाक एक काडून उडोवचो.
transcribe-dialog-title = माध्यमांची प्रतिलिपी करची
transcribe-dialog-language = ऑडियो भास
transcribe-action = प्रतिलिपीत करप
cancel = रद्द
settings-api-key-add = की जोडची
settings-api-key-manage = की वेवस्थापन करप
settings-api-key-create = निर्माण करचें
settings-api-key-replace = बदलचें
settings-api-key-close = धांपप
settings-api-key-dialog-title = एपीआय की
settings-api-key-target-env = वातावरण चडांत चड { $name } तयार जातलो
settings-api-key-target-store = तो प्रणाली स्टोरांत { $name } म्हणून जतनाय घेतले
settings-api-key-present = { $where } हातूंत पयलींच कळ आसा
settings-api-key-absent = { $where } हातूंत कळ ना
settings-api-key-needs-name = पयलीं प्रमाणपत्राक नांव दिवचें
settings-api-key-deleted = की काडून उडयली
settings-api-key-restart = सेवा परतून सुरू करात म्हणजे ती दिसता
settings-api-key-not-needed = हो पुरवणदार कळ वापरना
