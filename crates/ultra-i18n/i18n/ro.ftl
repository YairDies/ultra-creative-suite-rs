# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Romanian (ro).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. La rama [few] cubre el 0 y los números de 2 a 19 —y los
# acabados en 02-19—, que en rumano no llevan preposición: «3 rânduri», «19 rânduri». La rama por
# defecto cubre de 20 en adelante, que es justo donde el rumano pide «de»: «20 de rânduri»,
# «1.234 de rânduri». Comprobado con 20 y con 101.

app-name = Ultra Captions
app-description = Un editor de subtitrări accesibil, care îmbină transcrierea automată cu Whisper local și setarea timpilor de la tastatură. Parte din familia Ultra de programe accesibile.

status-ready = Gata.
status-loaded = Încărcat: { $file }
status-mark-start = Început marcat la { $time }.
status-mark-snapped = Tăietura a fost mutată la cuvântul cel mai apropiat: { $time }
status-mark-snapped-start = Început marcat la { $time } (marginea cuvântului)
status-mark-snapped-end = Sfârșitul marcat la { $time } (marginea cuvântului)
status-word-no-fallback = Transcrierea la nivel de cuvânt nu are o rezervă externă. Dacă Groq nu este disponibil, transcrierea se va face fără timpii cuvintelor.
status-mark-end = Sfârșit marcat la { $time }.
status-transcribing = Transcriere — acest lucru poate dura ceva timp pentru fișiere mai lungi...
status-transcription-failed = Transcrierea a eșuat: { $error }

status-transcription-done = { $count ->
    [one] Transcriere terminată: { $count_text } rând. Verifică și ajustează timpii dacă e nevoie.
    [few] Transcriere terminată: { $count_text } rânduri. Verifică și ajustează timpii dacă e nevoie.
   *[other] Transcriere terminată: { $count_text } de rânduri. Verifică și ajustează timpii dacă e nevoie.
}

status-imported = { $count ->
    [one] { $count_text } rând importat din { $file }.
    [few] { $count_text } rânduri importate din { $file }.
   *[other] { $count_text } de rânduri importate din { $file }.
}

status-exported = { $count ->
    [one] { $count_text } rând exportat în { $file }.
    [few] { $count_text } rânduri exportate în { $file }.
   *[other] { $count_text } de rânduri exportate în { $file }.
}

status-exported-without-words = Marcajele la nivel de cuvânt nu sunt salvate în formatul { $format }.



error-whisper-not-found = Motorul Whisper nu a fost găsit. Poate fi descărcat din fereastra de setări, în Componente locale; aceasta este whisper.cpp, nu versiunea Python. Pagina proiectului: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Procesul Whisper nu a putut fi pornit.
error-whisper-no-output = Whisper s-a terminat, dar nu a creat niciun fișier .srt.
error-open-media = Fișierul nu a putut fi deschis: { $error }

toolbar-open-media = Deschide media...
toolbar-open-media-help = Deschide un fișier media
toolbar-transcribe = Transcrie media
toolbar-transcribe-help = Transcrie fișierul media
toolbar-import-subtitles = Importă subtitrări
toolbar-import-subtitles-help = Importați un fișier de subtitrare
toolbar-export-subtitles = Exportați subtitrări
toolbar-export-subtitles-help = Exportați subtitrările într-un fișier
toolbar-new-line = Rând nou (Ctrl+N)
toolbar-new-line-help = Adaugă un rând de subtitrare
toolbar-delete-line = Șterge rândul
toolbar-delete-line-help = Șterge rândul de subtitrare selectat

list-captions = Rânduri de subtitrare
column-start = Început
column-end = Sfârșit
column-text = Text

caption-row-label = { $number } din { $total }: { $start } până la { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } din { $total }: { $start } – { $end } { $text }
list-empty-line = Linie goală
list-line-shortened = { $text }…

words-show = Arată cuvinte
words-hide = Ascunde cuvintele
words-count = { $count } cuvinte
words-line = { $text } ({ $start }–{ $end })
words-announce = Cuvinte de rând { $number }: { $words }
words-hidden = Cuvinte ascunse
words-none = Această linie nu are cuvinte.

frame-label = Cadru video
frame-label-state = { $label }: { $state }
frame-previous = Cadru anterior
frame-next = Cadru următor
frame-position = Cadrul { $number }, la { $time }
frame-playing = Se redă videoclipul
frame-paused = Videoclipul este întrerupt la { $time }

timeline-label = Poziția de redare
timeline-position = { $position } din { $duration }
timeline-position-only = Poziția { $position }

frame-describe = Descrie cadrul
frame-description = Cadru la { $time }: { $description }
section-media = Media
section-frame = Cadru
section-edit = Editare
section-translation = Traducere
translation-language = Limba țintă: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formal
translation-tone-informal = Informale
translation-tone-neutral = Neutru
translation-tone-tecnico = Tehnic
translation-tone-literario = Literar
translation-glossary = Glosar de termeni, câte unul pe rând, ca termen: traducere
translation-requirements = Cerințe personalizate pentru traducere
translation-button = Traduceți toate rândurile în { $language }
translation-progress = Progresul traducerii
translation-progress-text = Traducere, lot { $done } din { $total }
translation-empty = Nu există rânduri de tradus încă.
status-translating = Se traduce...
status-translation-done = Traducerea terminată: { $translated } rânduri traduse, { $failed } eșuate.
status-translation-failed = Traducerea a eșuat: { $error }
status-no-translation-route = Nu există modele de traducere configurate. Configurați-le în Setări, secțiunea 3.
list-row-translation-failed = { $text } (netradus)
frame-hint = { $frame }. Săgeți: mutați un cadru. Controlul D: descrieți-l.
frame-no-vision = Nu este configurat niciun furnizor de viziune.
status-focus-failed = Focalizarea nu sa mutat la acea secțiune.
status-describing = Descriind cadrul...

detail-selected-line = Rândul selectat
detail-text-label = Text:
detail-text-help = Textul subtitrării rândului selectat
detail-start-label = Început:
detail-end-label = Sfârșit:

mark-start = Marchează începutul la poziția curentă ( [ )
mark-start-help = Marchează timpul de început la poziția curentă de redare
mark-end = Marchează sfârșitul la poziția curentă ( ] )
mark-end-help = Marchează timpul de sfârșit la poziția curentă de redare

play-pause = Redare / Pauză (Spațiu)
play-pause-help = Pornește sau pune pe pauză redarea
playback-position = Poziția de redare

dialog-filter-media = Fișiere media
dialog-filter-subtitles = Fișiere de subtitrare
dialog-filter-all = Toate fișierele
dialog-format = Format
dialog-save-as = Salvați ca { $format }

close = Închide

language-announce = Limbă: { $language }
language-switch = Schimbă interfața în { $language }
menu-settings = Setări
menu-interface-language = Limba interfeței: { $language }
menu-bar-name = meniul de setări
status-label = Stare

settings-title = Furnizori AI
settings-base-url = URL de bază
settings-api-key = Cheie API
settings-test-connection = Testează conexiunea
settings-testing = Se testează conexiunea...
settings-test-done = Finalizat
settings-test-failed = Eșuat
settings-connection-ok = Conexiune reușită. Modele disponibile: { $count }
settings-connection-error = Eroare: { $reason }
settings-api-key-from-env = Se folosește variabila de mediu { $name }
settings-api-key-save = Salvează în portchei de sistem
settings-api-key-forget = Șterge din portchei de sistem
settings-api-key-stored = Salvat în portchei de sistem
settings-model = Model
settings-provider-local-whisper = Whisper local (nu e nevoie de cheie)
settings-save = Salvează setările
settings-hint = Lasă adresa goală pentru a folosi Whisper local.
status-settings-saved = Setări salvate.
status-line-count = { $count ->
    [one] { $count_text } rând de subtitrare
    [few] { $count_text } rânduri de subtitrare
   *[other] { $count_text } de rânduri de subtitrare
}
error-missing-key = Un furnizor la distanță are nevoie de o cheie API.
error-settings = Setările nu au putut fi salvate: { $error }
error-no-media = Nu este deschis niciun fișier media.

media-info = Informații media despre { $file }
media-duration = Durată: { $duration }
media-no-duration = Durată: necunoscută
media-audio = Audio: { $channels } canale la { $rate } Hz
media-no-audio = Fără pistă audio
media-has-video = Pistă video: prezentă
media-no-video = Pistă video: absentă

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Adaugă furnizor
settings-section-providers = 2. Furnizori configurați
settings-section-chains = 3. Lanțuri de furnizori
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Secțiune: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } din { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponibil
settings-add-pending = completează mai întâi câmpurile obligatorii
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: așteaptă descărcarea
settings-model-downloading-name = { $name }: se descarcă... { $percent } %
settings-model-ready = { $name }: gata de folosit
settings-model-delete = Elimină modelul { $name }
settings-model-deleted = Modelul { $name } eliminat
settings-model-delete-failed = Modelul nu a putut fi eliminat: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modele Whisper






settings-providers = Furnizori
settings-provider = Furnizor
settings-identifier = Identificator
settings-name = Nume
settings-api-flavour = Dialect API
settings-credential-kind = Tip de acreditare
settings-credential-env = Variabilă de mediu
settings-credential-keyring = Portchei de sistem
settings-credential-none = Niciunul (serviciu local)
settings-credential-name = Numele variabilei sau al intrării din portchei
settings-credential-missing = Lipsește numele acreditării.
settings-capabilities = Capacități
settings-add-provider = Adaugă furnizor
settings-edit = Editează
settings-remove = Elimină
settings-remove-confirm = Elimini furnizorul { $name }?
settings-cancel = Anulează
settings-remove-yes = Da, elimină
settings-remove-no = Nu
settings-move-up = Mută în sus
settings-move-down = Mută în jos
settings-add-to-chain = Adaugă la lanț
settings-no-chain = Niciun lanț: încă nu îl deservește nimeni
settings-ready = Pregătit
settings-unavailable = Indisponibil: { $reason }
settings-status = Starea setărilor
settings-saved = Setări salvate.
settings-provider-saved = Furnizor salvat.
settings-provider-removed = Furnizor eliminat.
settings-done = Gata.
# ── Componentes locales ────────────────────
settings-local-components = Componente locale
settings-local-intro = Tot ce este pe această pagină se descarcă în propriul tău dosar. Nu se instalează nimic în sistem.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg este necesar pentru prelucrarea audio și video. Fără el, aplicația nu poate transcrie fișiere video.
settings-ffmpeg-install = Verifică sau instalează FFmpeg
settings-ffmpeg-installed = Instalat în { $path }
settings-ffmpeg-missing = Negăsit
settings-ffmpeg-downloading = Se descarcă...
settings-ffmpeg-progress = Se descarcă: { $percent } %
settings-ffmpeg-unpacking = Se dezarhivează...
settings-whisper-engine = Motor Whisper
settings-whisper-help = Motorul nu este inclus. Descărcați-l cu butonul de mai jos sau instalați whisper.cpp manual de pe https://github.com/ggml-org/whisper.cpp. Aplicația găsește whisper-cli de la sine: pe PATH, lângă aplicație sau unde a fost deja configurată.
settings-whisper-download = Verificați sau descărcați whisper.cpp
settings-models = Modele GGML
settings-model-download = Descarcă
settings-model-cached = În memoria cache
settings-model-downloading = Se descarcă...
settings-tree-announce = Arborele secțiunilor: { $section }
settings-tree-focus-failed = Nu s-a putut muta focalizarea în arborele de secțiuni.
settings-method-title = Cum se instalează
settings-method-ask = Alegeți metoda de instalare:
settings-method-download = Descărcare directă
settings-method-install = Instala
settings-method-none = Niciun instrument instalat nu știe cum să facă acest lucru singur.
settings-method-failed = { $method } nu l-a putut instala: { $reason }. A încercat: { $command }
settings-path-added = Dosar adăugat la PATH: { $path } ({ $before } -> { $after } intrări).
settings-path-already = Dosarul { $path } era deja pe PATH (înregistrări { $before }).
settings-path-restart = Deconectați-vă și reconectați-vă, astfel încât programele care sunt deja deschise să-l vadă.
settings-path-failed = Nu s-a putut adăuga { $path } la PATH: { $reason }
settings-model-no-engine = Modelele se află în folderul de modele al motorului whisper.cpp, așa că motorul este pe primul loc: folosește butonul de mai sus.
settings-discovery-started = Descoperirea capabilităților modelului...
settings-discovery-done = Modele { $models }, { $confirmed } cu o capacitate confirmată.
settings-discovery-failed = Furnizorul a fost salvat, dar capabilitățile sale nu au putut fi descoperite: { $reason }
settings-discovery-no-key = Furnizorul a fost salvat. Nu există nicio cheie pentru a-i descoperi capacitățile.
settings-chain-title = Lanț de modele după îndemânare
settings-chain-capability = Îndemânare
settings-chain-capability-name = Îndemânare în lanț
settings-chain-add = Adăugați un model la lanțul { $capability }
settings-chain-add-empty = Nu s-au descoperit modele pentru această abilitate. Configurați un furnizor în Ctrl+1.
settings-chain-empty = Niciun model în lanțul { $capability } încă.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mutați { $model } din { $provider } în sus, prioritate { $position }
settings-chain-down = Mutați { $model } din { $provider } în jos, prioritate { $position }
settings-chain-remove = Scoateți { $model } de { $provider } din lanț
settings-chain-capability-changed = Abilitate: { $capability }
settings-chain-model-added = { $model } adăugat la lanțul { $capability }
settings-chain-model-removed = { $model } scos din lanț
settings-chain-default-model = m
settings-provider-added-cleared = Furnizorul { $id } a fost adăugat. Formularul a fost șters.
settings-chain-list-name = Modele din lanțul { $capability }.
settings-chain-row-accessible = Model { $model }, furnizor { $provider }, prioritate { $position }
settings-saved-reloaded = Salvat. Serviciul utilizează deja noua configurație (reviziunea { $revision }).
settings-saved-without-service = Salvat. Serviciul nu rulează; va folosi această configurație când va porni.
settings-saved-not-applied = Salvat, dar serviciul nu l-a aplicat: { $reason }
settings-chain-add-complete = Fiecare model descoperit care poate face acest lucru este deja în lanț. Scoateți unul pentru a-l schimba.
transcribe-dialog-title = Transcrie media
transcribe-dialog-language = Limba audio
transcribe-action = Transcrie
cancel = Anula
settings-api-key-add = Add key
settings-api-key-manage = Manage key
settings-api-key-create = Create
settings-api-key-replace = Replace
settings-api-key-close = Close
settings-api-key-dialog-title = API key
settings-api-key-target-env = The environment variable { $name } will be created
settings-api-key-target-store = It will be saved in the system store as { $name }
settings-api-key-present = There is already a key in { $where }
settings-api-key-absent = There is no key in { $where }
settings-api-key-needs-name = Give the credential a name first
settings-api-key-deleted = Key deleted
settings-api-key-restart = Reporniți serviciul astfel încât să îl vadă
settings-api-key-not-needed = Acest furnizor nu folosește o cheie
