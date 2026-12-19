# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Slovak (sk).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. En eslovaco la rama [few] cubre exactamente 2, 3 y 4 —no por el
# último dígito, como en ruso—, y la rama por defecto cubre todo lo demás: «riadky» con 3 y «riadkov» con
# 1234, que es lo correcto en eslovaco (21 riadok es singular, así que no cae en few).

app-name = Ultra Captions
app-description = Dostupný editor titulkov, ktorý spája automatický prepis s lokálnym Whisper a nastavovanie časovania z klávesnice. Súčasť rodiny Ultra dostupných programov.

status-ready = Pripravené.
status-loaded = Načítané: { $file }
status-mark-start = Začiatok označený v { $time }.
status-mark-snapped = Strih presunutý k najbližšiemu slovu: { $time }
status-mark-snapped-start = Začiatok označený na { $time } (okraj slova)
status-mark-snapped-end = Koniec označený na { $time } (okraj slova)
status-word-no-fallback = Prepis na úrovni slov nemá externú náhradu. Ak Groq nie je dostupný, prepis prebehne bez časov slov.
status-mark-end = Koniec označený v { $time }.
status-transcribing = Prepis – pri dlhších súboroch to môže chvíľu trvať...
status-transcription-failed = Prepis zlyhal: { $error }

status-transcription-done = { $count ->
    [one] Prepis hotový: { $count_text } riadok. Skontrolujte časovanie a v prípade potreby ho upravte.
    [few] Prepis hotový: { $count_text } riadky. Skontrolujte časovanie a v prípade potreby ho upravte.
   *[other] Prepis hotový: { $count_text } riadkov. Skontrolujte časovanie a v prípade potreby ho upravte.
}

status-imported = { $count ->
    [one] Importovaný { $count_text } riadok zo súboru { $file }.
    [few] Importované { $count_text } riadky zo súboru { $file }.
   *[other] Importovaných { $count_text } riadkov zo súboru { $file }.
}

status-exported = { $count ->
    [one] Exportovaný { $count_text } riadok do súboru { $file }.
    [few] Exportované { $count_text } riadky do súboru { $file }.
   *[other] Exportovaných { $count_text } riadkov do súboru { $file }.
}

status-exported-without-words = Značky na úrovni slov sa neukladajú vo formáte { $format }.



error-whisper-not-found = Whisper engine sa nenašiel. Dá sa stiahnuť z okna nastavení v Lokálnych komponentoch; toto je whisper.cpp, nie verzia Pythonu. Stránka projektu: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Proces Whisper sa nepodarilo spustiť.
error-whisper-no-output = Whisper skončil, ale nevytvoril žiadny súbor .srt.
error-open-media = Súbor sa nepodarilo otvoriť: { $error }

toolbar-open-media = Otvoriť médiá...
toolbar-open-media-help = Otvoriť mediálny súbor
toolbar-transcribe = Prepisujte médiá
toolbar-transcribe-help = Prepíšte mediálny súbor
toolbar-import-subtitles = Importovať titulky
toolbar-import-subtitles-help = Importujte súbor s titulkami
toolbar-export-subtitles = Exportujte titulky
toolbar-export-subtitles-help = Exportujte titulky do súboru
toolbar-new-line = Nový riadok (Ctrl+N)
toolbar-new-line-help = Pridať nový riadok titulkov
toolbar-delete-line = Odstrániť riadok
toolbar-delete-line-help = Odstrániť vybraný riadok titulkov

list-captions = Riadky titulkov
column-start = Začiatok
column-end = Koniec
column-text = Text

caption-row-label = { $number } z { $total }: { $start } až { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } z { $total }: { $start } – { $end } { $text }
list-empty-line = Prázdny riadok
list-line-shortened = { $text }…

words-show = Ukáž slová
words-hide = Skryť slová
words-count = { $count } slová
words-line = { $text } ({ $start } – { $end })
words-announce = Slová riadku { $number }: { $words }
words-hidden = Slová skryté
words-none = Tento riadok nemá slová.

frame-label = Snímka videa
frame-label-state = { $label }: { $state }
frame-previous = Predchádzajúca snímka
frame-next = Ďalšia snímka
frame-position = Snímka { $number }, o { $time }
frame-playing = Video sa prehráva
frame-paused = Video je pozastavené na { $time }

timeline-label = Pozícia prehrávania
timeline-position = { $position } z { $duration }
timeline-position-only = Pozícia { $position }

frame-describe = Opísať snímku
frame-description = Snímka o { $time }: { $description }
section-media = Médiá
section-frame = Rám
section-edit = Úprava
section-translation = Preklad
translation-language = Cieľový jazyk: { $language }
translation-tone = Tón: { $tone }
translation-tone-formal = Formálne
translation-tone-informal = Neformálne
translation-tone-neutral = Neutrálne
translation-tone-tecnico = Technická
translation-tone-literario = Literárne
translation-glossary = Slovník pojmov, jeden na riadok, ako termín: preklad
translation-requirements = Vlastné požiadavky na preklad
translation-button = Preložte všetky riadky do { $language }
translation-progress = Priebeh prekladu
translation-progress-text = Preklad, šarža { $done } z { $total }
translation-empty = Zatiaľ nie sú žiadne riadky na preklad.
status-translating = Prekladá sa...
status-translation-done = Preklad dokončený: { $translated } preložených riadkov, { $failed } zlyhalo.
status-translation-failed = Preklad zlyhal: { $error }
status-no-translation-route = Nie sú nakonfigurované žiadne modely prekladu. Nastavte ich v Nastaveniach, sekcia 3.
list-row-translation-failed = { $text } (nepreložené)
frame-hint = { $frame }. Šípky: posun o jeden rámik. Kontrola D: popíšte to.
frame-no-vision = Nie je nastavený žiadny poskytovateľ videnia.
status-focus-failed = Zameranie sa nepresunulo na túto sekciu.
status-describing = Popis rámu...

detail-selected-line = Vybraný riadok
detail-text-label = Text:
detail-text-help = Text titulkov vybraného riadku
detail-start-label = Začiatok:
detail-end-label = Koniec:

mark-start = Označiť začiatok v aktuálnej pozícii ( [ )
mark-start-help = Označiť čas začiatku v aktuálnej pozícii prehrávania
mark-end = Označiť koniec v aktuálnej pozícii ( ] )
mark-end-help = Označiť čas konca v aktuálnej pozícii prehrávania

play-pause = Prehrať / Pozastaviť (Medzerník)
play-pause-help = Prehrať alebo pozastaviť prehrávanie
playback-position = Pozícia prehrávania

dialog-filter-media = Mediálne súbory
dialog-filter-subtitles = Súbory s titulkami
dialog-filter-all = Všetky súbory
dialog-format = Formátovať
dialog-save-as = Uložiť ako { $format }

close = Zavrieť

language-announce = Jazyk: { $language }
language-switch = Prepnúť rozhranie do jazyka { $language }
menu-settings = Nastavenia
menu-interface-language = Jazyk rozhrania: { $language }
menu-bar-name = Ponuka nastavení
status-label = Stav

settings-title = Poskytovatelia AI
settings-base-url = Základná URL
settings-api-key = Kľúč API
settings-test-connection = Otestovať pripojenie
settings-testing = Testovanie pripojenia...
settings-test-done = Dokončené
settings-test-failed = Zlyhalo
settings-connection-ok = Pripojenie prebehlo úspešne. Dostupné modely: { $count }
settings-connection-error = Chyba: { $reason }
settings-api-key-from-env = Používa sa premenná prostredia { $name }
settings-api-key-save = Uložiť do systémovej kľúčenky
settings-api-key-forget = Odstrániť zo systémovej kľúčenky
settings-api-key-stored = Uložené do systémovej kľúčenky
settings-model = Model
settings-provider-local-whisper = Lokálny Whisper (kľúč nie je potrebný)
settings-save = Uložiť nastavenia
settings-hint = Nechajte adresu prázdnu, ak chcete použiť lokálny Whisper.
status-settings-saved = Nastavenia uložené.
status-line-count = { $count ->
    [one] { $count_text } riadok titulkov
    [few] { $count_text } riadky titulkov
   *[other] { $count_text } riadkov titulkov
}
error-missing-key = Vzdialený poskytovateľ vyžaduje kľúč API.
error-settings = Nastavenia sa nepodarilo uložiť: { $error }
error-no-media = Nie je otvorený žiadny mediálny súbor.

media-info = Informácie o médiu { $file }
media-duration = Dĺžka: { $duration }
media-no-duration = Dĺžka: neznáma
media-audio = Zvuk: { $channels } kanálov pri { $rate } Hz
media-no-audio = Žiadna zvuková stopa
media-has-video = Obrazová stopa: je
media-no-video = Obrazová stopa: nie je

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Pridať poskytovateľa
settings-section-providers = 2. Nastavení poskytovatelia
settings-section-chains = 3. Reťazce poskytovateľov
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sekcia: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } z { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dostupné
settings-add-pending = najprv vyplňte povinné polia
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: čaká na prevzatie
settings-model-downloading-name = { $name }: preberá sa... { $percent } %
settings-model-ready = { $name }: pripravený na použitie
settings-model-delete = Odstrániť model { $name }
settings-model-deleted = Model { $name } odstránený
settings-model-delete-failed = Model sa nepodarilo odstrániť: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modely Whisper






settings-providers = Poskytovatelia
settings-provider = Poskytovateľ
settings-identifier = Identifikátor
settings-name = Názov
settings-api-flavour = Dialekt API
settings-credential-kind = Typ prihlasovacích údajov
settings-credential-env = Premenná prostredia
settings-credential-keyring = Systémová kľúčenka
settings-credential-none = Žiadna (miestna služba)
settings-credential-name = Názov premennej alebo položky kľúčenky
settings-credential-missing = Chýba názov prihlasovacích údajov.
settings-capabilities = Možnosti
settings-add-provider = Pridať poskytovateľa
settings-edit = Upraviť
settings-remove = Odstrániť
settings-remove-confirm = Odstrániť poskytovateľa { $name }?
settings-cancel = Zrušiť
settings-remove-yes = Áno, odstrániť
settings-remove-no = Nie
settings-move-up = Presunúť nahor
settings-move-down = Presunúť nadol
settings-add-to-chain = Pridať do reťazca
settings-no-chain = Žiadny reťazec: zatiaľ ho nikto neobsluhuje
settings-ready = Pripravené
settings-unavailable = Nedostupné: { $reason }
settings-status = Stav nastavení
settings-saved = Nastavenia boli uložené.
settings-provider-saved = Poskytovateľ bol uložený.
settings-provider-removed = Poskytovateľ bol odstránený.
settings-done = Hotovo.
# ── Componentes locales ────────────────────
settings-local-components = Lokálne komponenty
settings-local-intro = Všetko na tejto stránke sa sťahuje do vášho vlastného priečinka. Do systému sa nič neinštaluje.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potrebný na spracovanie zvuku a videa. Bez neho aplikácia nedokáže prepísať videosúbory.
settings-ffmpeg-install = Skontrolovať alebo nainštalovať FFmpeg
settings-ffmpeg-installed = Nainštalované v { $path }
settings-ffmpeg-missing = Nenájdené
settings-ffmpeg-downloading = Sťahuje sa...
settings-ffmpeg-progress = Sťahuje sa: { $percent } %
settings-ffmpeg-unpacking = Rozbaľuje sa...
settings-whisper-engine = Motor Whisper
settings-whisper-help = Motor nie je súčasťou dodávky. Stiahnite si ho pomocou tlačidla nižšie alebo si nainštalujte whisper.cpp ručne z https://github.com/ggml-org/whisper.cpp. Aplikácia nájde whisper-cli sama: na PATH, vedľa aplikácie alebo tam, kde už bola nakonfigurovaná.
settings-whisper-download = Skontrolujte alebo stiahnite whisper.cpp
settings-models = Modely GGML
settings-model-download = Prevziať
settings-model-cached = V medzipamäti
settings-model-downloading = Sťahuje sa...
settings-tree-announce = Strom sekcií: { $section }
settings-tree-focus-failed = Nepodarilo sa presunúť zameranie na strom sekcií.
settings-method-title = Ako ho nainštalovať
settings-method-ask = Vyberte spôsob inštalácie:
settings-method-download = Priame stiahnutie
settings-method-install = Inštalovať
settings-method-none = Žiadny nainštalovaný nástroj nevie, ako to urobiť sám.
settings-method-failed = { $method } sa nepodarilo nainštalovať: { $reason }. Vyskúšalo to: { $command }
settings-path-added = Priečinok pridaný do PATH: { $path } ({ $before } -> { $after } položky).
settings-path-already = Priečinok { $path } už bol na ceste PATH (položky { $before }).
settings-path-restart = Odhláste sa a znova prihláste, aby to videli programy, ktoré sú už otvorené.
settings-path-failed = Nepodarilo sa pridať { $path } do PATH: { $reason }
settings-model-no-engine = Modely sa nachádzajú v priečinku modelov motora whisper.cpp, takže motor je na prvom mieste: použite tlačidlo vyššie.
settings-discovery-started = Objavovanie schopností modelu...
settings-discovery-done = Modely { $models }, { $confirmed } s potvrdenou schopnosťou.
settings-discovery-failed = Poskytovateľ bol uložený, ale jeho možnosti nebolo možné zistiť: { $reason }
settings-discovery-no-key = Poskytovateľ bol uložený. Neexistuje žiadny kľúč na objavovanie jeho schopností.
settings-chain-title = Modelujte reťaz podľa zručnosti
settings-chain-capability = Zručnosť
settings-chain-capability-name = Reťazová zručnosť
settings-chain-add = Pridajte model do reťaze { $capability }
settings-chain-add-empty = Pre túto zručnosť sa nenašli žiadne modely. Nakonfigurujte poskytovateľa pomocou Ctrl+1.
settings-chain-empty = Zatiaľ žiadny model v reťazci { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Posunúť { $model } zo { $provider } nahor, priorita { $position }
settings-chain-down = Presuňte { $model } zo { $provider } nadol, priorita { $position }
settings-chain-remove = Odstráňte { $model } z { $provider } z reťaze
settings-chain-capability-changed = Zručnosť: { $capability }
settings-chain-model-added = { $model } pridaný do reťazca { $capability }
settings-chain-model-removed = { $model } odstránené z reťaze
settings-chain-default-model = p
settings-provider-added-cleared = Bol pridaný poskytovateľ { $id }. Formulár bol vymazaný.
settings-chain-list-name = Modely v reťazci { $capability }
settings-chain-row-accessible = Model { $model }, poskytovateľ { $provider }, priorita { $position }
settings-saved-reloaded = Uložené. Služba už používa novú konfiguráciu (revízia { $revision }).
settings-saved-without-service = Uložené. Služba nie je spustená; pri spustení použije túto konfiguráciu.
settings-saved-not-applied = Uložené, ale služba ho nepoužila: { $reason }
settings-chain-add-complete = Každý objavený model, ktorý to dokáže, je už v reťazci. Odstráňte jeden, aby ste ho zmenili.
transcribe-dialog-title = Prepisujte médiá
transcribe-dialog-language = Jazyk zvuku
transcribe-action = Prepisovať
cancel = Zrušiť
settings-api-key-add = Pridať kľúč
settings-api-key-manage = Spravovať kľúč
settings-api-key-create = Vytvorte
settings-api-key-replace = Nahradiť
settings-api-key-close = Zavrieť
settings-api-key-dialog-title = API kľúč
settings-api-key-target-env = Vytvorí sa premenná prostredia { $name }
settings-api-key-target-store = Uloží sa do systémového úložiska ako { $name }
settings-api-key-present = V { $where } už kľúč je
settings-api-key-absent = V { $where } nie je žiadny kľúč
settings-api-key-needs-name = Najprv zadajte meno poverenia
settings-api-key-deleted = Kľúč bol odstránený
settings-api-key-restart = Reštartujte službu, aby ju videla
settings-api-key-not-needed = Tento poskytovateľ nepoužíva kľúč
