# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Belarusian (be).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other, con la forma de «many» (de 5 en adelante) en la rama por
# defecto, que es donde Fluent la busca. La rama [few] cubre los recuentos cuyo último dígito es
# 2, 3 o 4 —salvo 12, 13 y 14—, que es la regla bielorrusa para el genitivo singular:  «1 радок», «3 радкі», «5 радкоў».

app-name = Ultra Captions
app-description = Даступны рэдактар субтытраў, які спалучае аўтаматычную транскрыпцыю з лакальным Whisper і ўсталяванне часу з клавіятуры. Частка сям'і Ultra даступных праграм.

status-ready = Гатово.
status-loaded = Загружана: { $file }
status-mark-start = Пачатак пазначаны ў { $time }.
status-mark-snapped = Разрэз перанесены да найбліжэйшага слова: { $time }
status-mark-snapped-start = Пачатак пазначаны ў { $time } (край слова)
status-mark-snapped-end = Канец пазначаны ў { $time } (край слова)
status-word-no-fallback = Транскрыпцыя на ўзроўні слоў не мае знешняга рэзерву. Калі Groq недаступны, транскрыпцыя будзе выканана без часу слоў.
status-mark-end = Канец пазначаны ў { $time }.
status-transcribing = Транскрыпцыя - гэта можа заняць некаторы час для больш доўгіх файлаў...
status-transcription-failed = Транскрыпцыя не ўдалася: { $error }

status-transcription-done = { $count ->
    [one] Транскрыпцыя завершана: { $count_text } радок. Праверце і пры неабходнасці папраўце час.
    [few] Транскрыпцыя завершана: { $count_text } радкі. Праверце і пры неабходнасці папраўце час.
   *[other] Транскрыпцыя завершана: { $count_text } радкоў. Праверце і пры неабходнасці папраўце час.
}

status-imported = { $count ->
    [one] Імпартаваны { $count_text } радок з { $file }.
    [few] Імпартаваныя { $count_text } радкі з { $file }.
   *[other] Імпартавана { $count_text } радкоў з { $file }.
}

status-exported = { $count ->
    [one] Экспартаваны { $count_text } радок у { $file }.
    [few] Экспартаваныя { $count_text } радкі ў { $file }.
   *[other] Экспартавана { $count_text } радкоў у { $file }.
}

status-exported-without-words = Адзнакі ўзроўню слоў не захоўваюцца ў фармаце { $format }.



error-whisper-not-found = Рухавік Whisper не знойдзены. Яго можна загрузіць з акна налад у лакальных кампанентах; гэта whisper.cpp, а не версія Python. Старонка праекта: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Не ўдалося запусціць працэс Whisper.
error-whisper-no-output = Whisper завяршыўся, але не стварыў файл .srt.
error-open-media = Не ўдалося адкрыць файл: { $error }

toolbar-open-media = Адкрыць медыя...
toolbar-open-media-help = Адкрыць медыяфайл
toolbar-transcribe = Транскрыбаваць носьбіты
toolbar-transcribe-help = Расшыфруйце медыяфайл
toolbar-import-subtitles = Імпартаваць субтытры
toolbar-import-subtitles-help = Імпартаваць файл субтытраў
toolbar-export-subtitles = Экспарт субтытраў
toolbar-export-subtitles-help = Экспартаваць субтытры ў файл
toolbar-new-line = Новы радок (Ctrl+N)
toolbar-new-line-help = Дадаць новы радок субтытраў
toolbar-delete-line = Выдаліць радок
toolbar-delete-line-help = Выдаліць выбраны радок субтытраў

list-captions = Радкі субтытраў
column-start = Пачатак
column-end = Канец
column-text = Тэкст

caption-row-label = { $number } ад { $total }: { $start } да { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } з { $total }: { $start } – { $end } { $text }
list-empty-line = Пусты радок
list-line-shortened = { $text }…

words-show = Паказаць словы
words-hide = Схаваць словы
words-count = { $count } словы
words-line = { $text } ({ $start }–{ $end })
words-announce = Словы радка { $number }: { $words }
words-hidden = Словы схаваныя
words-none = У гэтым радку няма слоў.

frame-label = Кадр для відэа
frame-label-state = { $label }: { $state }
frame-previous = Папярэдні кадр
frame-next = Наступны кадр
frame-position = Рама { $number }, { $time }
frame-playing = Прайграваецца відэа
frame-paused = Відэа прыпынена на { $time }

timeline-label = Пазіцыя прайгравання
timeline-position = { $position } з { $duration }
timeline-position-only = Пазіцыя { $position }

frame-describe = Апішыце кадр
frame-description = Кадр у { $time }: { $description }
section-media = СМІ
section-frame = Каркас
section-edit = Рэдагаванне
section-translation = Пераклад
translation-language = Мова перакладу: { $language }
translation-tone = Тон: { $tone }
translation-tone-formal = Афіцыйны
translation-tone-informal = Нефармальныя
translation-tone-neutral = Нейтральны
translation-tone-tecnico = Тэхнічны
translation-tone-literario = Літаратурная
translation-glossary = Гласарый тэрмінаў, па адным у радку, як тэрмін: пераклад
translation-requirements = Індывідуальныя патрабаванні да перакладу
translation-button = Перакласці ўсе радкі на { $language }
translation-progress = Ход перакладу
translation-progress-text = Пераклад, партыя { $done } з { $total }
translation-empty = Пакуль няма радкоў для перакладу.
status-translating = Пераклад...
status-translation-done = Пераклад скончаны: перакладзена { $translated } радкоў, { $failed } не атрымалася.
status-translation-failed = Збой перакладу: { $error }
status-no-translation-route = Няма наладжаных мадэляў перакладу. Наладзьце іх у Наладах, раздзел 3.
list-row-translation-failed = { $text } (без перакладу)
frame-hint = { $frame }. Стрэлкі: перамяшчэнне на адзін кадр. Кантроль D: апішыце гэта.
frame-no-vision = Пастаўшчык бачання не наладжаны.
status-focus-failed = Фокус не перамясціўся на гэты раздзел.
status-describing = Апісанне кадра...

detail-selected-line = Выбраны радок
detail-text-label = Тэкст:
detail-text-help = Тэкст субтытраў выбранага радка
detail-start-label = Пачатак:
detail-end-label = Канец:

mark-start = Пазначыць пачатак у бягучай пазіцыі ( [ )
mark-start-help = Пазначыць час пачатку ў бягучай пазіцыі прайгравання
mark-end = Пазначыць канец у бягучай пазіцыі ( ] )
mark-end-help = Пазначыць час канца ў бягучай пазіцыі прайгравання

play-pause = Прайграць / Пауза (Прабел)
play-pause-help = Прайграць або прыпыніць
playback-position = Пазіцыя прайгравання

dialog-filter-media = Медыяфайлы
dialog-filter-subtitles = Файлы субтытраў
dialog-filter-all = Усе файлы
dialog-format = фармат
dialog-save-as = Захаваць як { $format }

close = Закрыць

language-announce = Мова: { $language }
language-switch = Пераключыць інтэрфейс на { $language }
menu-settings = Налады
menu-interface-language = Мова інтэрфейсу: { $language }
menu-bar-name = Меню налад
status-label = Стан

settings-title = Пастаўшчыкі ШІ
settings-base-url = Базавы URL
settings-api-key = Ключ API
settings-test-connection = Праверыць злучэнне
settings-testing = Праверка злучэння...
settings-test-done = Завершана
settings-test-failed = Не ўдалося
settings-connection-ok = Злучэнне паспяховае. Даступныя мадэлі: { $count }
settings-connection-error = Памылка: { $reason }
settings-api-key-from-env = Выкарыстоўваецца зменная асяроддзя { $name }
settings-api-key-save = Захаваць у сістэмным сховішчы ключоў
settings-api-key-forget = Выдаліць з сістэмнага сховішча ключоў
settings-api-key-stored = Захавана ў сістэмным сховішчы ключоў
settings-model = Мадэль
settings-provider-local-whisper = Лакальны Whisper (ключ не патрэбны)
settings-save = Захаваць налады
settings-hint = Пакіньце адрас пустым, каб выкарыстоўваць лакальны Whisper.
status-settings-saved = Налады захаваны.
status-line-count = { $count ->
    [one] { $count_text } радок субтытраў
    [few] { $count_text } радкі субтытраў
   *[other] { $count_text } радкоў субтытраў
}
error-missing-key = Аддаленаму пастаўшчыку патрэбны ключ API.
error-settings = Не ўдалося захаваць налады: { $error }
error-no-media = Ніякі медыяфайл не адкрыты.

media-info = Інфармацыя пра медыя { $file }
media-duration = Працягласць: { $duration }
media-no-duration = Працягласць: невядомая
media-audio = Аўдыё: { $channels } каналаў пры { $rate } Hz
media-no-audio = Няма аўдыядарожкі
media-has-video = Відэадарожка: ёсць
media-no-video = Відэадарожка: няма

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Дадаць правайдэра
settings-section-providers = 2. Наладжаныя правайдэры
settings-section-chains = 3. Ланцужкі правайдэраў
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Раздзел: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } з { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = даступна
settings-add-pending = спярша запоўніце абавязковыя палі
# El selector de modelos y su estado.
settings-model-selector = Мадэль Whisper
settings-model-pending = { $name }: чакае спампоўкі
settings-model-downloading-name = { $name }: спампоўванне... { $percent } %
settings-model-ready = { $name }: гатова да выкарыстання
settings-model-delete = Выдаліць мадэль { $name }
settings-model-deleted = Мадэль { $name } выдалена
settings-model-delete-failed = Не ўдалося выдаліць мадэль: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Мадэлі Whisper






settings-providers = Правайдэры
settings-provider = Правайдэр
settings-identifier = Ідэнтыфікатар
settings-name = Назва
settings-api-flavour = Дыялект API
settings-credential-kind = Тып уліковых даных
settings-credential-env = Зменная асяроддзя
settings-credential-keyring = Сістэмнае сховішча ключоў
settings-credential-none = Няма (лакальная служба)
settings-credential-name = Назва зменнай або запісу сховішча ключоў
settings-credential-missing = Назва ўліковых даных адсутнічае.
settings-capabilities = Магчымасці
settings-add-provider = Дадаць правайдэра
settings-edit = Рэдагаваць
settings-remove = Выдаліць
settings-remove-confirm = Выдаліць правайдэра { $name }?
settings-cancel = Скасаваць
settings-remove-yes = Так, выдаліць
settings-remove-no = Не
settings-move-up = Перамясціць уверх
settings-move-down = Перамясціць уніз
settings-add-to-chain = Дадаць у ланцуг
settings-no-chain = Ланцуга няма: пакуль ніхто не абслугоўвае
settings-ready = Гатовы
settings-unavailable = Недаступна: { $reason }
settings-status = Стан канфігурацыі
settings-saved = Канфігурацыя захавана.
settings-provider-saved = Правайдэр захаваны.
settings-provider-removed = Правайдэр выдалены.
settings-done = Гатова.
# ── Componentes locales ────────────────────
settings-local-components = Лакальныя кампаненты
settings-local-intro = Усё на гэтай старонцы спампоўваецца ў вашу ўласную папку. У сістэму нічога не ўсталёўваецца.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg патрэбны для апрацоўкі гуку і відэа. Без яго праграма не можа расшыфроўваць відэафайлы.
settings-ffmpeg-install = Праверыць або ўсталяваць FFmpeg
settings-ffmpeg-installed = Усталявана ў { $path }
settings-ffmpeg-missing = Не знойдзена
settings-ffmpeg-downloading = Спампоўванне...
settings-ffmpeg-progress = Спампоўванне: { $percent } %
settings-ffmpeg-unpacking = Распакоўванне...
settings-whisper-engine = Рухавік Whisper
settings-whisper-help = Рухавік не ўваходзіць. Спампуйце яго кнопкай ніжэй або ўручную ўсталюйце whisper.cpp з https://github.com/ggml-org/whisper.cpp. Прыкладанне самастойна знаходзіць whisper-cli: у PATH, побач з прылажэннем або там, дзе яно ўжо было настроена.
settings-whisper-download = Праверце або загрузіце whisper.cpp
settings-models = Мадэлі GGML
settings-model-download = Спампаваць
settings-model-cached = У кэшы
settings-model-downloading = Спампоўванне...
settings-tree-announce = Дрэва раздзелаў: { $section }
settings-tree-focus-failed = Не атрымалася перамясціць фокус на дрэва раздзелаў.
settings-method-title = Як яго ўсталяваць
settings-method-ask = Выберыце спосаб ўстаноўкі:
settings-method-download = Прамая загрузка
settings-method-install = Усталяваць
settings-method-none = Ні адзін усталяваны інструмент не ведае, як зрабіць гэта самастойна.
settings-method-failed = { $method } не ​​можа ўсталяваць: { $reason }. Ён спрабаваў: { $command }
settings-path-added = Папка дададзена ў PATH: { $path } (запісы { $before } -> { $after }).
settings-path-already = Папка { $path } ужо была на PATH (запісы { $before }).
settings-path-restart = Выйдзіце і зноў увайдзіце, каб праграмы, якія ўжо адкрыты, бачылі гэта.
settings-path-failed = Не атрымалася дадаць { $path } у PATH: { $reason }
settings-model-no-engine = Мадэлі знаходзяцца ў тэчцы models рухавіка whisper.cpp, таму рухавік стаіць на першым месцы: выкарыстоўвайце кнопку вышэй.
settings-discovery-started = Выяўленне магчымасцей мадэлі...
settings-discovery-done = Мадэлі { $models }, { $confirmed } з пацверджанай магчымасцю.
settings-discovery-failed = Правайдэр захаваны, але не ўдалося выявіць яго магчымасці: { $reason }
settings-discovery-no-key = Правайдэр захаваны. Няма ключа, каб выявіць яго магчымасці.
settings-chain-title = Мадэляваць ланцужок па майстэрству
settings-chain-capability = Майстэрства
settings-chain-capability-name = Навык ланцуга
settings-chain-add = Дадайце мадэль у сетку { $capability }
settings-chain-add-empty = Для гэтага навыку не знойдзена мадэляў. Наладзьце пастаўшчыка з дапамогай Ctrl+1.
settings-chain-empty = У сетцы { $capability } пакуль няма мадэляў.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Перамясціць { $model } з { $provider } уверх, прыярытэт { $position }
settings-chain-down = Перамясціць { $model } з { $provider } уніз, прыярытэт { $position }
settings-chain-remove = Выдаліце ​​​​{ $model } з { $provider } з ланцужка
settings-chain-capability-changed = Навык: { $capability }
settings-chain-model-added = { $model } дададзены ў ланцуг { $capability }
settings-chain-model-removed = { $model } выдалены з ланцужка
settings-chain-default-model = м
settings-provider-added-cleared = Дададзены пастаўшчык { $id }. Форма ачышчана.
settings-chain-list-name = Мадэлі ў сетцы { $capability }.
settings-chain-row-accessible = Мадэль { $model }, пастаўшчык { $provider }, прыярытэт { $position }
settings-saved-reloaded = Захавана. Сэрвіс ужо выкарыстоўвае новую канфігурацыю (рэвізія { $revision }).
settings-saved-without-service = Захавана. Служба не працуе; ён будзе выкарыстоўваць гэтую канфігурацыю пры запуску.
settings-saved-not-applied = Захавана, але сэрвіс не прымяніў: { $reason }
settings-chain-add-complete = Кожная знойдзеная мадэль, якая можа гэта зрабіць, ужо ў ланцужку. Выдаліце ​​адзін, каб змяніць яго.
transcribe-dialog-title = Транскрыбаваць медыя
transcribe-dialog-language = Мова аўдыё
transcribe-action = Расшыфруйце
cancel = Адмяніць
settings-api-key-add = Дадаць ключ
settings-api-key-manage = Кіраваць ключом
settings-api-key-create = Ствараць
settings-api-key-replace = Замяніць
settings-api-key-close = Блізка
settings-api-key-dialog-title = Ключ API
settings-api-key-target-env = Будзе створана зменная асяроддзя { $name }
settings-api-key-target-store = Ён будзе захаваны ў сістэмнай краме як { $name }
settings-api-key-present = У { $where } ужо ёсць ключ
settings-api-key-absent = У { $where } няма ключа
settings-api-key-needs-name = Спачатку дайце імя ўліковым даным
settings-api-key-deleted = Ключ выдалены
settings-api-key-restart = Перазапусціце службу, каб яна ўбачыла гэта
settings-api-key-not-needed = Гэты пастаўшчык не выкарыстоўвае ключ
