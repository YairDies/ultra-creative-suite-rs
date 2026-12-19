# Ultra Captions — српски (ћирилица).
#
# Traducción automática asistida por el agente (DeepSeek 4.1 Flash) a partir del fichero
# serbio en alfabeto latino que ya existía (sr-Latn.ftl, traducción original de Loc.cs,
# obra de Demir Ajvazi). Se conserva su mismo texto y, sobre todo, su plural completo:
# este fichero SÍ distingue one/few/other, igual que el latino, y es el modelo que le
# falta a las demás lenguas eslavas traducidas por el agente.
#
# Fecha: 2026-11-25. Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.

app-name = Ultra Captions
app-description = Приступачан уређивач титлова: аутоматска транскрипција помоћу локалног Whisper-а и ручно одређивање времена са тастатуре. Део Ultra породице приступачних програма.

status-ready = Спремно.
status-loaded = Учитано: { $file }
status-mark-start = Почетак означен на { $time }.
status-mark-snapped = Рез је померен на најближу реч: { $time }
status-mark-snapped-start = Почетак означен на { $time } (ивица речи)
status-mark-snapped-end = Крај означен на { $time } (ивица речи)
status-word-no-fallback = Транскрипција на нивоу речи нема спољну резерву. Ако Groq није доступан, користиће се транскрипција без времена речи.
status-mark-end = Крај означен на { $time }.
status-transcribing = Транскрипција — ово може потрајати за дуже датотеке...
status-transcription-failed = Транскрипција није успела: { $error }

status-transcription-done = { $count ->
    [one] Транскрипција је готова: { $count_text } ред. Прегледај га и по потреби дотерај време.
    [few] Транскрипција је готова: { $count_text } реда. Прегледај их и по потреби дотерај време.
   *[other] Транскрипција је готова: { $count_text } редова. Прегледај их и по потреби дотерај време.
}

status-imported = { $count ->
    [one] Увезена { $count_text } линија из { $file }.
    [few] Увезене { $count_text } линије из { $file }.
   *[other] Увезено { $count_text } линија из { $file }.
}

status-exported = { $count ->
    [one] Извезена { $count_text } линија у { $file }.
    [few] Извезене { $count_text } линије у { $file }.
   *[other] Извезено { $count_text } линија у { $file }.
}

status-exported-without-words = Ознаке на нивоу речи се не чувају у формату { $format }.



error-whisper-not-found = Шапат мотор није пронађен. Може се преузети из прозора поставки, у Локалним компонентама; ово је ЗККСЦППКЗКС, а не Питхон верзија. Страница пројекта: ЗККСУРЛКЗКС
error-whisper-start = Whisper није могао да се покрене.
error-whisper-no-output = Whisper је завршио, али није направио .srt фајл.
error-open-media = Није могуће отворити фајл: { $error }

toolbar-open-media = Отвори медиј...
toolbar-open-media-help = Отвори медијски фајл
toolbar-transcribe = Транскрибујте медије
toolbar-transcribe-help = Транскрибујте медијску датотеку
toolbar-import-subtitles = Увезите титлове
toolbar-import-subtitles-help = Увезите датотеку титла
toolbar-export-subtitles = Извези титлове
toolbar-export-subtitles-help = Извезите титлове у датотеку
toolbar-new-line = Нови ред (Ctrl+N)
toolbar-new-line-help = Додај нови ред титла
toolbar-delete-line = Обриши ред
toolbar-delete-line-help = Обриши изабрани ред титла

list-captions = Редови титла
column-start = Почетак
column-end = Крај
column-text = Текст

caption-row-label = { $number } од { $total }: { $start } до { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } од { $total }: { $start } – { $end } { $text }
list-empty-line = Празна линија
list-line-shortened = { $text }…

words-show = Покажите речи
words-hide = Сакриј речи
words-count = { $count } речи
words-line = { $text } ({ $start }–{ $end })
words-announce = Речи линије { $number }: { $words }
words-hidden = Речи скривене
words-none = Овај ред нема речи.

frame-label = Кадар видеа
frame-label-state = { $label }: { $state }
frame-previous = Претходни кадар
frame-next = Следећи кадар
frame-position = Кадар { $number }, на { $time }
frame-playing = репродукује се
frame-paused = паузирано на { $time }

timeline-label = Положај репродукције
timeline-position = { $position } of { $duration }
timeline-position-only = Position { $position }

frame-describe = Опиши кадар
frame-description = Кадар на { $time }: { $description }
section-media = Медији
section-frame = Фраме
section-edit = Уређивање
section-translation = Превод
translation-language = Жељени језик: { $language }
translation-tone = Тон: { $tone }
translation-tone-formal = Формално
translation-tone-informal = Неформално
translation-tone-neutral = Неутрално
translation-tone-tecnico = Тецхницал
translation-tone-literario = Књижевна
translation-glossary = Речник појмова, по један у реду, као термин: превод
translation-requirements = Прилагођени захтеви за превод
translation-button = Преведите све редове у { $language }
translation-progress = Напредак превода
translation-progress-text = Превођење, серија { $done } од { $total }
translation-empty = Још увек нема редака за превод.
status-translating = Превођење...
status-translation-done = Превод је завршен: { $translated } редова преведено, { $failed } није успело.
status-translation-failed = Превод није успео: { $error }
status-no-translation-route = Нема конфигурисаних модела превођења. Подесите их у Подешавања, одељак 3.
list-row-translation-failed = { $text } (непреведено)
frame-hint = { $frame }. Стрелице: померите један оквир. Контрола D: опишите га.
frame-no-vision = Ниједан провајдер вида није подешен.
status-focus-failed = Фокус се није померио на ту деоницу.
status-describing = Описујући оквир...

detail-selected-line = Изабрани ред
detail-text-label = Текст:
detail-text-help = Текст титла за изабрани ред
detail-start-label = Почетак:
detail-end-label = Крај:

mark-start = Означи почетак на тренутној позицији ( [ )
mark-start-help = Означи време почетка на тренутној позицији репродукције
mark-end = Означи крај на тренутној позицији ( ] )
mark-end-help = Означи време краја на тренутној позицији репродукције

play-pause = Пусти / пауза (размак)
play-pause-help = Пусти или паузирај репродукцију
playback-position = Позиција репродукције

dialog-filter-media = Медијски фајлови
dialog-filter-subtitles = Датотеке титлова
dialog-filter-all = Сви фајлови
dialog-format = Формат
dialog-save-as = Сачувај као { $format }

close = Затвори

language-announce = Језик: { $language }
language-switch = Пребаци интерфејс на { $language }
menu-settings = Подешавања
menu-interface-language = Језик интерфејса: { $language }
menu-bar-name = Мени подешавања
status-label = Стање

settings-title = Пружаоци вештачке интелигенције
settings-base-url = Основни URL
settings-api-key = API кључ
settings-test-connection = Провери везу
settings-testing = Провера везе...
settings-test-done = Готово
settings-test-failed = Неуспешно
settings-connection-ok = Веза је успешна. Доступни модели: { $count }
settings-connection-error = Грешка: { $reason }
settings-api-key-from-env = Користи се променљива окружења { $name }
settings-api-key-save = Сачувај у системски привезак кључева
settings-api-key-forget = Уклони из системског привеска кључева
settings-api-key-stored = Сачувано у системском привеску кључева
settings-model = Модел
settings-provider-local-whisper = Локални Whisper (није потребан кључ)
settings-save = Сачувај подешавања
settings-hint = Остави адресу празну да се користи локални Whisper.
status-settings-saved = Подешавања су сачувана.
status-line-count = { $count ->
    [one] { $count_text } линија титла
    [few] { $count_text } линије титла
   *[other] { $count_text } линија титла
}
error-missing-key = Удаљени пружалац захтева API кључ.
error-settings = Није могуће сачувати подешавања: { $error }
error-no-media = Ниједан медијски фајл није отворен.

media-info = Подаци о медију за { $file }
media-duration = Трајање: { $duration }
media-no-duration = Трајање: непознато
media-audio = Звук: { $channels } канала на { $rate } Hz
media-no-audio = Нема звучне траке
media-has-video = Видео трака: постоји
media-no-video = Видео трака: не постоји

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Додај пружаоца
settings-section-providers = 2. Подешени пружаоци
settings-section-chains = 3. Ланци пружалаца
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Одељак: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } од { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = доступно
settings-add-pending = прво попуните обавезна поља
# El selector de modelos y su estado.
settings-model-selector = Whisper модел
settings-model-pending = { $name }: чека преузимање
settings-model-downloading-name = { $name }: преузимање... { $percent } %
settings-model-ready = { $name }: спреман за употребу
settings-model-delete = Уклони модел { $name }
settings-model-deleted = Модел { $name } је уклоњен
settings-model-delete-failed = Није успело уклањање модела: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper модели






settings-providers = Пружаоци
settings-provider = Пружалац
settings-identifier = Идентификатор
settings-name = Назив
settings-api-flavour = Дијалекат API-ја
settings-credential-kind = Врста акредитива
settings-credential-env = Променљива окружења
settings-credential-keyring = Системски привезак кључева
settings-credential-none = Нема (локална услуга)
settings-credential-name = Назив променљиве или уноса привеска кључева
settings-credential-missing = Недостаје назив акредитива.
settings-capabilities = Могућности
settings-add-provider = Додај пружаоца
settings-edit = Уреди
settings-remove = Уклони
settings-remove-confirm = Уклонити пружаоца { $name }?
settings-cancel = Откажи
settings-remove-yes = Да, уклони
settings-remove-no = Не
settings-move-up = Помери горе
settings-move-down = Помери доле
settings-add-to-chain = Додај у ланац
settings-no-chain = Нема ланца: још га нико не опслужује
settings-ready = Спремно
settings-unavailable = Није доступно: { $reason }
settings-status = Стање подешавања
settings-saved = Подешавања су сачувана.
settings-provider-saved = Пружалац је сачуван.
settings-provider-removed = Пружалац је уклоњен.
settings-done = Готово.
# ── Componentes locales ────────────────────
settings-local-components = Локалне компоненте
settings-local-intro = Све на овој страници преузима се у вашу сопствену фасциклу. У систем се ништа не инсталира.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg је потребан за обраду звука и видеа. Без њега апликација не може да транскрибује видео датотеке.
settings-ffmpeg-install = Провери или инсталирај FFmpeg
settings-ffmpeg-installed = Инсталирано у { $path }
settings-ffmpeg-missing = Није пронађено
settings-ffmpeg-downloading = Преузимање...
settings-ffmpeg-progress = Преузимање: { $percent } %
settings-ffmpeg-unpacking = Распакивање...
settings-whisper-engine = Whisper мотор
settings-whisper-help = Мотор није укључен. Преузмите га помоћу дугмета испод или ручно инсталирајте вхиспер.цпп са хттпс://гитхуб.цом/ггмл-орг/вхиспер.цпп. Апликација сама проналази вхиспер-цли: на ПАТХ, поред апликације или тамо где је већ била конфигурисана.
settings-whisper-download = Проверите или преузмите ЗККСЦППКЗКС
settings-models = GGML модели
settings-model-download = Преузми
settings-model-cached = У кешу
settings-model-downloading = Преузимање...
settings-tree-announce = Стабло секција: { $section }
settings-tree-focus-failed = Фокус није могао да се пребаци на стабло секција.
settings-method-title = Како га инсталирати
settings-method-ask = Изабери начин инсталације:
settings-method-download = Директно преузимање
settings-method-install = Инсталирај
settings-method-none = Ниједан инсталирани алат не уме то сам.
settings-method-failed = { $method } није могао да га инсталира: { $reason }. Покушано је: { $command }
settings-path-added = Фасцикла додата у PATH: { $path } (уноси { $before } -> { $after }).
settings-path-already = Фасцикла { $path } је већ била у PATH ({ $before } уноса).
settings-path-restart = Одјави се и пријави поново да би то видели програми који су већ отворени.
settings-path-failed = Није могло да се дода { $path } у PATH: { $reason }
settings-model-no-engine = Модели стоје у фасцикли models whisper.cpp мотора, па је мотор први: користи дугме изнад.
settings-discovery-started = Откривање могућности модела...
settings-discovery-done = { $models } модели, { $confirmed } са потврђеном способношћу.
settings-discovery-failed = Провајдер је сачуван, али његове могућности нису могле бити откривене: { $reason }
settings-discovery-no-key = Провајдер је сачуван. Не постоји кључ којим би се откриле његове могућности.
settings-chain-title = Модел ланца по вештини
settings-chain-capability = Вештина
settings-chain-capability-name = Вештина ланца
settings-chain-add = Додајте модел у ланац { $capability }
settings-chain-add-empty = Нису откривени модели за ову вештину. Конфигуришите добављача у Цтрл+1.
settings-chain-empty = Још нема модела у ланцу { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Померите { $model } од { $provider } горе, приоритет { $position }
settings-chain-down = Померите { $model } од { $provider } надоле, приоритет { $position }
settings-chain-remove = Уклоните { $model } од { $provider } из ланца
settings-chain-capability-changed = Вештина: { $capability }
settings-chain-model-added = { $model } је додат у ланац { $capability }
settings-chain-model-removed = { $model } уклоњен из ланца
settings-chain-default-model = п
settings-provider-added-cleared = Додан је провајдер { $id }. Образац је очишћен.
settings-chain-list-name = Модели у ланцу { $capability }.
settings-chain-row-accessible = Модел { $model }, добављач { $provider }, приоритет { $position }
settings-saved-without-service = Сачувано. Услуга не ради; користиће ову конфигурацију када се покрене.
settings-saved-reloaded = Сачувано. Услуга већ користи нову конфигурацију (ревизија { $revision }).
settings-saved-not-applied = Сачувано, али услуга је није применила: { $reason }
settings-chain-add-complete = Сваки откривени модел који то може да уради већ је у ланцу. Уклоните један да бисте га променили.
transcribe-dialog-title = Транскрибујте медије
transcribe-dialog-language = Аудио језик
transcribe-action = Транскрибовати
cancel = Откажи
settings-api-key-add = Додај кључ
settings-api-key-manage = Управљај кључем
settings-api-key-create = Креирај
settings-api-key-replace = Замените
settings-api-key-close = Затвори
settings-api-key-dialog-title = АПИ кључ
settings-api-key-target-env = The environment variable { $name } will be created
settings-api-key-target-store = It will be saved in the system store as { $name }
settings-api-key-present = There is already a key in { $where }
settings-api-key-absent = There is no key in { $where }
settings-api-key-needs-name = Прво дајте име акредитива
settings-api-key-deleted = Кључ је избрисан
settings-api-key-restart = Поново покрените услугу тако да је види
settings-api-key-not-needed = Овај провајдер не користи кључ
