# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Kazakh (kk).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El kazajo tiene one/other, pero tras un numeral el sustantivo queda en singular, así que las
# dos ramas dicen lo mismo; se conserva la estructura por coherencia entre idiomas.

app-name = Ultra Captions
app-description = Жергілікті Whisper-мен автоматты транскрипцияны және пернетақтадан уақыт белгілеуді біріктіретін қолжетімді субтитр редакторы. Ultra қолжетімді бағдарламалар отбасының бөлігі.

status-ready = Дайын.
status-loaded = Жүктелді: { $file }
status-mark-start = Басталуы { $time } уақытында белгіленді.
status-mark-snapped = Кесу ең жақын сөзге жылжытылды: { $time }
status-mark-snapped-start = Бастауы { $time } (сөз шеті)
status-mark-snapped-end = Соңы { $time } (сөз шеті) деп белгіленген
status-word-no-fallback = Сөз деңгейіндегі транскрипцияның сыртқы қоры жоқ. Groq қолжетімсіз болса, транскрипция сөз уақыттарынсыз орындалады.
status-mark-end = Аяқталуы { $time } уақытында белгіленді.
status-transcribing = Транскрипциялау — бұл ұзағырақ файлдар үшін біраз уақыт алуы мүмкін...
status-transcription-failed = Транскрипция сәтсіз аяқталды: { $error }

status-transcription-done = { $count ->
    [one] Транскрипция аяқталды: { $count_text } жол. Уақытты тексеріп, қажет болса түзетіңіз.
   *[other] Транскрипция аяқталды: { $count_text } жол. Уақытты тексеріп, қажет болса түзетіңіз.
}

status-imported = { $count ->
    [one] { $file } файлынан { $count_text } жол импортталды.
   *[other] { $file } файлынан { $count_text } жол импортталды.
}

status-exported = { $count ->
    [one] { $file } файлына { $count_text } жол экспортталды.
   *[other] { $file } файлына { $count_text } жол экспортталды.
}

status-exported-without-words = Сөз деңгейіндегі белгілер { $format } пішімінде сақталмайды.



error-whisper-not-found = Whisper табылмады. Оны былай орнатыңыз: pip install openai-whisper (Python және ffmpeg қажет).
error-whisper-start = Whisper процесін бастау мүмкін болмады.
error-whisper-no-output = Whisper аяқталды, бірақ .srt файлы жасалмады.
error-open-media = Файлды ашу мүмкін болмады: { $error }

toolbar-open-media = Медиа ашу...
toolbar-open-media-help = Медиа файлын ашу
toolbar-transcribe = Медиа транскрипциясы
toolbar-transcribe-help = Медиа файлды транскрипциялаңыз
toolbar-import-subtitles = Субтитрлерді импорттау
toolbar-import-subtitles-help = Субтитр файлын импорттау
toolbar-export-subtitles = Субтитрлерді экспорттау
toolbar-export-subtitles-help = Субтитрлерді файлға экспорттаңыз
toolbar-new-line = Жаңа жол (Ctrl+N)
toolbar-new-line-help = Жаңа субтитр жолын қосу
toolbar-delete-line = Жолды жою
toolbar-delete-line-help = Таңдалған субтитр жолын жою

list-captions = Субтитр жолдары
column-start = Басталуы
column-end = Аяқталуы
column-text = Мәтін

caption-row-label = { $number } { $total }: { $start } – { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Бос жол
list-line-shortened = { $text }…

words-show = Сөздерді көрсету
words-hide = Сөздерді жасыру
words-count = { $count } сөздер
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } жолының сөздері: { $words }
words-hidden = Сөздер жасырылды
words-none = Бұл жолда сөз жоқ.

frame-label = Бейне кадр
frame-label-state = { $label }: { $state }
frame-previous = Алдыңғы кадр
frame-next = Келесі кадр
frame-position = жақтауы { $number }, { $time }
frame-playing = Бейне ойнатылып жатыр
frame-paused = Бейне { $time } кезінде кідіртілген

timeline-label = Ойнату орны
timeline-position = { $position } { $duration }
timeline-position-only = { $position } орны

frame-describe = Фреймге сипаттама беріңіз
frame-description = { $time } жақтау: { $description }
frame-no-vision = Ешқандай көру провайдері конфигурацияланбаған.
status-describing = Рамканы сипаттау...

detail-selected-line = Таңдалған жол
detail-text-label = Мәтін:
detail-text-help = Таңдалған жолдың субтитр мәтіні
detail-start-label = Басталуы:
detail-end-label = Аяқталуы:

mark-start = Ағымдағы позицияда басталуды белгілеу ( [ )
mark-start-help = Ағымдағы ойнату позициясында басталу уақытын белгілеу
mark-end = Ағымдағы позицияда аяқталуды белгілеу ( ] )
mark-end-help = Ағымдағы ойнату позициясында аяқталу уақытын белгілеу

play-pause = Ойнату / Кідірту (Бос орын)
play-pause-help = Ойнату немесе кідірту
playback-position = Ойнату позициясы

dialog-filter-media = Медиа файлдар
dialog-filter-subtitles = Субтитр файлдары
dialog-filter-all = Барлық файлдар
dialog-format = Формат
dialog-save-as = { $format } ретінде сақтаңыз

about = Бағдарлама туралы
about-window-title = Ultra Captions туралы
about-close = «Бағдарлама туралы» терезесін жабу
close = Жабу
about-created-by = Жасаған: Demir Ajvazi
about-version = Нұсқа 0.1 (ерте қаңқа)
about-description = Қолжетімді субтитр редакторы: Whisper-мен автоматты транскрипция және пернетақтадан уақыт белгілеу. Ultra қолжетімді бағдарламалар отбасының бөлігі.
about-copyright = © 2026 Demir Ajvazi
about-license = Лицензия: GPL-3.0

language-announce = Тіл: { $language }
language-switch = Интерфейсті { $language } тіліне ауыстыру
status-label = Күйі

support-title = Бұл жобаны қалай қолдауға болады
support-open-kofi = Ko-fi ашу
support-open-sponsors = GitHub Sponsors ашу
support-copy-account = Банк шот нөмірін көшіру
support-intro = { $app } тегін және тегін болып қалады. Егер ол сізге көмектессе және дамуды қолдағыңыз келсе, үш жол бар. Қолдауыңыз бүкіл Ultra отбасына барады, тек осы бағдарламаға емес.
support-kofi = 1. KO-FI-ДА КАРТАМЕН (аккаунт қажет емес — ең оңайы)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ашу түймесін басыңыз, соманы жазыңыз, Donate түймесін басыңыз және картаңызбен (Visa немесе Mastercard, кредит немесе дебет) немесе PayPal арқылы төлеңіз. Аккаунт қажет емес.
support-sponsors = 2. GITHUB SPONSORS (ай сайын немесе бір рет)
    https://github.com/sponsors/demirajvazi10-max
    GitHub аккаунты барларға (немесе ашқысы келетіндерге — тегін). Төлем кәдімгі картамен, PayPal қажет емес. GitHub Sponsors ашу түймесін басыңыз, кіріңіз, айлық соманы немесе біржолғы төлемді таңдаңыз, карта деректерін енгізіп, растаңыз (банкіңіз қолданбасында немесе SMS кодымен растауды сұрауы мүмкін). Айлық қолдауды GitHub параметрлерінде кез келген уақытта тоқтатуға болады (Settings > Billing and licensing).
support-bank = 3. СЕРБИЯДАН БАНК АУДАРЫМЫ
    Алушы: Demir Ajvazi
    Шот: 265-0000006185877-28
    Банк: Raiffeisen banka
    Мақсаты: Donation for Ultra apps
    Ішкі аударымдарға арналған; халықаралық (SWIFT) аударымдар комиссияда шағын қайырымдылықтан қымбат түседі, сондықтан шетелден Ko-fi жақсырақ.
support-thanks = Тегін де көмектесе аласыз: бағдарлама туралы басқаларға айтыңыз, мәселелерді хабарлаңыз немесе GitHub-та жобаға жұлдыз қойыңыз. Рахмет!
status-account-copied = Шот нөмірі көшірілді: { $account }

settings-title = AI жеткізушілері
settings-base-url = Негізгі URL
settings-api-key = API кілті
settings-test-connection = Қосылымды тексеру
settings-testing = Қосылым тексерілуде...
settings-test-done = Дайын
settings-test-failed = Сәтсіз
settings-connection-ok = Қосылым сәтті. Қолжетімді модельдер: { $count }
settings-connection-error = Қате: { $reason }
settings-api-key-from-env = { $name } орта айнымалысы пайдаланылады
settings-api-key-save = Жүйелік кілт сақинасына сақтау
settings-api-key-forget = Жүйелік кілт сақинасынан жою
settings-api-key-stored = Жүйелік кілт сақинасында сақталды
settings-model = Модель
settings-provider-local-whisper = Жергілікті Whisper (кілт қажет емес)
settings-save = Параметрлерді сақтау
settings-hint = Жергілікті Whisper пайдалану үшін мекенжайды бос қалдырыңыз.
status-settings-saved = Параметрлер сақталды.
status-line-count = { $count ->
    [one] { $count_text } субтитр жолы
   *[other] { $count_text } субтитр жолы
}
error-missing-key = Қашықтағы жеткізушіге API кілті қажет.
error-settings = Параметрлерді сақтау мүмкін болмады: { $error }
error-no-media = Ешбір медиа файл ашылмаған.

media-info = { $file } медиа ақпараты
media-duration = Ұзақтығы: { $duration }
media-no-duration = Ұзақтығы: белгісіз
media-audio = Дыбыс: { $rate } Hz кезінде { $channels } арна
media-no-audio = Дыбыс жолы жоқ
media-has-video = Бейне жол: бар
media-no-video = Бейне жол: жоқ

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Жеткізуші қосу
settings-section-providers = 2. Реттелген жеткізушілер
settings-section-chains = 3. Жеткізуші тізбектері
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Бөлім: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = қолжетімді
settings-add-pending = алдымен міндетті өрістерді толтырыңыз
# El selector de modelos y su estado.
settings-model-selector = Whisper моделі
settings-model-pending = { $name }: жүктеуді күтуде
settings-model-downloading-name = { $name }: жүктелуде... { $percent } %
settings-model-ready = { $name }: пайдалануға дайын
settings-model-delete = { $name } моделін жою
settings-model-deleted = { $name } моделі жойылды
settings-model-delete-failed = Модельді жою мүмкін болмады: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper модельдері






settings-providers = Жеткізушілер
settings-provider = Жеткізуші
settings-identifier = Идентификатор
settings-name = Атауы
settings-api-flavour = API диалекті
settings-credential-kind = Тіркелгі деректерінің түрі
settings-credential-env = Орта айнымалысы
settings-credential-keyring = Жүйелік кілт сақинасы
settings-credential-none = Жоқ (жергілікті қызмет)
settings-credential-name = Айнымалының немесе кілт сақинасы жазбасының атауы
settings-credential-missing = Тіркелгі деректерінің атауы жоқ.
settings-capabilities = Мүмкіндіктер
settings-add-provider = Жеткізуші қосу
settings-edit = Өңдеу
settings-remove = Жою
settings-remove-confirm = { $name } жеткізушісін жою керек пе?
settings-cancel = Болдырмау
settings-remove-yes = Иә, жою
settings-remove-no = Жоқ
settings-move-up = Жоғары жылжыту
settings-move-down = Төмен жылжыту
settings-add-to-chain = Тізбекке қосу
settings-no-chain = Тізбек жоқ: әзірге ешкім қызмет көрсетпейді
settings-ready = Дайын
settings-unavailable = Қолжетімсіз: { $reason }
settings-status = Параметрлер күйі
settings-saved = Параметрлер сақталды.
settings-provider-saved = Жеткізуші сақталды.
settings-provider-removed = Жеткізуші жойылды.
settings-done = Дайын.
# ── Componentes locales ────────────────────
settings-local-components = Жергілікті компоненттер
settings-local-intro = Бұл беттегінің бәрі сіздің жеке қалтаңызға жүктеледі. Жүйеге ештеңе орнатылмайды.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Дыбыс пен бейнені өңдеу үшін FFmpeg қажет. Онсыз қолданба бейне файлдарын мәтінге көшіре алмайды.
settings-ffmpeg-install = FFmpeg-ті тексеру немесе орнату
settings-ffmpeg-installed = { $path } ішіне орнатылды
settings-ffmpeg-missing = Табылмады
settings-ffmpeg-downloading = Жүктелуде...
settings-ffmpeg-progress = Жүктелуде: { $percent } %
settings-ffmpeg-unpacking = Ашылуда...
settings-whisper-engine = Whisper қозғалтқышы
settings-whisper-path = Орындалатын файлға жол
settings-whisper-browse = Шолу...
settings-whisper-help = Қозғалтқыш қосылмаған. whisper.cpp-ны таратылымыңыздың пакетінен немесе оның шығарылымдар бетінен орнатып, орындалатын файлды осында таңдаңыз.
settings-models = GGML модельдері
settings-model-download = Жүктеу
settings-model-cached = Кэште
settings-model-downloading = Жүктелуде...
settings-discovery-started = Үлгі мүмкіндіктерін ашу...
settings-discovery-done = { $models } үлгілері, расталған мүмкіндігі бар { $confirmed }.
settings-discovery-failed = Провайдер сақталды, бірақ оның мүмкіндіктерін табу мүмкін болмады: { $reason }
settings-discovery-no-key = Провайдер сақталды. Оның мүмкіндіктерін ашудың кілті жоқ.
settings-chain-title = Шеберлік бойынша тізбекті модельдеу
settings-chain-capability = Шеберлік
settings-chain-capability-name = Тізбек дағдысы
settings-chain-add = { $capability } тізбегіне үлгі қосыңыз
settings-chain-add-empty = Бұл дағдыға арналған үлгілер табылмады. Провайдерді Ctrl+1 арқылы конфигурациялаңыз.
settings-chain-empty = { $capability } тізбегінде әлі ешқандай модель жоқ.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $model } { $provider } жоғары, { $position } басымдылығы
settings-chain-down = { $model } { $provider } төмен жылжытыңыз, { $position } басымдылығы
settings-chain-remove = { $provider } { $model } тізбектен алып тастаңыз
settings-chain-capability-changed = Дағды: { $capability }
settings-chain-model-added = { $model } { $capability } тізбегіне қосылды
settings-chain-model-removed = { $model } тізбектен жойылды
settings-chain-default-model = ә
settings-provider-added-cleared = { $id } провайдері қосылды. Пішін тазартылды.
settings-chain-row-accessible = Үлгі { $model }, провайдер { $provider }, басымдық { $position }
settings-chain-list-name = { $capability } тізбегіндегі үлгілер
settings-saved-reloaded = Сақталды. Қызмет жаңа конфигурацияны ({ $revision } ревизиясы) пайдаланып жатыр.
settings-saved-without-service = Сақталды. Қызмет жұмыс істемейді; ол іске қосылғанда осы конфигурацияны пайдаланады.
settings-saved-not-applied = Сақталды, бірақ қызмет оны қолданбады: { $reason }
settings-chain-add-complete = Мұны істей алатын әрбір табылған модель қазірдің өзінде тізбекте. Оны өзгерту үшін біреуін алып тастаңыз.
transcribe-dialog-title = Бұқаралық ақпарат құралдарын транскрипциялау
transcribe-dialog-language = Аудио тілі
transcribe-action = Транскрипциялау
cancel = Болдырмау
settings-api-key-add = Кілтті қосыңыз
settings-api-key-manage = Кілтті басқару
settings-api-key-create = Жасау
settings-api-key-replace = Ауыстыру
settings-api-key-close = Жабу
settings-api-key-dialog-title = API кілті
settings-api-key-target-env = { $name } орта айнымалысы жасалады
settings-api-key-target-store = Ол жүйелік дүкенде { $name } ретінде сақталады
settings-api-key-present = { $where } ішінде кілт әлдеқашан бар
settings-api-key-absent = { $where } ішінде кілт жоқ
settings-api-key-needs-name = Алдымен тіркелгі деректеріне атау беріңіз
settings-api-key-deleted = Кілт жойылды
settings-api-key-restart = Қызметті көру үшін оны қайта іске қосыңыз
settings-api-key-not-needed = Бұл провайдер кілтті пайдаланбайды
