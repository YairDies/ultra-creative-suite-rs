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
status-mark-snapped = Розріз перенесено до найближчого слова: { $time }
status-mark-snapped-start = Початок позначено на { $time } (край слова)
status-mark-snapped-end = Кінець позначено на { $time } (край слова)
status-word-no-fallback = Транскрипція на рівні слів не має зовнішнього резерву. Якщо Groq недоступний, транскрипція виконуватиметься без часів слів.
status-mark-end = Кінець позначено о { $time }.
status-transcribing = Транскрибування — для більших файлів це може зайняти деякий час...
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

status-exported-without-words = Словесні позначки не зберігаються у форматі { $format }.



error-whisper-not-found = Двигун Whisper не знайдено. Його можна завантажити у вікні налаштувань у локальних компонентах; це whisper.cpp, а не версія Python. Сторінка проекту: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Не вдалося запустити процес Whisper.
error-whisper-no-output = Whisper завершився, але не створив файлу .srt.
error-open-media = Не вдалося відкрити файл: { $error }

toolbar-open-media = Відкрити медіа...
toolbar-open-media-help = Відкрити медіафайл
toolbar-transcribe = Транскрибувати медіа
toolbar-transcribe-help = Транскрибуйте медіафайл
toolbar-import-subtitles = Імпорт субтитрів
toolbar-import-subtitles-help = Імпортувати файл субтитрів
toolbar-export-subtitles = Експортувати субтитри
toolbar-export-subtitles-help = Експортувати субтитри у файл
toolbar-new-line = Новий рядок (Ctrl+N)
toolbar-new-line-help = Додати новий рядок субтитрів
toolbar-delete-line = Видалити рядок
toolbar-delete-line-help = Видалити вибраний рядок субтитрів

list-captions = Рядки субтитрів
column-start = Початок
column-end = Кінець
column-text = Текст

caption-row-label = { $number } від { $total }: { $start } до { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } з { $total }: { $start } – { $end } { $text }
list-empty-line = Порожній рядок
list-line-shortened = { $text }…

words-show = Показати слова
words-hide = Сховати слова
words-count = { $count } слова
words-line = { $text } ({ $start }–{ $end })
words-announce = Слова рядка { $number }: { $words }
words-hidden = Слова приховані
words-none = У цьому рядку немає слів.

frame-label = Кадр відео
frame-label-state = { $label }: { $state }
frame-previous = Попередній кадр
frame-next = Наступний кадр
frame-position = Кадр { $number }, на { $time }
frame-playing = відтворення
frame-paused = пауза на { $time }

timeline-label = Позиція відтворення
timeline-position = { $position } з { $duration }
timeline-position-only = Позиція { $position }

frame-describe = Описати кадр
frame-description = Кадр на { $time }: { $description }
section-media = ЗМІ
section-frame = рамка
section-edit = Редагування
section-translation = Переклад
translation-language = Мова перекладу: { $language }
translation-tone = Тон: { $tone }
translation-tone-formal = Формальний
translation-tone-informal = Неформальний
translation-tone-neutral = Нейтральний
translation-tone-tecnico = технічний
translation-tone-literario = Літературний
translation-glossary = Глосарій термінів, по одному на рядок, як термін: переклад
translation-requirements = Індивідуальні вимоги до перекладу
translation-button = Перекладіть усі рядки на { $language }
translation-progress = Прогрес перекладу
translation-progress-text = Переклад, партія { $done } з { $total }
translation-empty = Ще немає рядків для перекладу.
status-translating = Переклад...
status-translation-done = Переклад завершено: перекладено { $translated } рядків, { $failed } не вдалося.
status-translation-failed = Помилка перекладу: { $error }
status-no-translation-route = Немає налаштованих моделей перекладу. Налаштуйте їх у налаштуваннях, розділ 3.
list-row-translation-failed = { $text } (не перекладено)
frame-hint = { $frame }. Стрілки: переміщення на один кадр. Контроль D: опишіть його.
frame-no-vision = Постачальника зору не налаштовано.
status-focus-failed = Фокус не перемістився на цей розділ.
status-describing = Опис кадру...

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
dialog-filter-subtitles = Файли субтитрів
dialog-filter-all = Усі файли
dialog-format = Формат
dialog-save-as = Зберегти як { $format }

close = Закрити

language-announce = Мова: { $language }
language-switch = Перемкнути інтерфейс на { $language }
menu-settings = Налаштування
menu-interface-language = Мова інтерфейсу: { $language }
menu-bar-name = Меню налаштувань
status-label = Стан

settings-title = Постачальники ШІ
settings-base-url = Базовий URL
settings-api-key = Ключ API
settings-test-connection = Перевірити з'єднання
settings-testing = Перевірка з'єднання...
settings-test-done = Завершено
settings-test-failed = Не вдалося
settings-connection-ok = З'єднання успішне. Доступні моделі: { $count }
settings-connection-error = Помилка: { $reason }
settings-api-key-from-env = Використовується змінна середовища { $name }
settings-api-key-save = Зберегти в системній зв'язці ключів
settings-api-key-forget = Вилучити із системної зв'язки ключів
settings-api-key-stored = Збережено в системній зв'язці ключів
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Додати постачальника
settings-section-providers = 2. Налаштовані постачальники
settings-section-chains = 3. Ланцюжки постачальників
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Розділ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } з { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = доступно
settings-add-pending = спершу заповніть обов’язкові поля
# El selector de modelos y su estado.
settings-model-selector = Модель Whisper
settings-model-pending = { $name }: очікує завантаження
settings-model-downloading-name = { $name }: завантаження... { $percent } %
settings-model-ready = { $name }: готово до використання
settings-model-delete = Вилучити модель { $name }
settings-model-deleted = Модель { $name } вилучено
settings-model-delete-failed = Не вдалося вилучити модель: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Моделі Whisper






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
settings-remove-confirm = Вилучити постачальника { $name }?
settings-cancel = Скасувати
settings-remove-yes = Так, вилучити
settings-remove-no = Ні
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
settings-local-components = Локальні компоненти
settings-local-intro = Усе на цій сторінці завантажується у вашу власну теку. У систему нічого не встановлюється.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg потрібен для обробки звуку та відео. Без нього застосунок не зможе розшифрувати відеофайли.
settings-ffmpeg-install = Перевірити або встановити FFmpeg
settings-ffmpeg-installed = Встановлено в { $path }
settings-ffmpeg-missing = Не знайдено
settings-ffmpeg-downloading = Завантаження...
settings-ffmpeg-progress = Завантаження: { $percent } %
settings-ffmpeg-unpacking = Розпакування...
settings-whisper-engine = Рушій Whisper
settings-whisper-help = Двигун не входить. Завантажте його за допомогою кнопки нижче або встановіть whisper.cpp вручну з https://github.com/ggml-org/whisper.cpp. Програма сама знаходить whisper-cli: на ШЛЯХУ, поруч із програмою або там, де вона вже була налаштована.
settings-whisper-download = Перевірте або завантажте whisper.cpp
settings-models = Моделі GGML
settings-model-download = Завантажити
settings-model-cached = У кеші
settings-model-downloading = Завантаження...
settings-tree-announce = Дерево розділів: { $section }
settings-tree-focus-failed = Не вдалося перемістити фокус на дерево розділів.
settings-method-title = Як його встановити
settings-method-ask = Виберіть спосіб установки:
settings-method-download = Пряме завантаження
settings-method-install = встановити
settings-method-none = Жоден встановлений інструмент не знає, як зробити це самостійно.
settings-method-failed = { $method } не ​​вдалося встановити: { $reason }. Він спробував: { $command }
settings-path-added = Папку додано до ШЛЯХУ: { $path } (записи { $before } -> { $after }).
settings-path-already = Папка { $path } уже була на PATH (записи { $before }).
settings-path-restart = Вийдіть і знову ввійдіть, щоб програми, які вже відкриті, побачили його.
settings-path-failed = Не вдалося додати { $path } до PATH: { $reason }
settings-model-no-engine = Моделі зберігаються в папці models двигуна whisper.cpp, тому механізм стоїть на першому місці: скористайтеся кнопкою вище.
settings-discovery-started = Виявлення можливостей моделі...
settings-discovery-done = Моделі { $models }, { $confirmed } із підтвердженою можливістю.
settings-discovery-failed = Провайдера збережено, але його можливості виявити не вдалося: { $reason }
settings-discovery-no-key = Провайдер збережено. Немає ключа, щоб відкрити його можливості.
settings-chain-title = Модельний ланцюжок за майстерністю
settings-chain-capability = Майстерність
settings-chain-capability-name = Ланцюговий навик
settings-chain-add = Додайте модель до мережі { $capability }
settings-chain-add-empty = Для цієї навички не знайдено моделей. Налаштуйте постачальника за допомогою Ctrl+1.
settings-chain-empty = У мережі { $capability } ще немає моделей.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Перемістити { $model } з { $provider } вгору, пріоритет { $position }
settings-chain-down = Перемістити { $model } з { $provider } вниз, пріоритет { $position }
settings-chain-remove = Видаліть { $model } з { $provider } із ланцюга
settings-chain-capability-changed = Навички: { $capability }
settings-chain-model-added = { $model } додано до ланцюжка { $capability }
settings-chain-model-removed = { $model } знято з ланцюга
settings-chain-default-model = м
settings-provider-added-cleared = Додано постачальника { $id }. Форма очищена.
settings-chain-list-name = Моделі в мережі { $capability }.
settings-chain-row-accessible = Модель { $model }, постачальник { $provider }, пріоритет { $position }
settings-saved-reloaded = Збережено. Сервіс уже використовує нову конфігурацію (версія { $revision }).
settings-saved-without-service = Збережено. Служба не працює; він використовуватиме цю конфігурацію під час запуску.
settings-saved-not-applied = Збережено, але сервіс не застосував: { $reason }
settings-chain-add-complete = Кожна знайдена модель, яка може це зробити, вже є в ланцюжку. Видаліть один, щоб змінити його.
transcribe-dialog-title = Транскрибувати медіа
transcribe-dialog-language = Мова аудіо
transcribe-action = Транскрибувати
cancel = Скасувати
settings-api-key-add = Додати ключ
settings-api-key-manage = Керувати ключем
settings-api-key-create = Створити
settings-api-key-replace = Замінити
settings-api-key-close = Закрити
settings-api-key-dialog-title = Ключ API
settings-api-key-target-env = Буде створено змінну середовища { $name }
settings-api-key-target-store = Його буде збережено в системному сховищі як { $name }
settings-api-key-present = У { $where } вже є ключ
settings-api-key-absent = У { $where } немає ключа
settings-api-key-needs-name = Спочатку дайте обліковим даним назву
settings-api-key-deleted = Ключ видалено
settings-api-key-restart = Перезапустіть службу, щоб вона побачила це
settings-api-key-not-needed = Цей провайдер не використовує ключ
