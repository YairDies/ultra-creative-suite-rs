# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Tatar (tt).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El tártaro tiene one/other, pero tras un numeral el sustantivo queda en singular, así que las
# dos ramas dicen lo mismo; se conserva la estructura por coherencia entre idiomas.

app-name = Ultra Captions
app-description = Керү мөмкинлеге булган субтитр редакторы: җирле Whisper белән автоматик транскрипцияне һәм клавиатурадан вакыт билгеләүне берләштерә. Ultra керү мөмкинлеге булган программалар гаиләсенең бер өлеше.

status-ready = Әзер.
status-loaded = Йөкләнде: { $file }
status-mark-start = { $time } вакытында башлангыч билгеләнде.
status-mark-snapped = Кыю иң якын сүзгә күчерелде: { $time }
status-mark-snapped-start = { $time } белән билгеләнгән башлау (сүз кыры)
status-mark-snapped-end = Ахыры { $time } белән билгеләнгән (сүз кыры)
status-word-no-fallback = Сүз дәрәҗәсендәге транскрипциянең тышкы запасы юк. Groq мөмкин булмаса, транскрипция сүз вакытларыннан башка башкарыла.
status-mark-end = { $time } вакытында ахыр билгеләнде.
status-transcribing = Транскрипция - бу озын файллар өчен бераз вакыт алырга мөмкин ...
status-transcription-failed = Транскрипция уңышсыз тәмамланды: { $error }

status-transcription-done = { $count ->
    [one] Транскрипция тәмамланды: { $count_text } юл. Вакытларны тикшерегез, кирәк булса төзәтегез.
   *[other] Транскрипция тәмамланды: { $count_text } юл. Вакытларны тикшерегез, кирәк булса төзәтегез.
}

status-imported = { $count ->
    [one] { $file } файлыннан { $count_text } юл импортланды.
   *[other] { $file } файлыннан { $count_text } юл импортланды.
}

status-exported = { $count ->
    [one] { $file } файлына { $count_text } юл экспортланды.
   *[other] { $file } файлына { $count_text } юл экспортланды.
}

status-exported-without-words = Сүз дәрәҗәсендәге билгеләр { $format } форматында сакланмый.



error-whisper-not-found = Whisper табылмады. Аны болай урнаштырыгыз: pip install openai-whisper (Python һәм ffmpeg кирәк).
error-whisper-start = Whisper процессы эшли башламады.
error-whisper-no-output = Whisper тәмамланды, ләкин .srt файлы ясалмады.
error-open-media = Файлны ачарга мөмкин булмады: { $error }

toolbar-open-media = Медиа ачу...
toolbar-open-media-help = Медиа файлын ачу
toolbar-transcribe = Медиа транскрипциясе
toolbar-transcribe-help = Медиа файлны транскрипцияләгез
toolbar-import-subtitles = Субтитрларны импортлау
toolbar-import-subtitles-help = Субтитр файлын импортлау
toolbar-export-subtitles = Субтитрларны экспортлау
toolbar-export-subtitles-help = Субтитрларны файлга экспортлагыз
toolbar-new-line = Яңа юл (Ctrl+N)
toolbar-new-line-help = Яңа субтитр юлы өстәү
toolbar-delete-line = Юлны бетерү
toolbar-delete-line-help = Сайланган субтитр юлын бетерү

list-captions = Субтитр юллары
column-start = Башлангыч
column-end = Ахыр
column-text = Текст

caption-row-label = { $number } { $total }: { $start } - { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Буш сызык
list-line-shortened = { $text }…

words-show = Сүзләр күрсәт
words-hide = Сүзләрне яшер
words-count = { $count } сүзләре
words-line = { $text } ({ $start } - { $end })
words-announce = { $number } сызыгы сүзләре: { $words }
words-hidden = Яшерен сүзләр
words-none = Бу юлда сүз юк.

frame-label = Видео каркасы
frame-label-state = { $label }: { $state }
frame-previous = Алдагы рам
frame-next = Киләсе рам
frame-position = Рамка { $number }, { $time }
frame-playing = Видео уйный
frame-paused = Видео { $time } паузасында

timeline-label = Уйнау позициясе
timeline-position = { $duration }ның { $position }
timeline-position-only = { $position } позициясе

frame-describe = Рамны сурәтләгез
frame-description = { $time } рамкасы: { $description }
frame-no-vision = Күрү провайдеры конфигурацияләнмәгән.
status-describing = Рамны сурәтләү ...

detail-selected-line = Сайланган юл
detail-text-label = Текст:
detail-text-help = Сайланган юлның субтитр тексты
detail-start-label = Башлангыч:
detail-end-label = Ахыр:

mark-start = Агымдагы урында башлангычны билгеләү ( [ )
mark-start-help = Агымдагы уйнату урынында башлангыч вакытны билгеләү
mark-end = Агымдагы урында ахырны билгеләү ( ] )
mark-end-help = Агымдагы уйнату урынында ахыр вакытны билгеләү

play-pause = Уйнату / Туктату (Буш урын)
play-pause-help = Уйнату яки туктату
playback-position = Уйнату урыны

dialog-filter-media = Медиа файллар
dialog-filter-subtitles = Субтитр файллары
dialog-filter-all = Барлык файллар
dialog-format = Формат
dialog-save-as = { $format } итеп саклагыз

about = Программа турында
about-window-title = Ultra Captions турында
about-close = «Программа турында» тәрәзәсен ябу
close = Ябу
about-created-by = Ясаучы: Demir Ajvazi
about-version = Версия 0.1 (иртә нигез)
about-description = Керү мөмкинлеге булган субтитр редакторы: Whisper белән автоматик транскрипция һәм клавиатурадан вакыт билгеләү. Ultra керү мөмкинлеге булган программалар гаиләсенең бер өлеше.
about-copyright = © 2026 Demir Ajvazi
about-license = Лицензия: GPL-3.0

language-announce = Тел: { $language }
language-switch = Интерфейсны { $language } теленә күчерү
status-label = Хәл

support-title = Бу проектны ничек якларга
support-open-kofi = Ko-fi ачу
support-open-sponsors = GitHub Sponsors ачу
support-copy-account = Банк счеты номерын күчерү
support-intro = { $app } бушлай һәм бушлай булып калачак. Ул сезгә ярдәм итсә һәм сез үсешне якларга теләсәгез, өч юл бар. Ярдәмегез бөтен Ultra гаиләсенә китә, бары тик бу программага гына түгел.
support-kofi = 1. KO-FI ДА КАРТА БЕЛӘН (аккаунт кирәкми — иң җиңеле)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ачу төймәсен басыгыз, сумманы языгыз, Donate төймәсен басыгыз һәм картагыз белән (Visa яки Mastercard, кредит яки дебет) яки PayPal аша түләгез. Аккаунт кирәкми.
support-sponsors = 2. GITHUB SPONSORS (ай саен яки бер тапкыр)
    https://github.com/sponsors/demirajvazi10-max
    GitHub аккаунты булганнарга (яки ачарга теләүчеләргә — бушлай). Түләү гадәти карта белән, PayPal кирәкми. GitHub Sponsors ачу төймәсен басыгыз, керегез, айлык сумманы яки бер тапкыр түләүне сайлагыз, карта мәгълүматларын кертегез һәм раслагыз (банкыгыз кушымтасында яки SMS коды белән раслау сорарга мөмкин). Айлык ярдәмне GitHub көйләүләрендә теләсә кайчан туктатырга мөмкин (Settings > Billing and licensing).
support-bank = 3. СЕРБИЯДӘН БАНК КҮЧЕРЕМЕ
    Алучы: Demir Ajvazi
    Счет: 265-0000006185877-28
    Банк: Raiffeisen banka
    Максат: Donation for Ultra apps
    Эчке күчермәләр өчен; халыкара (SWIFT) күчермәләрдә комиссия кечкенә иганәдән кыйммәтрәк төшә, шуңа күрә чит илләрдән Ko-fi яхшырак.
support-thanks = Бушлай да ярдәм итә аласыз: программа турында башкаларга сөйләгез, проблемалар турында хәбәр итегез яки GitHub та проекткa йолдыз куегыз. Рәхмәт!
status-account-copied = Счет номеры күчерелде: { $account }

settings-title = AI тәэмин итүчеләр
settings-base-url = Нигез URL
settings-api-key = API ачкычы
settings-test-connection = Элемтәне тикшерү
settings-testing = Элемтә тикшерелә...
settings-test-done = Тәмамланды
settings-test-failed = Уңышсыз
settings-connection-ok = Элемтә уңышлы. Мөмкин булган модельләр: { $count }
settings-connection-error = Хата: { $reason }
settings-api-key-from-env = { $name } тирәлек үзгәрүчәне кулланыла
settings-api-key-save = Системаның ачкыч боҗрасына саклау
settings-api-key-forget = Системаның ачкыч боҗрасыннан бетерү
settings-api-key-stored = Системаның ачкыч боҗрасына сакланды
settings-model = Модель
settings-provider-local-whisper = Җирле Whisper (ачкыч кирәкми)
settings-save = Көйләүләрне саклау
settings-hint = Җирле Whisper куллану өчен адресны буш калдырыгыз.
status-settings-saved = Көйләүләр сакланды.
status-line-count = { $count ->
    [one] { $count_text } субтитр юлы
   *[other] { $count_text } субтитр юлы
}
error-missing-key = Ерак тәэмин итүчегә API ачкычы кирәк.
error-settings = Көйләүләрне саклап булмады: { $error }
error-no-media = Бернинди медиа файл ачылмаган.

media-info = { $file } медиа мәгълүматы
media-duration = Дәвамлылык: { $duration }
media-no-duration = Дәвамлылык: билгесез
media-audio = Аудио: { $rate } Hz да { $channels } канал
media-no-audio = Аудио юл юк
media-has-video = Видео юл: бар
media-no-video = Видео юл: юк

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Тәэмин итүче өстәү
settings-section-providers = 2. Көйләнгән тәэмин итүчеләр
settings-section-chains = 3. Тәэмин итүчеләр чылбырлары
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Бүлек: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } эченнән { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = мөмкин
settings-add-pending = башта мәҗбүри кырларны тутырыгыз
# El selector de modelos y su estado.
settings-model-selector = Whisper моделе
settings-model-pending = { $name }: йөкләү көтелә
settings-model-downloading-name = { $name }: йөкләнә... { $percent } %
settings-model-ready = { $name }: кулланырга әзер
settings-model-delete = { $name } моделен бетерү
settings-model-deleted = { $name } моделе бетерелде
settings-model-delete-failed = Модельне бетерә алмадык: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper модельләре






settings-providers = Тәэмин итүчеләр
settings-provider = Тәэмин итүче
settings-identifier = Идентификатор
settings-name = Исем
settings-api-flavour = API диалекты
settings-credential-kind = Хисап язмасы мәгълүматлары төре
settings-credential-env = Мохит үзгәрүчәне
settings-credential-keyring = Системаның ачкыч боҗрасы
settings-credential-none = Юк (локал хезмәт)
settings-credential-name = Үзгәрүчәнең яки ачкыч боҗрасы язмасының исеме
settings-credential-missing = Хисап язмасы мәгълүматларының исеме юк.
settings-capabilities = Мөмкинлекләр
settings-add-provider = Тәэмин итүче өстәү
settings-edit = Үзгәртү
settings-remove = Бетерү
settings-remove-confirm = { $name } тәэмин итүчене бетерергә?
settings-cancel = Баш тарту
settings-remove-yes = Әйе, бетерү
settings-remove-no = Юк
settings-move-up = Өскә күчерү
settings-move-down = Аска күчерү
settings-add-to-chain = Чылбырга өстәү
settings-no-chain = Чылбыр юк: әлегә беркем дә хезмәт күрсәтми
settings-ready = Әзер
settings-unavailable = Мөмкин түгел: { $reason }
settings-status = Көйләүләр хәле
settings-saved = Көйләүләр сакланды.
settings-provider-saved = Тәэмин итүче сакланды.
settings-provider-removed = Тәэмин итүче бетерлде.
settings-done = Әзер.
# ── Componentes locales ────────────────────
settings-local-components = Җирлеге компонентлар
settings-local-intro = Бу биттәге бар нәрсә сезнең үз папкагызга йөкләнә. Системага бернәрсә дә куелмый.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Тавыш һәм видеоны эшкәртү өчен FFmpeg кирәк. Ул булмаса, кушымта видеофайлларны текстка күчерә алмый.
settings-ffmpeg-install = FFmpeg-ны тикшерү яки кую
settings-ffmpeg-installed = { $path } эченә куелган
settings-ffmpeg-missing = Табылмады
settings-ffmpeg-downloading = Йөкләнә...
settings-ffmpeg-progress = Йөкләнә: { $percent } %
settings-ffmpeg-unpacking = Ачыла...
settings-whisper-engine = Whisper йөрткече
settings-whisper-path = Башкарыла торган файлга юл
settings-whisper-browse = Карап чыгу...
settings-whisper-help = Йөрткеч кертелмәгән. whisper.cpp-ны таратуыгызның пакетыннан яки аның чыгарылышлар битеннән куегыз, аннары монда башкарыла торган файлны сайлагыз.
settings-models = GGML модельләре
settings-model-download = Йөкләү
settings-model-cached = Кэштә
settings-model-downloading = Йөкләнә...
settings-discovery-started = Модель мөмкинлекләрен ачу ...
settings-discovery-done = { $models } модельләре, { $confirmed } расланган мөмкинлек белән.
settings-discovery-failed = Провайдер сакланган, ләкин аның мөмкинлекләрен табып булмады: { $reason }
settings-discovery-no-key = Провайдер сакланган. Аның мөмкинлекләрен ачу өчен ачкыч юк.
settings-chain-title = Осталык буенча модель чылбыр
settings-chain-capability = Осталык
settings-chain-capability-name = Чылбыр осталыгы
settings-chain-add = { $capability } чылбырына модель өстәгез
settings-chain-add-empty = Бу осталык өчен бернинди модель дә табылмады. Ctrl + 1 провайдерын конфигурацияләгез.
settings-chain-empty = { $capability } чылбырында әлегә модель юк.
settings-chain-row = { $model } - { $provider }
settings-chain-up = { $model } { $provider } өскә күчерегез, өстенлекле { $position }
settings-chain-down = { $provider }ның { $model } аска күчерегез, өстенлекле { $position }
settings-chain-remove = { $model } { $provider } чылбырдан чыгар
settings-chain-capability-changed = Осталык: { $capability }
settings-chain-model-added = { $model } { $capability } чылбырына өстәлде
settings-chain-model-removed = { $model } чылбырдан алынды
settings-chain-default-model = к
settings-provider-added-cleared = Провайдер { $id } өстәлде. Форма чистартылды.
settings-chain-list-name = { $capability } чылбырындагы модельләр
settings-chain-row-accessible = { $model } моделе, тәэмин итүче { $provider }, өстенлекле { $position }
settings-saved-reloaded = Сакланган. Сервис яңа конфигурацияне куллана ({ $revision } редакциясе).
settings-saved-without-service = Сакланган. Хезмәт эшләми; башлангач бу конфигурацияне кулланачак.
settings-saved-not-applied = Сакланды, ләкин хезмәт аны кулланмады: { $reason }
settings-chain-add-complete = Моны эшли алган һәрбер ачылган модель чылбырда. Аны үзгәртү өчен берсен алып ташлагыз.
transcribe-dialog-title = Масса-күләм мәгълүмат чараларын транскрипцияләгез
transcribe-dialog-language = Аудио тел
transcribe-action = Транскрипция
cancel = Баш тарту
settings-api-key-add = Ачкыч өстәгез
settings-api-key-manage = Ачкыч белән идарә итү
settings-api-key-create = Ярат
settings-api-key-replace = Алмаштыру
settings-api-key-close = Ябу
settings-api-key-dialog-title = API ачкычы
settings-api-key-target-env = { $name } әйләнә-тирә үзгәрүчән булдырылачак
settings-api-key-target-store = Ул система кибетендә { $name } итеп сакланачак
settings-api-key-present = { $where }да ачкыч бар
settings-api-key-absent = { $where }да ачкыч юк
settings-api-key-needs-name = Башта таныклыкны бирегез
settings-api-key-deleted = Ачкыч бетерелде
settings-api-key-restart = Хезмәтне ул яңадан күрсен
settings-api-key-not-needed = Бу провайдер ачкыч кулланмый
