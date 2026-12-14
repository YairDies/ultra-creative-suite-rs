# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Armenian (hy).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El armenio tiene one/other, pero tras un numeral el sustantivo queda en singular, así que las
# dos ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan los
# mismos mensajes.

app-name = Ultra Captions
app-description = Մատչելի ենթագրերի խմբագրիչ, որը միացնում է ավտոմատ արտագրումը տեղական Whisper-ով և ժամանակների սահմանումը ստեղնաշարից։ Ultra մատչելի ծրագրերի ընտանիքի մաս։

status-ready = Պատրաստ է։
status-loaded = Բեռնված է՝ { $file }
status-mark-start = Սկիզբը նշված է { $time }-ին։
status-mark-snapped = Կտրվածքը տեղափոխվել է ամենամոտ բառին՝ { $time }
status-mark-snapped-start = Սկիզբը նշված է { $time }-ից (բառի եզր)
status-mark-snapped-end = Վերջը նշված է { $time } (բառի եզր)
status-word-no-fallback = Բառերի մակարդակով տառադարձումը չունի արտաքին պահուստ։ Եթե Groq-ը հասանելի չէ, տառադարձումը կկատարվի առանց բառերի ժամանակների։
status-mark-end = Վերջը նշված է { $time }-ին։
status-transcribing = Տառադարձում. դա կարող է որոշ ժամանակ տևել ավելի երկար ֆայլերի համար...
status-transcription-failed = Արտագրումը ձախողվեց՝ { $error }

status-transcription-done = { $count ->
    [one] Արտագրումն ավարտված է՝ { $count_text } տող։ Ստուգեք ժամանակները և անհրաժեշտության դեպքում ուղղեք։
   *[other] Արտագրումն ավարտված է՝ { $count_text } տող։ Ստուգեք ժամանակները և անհրաժեշտության դեպքում ուղղեք։
}

status-imported = { $count ->
    [one] { $file } ֆայլից ներմուծվել է { $count_text } տող։
   *[other] { $file } ֆայլից ներմուծվել է { $count_text } տող։
}

status-exported = { $count ->
    [one] { $file } ֆայլ արտահանվել է { $count_text } տող։
   *[other] { $file } ֆայլ արտահանվել է { $count_text } տող։
}

status-exported-without-words = Բառի մակարդակի նշանները չեն պահպանվում { $format } ձևաչափով:



error-whisper-not-found = Whisper-ը չի գտնվել։ Տեղադրեք այսպես՝ pip install openai-whisper (անհրաժեշտ են Python և ffmpeg)։
error-whisper-start = Whisper-ի գործընթացը չհաջողվեց սկսել։
error-whisper-no-output = Whisper-ն ավարտվեց, բայց .srt ֆայլ չստեղծվեց։
error-open-media = Ֆայլը չհաջողվեց բացել՝ { $error }

toolbar-open-media = Բացել մեդիա…
toolbar-open-media-help = Բացել մեդիա ֆայլ
toolbar-transcribe = Տառադարձեք լրատվամիջոցները
toolbar-transcribe-help = Տառադարձեք մեդիա ֆայլը
toolbar-import-subtitles = Ներմուծել ենթագրեր
toolbar-import-subtitles-help = Ներմուծեք ենթագրերի ֆայլ
toolbar-export-subtitles = Արտահանել ենթագրեր
toolbar-export-subtitles-help = Արտահանել ենթագրերը ֆայլ
toolbar-new-line = Նոր տող (Ctrl+N)
toolbar-new-line-help = Ավելացնել նոր ենթագրի տող
toolbar-delete-line = Ջնջել տողը
toolbar-delete-line-help = Ջնջել ընտրված ենթագրի տողը

list-captions = Ենթագրերի տողեր
column-start = Սկիզբ
column-end = Վերջ
column-text = Տեքստ

caption-row-label = { $number } { $total }-ից՝ { $start }-ից { $end }՝ { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Դատարկ գիծ
list-line-shortened = { $text }…

words-show = Ցույց տալ բառերը
words-hide = Թաքցնել բառերը
words-count = { $count } բառեր
words-line = { $text } ({ $start }–{ $end })
words-announce = Տողային բառեր { $number }՝ { $words }
words-hidden = Բառեր թաքնված
words-none = Այս տողը բառեր չունի։

frame-label = Տեսանյութի շրջանակ
frame-label-state = { $label }: { $state }
frame-previous = Նախորդ շրջանակը
frame-next = Հաջորդ շրջանակը
frame-position = Շրջանակ { $number }, { $time }
frame-playing = Տեսանյութը խաղում է
frame-paused = Տեսանյութը դադարեցված է { $time }-ում

timeline-label = Նվագարկման դիրքը
timeline-position = { $position } { $duration }-ից
timeline-position-only = Պաշտոն { $position }

frame-describe = Նկարագրեք շրջանակը
frame-description = Շրջանակ { $time }-ում՝ { $description }
frame-no-vision = Տեսողության մատակարար չկա կազմաձևված:
status-describing = Նկարագրելով շրջանակը...

detail-selected-line = Ընտրված տող
detail-text-label = Տեքստ՝
detail-text-help = Ընտրված տողի ենթագրի տեքստը
detail-start-label = Սկիզբ՝
detail-end-label = Վերջ՝

mark-start = Նշել սկիզբը ընթացիկ դիրքում ( [ )
mark-start-help = Նշել սկզբի ժամանակը ընթացիկ նվագարկման դիրքում
mark-end = Նշել վերջը ընթացիկ դիրքում ( ] )
mark-end-help = Նշել վերջի ժամանակը ընթացիկ նվագարկման դիրքում

play-pause = Նվագարկել / Դադար (Բացատ)
play-pause-help = Նվագարկել կամ դադարեցնել
playback-position = Նվագարկման դիրք

dialog-filter-media = Մեդիա ֆայլեր
dialog-filter-subtitles = Ենթագրերի ֆայլեր
dialog-filter-all = Բոլոր ֆայլերը
dialog-format = Ձևաչափ
dialog-save-as = Պահպանել որպես { $format }

about = Ծրագրի մասին
about-window-title = Ultra Captions-ի մասին
about-close = Փակել «Ծրագրի մասին» պատուհանը
close = Փակել
about-created-by = Ստեղծող՝ Demir Ajvazi
about-version = Տարբերակ 0.1 (վաղ կմախք)
about-description = Մատչելի ենթագրերի խմբագրիչ՝ ավտոմատ արտագրում Whisper-ով և ժամանակների սահմանում ստեղնաշարից։ Ultra մատչելի ծրագրերի ընտանիքի մաս։
about-copyright = © 2026 Demir Ajvazi
about-license = Արտոնագիր՝ GPL-3.0

language-announce = Լեզու՝ { $language }
language-switch = Փոխել ինտերֆեյսը { $language }-ի
status-label = Կարգավիճակ

support-title = Ինչպես աջակցել այս նախագծին
support-open-kofi = Բացել Ko-fi
support-open-sponsors = Բացել GitHub Sponsors
support-copy-account = Պատճենել բանկային հաշվի համարը
support-intro = { $app }-ը անվճար է և կմնա անվճար։ Եթե այն օգնում է ձեզ և դուք ցանկանում եք աջակցել զարգացմանը, կա երեք եղանակ։ Ձեր աջակցությունը գնում է ողջ Ultra ընտանիքին, ոչ միայն այս ծրագրին։
support-kofi = 1. ՔԱՐՏՈՎ KO-FI-ՈՒՄ (հաշիվ պետք չէ — ամենահեշտը)
    https://ko-fi.com/ultracreativesuite
    Սեղմեք Բացել Ko-fi, մուտքագրեք գումարը, սեղմեք Donate և վճարեք ձեր քարտով (Visa կամ Mastercard, կրեդիտ կամ դեբիտ) կամ PayPal-ով։ Հաշիվ պետք չէ։
support-sponsors = 2. GITHUB SPONSORS (ամսական կամ մեկանգամյա)
    https://github.com/sponsors/demirajvazi10-max
    Նրանց համար, ովքեր ունեն GitHub հաշիվ (կամ ուզում են բացել — անվճար է)։ Վճարումը սովորական քարտով է, PayPal պետք չէ։ Սեղմեք Բացել GitHub Sponsors, մուտք գործեք, ընտրեք ամսական գումար կամ մեկանգամյա վճարում, լրացրեք քարտի տվյալները և հաստատեք (բանկը կարող է հաստատում պահանջել իր հավելվածում կամ SMS կոդով)։ Ամսական աջակցությունը կարելի է ցանկացած պահի դադարեցնել GitHub-ի կարգավորումներում (Settings > Billing and licensing)։
support-bank = 3. ԲԱՆԿԱՅԻՆ ՓՈԽԱՆՑՈՒՄ ՍԵՐԲԻԱՅԻՑ
    Ստացող՝ Demir Ajvazi
    Հաշիվ՝ 265-0000006185877-28
    Բանկ՝ Raiffeisen banka
    Նպատակ՝ Donation for Ultra apps
    Նախատեսված է ներքին փոխանցումների համար. միջազգային (SWIFT) փոխանցումները հաճախ միջնորդավճարներով ավելի թանկ են, քան փոքր նվիրատվությունը, ուստի արտերկրից Ko-fi-ն ավելի լավ ընտրություն է։
support-thanks = Կարող եք օգնել նաև անվճար՝ պատմեք ծրագրի մասին ուրիշներին, հայտնեք խնդիրների մասին կամ աստղ դրեք նախագծին GitHub-ում։ Շնորհակալություն։
status-account-copied = Հաշվի համարը պատճենված է՝ { $account }

settings-title = AI մատակարարներ
settings-base-url = Հիմնական URL
settings-api-key = API բանալի
settings-test-connection = Կապի ստուգում
settings-testing = Ընթանում է կապի ստուգում...
settings-test-done = Ավարտվեց
settings-test-failed = Չհաջողվեց
settings-connection-ok = Կապը հաջողվեց։ Հասանելի մոդելներ՝ { $count }
settings-connection-error = Սխալ՝ { $reason }
settings-api-key-from-env = Օգտագործվում է միջավայրի փոփոխականը՝ { $name }
settings-api-key-save = Պահել համակարգի բանալիների հավաքածուում
settings-api-key-forget = Հեռացնել համակարգի բանալիների հավաքածուից
settings-api-key-stored = Պահված է համակարգի բանալիների հավաքածուում
settings-model = Մոդել
settings-provider-local-whisper = Տեղական Whisper (բանալի պետք չէ)
settings-save = Պահել կարգավորումները
settings-hint = Թողեք հասցեն դատարկ՝ տեղական Whisper-ն օգտագործելու համար։
status-settings-saved = Կարգավորումները պահված են։
status-line-count = { $count ->
    [one] { $count_text } ենթագրի տող
   *[other] { $count_text } ենթագրի տող
}
error-missing-key = Հեռավոր մատակարարին API բանալի է պետք։
error-settings = Կարգավորումները չհաջողվեց պահել՝ { $error }
error-no-media = Ոչ մի մեդիա ֆայլ բացված չէ։

media-info = { $file }-ի մեդիա տեղեկություններ
media-duration = Տևողություն՝ { $duration }
media-no-duration = Տևողություն՝ անհայտ
media-audio = Ձայն՝ { $channels } ալիք { $rate } Hz-ով
media-no-audio = Ձայնային ուղի չկա
media-has-video = Տեսային ուղի՝ կա
media-no-video = Տեսային ուղի՝ չկա

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ավելացնել մատակարար
settings-section-providers = 2. Կարգավորված մատակարարներ
settings-section-chains = 3. Մատակարարների շղթաներ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Բաժին՝ { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total }-ից { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = հասանելի է
settings-add-pending = նախ լրացրեք պարտադիր դաշտերը
# El selector de modelos y su estado.
settings-model-selector = Whisper մոդել
settings-model-pending = { $name }։ ներբեռնումը սպասման մեջ է
settings-model-downloading-name = { $name }։ ներբեռնվում է... { $percent } %
settings-model-ready = { $name }։ պատրաստ է օգտագործման
settings-model-delete = Հեռացնել { $name } մոդելը
settings-model-deleted = { $name } մոդելը հեռացվել է
settings-model-delete-failed = Չհաջողվեց հեռացնել մոդելը։ { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper մոդելներ






settings-providers = Մատակարարներ
settings-provider = Մատակարար
settings-identifier = Նույնացուցիչ
settings-name = Անվանում
settings-api-flavour = API բարբառ
settings-credential-kind = Հավատարմագրի տեսակ
settings-credential-env = Միջավայրի փոփոխական
settings-credential-keyring = Համակարգի բանալիների հավաքածու
settings-credential-none = Ոչ մեկը (տեղական ծառայություն)
settings-credential-name = Փոփոխականի կամ բանալիների գրառման անվանում
settings-credential-missing = Հավատարմագրի անվանումը բացակայում է։
settings-capabilities = Հնարավորություններ
settings-add-provider = Ավելացնել մատակարար
settings-edit = Խմբագրել
settings-remove = Հեռացնել
settings-remove-confirm = Հեռացնել մատակարարին { $name }?
settings-cancel = Չեղարկել
settings-remove-yes = Այո, հեռացնել
settings-remove-no = Ոչ
settings-move-up = Տեղափոխել վերև
settings-move-down = Տեղափոխել ներքև
settings-add-to-chain = Ավելացնել շղթային
settings-no-chain = Շղթա չկա․ դեռ ոչ ոք չի սպասարկում
settings-ready = Պատրաստ
settings-unavailable = Հասանելի չէ․ { $reason }
settings-status = Կարգավորման վիճակ
settings-saved = Կարգավորումը պահվեց։
settings-provider-saved = Մատակարարը պահվեց։
settings-provider-removed = Մատակարարը հեռացվեց։
settings-done = Պատրաստ է։
# ── Componentes locales ────────────────────
settings-local-components = Տեղական բաղադրիչներ
settings-local-intro = Այս էջի ամեն ինչ ներբեռնվում է ձեր սեփական պանակում։ Համակարգում ոչինչ չի տեղադրվում։
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg-ը անհրաժեշտ է ձայն և տեսանյութ մշակելու համար։ Առանց դրա հավելվածը չի կարող արտագրել տեսանյութի ֆայլերը։
settings-ffmpeg-install = Ստուգել կամ տեղադրել FFmpeg
settings-ffmpeg-installed = Տեղադրված է { $path }
settings-ffmpeg-missing = Չի գտնվել
settings-ffmpeg-downloading = Ներբեռնվում է...
settings-ffmpeg-progress = Ներբեռնվում է․ { $percent } %
settings-ffmpeg-unpacking = Արխիվը բացվում է...
settings-whisper-engine = Whisper շարժիչ
settings-whisper-path = Ճանապարհը դեպի գործարկվող ֆայլ
settings-whisper-browse = Ընտրել...
settings-whisper-help = Շարժիչը ներառված չէ։ Տեղադրեք whisper.cpp-ը ձեր տարածման փաթեթից կամ դրա թողարկումների էջից, ապա ընտրեք գործարկվող ֆայլը այստեղ։
settings-models = GGML մոդելներ
settings-model-download = Ներբեռնել
settings-model-cached = Պահոցում
settings-model-downloading = Ներբեռնվում է...
settings-discovery-started = Մոդելի հնարավորությունների բացահայտում...
settings-discovery-done = { $models } մոդելներ, { $confirmed } հաստատված կարողությամբ:
settings-discovery-failed = Մատակարարը պահվեց, բայց նրա հնարավորությունները չհաջողվեց հայտնաբերել. { $reason }
settings-discovery-no-key = Մատակարարը պահպանված է: Չկա բանալի՝ բացահայտելու նրա հնարավորությունները:
settings-chain-title = Մոդել շղթա ըստ հմտության
settings-chain-capability = Հմտություն
settings-chain-capability-name = Շղթայի հմտություն
settings-chain-add = Ավելացնել մոդել { $capability } շղթային
settings-chain-add-empty = Այս հմտության համար մոդելներ չեն հայտնաբերվել: Կազմաձևեք մատակարարը Ctrl+1-ով:
settings-chain-empty = { $capability } շղթայում դեռ մոդել չկա:
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $model } { $provider }-ից տեղափոխել վերև, առաջնահերթություն { $position }
settings-chain-down = Տեղափոխեք { $model } { $provider }-ից ներքև, առաջնահերթություն { $position }
settings-chain-remove = Հեռացրեք { $model }-ը { $provider }-ից շղթայից
settings-chain-capability-changed = Հմտություն՝ { $capability }
settings-chain-model-added = { $model } ավելացվել է { $capability } շղթային
settings-chain-model-removed = { $model }-ը հանվել է շղթայից
settings-chain-default-model = լ
settings-provider-added-cleared = Ավելացվել է մատակարար { $id }: Ձևը մաքրված է:
settings-chain-list-name = Մոդելներ { $capability } շղթայում
settings-chain-row-accessible = Մոդել { $model }, մատակարար { $provider }, առաջնահերթություն { $position }
settings-saved-reloaded = Պահպանված է: Ծառայությունն արդեն օգտագործում է նոր կոնֆիգուրացիան (վերափոխում { $revision }):
settings-saved-without-service = Պահպանված է: Ծառայությունը չի աշխատում; այն կօգտագործի այս կոնֆիգուրացիան, երբ այն սկսվի:
settings-saved-not-applied = Պահված է, բայց ծառայությունը չի կիրառել այն՝ { $reason }
settings-chain-add-complete = Յուրաքանչյուր հայտնաբերված մոդել, որը կարող է դա անել, արդեն շղթայում է: Հեռացրեք մեկը՝ այն փոխելու համար:
transcribe-dialog-title = Տառադարձեք լրատվամիջոցները
transcribe-dialog-language = Աուդիո լեզու
transcribe-action = Արտագրել
cancel = Չեղարկել
settings-api-key-add = Ավելացնել բանալի
settings-api-key-manage = Կառավարեք բանալին
settings-api-key-create = Ստեղծել
settings-api-key-replace = Փոխարինել
settings-api-key-close = Փակել
settings-api-key-dialog-title = API բանալի
settings-api-key-target-env = Կստեղծվի { $name } շրջակա միջավայրի փոփոխականը
settings-api-key-target-store = Այն կպահվի համակարգի պահեստում որպես { $name }
settings-api-key-present = { $where }-ում արդեն կա բանալի
settings-api-key-absent = { $where }-ում բանալի չկա
settings-api-key-needs-name = Նախ հավատարմագիրը անուն տվեք
settings-api-key-deleted = Բանալին ջնջված է
settings-api-key-restart = Վերագործարկեք ծառայությունը, որպեսզի այն տեսնի
settings-api-key-not-needed = Այս մատակարարը բանալի չի օգտագործում
