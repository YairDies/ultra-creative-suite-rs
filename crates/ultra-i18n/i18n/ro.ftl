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



error-whisper-not-found = Whisper nu a fost găsit. Instalează-l cu: pip install openai-whisper (necesită Python + ffmpeg).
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
frame-no-vision = Nu este configurat niciun furnizor de viziune.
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

about = Despre
about-window-title = Despre Ultra Captions
about-close = Închide fereastra Despre
close = Închide
about-created-by = Creat de Demir Ajvazi
about-version = Versiunea 0.1 (schiță timpurie)
about-description = Un editor de subtitrări accesibil: transcriere automată cu Whisper și setarea timpilor de la tastatură. Parte din familia Ultra de programe accesibile.
about-copyright = © 2026 Demir Ajvazi
about-license = Licență: GPL-3.0

language-announce = Limbă: { $language }
language-switch = Schimbă interfața în { $language }
status-label = Stare

support-title = Cum poți susține acest proiect
support-open-kofi = Deschide Ko-fi
support-open-sponsors = Deschide GitHub Sponsors
support-copy-account = Copiază numărul contului bancar
support-intro = { $app } este gratuit și va rămâne gratuit. Dacă te ajută și vrei să susții dezvoltarea, există trei căi. Susținerea ta merge către toată familia Ultra, nu doar către acest program.
support-kofi = 1. CU CARDUL PE KO-FI (nu e nevoie de cont — cel mai simplu)
    https://ko-fi.com/ultracreativesuite
    Apasă Deschide Ko-fi, scrie o sumă, apasă Donate și plătește cu cardul (Visa sau Mastercard, credit sau debit) ori prin PayPal. Nu e nevoie de cont.
support-sponsors = 2. GITHUB SPONSORS (lunar sau o singură dată)
    https://github.com/sponsors/demirajvazi10-max
    Pentru cei care au cont GitHub (sau vor să-și facă unul — e gratuit). Plata se face cu un card obișnuit, fără PayPal. Apasă Deschide GitHub Sponsors, autentifică-te, alege o sumă lunară sau o plată unică, introdu datele cardului și confirmă (banca poate cere confirmarea în aplicația ei sau printr-un cod SMS). Susținerea lunară poate fi oprită oricând din setările GitHub (Settings > Billing and licensing).
support-bank = 3. TRANSFER BANCAR DIN SERBIA
    Beneficiar: Demir Ajvazi
    Cont: 265-0000006185877-28
    Bancă: Raiffeisen banka
    Scop: Donation for Ultra apps
    Gândit pentru transferuri interne; transferurile internaționale (SWIFT) costă adesea în comisioane mai mult decât valorează o donație mică, așa că din străinătate Ko-fi este alegerea mai bună.
support-thanks = Poți ajuta și gratuit: povestește altora despre program, raportează probleme sau dă o stea proiectului pe GitHub. Mulțumim!
status-account-copied = Număr de cont copiat: { $account }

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
settings-whisper-path = Calea către executabil
settings-whisper-browse = Răsfoiește...
settings-whisper-help = Motorul nu este inclus. Instalează whisper.cpp din pachetul distribuției tale sau de pe pagina sa de versiuni, apoi alege executabilul aici.
settings-models = Modele GGML
settings-model-download = Descarcă
settings-model-cached = În memoria cache
settings-model-downloading = Se descarcă...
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
