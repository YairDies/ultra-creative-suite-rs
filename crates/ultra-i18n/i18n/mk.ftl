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
status-mark-end = Крајот е означен во { $time }.
status-transcribing = Се препишува со Whisper — кај долгите датотеки може да потрае…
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

error-whisper-not-found = Whisper не е пронајден. Инсталирајте го со: pip install openai-whisper (потребни се Python и ffmpeg).
error-whisper-start = Не можеше да се стартува процесот на Whisper.
error-whisper-no-output = Whisper заврши, но не создаде .srt датотека.
error-open-media = Датотеката не можеше да се отвори: { $error }

toolbar-open-media = Отвори медиум...
toolbar-open-media-help = Отвори медиумска датотека
toolbar-transcribe = Препиши со Whisper
toolbar-transcribe-help = Препиши го медиумот со Whisper
toolbar-import-srt = Увези .srt
toolbar-import-srt-help = Увези SRT датотека
toolbar-export-srt = Извези .srt
toolbar-export-srt-help = Извези SRT датотека
toolbar-new-line = Нов ред (Ctrl+N)
toolbar-new-line-help = Додај нов ред титлови
toolbar-delete-line = Избриши ред
toolbar-delete-line-help = Избриши го избраниот ред титлови

list-captions = Редови титлови
column-start = Почеток
column-end = Крај
column-text = Текст

caption-row-label = од { $start } до { $end }: { $text }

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
dialog-filter-srt = SubRip титлови
dialog-filter-all = Сите датотеки

about = За програмата
about-window-title = За Ultra Captions
about-close = Затвори го прозорецот За програмата
close = Затвори
about-created-by = Создадено од Demir Ajvazi
about-version = Верзија 0.1 (ран скелет)
about-description = Достапен уредувач на титлови: автоматско препишување со Whisper и поставување време од тастатурата. Дел од семејството Ultra достапни програми.
about-copyright = © 2026 Demir Ajvazi
about-license = Лиценца: GPL-3.0

language-announce = Јазик: { $language }
language-switch = Префрли го интерфејсот на { $language }
status-label = Состојба

support-title = Како да го поддржите овој проект
support-open-kofi = Отвори Ko-fi
support-open-sponsors = Отвори GitHub Sponsors
support-copy-account = Копирај го бројот на банкарската сметка
support-intro = { $app } е бесплатна и ќе остане бесплатна. Ако ви помага и сакате да го поддржите развојот, има три начини. Вашата поддршка оди за целото семејство Ultra, не само за оваа програма.
support-kofi = 1. СО КАРТИЧКА НА KO-FI (не е потребна сметка — најлесно)
    https://ko-fi.com/ultracreativesuite
    Притиснете Отвори Ko-fi, внесете сума, притиснете Donate и платете со вашата картичка (Visa или Mastercard, кредитна или дебитна) или преку PayPal. Не е потребна сметка.
support-sponsors = 2. GITHUB SPONSORS (месечно или еднократно)
    https://github.com/sponsors/demirajvazi10-max
    За оние што имаат GitHub сметка (или сакаат да отворат — бесплатно е). Плаќањето е со обична картичка, без PayPal. Притиснете Отвори GitHub Sponsors, најавете се, изберете месечна сума или еднократно плаќање, внесете ги податоците од картичката и потврдете (банката може да побара потврда во нејзината апликација или со SMS код). Месечната поддршка може да се прекине во секое време во поставките на GitHub (Settings > Billing and licensing).
support-bank = 3. БАНКАРСКИ ПРЕНОС ОД СРБИЈА
    Примач: Demir Ajvazi
    Сметка: 265-0000006185877-28
    Банка: Raiffeisen banka
    Намена: Donation for Ultra apps
    За домашни преноси; меѓународните (SWIFT) преноси често чинат повеќе во провизии отколку што вреди мала донација, затоа од странство Ko-fi е подобра опција.
support-thanks = Можете да помогнете и бесплатно: кажете им на другите за програмата, пријавете проблеми или дајте ѕвезда на проектот на GitHub. Ви благодариме!
status-account-copied = Бројот на сметката е копиран: { $account }

settings-title = AI добавувачи
settings-base-url = Основен URL
settings-api-key = API клуч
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