# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Luxembourgish (lb).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en luxemburgués (CLDR: one, other).

app-name = Ultra Captions
app-description = En zougänglechen Ënnertitel-Editeur, deen automatesch Transkriptioun mat lokalem Whisper a Zäitsetze vun der Tastatur kombinéiert. Deel vun der Ultra-Famill vun zougänglecher Software.

status-ready = Bereet.
status-loaded = Gelueden: { $file }
status-mark-start = Ufank markéiert um { $time }.
status-mark-end = Enn markéiert um { $time }.
status-transcribing = Whisper transkribéiert — bei laangen Dateien kann dat eng Zäit daueren…
status-transcription-failed = D'Transkriptioun ass feelgeschlo: { $error }

status-transcription-done = { $count ->
    [one] Transkriptioun fäerdeg: { $count_text } Zeil. Kontrolléier d'Zäiten a korrigéier se wann néideg.
   *[other] Transkriptioun fäerdeg: { $count_text } Zeilen. Kontrolléier d'Zäiten a korrigéier se wann néideg.
}

status-imported = { $count ->
    [one] { $count_text } Zeil importéiert vun { $file }.
   *[other] { $count_text } Zeilen importéiert vun { $file }.
}

status-exported = { $count ->
    [one] { $count_text } Zeil exportéiert op { $file }.
   *[other] { $count_text } Zeilen exportéiert op { $file }.
}

error-whisper-not-found = Whisper gouf net fonnt. Installéier et mat: pip install openai-whisper (brauch Python + ffmpeg).
error-whisper-start = De Whisper-Prozess konnt net gestart ginn.
error-whisper-no-output = Whisper ass fäerdeg, huet awer keng .srt-Datei erstallt.
error-open-media = D'Datei konnt net opgemaach ginn: { $error }

toolbar-open-media = Medien opmaachen...
toolbar-open-media-help = Mediendatei opmaachen
toolbar-transcribe = Mat Whisper transkribéieren
toolbar-transcribe-help = Medien mat Whisper transkribéieren
toolbar-import-srt = .srt importéieren
toolbar-import-srt-help = SRT-Datei importéieren
toolbar-export-srt = .srt exportéieren
toolbar-export-srt-help = SRT-Datei exportéieren
toolbar-new-line = Nei Zeil (Ctrl+N)
toolbar-new-line-help = Eng nei Ënnertitelzeil derbäisetzen
toolbar-delete-line = Zeil läschen
toolbar-delete-line-help = Déi ausgewielt Ënnertitelzeil läschen

list-captions = Ënnertitelzeilen
column-start = Ufank
column-end = Enn
column-text = Text

caption-row-label = vum { $start } bis { $end }: { $text }

detail-selected-line = Ausgewielt Zeil
detail-text-label = Text:
detail-text-help = Ënnertiteltext vun der ausgewielter Zeil
detail-start-label = Ufank:
detail-end-label = Enn:

mark-start = Ufank op der aktueller Positioun markéieren ( [ )
mark-start-help = Ufankszäit op der aktueller Ofspillpositioun markéieren
mark-end = Enn op der aktueller Positioun markéieren ( ] )
mark-end-help = Endzäit op der aktueller Ofspillpositioun markéieren

play-pause = Ofspillen / Paus (Espace)
play-pause-help = Ofspillen oder pauséieren
playback-position = Ofspillpositioun

dialog-filter-media = Mediendateien
dialog-filter-srt = SubRip-Ënnertitelen
dialog-filter-all = All Dateien

about = Iwwer
about-window-title = Iwwer Ultra Captions
about-close = D'Iwwer-Fënster zoumaachen
close = Zoumaachen
about-created-by = Erschaaft vum Demir Ajvazi
about-version = Versioun 0.1 (fréien Entworf)
about-description = En zougänglechen Ënnertitel-Editeur: automatesch Transkriptioun mam Whisper an Zäitsetze vun der Tastatur. Deel vun der Ultra-Famill vun zougängleche Programmer.
about-copyright = © 2026 Demir Ajvazi
about-license = Lizenz: GPL-3.0

language-announce = Sprooch: { $language }
language-switch = D'Interface op { $language } ëmstellen
status-label = Status

support-title = Wéi dëse Projet ënnerstëtzen
support-open-kofi = Ko-fi opmaachen
support-open-sponsors = GitHub Sponsors opmaachen
support-copy-account = Bankkontonummer kopéieren
support-intro = { $app } ass gratis a bleift et. Wann et Iech hëlleft a Dir wëllt d'Entwécklung ënnerstëtzen, gëtt et dräi Weeër. Är Ënnerstëtzung geet un déi ganz Ultra-Famill, net nëmmen un dëse Programm.
support-kofi = 1. MAT KAART OP KO-FI (kee Kont néideg — am einfachsten)
    https://ko-fi.com/ultracreativesuite
    Dréckt Ko-fi opmaachen, gitt e Betrag an, dréckt Donate a bezuelt mat Ärer Kaart (Visa oder Mastercard, Kredit oder Debit) oder iwwer PayPal. Dir braucht kee Kont.
support-sponsors = 2. GITHUB SPONSORS (monatlech oder eng Kéier)
    https://github.com/sponsors/demirajvazi10-max
    Fir déi mat engem GitHub-Kont (oder déi een uleeë wëllen — et ass gratis). Bezuelt gëtt mat enger normaler Kaart, ouni PayPal. Dréckt GitHub Sponsors opmaachen, meldt Iech un, wielt e monatleche Betrag oder eng eenzeg Bezuelung, gitt Är Kaartendaten an a bestätegt (Är Bank kann eng Bestätegung an hirer App oder mat engem SMS-Code froen). D'monatlech Ënnerstëtzung kann zu all Moment an den GitHub-Astellungen agestoppt ginn (Settings > Billing and licensing).
support-bank = 3. BANKIWWERWEISUNG VU SERBIEN
    Empfänger: Demir Ajvazi
    Kont: 265-0000006185877-28
    Bank: Raiffeisen banka
    Zweck: Donation for Ultra apps
    Fir Banneslandsiwwerweisungen; international (SWIFT) Iwwerweisunge kaschten oft méi u Gebühren wéi eng kleng Spend wäert ass, dofir ass vu baussen Ko-fi déi besser Wiel.
support-thanks = Dir kënnt och gratis hëllefen: erzielt aneren vum Programm, mellt Problemer oder gitt dem Projet en Härzchen op GitHub. Merci!
status-account-copied = Kontonummer kopéiert: { $account }

settings-title = AI-Ubidder
settings-base-url = Basis-URL
settings-api-key = API-Schlëssel
settings-model = Modell
settings-provider-local-whisper = Lokale Whisper (kee Schlëssel néideg)
settings-save = Astellungen späicheren
settings-hint = Loosst d'Adress eidel fir lokale Whisper ze benotzen.
status-settings-saved = Astellungen gespäichert.
status-line-count = { $count ->
    [one] { $count_text } Ënnertitelzeil
   *[other] { $count_text } Ënnertitelzeilen
}
error-missing-key = En externen Ubidder brauch en API-Schlëssel.
error-settings = D'Astellungen konnten net gespäichert ginn: { $error }
error-no-media = Et ass keng Mediendatei opgemaach.

media-info = Medieninformatioun fir { $file }
media-duration = Dauer: { $duration }
media-no-duration = Dauer: onbekannt
media-audio = Audio: { $channels } Kanäl bei { $rate } Hz
media-no-audio = Keng Audiospur
media-has-video = Videospur: hei
media-no-video = Videospur: net hei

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