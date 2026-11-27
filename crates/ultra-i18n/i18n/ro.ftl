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
status-mark-end = Sfârșit marcat la { $time }.
status-transcribing = Se transcrie cu Whisper — la fișierele lungi poate dura…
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

error-whisper-not-found = Whisper nu a fost găsit. Instalează-l cu: pip install openai-whisper (necesită Python + ffmpeg).
error-whisper-start = Procesul Whisper nu a putut fi pornit.
error-whisper-no-output = Whisper s-a terminat, dar nu a creat niciun fișier .srt.
error-open-media = Fișierul nu a putut fi deschis: { $error }

toolbar-open-media = Deschide media...
toolbar-open-media-help = Deschide un fișier media
toolbar-transcribe = Transcrie cu Whisper
toolbar-transcribe-help = Transcrie media cu Whisper
toolbar-import-srt = Importă .srt
toolbar-import-srt-help = Importă un fișier SRT
toolbar-export-srt = Exportă .srt
toolbar-export-srt-help = Exportă un fișier SRT
toolbar-new-line = Rând nou (Ctrl+N)
toolbar-new-line-help = Adaugă un rând de subtitrare
toolbar-delete-line = Șterge rândul
toolbar-delete-line-help = Șterge rândul de subtitrare selectat

list-captions = Rânduri de subtitrare
column-start = Început
column-end = Sfârșit
column-text = Text

caption-row-label = de la { $start } la { $end }: { $text }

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
dialog-filter-srt = Subtitrări SubRip
dialog-filter-all = Toate fișierele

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