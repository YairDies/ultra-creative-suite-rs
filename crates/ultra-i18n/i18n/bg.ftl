# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Bulgarian (bg).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en búlgaro (CLDR: one, other).

app-name = Ultra Captions
app-description = Достъпен редактор на субтитри, който съчетава автоматично транскрибиране с локален Whisper и задаване на времената от клавиатурата. Част от семейството Ultra достъпни програми.

status-ready = Готово.
status-loaded = Заредено: { $file }
status-mark-start = Началото е отбелязано в { $time }.
status-mark-snapped = Изрязването е преместено до най-близката дума: { $time }
status-mark-snapped-start = Начало, маркирано при { $time } (край на думата)
status-mark-snapped-end = Краят е отбелязан при { $time } (край на думата)
status-word-no-fallback = Транскрипцията на ниво дума няма външен резерв. Ако Groq не е наличен, ще се използва транскрипция без времена на думите.
status-mark-end = Краят е отбелязан в { $time }.
status-transcribing = Транскрибиране — това може да отнеме известно време за по-дълги файлове...
status-transcription-failed = Транскрибирането не успя: { $error }

status-transcription-done = { $count ->
    [one] Транскрибирането е готово: { $count_text } ред. Проверете и коригирайте времената при нужда.
   *[other] Транскрибирането е готово: { $count_text } реда. Проверете и коригирайте времената при нужда.
}

status-imported = { $count ->
    [one] Импортиран е { $count_text } ред от { $file }.
   *[other] Импортирани са { $count_text } реда от { $file }.
}

status-exported = { $count ->
    [one] Експортиран е { $count_text } ред в { $file }.
   *[other] Експортирани са { $count_text } реда в { $file }.
}

status-exported-without-words = Знаците на ниво дума не се записват във формат { $format }.



error-whisper-not-found = Whisper двигател не е намерен. Може да се изтегли от прозореца с настройки, в Локални компоненти; това е whisper.cpp, а не версията на Python. Страница на проекта: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Процесът на Whisper не можа да бъде стартиран.
error-whisper-no-output = Whisper приключи, но не създаде файл .srt.
error-open-media = Файлът не можа да бъде отворен: { $error }

toolbar-open-media = Отвори медия...
toolbar-open-media-help = Отвори медиен файл
toolbar-transcribe = Транскрибиране на медии
toolbar-transcribe-help = Транскрибирайте медийния файл
toolbar-import-subtitles = Импортиране на субтитри
toolbar-import-subtitles-help = Импортирайте файл със субтитри
toolbar-export-subtitles = Експортиране на субтитри
toolbar-export-subtitles-help = Експортирайте субтитрите във файл
toolbar-new-line = Нов ред (Ctrl+N)
toolbar-new-line-help = Добави нов ред субтитри
toolbar-delete-line = Изтрий реда
toolbar-delete-line-help = Изтрий избрания ред субтитри

list-captions = Редове субтитри
column-start = Начало
column-end = Край
column-text = Текст

caption-row-label = { $number } от { $total }: { $start } до { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } от { $total }: { $start } – { $end } { $text }
list-empty-line = Празен ред
list-line-shortened = { $text }…

words-show = Покажете думи
words-hide = Скриване на думи
words-count = { $count } думи
words-line = { $text } ({ $start }–{ $end })
words-announce = Думи от реда { $number }: { $words }
words-hidden = Скрити думи
words-none = Този ред няма думи.

frame-label = Кадър от видео
frame-label-state = { $label }: { $state }
frame-previous = Предишен кадър
frame-next = Следващ кадър
frame-position = Кадър { $number }, на { $time }
frame-playing = Видеото се възпроизвежда
frame-paused = Видеото е поставено на пауза в { $time }

timeline-label = Позиция за възпроизвеждане
timeline-position = { $position } на { $duration }
timeline-position-only = Позиция { $position }

frame-describe = Опиши кадъра
frame-description = Кадър на { $time }: { $description }
section-media = Медия
section-frame = Рамка
section-edit = Редактиране
section-translation = Превод
translation-language = Целеви език: { $language }
translation-tone = Тон: { $tone }
translation-tone-formal = Официално
translation-tone-informal = Неформално
translation-tone-neutral = Неутрален
translation-tone-tecnico = технически
translation-tone-literario = Литературен
translation-glossary = Речник на термините, по един на ред, като термин: превод
translation-requirements = Персонализирани изисквания към превода
translation-button = Преведете всички редове на { $language }
translation-progress = Напредък на превода
translation-progress-text = Превеждане, партида { $done } от { $total }
translation-empty = Все още няма редове за превод.
status-translating = Превежда се...
status-translation-done = Преводът е завършен: { $translated } реда са преведени, { $failed } са неуспешни.
status-translation-failed = Неуспешен превод: { $error }
status-no-translation-route = Няма конфигурирани модели за превод. Настройте ги в Настройки, раздел 3.
list-row-translation-failed = { $text } (непреведен)
frame-hint = { $frame }. Стрелки: преместете един кадър. Контрол D: опишете го.
frame-no-vision = Не е настроен доставчик на зрение.
status-focus-failed = Фокусът не се премести в този раздел.
status-describing = Описание на рамката...

detail-selected-line = Избран ред
detail-text-label = Текст:
detail-text-help = Текст на субтитрите от избрания ред
detail-start-label = Начало:
detail-end-label = Край:

mark-start = Отбележи начало в текущата позиция ( [ )
mark-start-help = Отбележи началното време в текущата позиция на възпроизвеждане
mark-end = Отбележи край в текущата позиция ( ] )
mark-end-help = Отбележи крайното време в текущата позиция на възпроизвеждане

play-pause = Възпроизведи / Пауза (Интервал)
play-pause-help = Възпроизведи или постави на пауза
playback-position = Позиция на възпроизвеждане

dialog-filter-media = Медийни файлове
dialog-filter-subtitles = Файлове със субтитри
dialog-filter-all = Всички файлове
dialog-format = формат
dialog-save-as = Запазете като { $format }

close = Затвори

language-announce = Език: { $language }
language-switch = Превключи интерфейса на { $language }
menu-settings = Настройки
menu-interface-language = Език на интерфейса: { $language }
menu-bar-name = Меню с настройки
status-label = Състояние

settings-title = Доставчици на AI
settings-base-url = Базов URL
settings-api-key = API ключ
settings-test-connection = Провери връзката
settings-testing = Проверка на връзката...
settings-test-done = Готово
settings-test-failed = Неуспешно
settings-connection-ok = Връзката е успешна. Налични модели: { $count }
settings-connection-error = Грешка: { $reason }
settings-api-key-from-env = Използва се променливата на средата { $name }
settings-api-key-save = Запази в системния ключодържател
settings-api-key-forget = Премахни от системния ключодържател
settings-api-key-stored = Запазено в системния ключодържател
settings-model = Модел
settings-provider-local-whisper = Локален Whisper (не е нужен ключ)
settings-save = Запази настройките
settings-hint = Оставете адреса празен, за да използвате локален Whisper.
status-settings-saved = Настройките са запазени.
status-line-count = { $count ->
    [one] { $count_text } ред субтитри
   *[other] { $count_text } реда субтитри
}
error-missing-key = Отдалечен доставчик се нуждае от API ключ.
error-settings = Настройките не можаха да бъдат запазени: { $error }
error-no-media = Няма отворен медиен файл.

media-info = Информация за медията { $file }
media-duration = Продължителност: { $duration }
media-no-duration = Продължителност: неизвестна
media-audio = Аудио: { $channels } канала при { $rate } Hz
media-no-audio = Няма аудио пътека
media-has-video = Видео пътека: има
media-no-video = Видео пътека: няма

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Добави доставчик
settings-section-providers = 2. Настроени доставчици
settings-section-chains = 3. Вериги от доставчици
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Раздел: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } от { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = налично
settings-add-pending = първо попълнете задължителните полета
# El selector de modelos y su estado.
settings-model-selector = Модел Whisper
settings-model-pending = { $name }: чака изтегляне
settings-model-downloading-name = { $name }: изтегля се... { $percent } %
settings-model-ready = { $name }: готов за употреба
settings-model-delete = Премахни модела { $name }
settings-model-deleted = Моделът { $name } е премахнат
settings-model-delete-failed = Моделът не можа да бъде премахнат: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Модели Whisper






settings-providers = Доставчици
settings-provider = Доставчик
settings-identifier = Идентификатор
settings-name = Име
settings-api-flavour = Диалект на API
settings-credential-kind = Тип на данните за достъп
settings-credential-env = Променлива на средата
settings-credential-keyring = Системен ключодържател
settings-credential-none = Няма (локална услуга)
settings-credential-name = Име на променливата или на записа в ключодържателя
settings-credential-missing = Липсва името на данните за достъп.
settings-capabilities = Възможности
settings-add-provider = Добави доставчик
settings-edit = Редактирай
settings-remove = Премахни
settings-remove-confirm = Да се премахне ли доставчикът { $name }?
settings-cancel = Отказ
settings-remove-yes = Да, премахни
settings-remove-no = Не
settings-move-up = Премести нагоре
settings-move-down = Премести надолу
settings-add-to-chain = Добави към веригата
settings-no-chain = Няма верига: още никой не я обслужва
settings-ready = Готово
settings-unavailable = Недостъпно: { $reason }
settings-status = Състояние на настройките
settings-saved = Настройките са запазени.
settings-provider-saved = Доставчикът е запазен.
settings-provider-removed = Доставчикът е премахнат.
settings-done = Готово.
# ── Componentes locales ────────────────────
settings-local-components = Локални компоненти
settings-local-intro = Всичко на тази страница се изтегля в собствената ви папка. Нищо не се инсталира в системата.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg е нужен за обработка на звук и видео. Без него приложението не може да транскрибира видеофайлове.
settings-ffmpeg-install = Провери или инсталирай FFmpeg
settings-ffmpeg-installed = Инсталиран в { $path }
settings-ffmpeg-missing = Не е намерен
settings-ffmpeg-downloading = Изтегляне...
settings-ffmpeg-progress = Изтегляне: { $percent } %
settings-ffmpeg-unpacking = Разпакетиране...
settings-whisper-engine = Двигател Whisper
settings-whisper-help = Двигателят не е включен. Изтеглете го с бутона по-долу или инсталирайте whisper.cpp на ръка от https://github.com/ggml-org/whisper.cpp. Приложението намира whisper-cli само: на PATH, до приложението или където вече е конфигурирано.
settings-whisper-download = Проверете или изтеглете whisper.cpp
settings-models = Модели GGML
settings-model-download = Изтегли
settings-model-cached = В кеша
settings-model-downloading = Изтегляне...
settings-tree-announce = Дърво на секциите: { $section }
settings-tree-focus-failed = Фокусът не можа да се премести към дървото на секциите.
settings-method-title = Как да го инсталирате
settings-method-ask = Изберете метода на инсталиране:
settings-method-download = Директно изтегляне
settings-method-install = Инсталирайте
settings-method-none = Никой инсталиран инструмент не знае как да направи това сам.
settings-method-failed = { $method } не ​​можа да го инсталира: { $reason }. Опита се: { $command }
settings-path-added = Папка, добавена към PATH: { $path } ({ $before } -> { $after } записи).
settings-path-already = Папката { $path } вече беше на PATH (записи { $before }).
settings-path-restart = Излезте и влезте отново, така че програмите, които вече са отворени, да го видят.
settings-path-failed = Не може да се добави { $path } към PATH: { $reason }
settings-model-no-engine = Моделите живеят в папката models на двигателя whisper.cpp, така че двигателят е на първо място: използвайте бутона по-горе.
settings-discovery-started = Откриване на възможностите на модела...
settings-discovery-done = { $models } модели, { $confirmed } с потвърдена способност.
settings-discovery-failed = Доставчикът е запазен, но неговите възможности не могат да бъдат открити: { $reason }
settings-discovery-no-key = Доставчикът е запазен. Няма ключ, с който да откриете възможностите му.
settings-chain-title = Верига за модели по умение
settings-chain-capability = Умение
settings-chain-capability-name = Верижно умение
settings-chain-add = Добавете модел към веригата { $capability }
settings-chain-add-empty = Няма открити модели за това умение. Конфигурирайте доставчик в Ctrl+1.
settings-chain-empty = Все още няма модел във веригата { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Преместете { $model } от { $provider } нагоре, приоритет { $position }
settings-chain-down = Преместете { $model } от { $provider } надолу, приоритет { $position }
settings-chain-remove = Премахнете { $model } на { $provider } от веригата
settings-chain-capability-changed = Умение: { $capability }
settings-chain-model-added = { $model } е добавен към веригата { $capability }
settings-chain-model-removed = { $model } отстранен от веригата
settings-chain-default-model = м
settings-provider-added-cleared = Добавен е доставчик { $id }. Формулярът е изчистен.
settings-chain-list-name = Модели от веригата { $capability }.
settings-chain-row-accessible = Модел { $model }, доставчик { $provider }, приоритет { $position }
settings-saved-reloaded = Запазено. Услугата вече използва новата конфигурация (версия { $revision }).
settings-saved-without-service = Запазено. Услугата не работи; ще използва тази конфигурация, когато стартира.
settings-saved-not-applied = Запазено, но услугата не го е приложила: { $reason }
settings-chain-add-complete = Всеки открит модел, който може да направи това, вече е във веригата. Премахнете един, за да го промените.
transcribe-dialog-title = Транскрибирайте медиите
transcribe-dialog-language = Аудио език
transcribe-action = Транскрибиране
cancel = Отказ
settings-api-key-add = Добавете ключ
settings-api-key-manage = Управление на ключа
settings-api-key-create = Създавайте
settings-api-key-replace = Сменете
settings-api-key-close = затвори
settings-api-key-dialog-title = API ключ
settings-api-key-target-env = Ще бъде създадена променливата на средата { $name }
settings-api-key-target-store = Той ще бъде записан в системното хранилище като { $name }
settings-api-key-present = Вече има ключ в { $where }
settings-api-key-absent = Няма ключ в { $where }
settings-api-key-needs-name = Първо дайте име на идентификационните данни
settings-api-key-deleted = Ключът е изтрит
settings-api-key-restart = Рестартирайте услугата, за да я види
settings-api-key-not-needed = Този доставчик не използва ключ
