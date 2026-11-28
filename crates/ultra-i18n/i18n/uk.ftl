# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Ukrainian (uk).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other, con la forma de «many» (de 5 en adelante) en la rama por
# defecto, que es donde Fluent la busca. La rama [few] cubre los recuentos cuyo último dígito es
# 2, 3 o 4 —salvo 12, 13 y 14—, que es la regla ucraniana para el genitivo singular:  «1 рядок», «3 рядки», «5 рядків».

app-name = Ultra Captions
app-description = Доступний редактор субтитрів, що поєднує автоматичне транскрибування локальним Whisper і встановлення таймінгу з клавіатури. Частина родини Ultra доступних програм.

status-ready = Готово.
status-loaded = Завантажено: { $file }
status-mark-start = Початок позначено о { $time }.
status-mark-end = Кінець позначено о { $time }.
status-transcribing = Триває транскрибування Whisper — для довгих файлів це може зайняти час…
status-transcription-failed = Транскрибування не вдалося: { $error }

status-transcription-done = { $count ->
    [one] Транскрибування завершено: { $count_text } рядок. Перевірте й за потреби виправте таймінг.
    [few] Транскрибування завершено: { $count_text } рядки. Перевірте й за потреби виправте таймінг.
   *[other] Транскрибування завершено: { $count_text } рядків. Перевірте й за потреби виправте таймінг.
}

status-imported = { $count ->
    [one] Імпортовано { $count_text } рядок із { $file }.
    [few] Імпортовано { $count_text } рядки із { $file }.
   *[other] Імпортовано { $count_text } рядків із { $file }.
}

status-exported = { $count ->
    [one] Експортовано { $count_text } рядок у { $file }.
    [few] Експортовано { $count_text } рядки у { $file }.
   *[other] Експортовано { $count_text } рядків у { $file }.
}

error-whisper-not-found = Whisper не знайдено. Встановіть командою: pip install openai-whisper (потрібні Python і ffmpeg).
error-whisper-start = Не вдалося запустити процес Whisper.
error-whisper-no-output = Whisper завершився, але не створив файлу .srt.
error-open-media = Не вдалося відкрити файл: { $error }

toolbar-open-media = Відкрити медіа...
toolbar-open-media-help = Відкрити медіафайл
toolbar-transcribe = Транскрибувати з Whisper
toolbar-transcribe-help = Транскрибувати медіа з Whisper
toolbar-import-srt = Імпорт .srt
toolbar-import-srt-help = Імпортувати файл SRT
toolbar-export-srt = Експорт .srt
toolbar-export-srt-help = Експортувати файл SRT
toolbar-new-line = Новий рядок (Ctrl+N)
toolbar-new-line-help = Додати новий рядок субтитрів
toolbar-delete-line = Видалити рядок
toolbar-delete-line-help = Видалити вибраний рядок субтитрів

list-captions = Рядки субтитрів
column-start = Початок
column-end = Кінець
column-text = Текст

caption-row-label = з { $start } по { $end }: { $text }

detail-selected-line = Вибраний рядок
detail-text-label = Текст:
detail-text-help = Текст субтитрів вибраного рядка
detail-start-label = Початок:
detail-end-label = Кінець:

mark-start = Позначити початок у поточній позиції ( [ )
mark-start-help = Позначити час початку в поточній позиції відтворення
mark-end = Позначити кінець у поточній позиції ( ] )
mark-end-help = Позначити час кінця в поточній позиції відтворення

play-pause = Відтворити / Пауза (Пробіл)
play-pause-help = Відтворити або призупинити
playback-position = Позиція відтворення

dialog-filter-media = Медіафайли
dialog-filter-srt = Субтитри SubRip
dialog-filter-all = Усі файли

about = Про програму
about-window-title = Про Ultra Captions
about-close = Закрити вікно «Про програму»
close = Закрити
about-created-by = Створив Demir Ajvazi
about-version = Версія 0.1 (ранній каркас)
about-description = Доступний редактор субтитрів: автоматичне транскрибування Whisper і встановлення таймінгу з клавіатури. Частина родини Ultra доступних програм.
about-copyright = © 2026 Demir Ajvazi
about-license = Ліцензія: GPL-3.0

language-announce = Мова: { $language }
language-switch = Перемкнути інтерфейс на { $language }
status-label = Стан

support-title = Як підтримати цей проєкт
support-open-kofi = Відкрити Ko-fi
support-open-sponsors = Відкрити GitHub Sponsors
support-copy-account = Скопіювати номер банківського рахунку
support-intro = { $app } безкоштовний і таким залишиться. Якщо він допомагає і ви хочете підтримати розробку, є три способи. Підтримка йде всій родині Ultra, а не лише цій програмі.
support-kofi = 1. КАРТКОЮ НА KO-FI (акаунт не потрібен — найпростіше)
    https://ko-fi.com/ultracreativesuite
    Натисніть «Відкрити Ko-fi», введіть суму, натисніть «Donate» і сплатіть карткою (Visa або Mastercard, кредитна чи дебетова) або через PayPal. Акаунт не потрібен.
support-sponsors = 2. GITHUB SPONSORS (щомісяця або одноразово)
    https://github.com/sponsors/demirajvazi10-max
    Для тих, хто має акаунт GitHub (або хоче створити — це безкоштовно). Оплата звичайною карткою, PayPal не потрібен. Натисніть «Відкрити GitHub Sponsors», увійдіть, виберіть щомісячну суму або одноразовий платіж, введіть дані картки й підтвердьте (банк може попросити підтвердження в застосунку або кодом із SMS). Щомісячну підтримку можна будь-коли зупинити в налаштуваннях GitHub (Settings > Billing and licensing).
support-bank = 3. БАНКІВСЬКИЙ ПЕРЕКАЗ ІЗ СЕРБІЇ
    Отримувач: Demir Ajvazi
    Рахунок: 265-0000006185877-28
    Банк: Raiffeisen banka
    Призначення: Donation for Ultra apps
    Для переказів усередині країни; міжнародні перекази (SWIFT) часто коштують у комісіях більше, ніж невеликий внесок, тому з-за кордону краще Ko-fi.
support-thanks = Допомогти можна й безкоштовно: розкажіть про програму іншим, повідомте про проблеми або поставте проєкту зірку на GitHub. Дякуємо!
status-account-copied = Номер рахунку скопійовано: { $account }

settings-title = Постачальники ШІ
settings-base-url = Базовий URL
settings-api-key = Ключ API
settings-model = Модель
settings-provider-local-whisper = Локальний Whisper (ключ не потрібен)
settings-save = Зберегти налаштування
settings-hint = Залиште адресу порожньою, щоб використовувати локальний Whisper.
status-settings-saved = Налаштування збережено.
status-line-count = { $count ->
    [one] { $count_text } рядок субтитрів
    [few] { $count_text } рядки субтитрів
   *[other] { $count_text } рядків субтитрів
}
error-missing-key = Віддаленому постачальнику потрібен ключ API.
error-settings = Не вдалося зберегти налаштування: { $error }
error-no-media = Жодного медіафайлу не відкрито.

media-info = Інформація про медіафайл { $file }
media-duration = Тривалість: { $duration }
media-no-duration = Тривалість: невідома
media-audio = Аудіо: { $channels } каналів, { $rate } Гц
media-no-audio = Немає аудіодоріжки
media-has-video = Відеодоріжка: є
media-no-video = Відеодоріжка: немає

# ── Ventana de configuración del servicio de IA ──────────────────────────────
settings-providers = Постачальники
settings-provider = Постачальник
settings-identifier = Ідентифікатор
settings-name = Ім'я
settings-api-flavour = Діалект API
settings-credential-kind = Тип облікових даних
settings-credential-env = Змінна середовища
settings-credential-keyring = Системна зв'язка ключів
settings-credential-none = Немає (локальна служба)
settings-credential-name = Ім'я змінної або запису зв'язки ключів
settings-credential-missing = Відсутнє ім'я облікових даних.
settings-capabilities = Можливості
settings-add-provider = Додати постачальника
settings-edit = Змінити
settings-remove = Вилучити
settings-move-up = Перемістити вгору
settings-move-down = Перемістити вниз
settings-add-to-chain = Додати до ланцюжка
settings-no-chain = Немає ланцюжка: поки ніхто його не обслуговує
settings-ready = Готово
settings-unavailable = Недоступно: { $reason }
settings-status = Стан налаштувань
settings-saved = Налаштування збережено.
settings-provider-saved = Постачальника збережено.
settings-provider-removed = Постачальника вилучено.
settings-done = Готово.
# ── Componentes locales ────────────────────
settings-local-components = Local components
settings-local-intro = Everything on this page is downloaded to your own folder. Nothing is installed system-wide.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is needed to process audio and video. Without it, the application cannot transcribe video files.
settings-ffmpeg-install = Check or install FFmpeg
settings-ffmpeg-installed = Installed at { $path }
settings-ffmpeg-missing = Not found
settings-ffmpeg-downloading = Downloading...
settings-ffmpeg-progress = Downloading: { $percent }%
settings-ffmpeg-unpacking = Unpacking...
settings-whisper-engine = Whisper engine
settings-whisper-path = Path to the executable
settings-whisper-browse = Browse...
settings-whisper-help = The engine is not included. Install whisper.cpp from your distribution's package or from its releases page, then choose the executable here.
settings-models = GGML models
settings-model-download = Download
settings-model-cached = In cache
settings-model-downloading = Downloading...

