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
status-mark-end = { $time } вакытында ахыр билгеләнде.
status-transcribing = Whisper белән транскрипцияләнә — озын файлларда вакыт китәргә мөмкин…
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

error-whisper-not-found = Whisper табылмады. Аны болай урнаштырыгыз: pip install openai-whisper (Python һәм ffmpeg кирәк).
error-whisper-start = Whisper процессы эшли башламады.
error-whisper-no-output = Whisper тәмамланды, ләкин .srt файлы ясалмады.
error-open-media = Файлны ачарга мөмкин булмады: { $error }

toolbar-open-media = Медиа ачу...
toolbar-open-media-help = Медиа файлын ачу
toolbar-transcribe = Whisper белән транскрипцияләү
toolbar-transcribe-help = Медианы Whisper белән транскрипцияләү
toolbar-import-srt = .srt импортлау
toolbar-import-srt-help = SRT файлын импортлау
toolbar-export-srt = .srt экспортлау
toolbar-export-srt-help = SRT файлын экспортлау
toolbar-new-line = Яңа юл (Ctrl+N)
toolbar-new-line-help = Яңа субтитр юлы өстәү
toolbar-delete-line = Юлны бетерү
toolbar-delete-line-help = Сайланган субтитр юлын бетерү

list-captions = Субтитр юллары
column-start = Башлангыч
column-end = Ахыр
column-text = Текст

caption-row-label = { $start } дән { $end } гә кадәр: { $text }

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
dialog-filter-srt = SubRip субтитрлары
dialog-filter-all = Барлык файллар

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
# PENDIENTE DE TRADUCIR. Estas claves están en inglés a propósito: el traductor
# recurre al inglés cuando falta una clave, y la prueba de paridad exige que todos
# los idiomas tengan las mismas. Se traducen por tandas.
settings-providers = Providers
settings-provider = Provider
settings-identifier = Identifier
settings-name = Name
settings-api-flavour = API dialect
settings-credential-kind = Credential type
settings-credential-env = Environment variable
settings-credential-keyring = System keyring
settings-credential-none = None (local service)
settings-credential-name = Variable or keyring entry name
settings-credential-missing = The credential name is missing.
settings-capabilities = Capabilities
settings-add-provider = Add provider
settings-edit = Edit
settings-remove = Remove
settings-move-up = Move up
settings-move-down = Move down
settings-add-to-chain = Add to chain
settings-no-chain = No chain: nobody serves it yet
settings-ready = Ready
settings-unavailable = Not available: { $reason }
settings-status = Configuration status
settings-saved = Configuration saved.
settings-provider-saved = Provider saved.
settings-provider-removed = Provider removed.
settings-done = Done.