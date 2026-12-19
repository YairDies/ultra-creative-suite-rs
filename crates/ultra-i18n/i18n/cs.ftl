# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Czech (cs).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. En checo la rama [few] cubre exactamente 2, 3 y 4 —no por el
# último dígito, como en ruso—, y la rama por defecto cubre todo lo demás: «řádky» con 3 y «řádků» con
# 1234, que es lo correcto en checo (21 řádek es singular, así que no cae en few).

app-name = Ultra Captions
app-description = Dostupné editorem titulků, který spojuje automatický přepis s lokálním Whisper a nastavování časování z klávesnice. Součást rodiny Ultra dostupných programů.

status-ready = Připraveno.
status-loaded = Načteno: { $file }
status-mark-start = Začátek označen v { $time }.
status-mark-snapped = Střih přesunut k nejbližšímu slovu: { $time }
status-mark-snapped-start = Začátek označen na { $time } (hrana slova)
status-mark-snapped-end = Konec označen u { $time } (hrana slova)
status-word-no-fallback = Přepis na úrovni slov nemá vnější náhradu. Pokud Groq není dostupný, přepis proběhne bez časů slov.
status-mark-end = Konec označen v { $time }.
status-transcribing = Přepis – u delších souborů to může chvíli trvat...
status-transcription-failed = Přepis selhal: { $error }

status-transcription-done = { $count ->
    [one] Přepis hotov: { $count_text } řádek. Zkontrolujte časování a v případě potřeby ho upravte.
    [few] Přepis hotov: { $count_text } řádky. Zkontrolujte časování a v případě potřeby ho upravte.
   *[other] Přepis hotov: { $count_text } řádků. Zkontrolujte časování a v případě potřeby ho upravte.
}

status-imported = { $count ->
    [one] Importován { $count_text } řádek ze souboru { $file }.
    [few] Importovány { $count_text } řádky ze souboru { $file }.
   *[other] Importováno { $count_text } řádků ze souboru { $file }.
}

status-exported = { $count ->
    [one] Exportován { $count_text } řádek do souboru { $file }.
    [few] Exportovány { $count_text } řádky do souboru { $file }.
   *[other] Exportováno { $count_text } řádků do souboru { $file }.
}

status-exported-without-words = Značky na úrovni slov se neukládají ve formátu { $format }.



error-whisper-not-found = Whisper engine nebyl nalezen. Lze jej stáhnout z okna nastavení v části Místní součásti; toto je whisper.cpp, ne verze Pythonu. Stránka projektu: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Proces Whisper se nepodařilo spustit.
error-whisper-no-output = Whisper skončil, ale nevytvořil žádný soubor .srt.
error-open-media = Soubor se nepodařilo otevřít: { $error }

toolbar-open-media = Otevřít média...
toolbar-open-media-help = Otevřít mediální soubor
toolbar-transcribe = Přepis médií
toolbar-transcribe-help = Přepište mediální soubor
toolbar-import-subtitles = Import titulků
toolbar-import-subtitles-help = Importujte soubor s titulky
toolbar-export-subtitles = Export titulků
toolbar-export-subtitles-help = Exportujte titulky do souboru
toolbar-new-line = Nový řádek (Ctrl+N)
toolbar-new-line-help = Přidat nový řádek titulků
toolbar-delete-line = Smazat řádek
toolbar-delete-line-help = Smazat vybraný řádek titulků

list-captions = Řádky titulků
column-start = Začátek
column-end = Konec
column-text = Text

caption-row-label = { $number } z { $total }: { $start } až { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } z { $total }: { $start } – { $end } { $text }
list-empty-line = Prázdný řádek
list-line-shortened = { $text }…

words-show = Zobrazit slova
words-hide = Skrýt slova
words-count = { $count } slova
words-line = { $text } ({ $start }–{ $end })
words-announce = Slova řádku { $number }: { $words }
words-hidden = Skrytá slova
words-none = Tento řádek nemá žádná slova.

frame-label = Snímek videa
frame-label-state = { $label }: { $state }
frame-previous = Předchozí snímek
frame-next = Další snímek
frame-position = Snímek { $number }, v { $time }
frame-playing = Video se přehrává
frame-paused = Video je pozastaveno na { $time }

timeline-label = Pozice přehrávání
timeline-position = { $position } z { $duration }
timeline-position-only = Pozice { $position }

frame-describe = Popsat snímek
frame-description = Snímek v { $time }: { $description }
section-media = Média
section-frame = Rám
section-edit = Editace
section-translation = Překlad
translation-language = Cílový jazyk: { $language }
translation-tone = Tón: { $tone }
translation-tone-formal = Formální
translation-tone-informal = Neformální
translation-tone-neutral = Neutrální
translation-tone-tecnico = Technický
translation-tone-literario = Literární
translation-glossary = Slovník pojmů, jeden na řádek, jako termín: překlad
translation-requirements = Vlastní požadavky na překlad
translation-button = Přeložte všechny řádky do { $language }
translation-progress = Průběh překladu
translation-progress-text = Překlad, šarže { $done } z { $total }
translation-empty = Zatím nejsou žádné řádky k překladu.
status-translating = Překlad...
status-translation-done = Překlad dokončen: { $translated } přeloženo řádků, { $failed } se nezdařilo.
status-translation-failed = Překlad se nezdařil: { $error }
status-no-translation-route = Nejsou nakonfigurovány žádné modely překladu. Nastavte je v Nastavení, sekce 3.
list-row-translation-failed = { $text } (nepřeloženo)
frame-hint = { $frame }. Šipky: posun o jeden snímek. Kontrola D: popiš to.
frame-no-vision = Není nastaven žádný poskytovatel vidění.
status-focus-failed = Zaměření se na tuto sekci nepřesunulo.
status-describing = Popis rámu...

detail-selected-line = Vybraný řádek
detail-text-label = Text:
detail-text-help = Text titulků vybraného řádku
detail-start-label = Začátek:
detail-end-label = Konec:

mark-start = Označit začátek v aktuální pozici ( [ )
mark-start-help = Označit čas začátku v aktuální pozici přehrávání
mark-end = Označit konec v aktuální pozici ( ] )
mark-end-help = Označit čas konce v aktuální pozici přehrávání

play-pause = Přehrát / Pozastavit (Mezerník)
play-pause-help = Přehrát nebo pozastavit přehrávání
playback-position = Pozice přehrávání

dialog-filter-media = Mediální soubory
dialog-filter-subtitles = Soubory s titulky
dialog-filter-all = Všechny soubory
dialog-format = Formát
dialog-save-as = Uložit jako { $format }

close = Zavřít

language-announce = Jazyk: { $language }
language-switch = Přepnout rozhraní do jazyka { $language }
menu-settings = Nastavení
menu-interface-language = Jazyk rozhraní: { $language }
menu-bar-name = Nabídka nastavení
status-label = Stav

settings-title = Poskytovatelé AI
settings-base-url = Základní URL
settings-api-key = Klíč API
settings-test-connection = Otestovat připojení
settings-testing = Testování připojení...
settings-test-done = Dokončeno
settings-test-failed = Selhalo
settings-connection-ok = Připojení proběhlo úspěšně. Dostupné modely: { $count }
settings-connection-error = Chyba: { $reason }
settings-api-key-from-env = Používá se proměnná prostředí { $name }
settings-api-key-save = Uložit do systémové klíčenky
settings-api-key-forget = Odstranit ze systémové klíčenky
settings-api-key-stored = Uloženo do systémové klíčenky
settings-model = Model
settings-provider-local-whisper = Lokální Whisper (klíč není potřeba)
settings-save = Uložit nastavení
settings-hint = Nechte adresu prázdnou, chcete-li použít lokální Whisper.
status-settings-saved = Nastavení uloženo.
status-line-count = { $count ->
    [one] { $count_text } řádek titulků
    [few] { $count_text } řádky titulků
   *[other] { $count_text } řádků titulků
}
error-missing-key = Vzdálený poskytovatel vyžaduje klíč API.
error-settings = Nastavení se nepodařilo uložit: { $error }
error-no-media = Není otevřen žádný mediální soubor.

media-info = Informace o médiu { $file }
media-duration = Délka: { $duration }
media-no-duration = Délka: neznámá
media-audio = Zvuk: { $channels } kanálů při { $rate } Hz
media-no-audio = Žádná zvuková stopa
media-has-video = Obrazová stopa: je
media-no-video = Obrazová stopa: není

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Přidat poskytovatele
settings-section-providers = 2. Nastavení poskytovatelé
settings-section-chains = 3. Řetězce poskytovatelů
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sekce: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } z { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dostupné
settings-add-pending = nejprve vyplňte povinná pole
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: čeká na stažení
settings-model-downloading-name = { $name }: stahuje se... { $percent } %
settings-model-ready = { $name }: připraven k použití
settings-model-delete = Odebrat model { $name }
settings-model-deleted = Model { $name } odebrán
settings-model-delete-failed = Model se nepodařilo odebrat: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modely Whisper






settings-providers = Poskytovatelé
settings-provider = Poskytovatel
settings-identifier = Identifikátor
settings-name = Název
settings-api-flavour = Dialekt API
settings-credential-kind = Typ přihlašovacích údajů
settings-credential-env = Proměnná prostředí
settings-credential-keyring = Systémová klíčenka
settings-credential-none = Žádná (místní služba)
settings-credential-name = Název proměnné nebo položky klíčenky
settings-credential-missing = Chybí název přihlašovacích údajů.
settings-capabilities = Možnosti
settings-add-provider = Přidat poskytovatele
settings-edit = Upravit
settings-remove = Odebrat
settings-remove-confirm = Odebrat poskytovatele { $name }?
settings-cancel = Zrušit
settings-remove-yes = Ano, odebrat
settings-remove-no = Ne
settings-move-up = Přesunout nahoru
settings-move-down = Přesunout dolů
settings-add-to-chain = Přidat do řetězce
settings-no-chain = Žádný řetězec: zatím ho nikdo neobsluhuje
settings-ready = Připraveno
settings-unavailable = Nedostupné: { $reason }
settings-status = Stav nastavení
settings-saved = Nastavení bylo uloženo.
settings-provider-saved = Poskytovatel byl uložen.
settings-provider-removed = Poskytovatel byl odebrán.
settings-done = Hotovo.
# ── Componentes locales ────────────────────
settings-local-components = Místní komponenty
settings-local-intro = Vše na této stránce se stahuje do vaší vlastní složky. Do systému se nic neinstaluje.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potřeba pro zpracování zvuku a videa. Bez něj aplikace nedokáže přepsat videosoubory.
settings-ffmpeg-install = Zkontrolovat nebo nainstalovat FFmpeg
settings-ffmpeg-installed = Nainstalováno v { $path }
settings-ffmpeg-missing = Nenalezeno
settings-ffmpeg-downloading = Stahuje se...
settings-ffmpeg-progress = Stahuje se: { $percent } %
settings-ffmpeg-unpacking = Rozbaluje se...
settings-whisper-engine = Motor Whisper
settings-whisper-help = Motor není součástí dodávky. Stáhněte si jej pomocí tlačítka níže nebo nainstalujte whisper.cpp ručně z https://github.com/ggml-org/whisper.cpp. Aplikace najde whisper-cli sama: na PATH, vedle aplikace nebo tam, kde již byla nakonfigurována.
settings-whisper-download = Zkontrolujte nebo stáhněte whisper.cpp
settings-models = Modely GGML
settings-model-download = Stáhnout
settings-model-cached = V mezipaměti
settings-model-downloading = Stahuje se...
settings-tree-announce = Strom sekcí: { $section }
settings-tree-focus-failed = Nelze přesunout fokus do stromu sekcí.
settings-method-title = Jak to nainstalovat
settings-method-ask = Vyberte způsob instalace:
settings-method-download = Přímé stahování
settings-method-install = Instalovat
settings-method-none = Žádný nainstalovaný nástroj neví, jak to udělat sám.
settings-method-failed = { $method } jej nemohl nainstalovat: { $reason }. Vyzkoušeno: { $command }
settings-path-added = Složka přidána do PATH: { $path } ({ $before } -> { $after } položky).
settings-path-already = Složka { $path } již byla na PATH (položky { $before }).
settings-path-restart = Odhlaste se a znovu se přihlaste, aby to viděly programy, které jsou již otevřené.
settings-path-failed = Nelze přidat { $path } do PATH: { $reason }
settings-model-no-engine = Modely jsou uloženy ve složce modelů enginu whisper.cpp, takže motor je na prvním místě: použijte tlačítko výše.
settings-discovery-started = Objevování schopností modelu...
settings-discovery-done = Modely { $models }, { $confirmed } s potvrzenou schopností.
settings-discovery-failed = Poskytovatel byl uložen, ale jeho možnosti se nepodařilo zjistit: { $reason }
settings-discovery-no-key = Poskytovatel byl uložen. Neexistuje žádný klíč, pomocí kterého by se daly objevit jeho schopnosti.
settings-chain-title = Modelujte řetěz podle dovednosti
settings-chain-capability = Dovednost
settings-chain-capability-name = Řetězová dovednost
settings-chain-add = Přidejte model do řetězu { $capability }
settings-chain-add-empty = Pro tuto dovednost nebyly nalezeny žádné modely. Nakonfigurujte poskytovatele pomocí Ctrl+1.
settings-chain-empty = Dosud žádný model v řetězci { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Přesunout { $model } ze { $provider } nahoru, priorita { $position }
settings-chain-down = Přesunout { $model } ze { $provider } dolů, priorita { $position }
settings-chain-remove = Odstraňte { $model } z { $provider } z řetězu
settings-chain-capability-changed = Dovednost: { $capability }
settings-chain-model-added = { $model } přidán do řetězce { $capability }
settings-chain-model-removed = { $model } odstraněn z řetězu
settings-chain-default-model = v
settings-provider-added-cleared = Přidán poskytovatel { $id }. Formulář vymazán.
settings-chain-list-name = Modely v řetězci { $capability }
settings-chain-row-accessible = Model { $model }, poskytovatel { $provider }, priorita { $position }
settings-saved-reloaded = Uloženo. Služba již používá novou konfiguraci (revize { $revision }).
settings-saved-without-service = Uloženo. Služba neběží; při spuštění použije tuto konfiguraci.
settings-saved-not-applied = Uloženo, ale služba to nepoužila: { $reason }
settings-chain-add-complete = Každý objevený model, který to umí, je již v řetězci. Chcete-li jej změnit, jeden odstraňte.
transcribe-dialog-title = Přepište média
transcribe-dialog-language = Jazyk zvuku
transcribe-action = Přepsat
cancel = Zrušit
settings-api-key-add = Přidat klíč
settings-api-key-manage = Spravovat klíč
settings-api-key-create = Vytvořit
settings-api-key-replace = Nahradit
settings-api-key-close = Blízko
settings-api-key-dialog-title = API klíč
settings-api-key-target-env = Vytvoří se proměnná prostředí { $name }
settings-api-key-target-store = Bude uložen do systémového úložiště jako { $name }
settings-api-key-present = V { $where } již klíč je
settings-api-key-absent = V { $where } není žádný klíč
settings-api-key-needs-name = Nejprve pojmenujte pověření
settings-api-key-deleted = Klíč smazán
settings-api-key-restart = Restartujte službu, aby ji viděla
settings-api-key-not-needed = Tento poskytovatel nepoužívá klíč
