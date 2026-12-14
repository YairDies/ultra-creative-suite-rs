# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Russian (ru).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other, con la forma de «many» (de 5 en adelante) en la rama por
# defecto, que es donde Fluent la busca. La rama [few] cubre los recuentos cuyo último dígito es
# 2, 3 o 4 —salvo 12, 13 y 14—, que es la regla rusa para el genitivo singular:  «1 строка», «3 строки», «5 строк».

app-name = Ultra Captions
app-description = Доступный редактор субтитров: автоматическое транскрибирование локальным Whisper и расстановка тайминга с клавиатуры. Часть семейства доступных программ Ultra.

status-ready = Готово.
status-loaded = Загружено: { $file }
status-mark-start = Начало отмечено в { $time }.
status-mark-snapped = Разрез перенесён к ближайшему слову: { $time }
status-mark-snapped-start = Начало отмечено на { $time } (край слова)
status-mark-snapped-end = Конец отмечен на { $time } (край слова)
status-word-no-fallback = Пословная расшифровка не имеет внешнего резерва. Если Groq недоступен, будет использована расшифровка без времени слов.
status-mark-end = Конец отмечен в { $time }.
status-transcribing = Расшифровка — для более длинных файлов это может занять некоторое время...
status-transcription-failed = Не удалось выполнить транскрибирование: { $error }

status-transcription-done = { $count ->
    [one] Транскрибирование завершено: { $count_text } строка. Проверьте и при необходимости поправьте тайминг.
    [few] Транскрибирование завершено: { $count_text } строки. Проверьте и при необходимости поправьте тайминг.
   *[other] Транскрибирование завершено: { $count_text } строк. Проверьте и при необходимости поправьте тайминг.
}

status-imported = { $count ->
    [one] Импортирована { $count_text } строка из { $file }.
    [few] Импортированы { $count_text } строки из { $file }.
   *[other] Импортировано { $count_text } строк из { $file }.
}

status-exported = { $count ->
    [one] Экспортирована { $count_text } строка в { $file }.
    [few] Экспортированы { $count_text } строки в { $file }.
   *[other] Экспортировано { $count_text } строк в { $file }.
}

status-exported-without-words = Метки уровня слова не сохраняются в формате { $format }.



error-whisper-not-found = Whisper не найден. Установите его командой: pip install openai-whisper (нужны Python и ffmpeg).
error-whisper-start = Не удалось запустить процесс Whisper.
error-whisper-no-output = Whisper завершился, но файл .srt не создан.
error-open-media = Не удалось открыть файл: { $error }

toolbar-open-media = Открыть медиафайл...
toolbar-open-media-help = Открыть медиафайл
toolbar-transcribe = Расшифровка медиа
toolbar-transcribe-help = Расшифруйте медиафайл
toolbar-import-subtitles = Импортировать субтитры
toolbar-import-subtitles-help = Импортировать файл субтитров
toolbar-export-subtitles = Экспортировать субтитры
toolbar-export-subtitles-help = Экспортировать субтитры в файл
toolbar-new-line = Новая строка (Ctrl+N)
toolbar-new-line-help = Добавить новую строку субтитров
toolbar-delete-line = Удалить строку
toolbar-delete-line-help = Удалить выбранную строку субтитров

list-captions = Строки субтитров
column-start = Начало
column-end = Конец
column-text = Текст

caption-row-label = { $number } из { $total }: { $start } в { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Пустая строка
list-line-shortened = { $text }…

words-show = Показать слова
words-hide = Скрыть слова
words-count = { $count } слова
words-line = { $text } ({ $start } – { $end })
words-announce = Слова строки { $number }: { $words }
words-hidden = Слова скрыты
words-none = В этой строке нет слов.

frame-label = Кадр видео
frame-label-state = { $label }: { $state }
frame-previous = Предыдущий кадр
frame-next = Следующий кадр
frame-position = Кадр { $number }, на { $time }
frame-playing = воспроизведение
frame-paused = пауза на { $time }

timeline-label = Позиция воспроизведения
timeline-position = { $position } из { $duration }
timeline-position-only = Позиция { $position }

frame-describe = Описать кадр
frame-description = Кадр на { $time }: { $description }
frame-no-vision = Поставщик зрения не настроен.
status-describing = Описание кадра...

detail-selected-line = Выбранная строка
detail-text-label = Текст:
detail-text-help = Текст субтитров выбранной строки
detail-start-label = Начало:
detail-end-label = Конец:

mark-start = Отметить начало в текущей позиции ( [ )
mark-start-help = Отметить время начала в текущей позиции воспроизведения
mark-end = Отметить конец в текущей позиции ( ] )
mark-end-help = Отметить время конца в текущей позиции воспроизведения

play-pause = Воспроизвести / Пауза (Пробел)
play-pause-help = Воспроизвести или приостановить
playback-position = Позиция воспроизведения

dialog-filter-media = Медиафайлы
dialog-filter-subtitles = Файлы субтитров
dialog-filter-all = Все файлы
dialog-format = Формат
dialog-save-as = Сохранить как { $format }

about = О программе
about-window-title = О программе Ultra Captions
about-close = Закрыть окно «О программе»
close = Закрыть
about-created-by = Создатель: Demir Ajvazi
about-version = Версия 0.1 (ранний каркас)
about-description = Доступный редактор субтитров: автоматическое транскрибирование с Whisper и расстановка тайминга с клавиатуры. Часть семейства доступных программ Ultra.
about-copyright = © 2026 Demir Ajvazi
about-license = Лицензия: GPL-3.0

language-announce = Язык: { $language }
language-switch = Переключить интерфейс на { $language }
status-label = Состояние

support-title = Как поддержать проект
support-open-kofi = Открыть Ko-fi
support-open-sponsors = Открыть GitHub Sponsors
support-copy-account = Скопировать номер банковского счёта
support-intro = { $app } — бесплатная программа и останется бесплатной. Если она вам помогает и вы хотите поддержать её разработку, есть три способа. Ваша поддержка идёт всему семейству Ultra, а не только этой программе.
support-kofi = 1. КАРТОЙ НА KO-FI (аккаунт не нужен — проще всего)
    https://ko-fi.com/ultracreativesuite
    Нажмите «Открыть Ko-fi», укажите сумму, нажмите Donate и оплатите своей картой (Visa или Mastercard, кредитной или дебетовой) либо через PayPal. Аккаунт заводить не нужно.
support-sponsors = 2. GITHUB SPONSORS (ежемесячно или разово)
    https://github.com/sponsors/demirajvazi10-max
    Для тех, у кого есть аккаунт GitHub (или кто хочет его завести — это бесплатно). Оплата обычной картой, PayPal не нужен. Нажмите «Открыть GitHub Sponsors», войдите, выберите сумму на месяц или разовый платёж, введите данные карты и подтвердите (банк может попросить подтверждение в приложении или кодом из СМС). Ежемесячную поддержку можно отменить в любой момент в настройках GitHub (Settings > Billing and licensing).
support-bank = 3. БАНКОВСКИЙ ПЕРЕВОД ИЗ СЕРБИИ
    Получатель: Demir Ajvazi
    Счёт: 265-0000006185877-28
    Банк: Raiffeisen banka
    Назначение: Donation for Ultra apps
    Это для переводов внутри страны; международные переводы (SWIFT) обычно стоят в комиссиях больше, чем небольшое пожертвование, поэтому из-за границы лучше Ko-fi.
support-thanks = Помочь можно и бесплатно: расскажите о программе другим, сообщите о проблемах или поставьте проекту звезду на GitHub. Спасибо!
status-account-copied = Номер счёта скопирован: { $account }

settings-title = Поставщики ИИ
settings-base-url = Базовый URL
settings-api-key = Ключ API
settings-test-connection = Проверить подключение
settings-testing = Проверка подключения...
settings-test-done = Готово
settings-test-failed = Ошибка
settings-connection-ok = Подключение успешно. Доступные модели: { $count }
settings-connection-error = Ошибка: { $reason }
settings-api-key-from-env = Используется переменная среды { $name }
settings-api-key-save = Сохранить в системной связке ключей
settings-api-key-forget = Удалить из системной связки ключей
settings-api-key-stored = Сохранено в системной связке ключей
settings-model = Модель
settings-provider-local-whisper = Локальный Whisper (ключ не нужен)
settings-save = Сохранить настройки
settings-hint = Оставьте адрес пустым, чтобы использовать локальный Whisper.
status-settings-saved = Настройки сохранены.
status-line-count = { $count ->
    [one] { $count_text } строка субтитров
    [few] { $count_text } строки субтитров
   *[other] { $count_text } строк субтитров
}
error-missing-key = Для удалённого поставщика нужен ключ API.
error-settings = Не удалось сохранить настройки: { $error }
error-no-media = Медиафайл не открыт.

media-info = Информация о медиафайле { $file }
media-duration = Длительность: { $duration }
media-no-duration = Длительность: неизвестна
media-audio = Аудио: каналов — { $channels }, { $rate } Гц
media-no-audio = Аудиодорожки нет
media-has-video = Видеодорожка: есть
media-no-video = Видеодорожка: нет

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Добавить поставщика
settings-section-providers = 2. Настроенные поставщики
settings-section-chains = 3. Цепочки поставщиков
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Раздел: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } из { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = доступно
settings-add-pending = сначала заполните обязательные поля
# El selector de modelos y su estado.
settings-model-selector = Модель Whisper
settings-model-pending = { $name }: ожидает загрузки
settings-model-downloading-name = { $name }: загрузка... { $percent } %
settings-model-ready = { $name }: готова к использованию
settings-model-delete = Удалить модель { $name }
settings-model-deleted = Модель { $name } удалена
settings-model-delete-failed = Не удалось удалить модель: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Модели Whisper






settings-providers = Поставщики
settings-provider = Поставщик
settings-identifier = Идентификатор
settings-name = Имя
settings-api-flavour = Диалект API
settings-credential-kind = Тип учётных данных
settings-credential-env = Переменная среды
settings-credential-keyring = Системная связка ключей
settings-credential-none = Нет (локальная служба)
settings-credential-name = Имя переменной или записи связки ключей
settings-credential-missing = Отсутствует имя учётных данных.
settings-capabilities = Возможности
settings-add-provider = Добавить поставщика
settings-edit = Изменить
settings-remove = Удалить
settings-remove-confirm = Удалить поставщика { $name }?
settings-cancel = Отмена
settings-remove-yes = Да, удалить
settings-remove-no = Нет
settings-move-up = Переместить вверх
settings-move-down = Переместить вниз
settings-add-to-chain = Добавить в цепочку
settings-no-chain = Нет цепочки: пока её никто не обслуживает
settings-ready = Готово
settings-unavailable = Недоступно: { $reason }
settings-status = Состояние настроек
settings-saved = Настройки сохранены.
settings-provider-saved = Поставщик сохранён.
settings-provider-removed = Поставщик удалён.
settings-done = Готово.
# ── Componentes locales ────────────────────
settings-local-components = Локальные компоненты
settings-local-intro = Всё на этой странице загружается в вашу собственную папку. В систему ничего не устанавливается.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg нужен для обработки звука и видео. Без него приложение не сможет расшифровать видеофайлы.
settings-ffmpeg-install = Проверить или установить FFmpeg
settings-ffmpeg-installed = Установлено в { $path }
settings-ffmpeg-missing = Не найдено
settings-ffmpeg-downloading = Загрузка...
settings-ffmpeg-progress = Загрузка: { $percent } %
settings-ffmpeg-unpacking = Распаковка...
settings-whisper-engine = Движок Whisper
settings-whisper-path = Путь к исполняемому файлу
settings-whisper-browse = Обзор...
settings-whisper-help = Движок не входит в состав. Установите whisper.cpp из пакета вашего дистрибутива или со страницы выпусков, а затем выберите исполняемый файл здесь.
settings-models = Модели GGML
settings-model-download = Скачать
settings-model-cached = В кэше
settings-model-downloading = Загрузка...
settings-discovery-started = Раскрытие возможностей модели...
settings-discovery-done = Модели { $models }, { $confirmed } с подтвержденной функциональностью.
settings-discovery-failed = Провайдер сохранен, но его возможности обнаружить не удалось: { $reason }
settings-discovery-no-key = Провайдер сохранен. Не существует ключа, с помощью которого можно было бы раскрыть его возможности.
settings-chain-title = Модельная цепочка по навыкам
settings-chain-capability = Навык
settings-chain-capability-name = Цепной навык
settings-chain-add = Добавьте модель в цепочку { $capability }
settings-chain-add-empty = Для этого навыка не обнаружено моделей. Настройте провайдера с помощью Ctrl+1.
settings-chain-empty = В цепочке { $capability } пока нет моделей.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Переместить { $model } из { $provider } вверх, приоритет { $position }.
settings-chain-down = Переместить { $model } из { $provider } вниз, приоритет { $position }.
settings-chain-remove = Удалите { $model } из { $provider } из цепочки.
settings-chain-capability-changed = Навык: { $capability }
settings-chain-model-added = { $model } добавлен в цепочку { $capability }
settings-chain-model-removed = { $model } удален из цепочки
settings-chain-default-model = м
settings-provider-added-cleared = Добавлен провайдер { $id }. Форма очищена.
settings-chain-list-name = Модели в цепочке { $capability }
settings-chain-row-accessible = Модель { $model }, поставщик { $provider }, приоритет { $position }
settings-saved-reloaded = Сохранено. Сервис уже использует новую конфигурацию (версия { $revision }).
settings-saved-without-service = Сохранено. Служба не запущена; он будет использовать эту конфигурацию при запуске.
settings-saved-not-applied = Сохранил, но сервис его не применил: { $reason }
settings-chain-add-complete = Каждая обнаруженная модель, способная это сделать, уже есть в цепочке. Удалите один, чтобы изменить его.
transcribe-dialog-title = Транскрипция СМИ
transcribe-dialog-language = Язык аудио
transcribe-action = Расшифровать
cancel = Отмена
settings-api-key-add = Добавить ключ
settings-api-key-manage = Управление ключом
settings-api-key-create = Создавать
settings-api-key-replace = Заменять
settings-api-key-close = Закрывать
settings-api-key-dialog-title = API-ключ
settings-api-key-target-env = Будет создана переменная среды { $name }.
settings-api-key-target-store = Он будет сохранен в системном магазине как { $name }.
settings-api-key-present = В { $where } уже есть ключ
settings-api-key-absent = В { $where } нет ключа
settings-api-key-needs-name = Сначала дайте учетным данным имя
settings-api-key-deleted = Ключ удален.
settings-api-key-restart = Перезапустите службу, чтобы она ее увидела.
settings-api-key-not-needed = Этот провайдер не использует ключ
