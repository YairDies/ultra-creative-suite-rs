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
status-mark-end = Аяқталуы { $time } уақытында белгіленді.
status-transcribing = Whisper-мен транскрипциялануда — ұзақ файлдарда уақыт алуы мүмкін…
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

error-whisper-not-found = Whisper табылмады. Оны былай орнатыңыз: pip install openai-whisper (Python және ffmpeg қажет).
error-whisper-start = Whisper процесін бастау мүмкін болмады.
error-whisper-no-output = Whisper аяқталды, бірақ .srt файлы жасалмады.
error-open-media = Файлды ашу мүмкін болмады: { $error }

toolbar-open-media = Медиа ашу...
toolbar-open-media-help = Медиа файлын ашу
toolbar-transcribe = Whisper-мен транскрипциялау
toolbar-transcribe-help = Медианы Whisper-мен транскрипциялау
toolbar-import-srt = .srt импорттау
toolbar-import-srt-help = SRT файлын импорттау
toolbar-export-srt = .srt экспорттау
toolbar-export-srt-help = SRT файлын экспорттау
toolbar-new-line = Жаңа жол (Ctrl+N)
toolbar-new-line-help = Жаңа субтитр жолын қосу
toolbar-delete-line = Жолды жою
toolbar-delete-line-help = Таңдалған субтитр жолын жою

list-captions = Субтитр жолдары
column-start = Басталуы
column-end = Аяқталуы
column-text = Мәтін

caption-row-label = { $start } бастап { $end } дейін: { $text }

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
dialog-filter-srt = SubRip субтитрлері
dialog-filter-all = Барлық файлдар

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