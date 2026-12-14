# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Danish (da).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en danés (CLDR: one, other).

app-name = Ultra Captions
app-description = En tilgængelig undertekstredigering, der kombinerer automatisk transskription med lokal Whisper og tidsindstilling fra tastaturet. Del af Ultra-familien af tilgængelig software.

status-ready = Klar.
status-loaded = Indlæst: { $file }
status-mark-start = Start markeret ved { $time }.
status-mark-snapped = Klip flyttet til nærmeste ord: { $time }
status-mark-snapped-start = Start markeret ved { $time } (ordkant)
status-mark-snapped-end = Slut markeret ved { $time } (ordkant)
status-word-no-fallback = Transskription på ordniveau har ingen ekstern erstatning. Hvis Groq ikke er tilgængelig, bruges transskription uden ordtider.
status-mark-end = Slut markeret ved { $time }.
status-transcribing = Transskribering - dette kan tage et stykke tid for længere filer...
status-transcription-failed = Transskription mislykkedes: { $error }

status-transcription-done = { $count ->
    [one] Transskription færdig: { $count_text } linje. Tjek tiderne, og ret dem om nødvendigt.
   *[other] Transskription færdig: { $count_text } linjer. Tjek tiderne, og ret dem om nødvendigt.
}

status-imported = { $count ->
    [one] { $count_text } linje importeret fra { $file }.
   *[other] { $count_text } linjer importeret fra { $file }.
}

status-exported = { $count ->
    [one] { $count_text } linje eksporteret til { $file }.
   *[other] { $count_text } linjer eksporteret til { $file }.
}

status-exported-without-words = Mærker på ordniveau gemmes ikke i { $format }-formatet.



error-whisper-not-found = Whisper blev ikke fundet. Installer det med: pip install openai-whisper (kræver Python + ffmpeg).
error-whisper-start = Whisper-processen kunne ikke startes.
error-whisper-no-output = Whisper blev færdig, men lavede ingen .srt-fil.
error-open-media = Filen kunne ikke åbnes: { $error }

toolbar-open-media = Åbn medie...
toolbar-open-media-help = Åbn mediefil
toolbar-transcribe = Transskribere medier
toolbar-transcribe-help = Transskriber mediefilen
toolbar-import-subtitles = Importer undertekster
toolbar-import-subtitles-help = Importer en undertekstfil
toolbar-export-subtitles = Eksporter undertekster
toolbar-export-subtitles-help = Eksporter underteksterne til en fil
toolbar-new-line = Ny linje (Ctrl+N)
toolbar-new-line-help = Tilføj ny undertekstlinje
toolbar-delete-line = Slet linje
toolbar-delete-line-help = Slet den valgte undertekstlinje

list-captions = Undertekstlinjer
column-start = Start
column-end = Slut
column-text = Tekst

caption-row-label = { $number } af { $total }: { $start } til { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Tom linje
list-line-shortened = { $text }…

words-show = Vis ord
words-hide = Skjul ord
words-count = { $count } ord
words-line = { $text } ({ $start }–{ $end })
words-announce = Ord af linje { $number }: { $words }
words-hidden = Ord skjult
words-none = Denne linje har ingen ord.

frame-label = Enkeltbillede
frame-label-state = { $label }: { $state }
frame-previous = Forrige enkeltbillede
frame-next = Næste enkeltbillede
frame-position = Billede { $number }, ved { $time }
frame-playing = afspilles
frame-paused = sat på pause ved { $time }

timeline-label = Afspilningsposition
timeline-position = { $position } af { $duration }
timeline-position-only = Position { $position }

frame-describe = Beskriv enkeltbilledet
frame-description = Enkeltbillede ved { $time }: { $description }
frame-no-vision = Der er ingen synsudbyder konfigureret.
status-describing = Beskriver rammen...

detail-selected-line = Valgt linje
detail-text-label = Tekst:
detail-text-help = Underteksttekst for den valgte linje
detail-start-label = Start:
detail-end-label = Slut:

mark-start = Markér start ved aktuel position ( [ )
mark-start-help = Markér starttid ved aktuel afspilningsposition
mark-end = Markér slut ved aktuel position ( ] )
mark-end-help = Markér sluttid ved aktuel afspilningsposition

play-pause = Afspil / Pause (Mellemrum)
play-pause-help = Afspil eller sæt på pause
playback-position = Afspilningsposition

dialog-filter-media = Mediefiler
dialog-filter-subtitles = Undertekstfiler
dialog-filter-all = Alle filer
dialog-format = Format
dialog-save-as = Gem som { $format }

about = Om
about-window-title = Om Ultra Captions
about-close = Luk vinduet Om
close = Luk
about-created-by = Lavet af Demir Ajvazi
about-version = Version 0.1 (tidlig skabelon)
about-description = En tilgængelig undertekstredigering: automatisk transskription med Whisper og tidsindstilling fra tastaturet. Del af Ultra-familien af tilgængelige programmer.
about-copyright = © 2026 Demir Ajvazi
about-license = Licens: GPL-3.0

language-announce = Sprog: { $language }
language-switch = Skift grænsefladen til { $language }
status-label = Status

support-title = Sådan støtter du dette projekt
support-open-kofi = Åbn Ko-fi
support-open-sponsors = Åbn GitHub Sponsors
support-copy-account = Kopiér bankkontonummer
support-intro = { $app } er gratis og bliver ved med at være det. Hvis det hjælper dig, og du vil støtte udviklingen, er der tre måder. Din støtte går til hele Ultra-familien, ikke kun dette program.
support-kofi = 1. MED KORT PÅ KO-FI (ingen konto nødvendig — det nemmeste)
    https://ko-fi.com/ultracreativesuite
    Tryk på Åbn Ko-fi, skriv et beløb, tryk på Donate og betal med dit kort (Visa eller Mastercard, kredit eller debet) eller via PayPal. Du behøver ingen konto.
support-sponsors = 2. GITHUB SPONSORS (månedligt eller en enkelt gang)
    https://github.com/sponsors/demirajvazi10-max
    For dem med en GitHub-konto (eller som vil oprette en — det er gratis). Betaling sker med et almindeligt kort, uden PayPal. Tryk på Åbn GitHub Sponsors, log ind, vælg et månedligt beløb eller en enkeltbetaling, indtast dine kortoplysninger og bekræft (din bank kan bede om bekræftelse i sin app eller med en SMS-kode). Månedlig støtte kan stoppes når som helst i GitHubs indstillinger (Settings > Billing and licensing).
support-bank = 3. BANKOVERFØRSEL FRA SERBIEN
    Modtager: Demir Ajvazi
    Konto: 265-0000006185877-28
    Bank: Raiffeisen banka
    Formål: Donation for Ultra apps
    Beregnet til indenlandske overførsler; internationale (SWIFT) overførsler koster ofte mere i gebyrer, end en lille donation er værd, så fra udlandet er Ko-fi det bedre valg.
support-thanks = Du kan også hjælpe gratis: fortæl andre om programmet, rapportér problemer eller giv projektet en stjerne på GitHub. Tak!
status-account-copied = Kontonummer kopieret: { $account }

settings-title = AI-udbydere
settings-base-url = Basis-URL
settings-api-key = API-nøgle
settings-test-connection = Test forbindelsen
settings-testing = Tester forbindelsen...
settings-test-done = Fuldført
settings-test-failed = Mislykkedes
settings-connection-ok = Forbindelsen lykkedes. Tilgængelige modeller: { $count }
settings-connection-error = Fejl: { $reason }
settings-api-key-from-env = Bruger miljøvariablen { $name }
settings-api-key-save = Gem i systemnøgleringen
settings-api-key-forget = Slet fra systemnøgleringen
settings-api-key-stored = Gemt i systemnøgleringen
settings-model = Model
settings-provider-local-whisper = Lokal Whisper (ingen nøgle nødvendig)
settings-save = Gem indstillinger
settings-hint = Lad adressen stå tom for at bruge lokal Whisper.
status-settings-saved = Indstillinger gemt.
status-line-count = { $count ->
    [one] { $count_text } undertekstlinje
   *[other] { $count_text } undertekstlinjer
}
error-missing-key = En ekstern udbyder kræver en API-nøgle.
error-settings = Indstillingerne kunne ikke gemmes: { $error }
error-no-media = Der er ikke åbnet nogen mediefil.

media-info = Medieoplysninger for { $file }
media-duration = Varighed: { $duration }
media-no-duration = Varighed: ukendt
media-audio = Lyd: { $channels } kanaler ved { $rate } Hz
media-no-audio = Ingen lydspor
media-has-video = Videospo: findes
media-no-video = Videospo: findes ikke

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Tilføj udbyder
settings-section-providers = 2. Opsatte udbydere
settings-section-chains = 3. Udbyderkæder
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Afsnit: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } af { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = tilgængelig
settings-add-pending = udfyld først de obligatoriske felter
# El selector de modelos y su estado.
settings-model-selector = Whisper-model
settings-model-pending = { $name }: afventer hentning
settings-model-downloading-name = { $name }: henter... { $percent } %
settings-model-ready = { $name }: klar til brug
settings-model-delete = Fjern modellen { $name }
settings-model-deleted = Modellen { $name } fjernet
settings-model-delete-failed = Modellen kunne ikke fjernes: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-modeller






settings-providers = Udbydere
settings-provider = Udbyder
settings-identifier = Identifikator
settings-name = Navn
settings-api-flavour = API-dialekt
settings-credential-kind = Type af legitimationsoplysninger
settings-credential-env = Miljøvariabel
settings-credential-keyring = Systemnøglering
settings-credential-none = Ingen (lokal tjeneste)
settings-credential-name = Navn på variabel eller element i nøgleringen
settings-credential-missing = Navnet på legitimationsoplysningerne mangler.
settings-capabilities = Funktioner
settings-add-provider = Tilføj udbyder
settings-edit = Rediger
settings-remove = Fjern
settings-remove-confirm = Fjern udbyderen { $name }?
settings-cancel = Annuller
settings-remove-yes = Ja, fjern
settings-remove-no = Nej
settings-move-up = Flyt op
settings-move-down = Flyt ned
settings-add-to-chain = Føj til kæde
settings-no-chain = Ingen kæde: endnu ingen betjener den
settings-ready = Klar
settings-unavailable = Ikke tilgængelig: { $reason }
settings-status = Status for indstillingerne
settings-saved = Indstillingerne er gemt.
settings-provider-saved = Udbyderen er gemt.
settings-provider-removed = Udbyderen er fjernet.
settings-done = Færdig.
# ── Componentes locales ────────────────────
settings-local-components = Lokale komponenter
settings-local-intro = Alt på denne side hentes ned i din egen mappe. Der installeres intet i systemet.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg er nødvendigt for at behandle lyd og video. Uden det kan programmet ikke transskribere videofiler.
settings-ffmpeg-install = Kontrollér eller installér FFmpeg
settings-ffmpeg-installed = Installeret i { $path }
settings-ffmpeg-missing = Ikke fundet
settings-ffmpeg-downloading = Henter...
settings-ffmpeg-progress = Henter: { $percent } %
settings-ffmpeg-unpacking = Udpakker...
settings-whisper-engine = Whisper-motor
settings-whisper-path = Sti til den kørbare fil
settings-whisper-browse = Gennemse...
settings-whisper-help = Motoren er ikke inkluderet. Installér whisper.cpp fra din distributions pakke eller fra dens udgivelsesside, og vælg den kørbare fil her.
settings-models = GGML-modeller
settings-model-download = Hent
settings-model-cached = I cachen
settings-model-downloading = Henter...
settings-discovery-started = Opdager modelegenskaber...
settings-discovery-done = { $models }-modeller, { $confirmed } med en bekræftet kapacitet.
settings-discovery-failed = Udbyderen er gemt, men dens muligheder kunne ikke opdages: { $reason }
settings-discovery-no-key = Udbyderen er gemt. Der er ingen nøgle at opdage dens muligheder med.
settings-chain-title = Modelkæde efter færdighed
settings-chain-capability = Dygtighed
settings-chain-capability-name = Kædefærdighed
settings-chain-add = Tilføj en model til { $capability }-kæden
settings-chain-add-empty = Ingen modeller fundet for denne færdighed. Konfigurer en udbyder i Ctrl+1.
settings-chain-empty = Ingen model i { $capability }-kæden endnu.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Flyt { $model } af { $provider } op, prioritet { $position }
settings-chain-down = Flyt { $model } af { $provider } ned, prioritet { $position }
settings-chain-remove = Fjern { $model } af { $provider } fra kæden
settings-chain-capability-changed = Færdighed: { $capability }
settings-chain-model-added = { $model } tilføjet til { $capability }-kæden
settings-chain-model-removed = { $model } fjernet fra kæden
settings-chain-default-model = s
settings-provider-added-cleared = Udbyder { $id } tilføjet. Formularen er ryddet.
settings-chain-list-name = Modeller i { $capability } kæden
settings-chain-row-accessible = Model { $model }, udbyder { $provider }, prioritet { $position }
settings-saved-reloaded = Gemt. Tjenesten bruger allerede den nye konfiguration (revision { $revision }).
settings-saved-without-service = Gemt. Tjenesten kører ikke; den vil bruge denne konfiguration, når den starter.
settings-saved-not-applied = Gemt, men tjenesten anvendte den ikke: { $reason }
settings-chain-add-complete = Hver opdaget model, der kan gøre dette, er allerede i kæden. Fjern en for at ændre den.
transcribe-dialog-title = Transskribere medierne
transcribe-dialog-language = Lydsprog
transcribe-action = Transskriber
cancel = Ophæve
settings-api-key-add = Tilføj nøgle
settings-api-key-manage = Administrer nøgle
settings-api-key-create = Skabe
settings-api-key-replace = Erstatte
settings-api-key-close = Tæt
settings-api-key-dialog-title = API nøgle
settings-api-key-target-env = Miljøvariablen { $name } oprettes
settings-api-key-target-store = Det vil blive gemt i systembutikken som { $name }
settings-api-key-present = Der er allerede en nøgle i { $where }
settings-api-key-absent = Der er ingen nøgle i { $where }
settings-api-key-needs-name = Giv legitimationsoplysningerne et navn først
settings-api-key-deleted = Nøglen er slettet
settings-api-key-restart = Genstart tjenesten, så den ser den
settings-api-key-not-needed = Denne udbyder bruger ikke en nøgle
