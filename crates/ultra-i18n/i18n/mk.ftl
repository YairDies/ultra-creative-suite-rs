# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Macedonian (mk).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en macedonio (CLDR: one, other):
# a diferencia del serbio o el búlgaro antiguo, aquí no hay formas «few»/«many» que cubrir.

app-name = Ultra Captions
app-description = Достапен уредувач на титлови што комбинира автоматско препишување со локален Whisper и поставување време од тастатурата. Дел од семејството Ultra достапни програми.

status-ready = Подготвено.
status-loaded = Вчитано: { $file }
status-mark-start = Почетокот е означен во { $time }.
status-mark-snapped = Сечењето е преместено до најблискиот збор: { $time }
status-mark-snapped-start = Почеток означен на { $time } (раб на зборот)
status-mark-snapped-end = Крајот означен на { $time } (раб на зборот)
status-word-no-fallback = Транскрипцијата на ниво на збор нема надворешна резерва. Ако Groq не е достапен, ќе се користи транскрипција без времиња на зборовите.
status-mark-end = Крајот е означен во { $time }.
status-transcribing = Се препишува - ова може да потрае некое време за подолги датотеки...
status-transcription-failed = Препишувањето не успеа: { $error }

status-transcription-done = { $count ->
    [one] Препишувањето е готово: { $count_text } ред. Проверете ги времињата и по потреба исправете.
   *[other] Препишувањето е готово: { $count_text } реда. Проверете ги времињата и по потреба исправете.
}

status-imported = { $count ->
    [one] Увезен е { $count_text } ред од { $file }.
   *[other] Увезени се { $count_text } реда од { $file }.
}

status-exported = { $count ->
    [one] Извезен е { $count_text } ред во { $file }.
   *[other] Извезени се { $count_text } реда во { $file }.
}

status-exported-without-words = Ознаките на ниво на збор не се зачувуваат во формат { $format }.



error-whisper-not-found = Моторот на шепот не е пронајден. Може да се преземе од прозорецот за поставки, во Локални компоненти; ова е whisper.cpp, а не верзијата на Python. Страница на проектот: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Не можеше да се стартува процесот на Whisper.
error-whisper-no-output = Whisper заврши, но не создаде .srt датотека.
error-open-media = Датотеката не можеше да се отвори: { $error }

toolbar-open-media = Отвори медиум...
toolbar-open-media-help = Отвори медиумска датотека
toolbar-transcribe = Транскрипција на медиуми
toolbar-transcribe-help = Транскрипирајте ја медиумската датотека
toolbar-import-subtitles = Увезете преводи
toolbar-import-subtitles-help = Увезете датотека со титл
toolbar-export-subtitles = Извезете преводи
toolbar-export-subtitles-help = Извезете ги преводите во датотека
toolbar-new-line = Нов ред (Ctrl+N)
toolbar-new-line-help = Додај нов ред титлови
toolbar-delete-line = Избриши ред
toolbar-delete-line-help = Избриши го избраниот ред титлови

list-captions = Редови титлови
column-start = Почеток
column-end = Крај
column-text = Текст

caption-row-label = { $number } од { $total }: { $start } до { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } од { $total }: { $start } – { $end } { $text }
list-empty-line = Празна линија
list-line-shortened = { $text }…

words-show = Покажете зборови
words-hide = Скриј зборови
words-count = { $count } зборови
words-line = { $text } ({ $start }–{ $end })
words-announce = Зборови од редот { $number }: { $words }
words-hidden = Скриени зборови
words-none = Оваа линија нема зборови.

frame-label = Кадар од видео
frame-label-state = { $label }: { $state }
frame-previous = Претходен кадар
frame-next = Следен кадар
frame-position = Кадар { $number }, во { $time }
frame-playing = Видеото се репродуцира
frame-paused = Видеото е паузирано на { $time }

timeline-label = Позиција за репродукција
timeline-position = { $position } од { $duration }
timeline-position-only = Позиција { $position }

frame-describe = Опиши го кадарот
frame-description = Кадар во { $time }: { $description }
section-media = Медиуми
section-frame = Рамка
section-edit = Уредување
section-translation = Превод
translation-language = Целен јазик: { $language }
translation-tone = Тон: { $tone }
translation-tone-formal = Формално
translation-tone-informal = Неформално
translation-tone-neutral = Неутрален
translation-tone-tecnico = Технички
translation-tone-literario = Литературен
translation-glossary = Речник на термини, по еден по ред, како термин: превод
translation-requirements = Прилагодени барања за превод
translation-button = Преведете ги сите редови на { $language }
translation-progress = Напредок во преводот
translation-progress-text = Преведување, серија { $done } од { $total }
translation-empty = Сè уште нема линии за преведување.
status-translating = Се преведува...
status-translation-done = Преводот е завршен: { $translated } преведени редови, { $failed } не успеа.
status-translation-failed = Преводот не успеа: { $error }
status-no-translation-route = Нема конфигурирани модели на превод. Поставете ги во Поставки, дел 3.
list-row-translation-failed = { $text } (непреведено)
frame-hint = { $frame }. Стрелки: поместете една рамка. Контрола Д: опишете ја.
frame-no-vision = Не е поставен давател на вид.
status-focus-failed = Фокусот не се пресели во тој дел.
status-describing = Опишувајќи ја рамката...

detail-selected-line = Избран ред
detail-text-label = Текст:
detail-text-help = Текст на титловите од избраниот ред
detail-start-label = Почеток:
detail-end-label = Крај:

mark-start = Означи почеток во тековната позиција ( [ )
mark-start-help = Означи го времето на почеток во тековната позиција на репродукција
mark-end = Означи крај во тековната позиција ( ] )
mark-end-help = Означи го времето на крај во тековната позиција на репродукција

play-pause = Репродуцирај / Пауза (Празно место)
play-pause-help = Репродуцирај или паузирај
playback-position = Позиција на репродукција

dialog-filter-media = Медиумски датотеки
dialog-filter-subtitles = Датотеки со титлови
dialog-filter-all = Сите датотеки
dialog-format = Формат
dialog-save-as = Зачувај како { $format }

close = Затвори

language-announce = Јазик: { $language }
language-switch = Префрли го интерфејсот на { $language }
menu-settings = Поставки
menu-interface-language = Јазик на интерфејс: { $language }
menu-bar-name = Мени за поставки
status-label = Состојба

settings-title = AI добавувачи
settings-base-url = Основен URL
settings-api-key = API клуч
settings-test-connection = Провери врска
settings-testing = Проверка на врската...
settings-test-done = Готово
settings-test-failed = Неуспешно
settings-connection-ok = Врската е успешна. Достапни модели: { $count }
settings-connection-error = Грешка: { $reason }
settings-api-key-from-env = Се користи променливата на околината { $name }
settings-api-key-save = Зачувај во системскиот приврзок за клучеви
settings-api-key-forget = Отстрани од системскиот приврзок за клучеви
settings-api-key-stored = Зачувано во системскиот приврзок за клучеви
settings-model = Модел
settings-provider-local-whisper = Локален Whisper (не е потребен клуч)
settings-save = Зачувај поставки
settings-hint = Оставете ја адресата празна за да користите локален Whisper.
status-settings-saved = Поставките се зачувани.
status-line-count = { $count ->
    [one] { $count_text } ред титлови
   *[other] { $count_text } реда титлови
}
error-missing-key = На далечински добавувач му треба API клуч.
error-settings = Поставките не можеа да се зачуваат: { $error }
error-no-media = Нема отворена медиумска датотека.

media-info = Медиумски информации за { $file }
media-duration = Времетраење: { $duration }
media-no-duration = Времетраење: непознато
media-audio = Аудио: { $channels } канали на { $rate } Hz
media-no-audio = Нема аудио патека
media-has-video = Видео патека: има
media-no-video = Видео патека: нема

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Додај добавувач
settings-section-providers = 2. Поставени добавувачи
settings-section-chains = 3. Синџири на добавувачи
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Оддел: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } од { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = достапно
settings-add-pending = прво пополнете ги задолжителните полиња
# El selector de modelos y su estado.
settings-model-selector = Модел Whisper
settings-model-pending = { $name }: чека преземање
settings-model-downloading-name = { $name }: се презема... { $percent } %
settings-model-ready = { $name }: подготвен за употреба
settings-model-delete = Отстрани го моделот { $name }
settings-model-deleted = Моделот { $name } е отстранет
settings-model-delete-failed = Моделот не можеше да се отстрани: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Модели Whisper






settings-providers = Добавувачи
settings-provider = Добавувач
settings-identifier = Идентификатор
settings-name = Име
settings-api-flavour = Дијалект на API
settings-credential-kind = Тип на акредитиви
settings-credential-env = Променлива на околината
settings-credential-keyring = Системски приврзок за клучеви
settings-credential-none = Нема (локална услуга)
settings-credential-name = Име на променливата или на записот во приврзокот за клучеви
settings-credential-missing = Недостасува името на акредитивите.
settings-capabilities = Можности
settings-add-provider = Додај добавувач
settings-edit = Уреди
settings-remove = Отстрани
settings-remove-confirm = Да се отстрани добавувачот { $name }?
settings-cancel = Откажи
settings-remove-yes = Да, отстрани
settings-remove-no = Не
settings-move-up = Премести нагоре
settings-move-down = Премести надолу
settings-add-to-chain = Додај во синџирот
settings-no-chain = Нема синџир: сè уште никој не го служи
settings-ready = Подготвено
settings-unavailable = Недостапно: { $reason }
settings-status = Состојба на поставките
settings-saved = Поставките се зачувани.
settings-provider-saved = Добавувачот е зачуван.
settings-provider-removed = Добавувачот е отстранет.
settings-done = Готово.
# ── Componentes locales ────────────────────
settings-local-components = Локални компоненти
settings-local-intro = Сè што е на оваа страница се презема во вашата сопствена папка. Ништо не се инсталира во системот.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg е потребен за обработка на звук и видео. Без него апликацијата не може да транскрибира видео-датотеки.
settings-ffmpeg-install = Провери или инсталирај FFmpeg
settings-ffmpeg-installed = Инсталирано во { $path }
settings-ffmpeg-missing = Не е најдено
settings-ffmpeg-downloading = Се презема...
settings-ffmpeg-progress = Се презема: { $percent } %
settings-ffmpeg-unpacking = Се отпакува...
settings-whisper-engine = Whisper-мотор
settings-whisper-help = Моторот не е вклучен. Преземете го со копчето подолу или инсталирајте го whisper.cpp рачно од https://github.com/ggml-org/whisper.cpp. Апликацијата наоѓа whisper-cli сама по себе: на ПАТ, до апликацијата или каде што веќе била конфигурирана.
settings-whisper-download = Проверете или преземете го whisper.cpp
settings-models = GGML-модели
settings-model-download = Преземи
settings-model-cached = Во кешот
settings-model-downloading = Се презема...
settings-tree-announce = Дрво на секции: { $section }
settings-tree-focus-failed = Не може да се премести фокусот на дрвото на делови.
settings-method-title = Како да го инсталирате
settings-method-ask = Изберете метод за инсталација:
settings-method-download = Директно преземање
settings-method-install = Инсталирајте
settings-method-none = Ниту една инсталирана алатка не знае како да го направи тоа самостојно.
settings-method-failed = { $method } не ​​можеше да го инсталира: { $reason }. Се обиде: { $command }
settings-path-added = Додадена е папка на PATH: { $path } ({ $before } -> { $after } записи).
settings-path-already = Папката { $path } веќе беше на PATH (записи { $before }).
settings-path-restart = Одјавете се и вратете се за да го видат програмите што се веќе отворени.
settings-path-failed = Не може да се додаде { $path } на ПАТКАТА: { $reason }
settings-model-no-engine = Моделите живеат во папката модели на моторот whisper.cpp, така што моторот е на прво место: користете го копчето погоре.
settings-discovery-started = Откривајќи ги можностите на моделот...
settings-discovery-done = Модели { $models }, { $confirmed } со потврдена способност.
settings-discovery-failed = Провајдерот е зачуван, но неговите способности не може да се откријат: { $reason }
settings-discovery-no-key = Провајдерот е зачуван. Нема клуч за откривање на неговите способности.
settings-chain-title = Модел на синџир по вештина
settings-chain-capability = Вештина
settings-chain-capability-name = Вештина со синџири
settings-chain-add = Додадете модел во ланецот { $capability }
settings-chain-add-empty = Не се откриени модели за оваа вештина. Конфигурирајте провајдер во Ctrl+1.
settings-chain-empty = Сè уште нема модел во ланецот { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Поместете го { $model } од { $provider } нагоре, приоритет { $position }
settings-chain-down = Поместете го { $model } од { $provider } надолу, приоритет { $position }
settings-chain-remove = Отстранете го { $model } од { $provider } од ланецот
settings-chain-capability-changed = Вештина: { $capability }
settings-chain-model-added = { $model } додаден во ланецот { $capability }
settings-chain-model-removed = { $model } отстранет од ланецот
settings-chain-default-model = с
settings-provider-added-cleared = Додаден е провајдер { $id }. Формата е исчистена.
settings-chain-list-name = Модели во синџирот { $capability }.
settings-chain-row-accessible = Модел { $model }, давател { $provider }, приоритет { $position }
settings-saved-reloaded = Зачувано. Услугата веќе ја користи новата конфигурација (ревизија { $revision }).
settings-saved-without-service = Зачувано. Услугата не работи; ќе ја користи оваа конфигурација кога ќе започне.
settings-saved-not-applied = Зачувано, но услугата не го примени: { $reason }
settings-chain-add-complete = Секој откриен модел што може да го направи тоа е веќе во синџирот. Отстранете еден за да го промените.
transcribe-dialog-title = Транскрипција на медиумите
transcribe-dialog-language = Аудио јазик
transcribe-action = Транскрипција
cancel = Откажи
settings-api-key-add = Додај клуч
settings-api-key-manage = Управувај со клучот
settings-api-key-create = Креирај
settings-api-key-replace = Заменете
settings-api-key-close = Затвори
settings-api-key-dialog-title = API клуч
settings-api-key-target-env = Променливата на животната средина { $name } ќе се креира
settings-api-key-target-store = Ќе се зачува во системската продавница како { $name }
settings-api-key-present = Веќе има клуч во { $where }
settings-api-key-absent = Нема клуч во { $where }
settings-api-key-needs-name = Прво дајте му име на акредитивата
settings-api-key-deleted = Клучот е избришан
settings-api-key-restart = Рестартирајте ја услугата за да ја види
settings-api-key-not-needed = Овој провајдер не користи клуч
