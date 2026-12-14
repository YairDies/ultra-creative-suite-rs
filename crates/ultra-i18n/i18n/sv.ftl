# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Swedish (sv).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en sueco (CLDR: one, other).

app-name = Ultra Captions
app-description = En tillgänglig undertextredigerare som kombinerar automatisk transkribering med lokal Whisper och tidsinställning från tangentbordet. En del av Ultra-familjen av tillgänglig programvara.

status-ready = Klar.
status-loaded = Laddad: { $file }
status-mark-start = Start markerad vid { $time }.
status-mark-snapped = Klippet flyttades till närmaste ord: { $time }
status-mark-snapped-start = Start markerad vid { $time } (ordkant)
status-mark-snapped-end = Slut markerad vid { $time } (ordkant)
status-word-no-fallback = Ordvis transkribering har ingen extern reserv. Om Groq inte är tillgänglig används transkribering utan ordtider.
status-mark-end = Slut markerat vid { $time }.
status-transcribing = Transkribering – detta kan ta ett tag för längre filer...
status-transcription-failed = Transkriberingen misslyckades: { $error }

status-transcription-done = { $count ->
    [one] Transkriberingen klar: { $count_text } rad. Kontrollera tiderna och justera vid behov.
   *[other] Transkriberingen klar: { $count_text } rader. Kontrollera tiderna och justera vid behov.
}

status-imported = { $count ->
    [one] { $count_text } rad importerad från { $file }.
   *[other] { $count_text } rader importerade från { $file }.
}

status-exported = { $count ->
    [one] { $count_text } rad exporterad till { $file }.
   *[other] { $count_text } rader exporterade till { $file }.
}

status-exported-without-words = Markeringar på ordnivå sparas inte i { $format }-formatet.



error-whisper-not-found = Whisper hittades inte. Installera det med: pip install openai-whisper (kräver Python + ffmpeg).
error-whisper-start = Kunde inte starta Whisper-processen.
error-whisper-no-output = Whisper blev klar men skapade ingen .srt-fil.
error-open-media = Kunde inte öppna filen: { $error }

toolbar-open-media = Öppna media...
toolbar-open-media-help = Öppna mediefil
toolbar-transcribe = Transkribera media
toolbar-transcribe-help = Transkribera mediafilen
toolbar-import-subtitles = Importera undertexter
toolbar-import-subtitles-help = Importera en undertextfil
toolbar-export-subtitles = Exportera undertexter
toolbar-export-subtitles-help = Exportera undertexterna till en fil
toolbar-new-line = Ny rad (Ctrl+N)
toolbar-new-line-help = Lägg till ny undertextrad
toolbar-delete-line = Ta bort rad
toolbar-delete-line-help = Ta bort den valda undertextraden

list-captions = Undertextrader
column-start = Start
column-end = Slut
column-text = Text

caption-row-label = { $number } av { $total }: { $start } till { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Tom linje
list-line-shortened = { $text }…

words-show = Visa ord
words-hide = Göm ord
words-count = { $count } ord
words-line = { $text } ({ $start }–{ $end })
words-announce = Ord av rad { $number }: { $words }
words-hidden = Ord gömda
words-none = Den här raden har inga ord.

frame-label = Enskild bildruta
frame-label-state = { $label }: { $state }
frame-previous = Föregående bildruta
frame-next = Nästa bildruta
frame-position = Bildruta { $number }, vid { $time }
frame-playing = spelas upp
frame-paused = pausad vid { $time }

timeline-label = Uppspelningsposition
timeline-position = { $position } av { $duration }
timeline-position-only = Position { $position }

frame-describe = Beskriv bildrutan
frame-description = Bildruta vid { $time }: { $description }
frame-no-vision = Ingen synleverantör är konfigurerad.
status-describing = Beskriver ramen...

detail-selected-line = Vald rad
detail-text-label = Text:
detail-text-help = Undertexttext för den valda raden
detail-start-label = Start:
detail-end-label = Slut:

mark-start = Markera start vid aktuell position ( [ )
mark-start-help = Markera starttiden vid aktuell uppspelningsposition
mark-end = Markera slut vid aktuell position ( ] )
mark-end-help = Markera sluttiden vid aktuell uppspelningsposition

play-pause = Spela / Pausa (Blanksteg)
play-pause-help = Spela upp eller pausa
playback-position = Uppspelningsposition

dialog-filter-media = Mediafiler
dialog-filter-subtitles = Undertextfiler
dialog-filter-all = Alla filer
dialog-format = Formatera
dialog-save-as = Spara som { $format }

about = Om
about-window-title = Om Ultra Captions
about-close = Stäng Om-fönstret
close = Stäng
about-created-by = Skapad av Demir Ajvazi
about-version = Version 0.1 (tidigt skelett)
about-description = En tillgänglig undertextredigerare: automatisk transkribering med Whisper och tidsinställning från tangentbordet. En del av Ultra-familjen av tillgängliga program.
about-copyright = © 2026 Demir Ajvazi
about-license = Licens: GPL-3.0

language-announce = Språk: { $language }
language-switch = Byt gränssnitt till { $language }
status-label = Status

support-title = Så stödjer du det här projektet
support-open-kofi = Öppna Ko-fi
support-open-sponsors = Öppna GitHub Sponsors
support-copy-account = Kopiera bankkontonummer
support-intro = { $app } är gratis och förblir gratis. Om det hjälper dig och du vill stödja utvecklingen finns det tre sätt. Ditt stöd går till hela Ultra-familjen, inte bara det här programmet.
support-kofi = 1. MED KORT PÅ KO-FI (inget konto behövs — enklast)
    https://ko-fi.com/ultracreativesuite
    Tryck på Öppna Ko-fi, ange ett belopp, tryck på Donate och betala med ditt kort (Visa eller Mastercard, kredit eller debet) eller via PayPal. Du behöver inget konto.
support-sponsors = 2. GITHUB SPONSORS (månadsvis eller en gång)
    https://github.com/sponsors/demirajvazi10-max
    För dem med ett GitHub-konto (eller som vill skaffa ett — det är gratis). Betalning sker med ett vanligt kort, utan PayPal. Tryck på Öppna GitHub Sponsors, logga in, välj ett månadsbelopp eller en engångsbetalning, ange kortuppgifterna och bekräfta (din bank kan begära bekräftelse i sin app eller med en SMS-kod). Månadsstödet kan stoppas när som helst i GitHubs inställningar (Settings > Billing and licensing).
support-bank = 3. BANKÖVERFÖRING FRÅN SERBIEN
    Mottagare: Demir Ajvazi
    Konto: 265-0000006185877-28
    Bank: Raiffeisen banka
    Syfte: Donation for Ultra apps
    Avsett för inrikes överföringar; internationella (SWIFT) överföringar kostar ofta mer i avgifter än en liten donation är värd, så från utlandet är Ko-fi det bättre valet.
support-thanks = Du kan också hjälpa till gratis: berätta om programmet för andra, rapportera problem eller ge projektet en stjärna på GitHub. Tack!
status-account-copied = Kontonummer kopierat: { $account }

settings-title = AI-leverantörer
settings-base-url = Bas-URL
settings-api-key = API-nyckel
settings-test-connection = Testa anslutningen
settings-testing = Testar anslutningen...
settings-test-done = Klart
settings-test-failed = Misslyckades
settings-connection-ok = Anslutningen lyckades. Tillgängliga modeller: { $count }
settings-connection-error = Fel: { $reason }
settings-api-key-from-env = Använder miljövariabeln { $name }
settings-api-key-save = Spara i systemnyckelringen
settings-api-key-forget = Ta bort från systemnyckelringen
settings-api-key-stored = Sparad i systemnyckelringen
settings-model = Modell
settings-provider-local-whisper = Lokal Whisper (ingen nyckel behövs)
settings-save = Spara inställningar
settings-hint = Lämna adressen tom för att använda lokal Whisper.
status-settings-saved = Inställningarna sparade.
status-line-count = { $count ->
    [one] { $count_text } undertextrad
   *[other] { $count_text } undertextrader
}
error-missing-key = En fjärrleverantör kräver en API-nyckel.
error-settings = Kunde inte spara inställningarna: { $error }
error-no-media = Ingen mediefil är öppen.

media-info = Mediainformation för { $file }
media-duration = Längd: { $duration }
media-no-duration = Längd: okänd
media-audio = Ljud: { $channels } kanaler vid { $rate } Hz
media-no-audio = Ingen ljudkanal
media-has-video = Videokanal: finns
media-no-video = Videokanal: saknas

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Lägg till leverantör
settings-section-providers = 2. Konfigurerade leverantörer
settings-section-chains = 3. Leverantörskedjor
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Avsnitt: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } av { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = tillgänglig
settings-add-pending = fyll i de obligatoriska fälten först
# El selector de modelos y su estado.
settings-model-selector = Whisper-modell
settings-model-pending = { $name }: nedladdning väntar
settings-model-downloading-name = { $name }: hämtar... { $percent } %
settings-model-ready = { $name }: redo att använda
settings-model-delete = Ta bort modellen { $name }
settings-model-deleted = Modellen { $name } borttagen
settings-model-delete-failed = Modellen kunde inte tas bort: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-modeller






settings-providers = Leverantörer
settings-provider = Leverantör
settings-identifier = Identifierare
settings-name = Namn
settings-api-flavour = API-dialekt
settings-credential-kind = Typ av inloggningsuppgifter
settings-credential-env = Miljövariabel
settings-credential-keyring = Systemnyckelring
settings-credential-none = Ingen (lokal tjänst)
settings-credential-name = Namn på variabel eller nyckelringspost
settings-credential-missing = Namnet på inloggningsuppgifterna saknas.
settings-capabilities = Funktioner
settings-add-provider = Lägg till leverantör
settings-edit = Redigera
settings-remove = Ta bort
settings-remove-confirm = Ta bort leverantören { $name }?
settings-cancel = Avbryt
settings-remove-yes = Ja, ta bort
settings-remove-no = Nej
settings-move-up = Flytta upp
settings-move-down = Flytta ned
settings-add-to-chain = Lägg till i kedja
settings-no-chain = Ingen kedja: ingen betjänar den ännu
settings-ready = Klar
settings-unavailable = Inte tillgängligt: { $reason }
settings-status = Status för inställningarna
settings-saved = Inställningarna har sparats.
settings-provider-saved = Leverantören har sparats.
settings-provider-removed = Leverantören har tagits bort.
settings-done = Klart.
# ── Componentes locales ────────────────────
settings-local-components = Lokala komponenter
settings-local-intro = Allt på den här sidan hämtas till din egen mapp. Inget installeras i systemet.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg behövs för att bearbeta ljud och video. Utan det kan programmet inte transkribera videofiler.
settings-ffmpeg-install = Kontrollera eller installera FFmpeg
settings-ffmpeg-installed = Installerat i { $path }
settings-ffmpeg-missing = Hittades inte
settings-ffmpeg-downloading = Hämtar...
settings-ffmpeg-progress = Hämtar: { $percent } %
settings-ffmpeg-unpacking = Packar upp...
settings-whisper-engine = Whisper-motor
settings-whisper-path = Sökväg till den körbara filen
settings-whisper-browse = Bläddra...
settings-whisper-help = Motorn ingår inte. Installera whisper.cpp från din distributions paket eller från dess utgivningssida och välj den körbara filen här.
settings-models = GGML-modeller
settings-model-download = Hämta
settings-model-cached = I cachen
settings-model-downloading = Hämtar...
settings-discovery-started = Upptäcker modellfunktioner...
settings-discovery-done = { $models }-modeller, { $confirmed } med en bekräftad kapacitet.
settings-discovery-failed = Leverantören har sparats, men dess funktioner kunde inte upptäckas: { $reason }
settings-discovery-no-key = Leverantören har sparats. Det finns ingen nyckel att upptäcka dess kapacitet med.
settings-chain-title = Modellkedja efter skicklighet
settings-chain-capability = Skicklighet
settings-chain-capability-name = Kedjeskicklighet
settings-chain-add = Lägg till en modell till { $capability }-kedjan
settings-chain-add-empty = Inga modeller har upptäckts för denna färdighet. Konfigurera en leverantör i Ctrl+1.
settings-chain-empty = Ingen modell i { $capability }-kedjan ännu.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Flytta { $model } av { $provider } uppåt, prioritet { $position }
settings-chain-down = Flytta { $model } av { $provider } nedåt, prioritet { $position }
settings-chain-remove = Ta bort { $model } från { $provider } från kedjan
settings-chain-capability-changed = Färdighet: { $capability }
settings-chain-model-added = { $model } läggs till i { $capability }-kedjan
settings-chain-model-removed = { $model } borttagen från kedjan
settings-chain-default-model = s
settings-provider-added-cleared = Leverantören { $id } har lagts till. Formulär rensad.
settings-chain-list-name = Modeller i { $capability }-kedjan
settings-chain-row-accessible = Modell { $model }, leverantör { $provider }, prioritet { $position }
settings-saved-reloaded = Sparad. Tjänsten använder redan den nya konfigurationen (revision { $revision }).
settings-saved-without-service = Sparad. Tjänsten körs inte; den kommer att använda den här konfigurationen när den startar.
settings-saved-not-applied = Sparad, men tjänsten tillämpade den inte: { $reason }
settings-chain-add-complete = Varje upptäckt modell som kan göra detta finns redan i kedjan. Ta bort en för att ändra den.
transcribe-dialog-title = Transkribera media
transcribe-dialog-language = Ljudspråk
transcribe-action = Transkribera
cancel = Avboka
settings-api-key-add = Lägg till nyckel
settings-api-key-manage = Hantera nyckel
settings-api-key-create = Skapa
settings-api-key-replace = Ersätta
settings-api-key-close = Nära
settings-api-key-dialog-title = API-nyckel
settings-api-key-target-env = Miljövariabeln { $name } kommer att skapas
settings-api-key-target-store = Den kommer att sparas i systembutiken som { $name }
settings-api-key-present = Det finns redan en nyckel i { $where }
settings-api-key-absent = Det finns ingen nyckel i { $where }
settings-api-key-needs-name = Ge legitimationen ett namn först
settings-api-key-deleted = Nyckel raderad
settings-api-key-restart = Starta om tjänsten så att den ser den
settings-api-key-not-needed = Denna leverantör använder ingen nyckel
