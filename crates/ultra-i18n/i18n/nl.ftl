# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Dutch (nl).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en neerlandés (CLDR: one, other).

app-name = Ultra Captions
app-description = Een toegankelijke ondertitelaar die automatische transcriptie met lokale Whisper combineert met tijdsinstelling via het toetsenbord. Onderdeel van de Ultra-familie van toegankelijke software.

status-ready = Gereed.
status-loaded = Geladen: { $file }
status-mark-start = Begin gemarkeerd op { $time }.
status-mark-snapped = Knip verplaatst naar het dichtstbijzijnde woord: { $time }
status-mark-snapped-start = Start gemarkeerd bij { $time } (woordrand)
status-mark-snapped-end = Einde gemarkeerd op { $time } (woordrand)
status-word-no-fallback = Transcriptie op woordniveau heeft geen externe terugval. Als Groq niet beschikbaar is, wordt getranscribeerd zonder woordtijden.
status-mark-end = Einde gemarkeerd op { $time }.
status-transcribing = Transcriberen — dit kan enige tijd duren voor langere bestanden...
status-transcription-failed = Transcriptie mislukt: { $error }

status-transcription-done = { $count ->
    [one] Transcriptie klaar: { $count_text } regel. Controleer de timing en pas die zo nodig aan.
   *[other] Transcriptie klaar: { $count_text } regels. Controleer de timing en pas die zo nodig aan.
}

status-imported = { $count ->
    [one] { $count_text } regel geïmporteerd uit { $file }.
   *[other] { $count_text } regels geïmporteerd uit { $file }.
}

status-exported = { $count ->
    [one] { $count_text } regel geëxporteerd naar { $file }.
   *[other] { $count_text } regels geëxporteerd naar { $file }.
}

status-exported-without-words = Markeringen op woordniveau worden niet opgeslagen in de { $format }-indeling.



error-whisper-not-found = Whisper niet gevonden. Installeer het met: pip install openai-whisper (vereist Python + ffmpeg).
error-whisper-start = Kan het Whisper-proces niet starten.
error-whisper-no-output = Whisper is klaar, maar heeft geen .srt-bestand gemaakt.
error-open-media = Kan het bestand niet openen: { $error }

toolbar-open-media = Media openen...
toolbar-open-media-help = Mediabestand openen
toolbar-transcribe = Media transcriberen
toolbar-transcribe-help = Transcribeer het mediabestand
toolbar-import-subtitles = Ondertitels importeren
toolbar-import-subtitles-help = Importeer een ondertitelbestand
toolbar-export-subtitles = Ondertitels exporteren
toolbar-export-subtitles-help = Exporteer de ondertitels naar een bestand
toolbar-new-line = Nieuwe regel (Ctrl+N)
toolbar-new-line-help = Nieuwe ondertitelregel toevoegen
toolbar-delete-line = Regel verwijderen
toolbar-delete-line-help = Geselecteerde ondertitelregel verwijderen

list-captions = Ondertitelregels
column-start = Begin
column-end = Einde
column-text = Tekst

caption-row-label = { $number } van { $total }: { $start } tot { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Lege regel
list-line-shortened = { $text }…

words-show = Laat woorden zien
words-hide = Woorden verbergen
words-count = { $count }-woorden
words-line = { $text } ({ $start }–{ $end })
words-announce = Woorden uit de regel { $number }: { $words }
words-hidden = Woorden verborgen
words-none = Deze regel heeft geen woorden.

frame-label = Videoframe
frame-label-state = { $label }: { $state }
frame-previous = Vorig frame
frame-next = Volgend frame
frame-position = Frame { $number }, op { $time }
frame-playing = wordt afgespeeld
frame-paused = gepauzeerd op { $time }

timeline-label = Afspeelpositie
timeline-position = { $position } of { $duration }
timeline-position-only = Positie { $position }

frame-describe = Frame beschrijven
frame-description = Frame op { $time }: { $description }
frame-no-vision = Er is geen visieprovider ingesteld.
status-describing = Het frame beschrijven...

detail-selected-line = Geselecteerde regel
detail-text-label = Tekst:
detail-text-help = Ondertiteltekst van de geselecteerde regel
detail-start-label = Begin:
detail-end-label = Einde:

mark-start = Begin markeren op huidige positie ( [ )
mark-start-help = Begintijd markeren op de huidige afspeelpositie
mark-end = Einde markeren op huidige positie ( ] )
mark-end-help = Eindtijd markeren op de huidige afspeelpositie

play-pause = Afspelen / Pauzeren (Spatie)
play-pause-help = Afspelen of pauzeren
playback-position = Afspeelpositie

dialog-filter-media = Mediabestanden
dialog-filter-subtitles = Ondertitelingsbestanden
dialog-filter-all = Alle bestanden
dialog-format = Formaat
dialog-save-as = Opslaan als { $format }

about = Over
about-window-title = Over Ultra Captions
about-close = Venster Over sluiten
close = Sluiten
about-created-by = Gemaakt door Demir Ajvazi
about-version = Versie 0.1 (vroege opzet)
about-description = Een toegankelijke ondertitelaar: automatische transcriptie met Whisper en tijdsinstelling via het toetsenbord. Onderdeel van de Ultra-familie van toegankelijke programma's.
about-copyright = © 2026 Demir Ajvazi
about-license = Licentie: GPL-3.0

language-announce = Taal: { $language }
language-switch = De interface omzetten naar { $language }
status-label = Status

support-title = Hoe u dit project kunt steunen
support-open-kofi = Ko-fi openen
support-open-sponsors = GitHub Sponsors openen
support-copy-account = Bankrekeningnummer kopiëren
support-intro = { $app } is gratis en blijft dat. Als het u helpt en u de ontwikkeling wilt steunen, zijn er drie manieren. Uw steun gaat naar de hele Ultra-familie, niet alleen naar dit programma.
support-kofi = 1. MET KAART OP KO-FI (geen account nodig — het eenvoudigst)
    https://ko-fi.com/ultracreativesuite
    Druk op Ko-fi openen, vul een bedrag in, druk op Donate en betaal met uw kaart (Visa of Mastercard, credit of debet) of via PayPal. Een account is niet nodig.
support-sponsors = 2. GITHUB SPONSORS (maandelijks of eenmalig)
    https://github.com/sponsors/demirajvazi10-max
    Voor wie een GitHub-account heeft (of er een wil maken — gratis). Betalen gaat met een gewone kaart, zonder PayPal. Druk op GitHub Sponsors openen, meld u aan, kies een maandbedrag of een eenmalige betaling, vul uw kaartgegevens in en bevestig (uw bank kan om bevestiging vragen in haar app of met een sms-code). Maandelijkse steun kunt u altijd stopzetten in de GitHub-instellingen (Settings > Billing and licensing).
support-bank = 3. BANKOVERSCHRIJVING VANUIT SERVIË
    Ontvanger: Demir Ajvazi
    Rekening: 265-0000006185877-28
    Bank: Raiffeisen banka
    Omschrijving: Donation for Ultra apps
    Bedoeld voor binnenlandse overschrijvingen; internationale (SWIFT) overschrijvingen kosten vaak meer aan kosten dan een kleine gift waard is, dus vanuit het buitenland is Ko-fi de betere keuze.
support-thanks = U kunt ook gratis helpen: vertel anderen over het programma, meld problemen of geef het project een ster op GitHub. Dank u wel!
status-account-copied = Rekeningnummer gekopieerd: { $account }

settings-title = AI-aanbieders
settings-base-url = Basis-URL
settings-api-key = API-sleutel
settings-test-connection = Verbinding testen
settings-testing = Verbinding wordt getest...
settings-test-done = Voltooid
settings-test-failed = Mislukt
settings-connection-ok = Verbinding geslaagd. Beschikbare modellen: { $count }
settings-connection-error = Fout: { $reason }
settings-api-key-from-env = Omgevingsvariabele { $name } wordt gebruikt
settings-api-key-save = Opslaan in de systeemsleutelhanger
settings-api-key-forget = Verwijderen uit de systeemsleutelhanger
settings-api-key-stored = Opgeslagen in de systeemsleutelhanger
settings-model = Model
settings-provider-local-whisper = Lokale Whisper (geen sleutel nodig)
settings-save = Instellingen opslaan
settings-hint = Laat het adres leeg om lokale Whisper te gebruiken.
status-settings-saved = Instellingen opgeslagen.
status-line-count = { $count ->
    [one] { $count_text } ondertitelregel
   *[other] { $count_text } ondertitelregels
}
error-missing-key = Een externe aanbieder heeft een API-sleutel nodig.
error-settings = Kan de instellingen niet opslaan: { $error }
error-no-media = Er is geen mediabestand geopend.

media-info = Mediainformatie van { $file }
media-duration = Duur: { $duration }
media-no-duration = Duur: onbekend
media-audio = Audio: { $channels } kanalen op { $rate } Hz
media-no-audio = Geen audiotrack
media-has-video = Videotrack: aanwezig
media-no-video = Videotrack: afwezig

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Aanbieder toevoegen
settings-section-providers = 2. Ingestelde aanbieders
settings-section-chains = 3. Aanbiederketens
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sectie: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } van { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = beschikbaar
settings-add-pending = vul eerst de verplichte velden in
# El selector de modelos y su estado.
settings-model-selector = Whisper-model
settings-model-pending = { $name }: download in afwachting
settings-model-downloading-name = { $name }: downloaden... { $percent } %
settings-model-ready = { $name }: klaar voor gebruik
settings-model-delete = Model { $name } verwijderen
settings-model-deleted = Model { $name } verwijderd
settings-model-delete-failed = Het model kon niet worden verwijderd: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-modellen






settings-providers = Aanbieders
settings-provider = Aanbieder
settings-identifier = Identificatie
settings-name = Naam
settings-api-flavour = API-dialect
settings-credential-kind = Type inloggegevens
settings-credential-env = Omgevingsvariabele
settings-credential-keyring = Systeemsleutelhanger
settings-credential-none = Geen (lokale dienst)
settings-credential-name = Naam van variabele of sleutelhangeritem
settings-credential-missing = De naam van de inloggegevens ontbreekt.
settings-capabilities = Mogelijkheden
settings-add-provider = Aanbieder toevoegen
settings-edit = Bewerken
settings-remove = Verwijderen
settings-remove-confirm = Aanbieder { $name } verwijderen?
settings-cancel = Annuleren
settings-remove-yes = Ja, verwijderen
settings-remove-no = Nee
settings-move-up = Omhoog verplaatsen
settings-move-down = Omlaag verplaatsen
settings-add-to-chain = Aan keten toevoegen
settings-no-chain = Geen keten: nog niemand bedient die
settings-ready = Gereed
settings-unavailable = Niet beschikbaar: { $reason }
settings-status = Status van de instellingen
settings-saved = Instellingen opgeslagen.
settings-provider-saved = Aanbieder opgeslagen.
settings-provider-removed = Aanbieder verwijderd.
settings-done = Klaar.
# ── Componentes locales ────────────────────
settings-local-components = Lokale onderdelen
settings-local-intro = Alles op deze pagina wordt naar uw eigen map gedownload. Er wordt niets in het systeem geïnstalleerd.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is nodig om audio en video te verwerken. Zonder FFmpeg kan de toepassing geen videobestanden transcriberen.
settings-ffmpeg-install = FFmpeg controleren of installeren
settings-ffmpeg-installed = Geïnstalleerd in { $path }
settings-ffmpeg-missing = Niet gevonden
settings-ffmpeg-downloading = Downloaden...
settings-ffmpeg-progress = Downloaden: { $percent } %
settings-ffmpeg-unpacking = Uitpakken...
settings-whisper-engine = Whisper-engine
settings-whisper-path = Pad naar het uitvoerbare bestand
settings-whisper-browse = Bladeren...
settings-whisper-help = De engine wordt niet meegeleverd. Installeer whisper.cpp uit het pakket van uw distributie of vanaf de releasepagina, en kies hier het uitvoerbare bestand.
settings-models = GGML-modellen
settings-model-download = Downloaden
settings-model-cached = In de cache
settings-model-downloading = Downloaden...
settings-discovery-started = Modelmogelijkheden ontdekken...
settings-discovery-done = { $models }-modellen, { $confirmed } met een bevestigde capaciteit.
settings-discovery-failed = Provider opgeslagen, maar de mogelijkheden ervan konden niet worden ontdekt: { $reason }
settings-discovery-no-key = Aanbieder opgeslagen. Er is geen sleutel om de mogelijkheden ervan te ontdekken.
settings-chain-title = Modelketen per vaardigheid
settings-chain-capability = Vaardigheid
settings-chain-capability-name = Ketenvaardigheid
settings-chain-add = Voeg een model toe aan de { $capability }-keten
settings-chain-add-empty = Er zijn geen modellen gevonden voor deze vaardigheid. Configureer een provider met Ctrl+1.
settings-chain-empty = Nog geen model in de { $capability }-keten.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Verplaats { $model } van { $provider } omhoog, prioriteit { $position }
settings-chain-down = Verplaats { $model } van { $provider } naar beneden, prioriteit { $position }
settings-chain-remove = Verwijder { $model } of { $provider } uit de ketting
settings-chain-capability-changed = Vaardigheid: { $capability }
settings-chain-model-added = { $model } toegevoegd aan de { $capability }-keten
settings-chain-model-removed = { $model } uit de ketting verwijderd
settings-chain-default-model = s
settings-provider-added-cleared = Aanbieder { $id } toegevoegd. Formulier gewist.
settings-chain-list-name = Modellen in de { $capability } keten
settings-chain-row-accessible = Model { $model }, provider { $provider }, prioriteit { $position }
settings-saved-reloaded = Opgeslagen. De service maakt al gebruik van de nieuwe configuratie (revisie { $revision }).
settings-saved-without-service = Opgeslagen. De service is niet actief; het zal deze configuratie gebruiken wanneer het start.
settings-saved-not-applied = Opgeslagen, maar de service heeft het niet toegepast: { $reason }
settings-chain-add-complete = Elk ontdekt model dat dit kan, zit al in de keten. Verwijder er één om deze te wijzigen.
transcribe-dialog-title = Transcribeer de media
transcribe-dialog-language = Audiotaal
transcribe-action = Transcriberen
cancel = Annuleren
settings-api-key-add = Sleutel toevoegen
settings-api-key-manage = Beheer sleutel
settings-api-key-create = Creëren
settings-api-key-replace = Vervangen
settings-api-key-close = Dichtbij
settings-api-key-dialog-title = API-sleutel
settings-api-key-target-env = De omgevingsvariabele { $name } wordt gemaakt
settings-api-key-target-store = Het wordt in de systeemopslag opgeslagen als { $name }
settings-api-key-present = Er is al een sleutel in { $where }
settings-api-key-absent = Er is geen sleutel in { $where }
settings-api-key-needs-name = Geef de referentie eerst een naam
settings-api-key-deleted = Sleutel verwijderd
settings-api-key-restart = Start de service opnieuw zodat deze deze ziet
settings-api-key-not-needed = Deze aanbieder maakt geen gebruik van een sleutel
