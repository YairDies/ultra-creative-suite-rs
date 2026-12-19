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



error-whisper-not-found = Fluistermotor niet gevonden. Het kan worden gedownload vanuit het instellingenvenster, in Lokale componenten; dit is whisper.cpp, niet de Python-versie. Projectpagina: https://github.com/ggml-org/whisper.cpp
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
caption-row-visible-numbered = { $number } of { $total }: { $start } – { $end } { $text }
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
section-media = Media
section-frame = Kader
section-edit = Bewerken
section-translation = Vertaling
translation-language = Doeltaal: { $language }
translation-tone = Toon: { $tone }
translation-tone-formal = Formeel
translation-tone-informal = Informeel
translation-tone-neutral = Neutrale
translation-tone-tecnico = Technisch
translation-tone-literario = Literair
translation-glossary = Verklarende woordenlijst, één per regel, als term: vertaling
translation-requirements = Aangepaste vereisten voor de vertaling
translation-button = Vertaal alle regels naar { $language }
translation-progress = Voortgang van de vertaling
translation-progress-text = Vertalen, batch { $done } van { $total }
translation-empty = Er zijn nog geen regels om te vertalen.
status-translating = Vertalen...
status-translation-done = Vertaling voltooid: { $translated } regels vertaald, { $failed } mislukt.
status-translation-failed = De vertaling is mislukt: { $error }
status-no-translation-route = Er zijn geen vertaalmodellen geconfigureerd. Stel ze in in Instellingen, sectie 3.
list-row-translation-failed = { $text } (onvertaald)
frame-hint = { $frame }. Pijlen: één frame verplaatsen. Controle D: beschrijf het.
frame-no-vision = Er is geen visieprovider ingesteld.
status-focus-failed = De focus is niet naar dat gedeelte verplaatst.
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

close = Sluiten

language-announce = Taal: { $language }
language-switch = De interface omzetten naar { $language }
menu-settings = Instellingen
menu-interface-language = Interfacetaal: { $language }
menu-bar-name = Instellingenmenu
status-label = Status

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
settings-whisper-help = De motor is niet inbegrepen. Download het met de onderstaande knop, of installeerwhisper.cpp handmatig vanaf https://github.com/ggml-org/whisper.cpp. De applicatie vindt fluister-cli zelf: op het PATH, naast de applicatie, of waar deze al geconfigureerd was.
settings-whisper-download = Controleer of download whisper.cpp
settings-models = GGML-modellen
settings-model-download = Downloaden
settings-model-cached = In de cache
settings-model-downloading = Downloaden...
settings-tree-announce = Sectiesboom: { $section }
settings-tree-focus-failed = Kan de focus niet verplaatsen naar de sectiestructuur.
settings-method-title = Hoe het te installeren
settings-method-ask = Kies de installatiemethode:
settings-method-download = Direct downloaden
settings-method-install = Installeren
settings-method-none = Geen enkele geïnstalleerde tool weet hoe dit op zichzelf moet worden gedaan.
settings-method-failed = { $method } kan het niet installeren: { $reason }. Het probeerde: { $command }
settings-path-added = Map toegevoegd aan het PATH: { $path } ({ $before } -> { $after }-items).
settings-path-already = De map { $path } stond al op het PATH ({ $before }-items).
settings-path-restart = Meld u af en weer aan, zodat de programma's die al geopend zijn dit kunnen zien.
settings-path-failed = Kon { $path } niet toevoegen aan het PATH: { $reason }
settings-model-no-engine = De modellen staan ​​in de map models van de enginewhise.cpp, dus de engine komt op de eerste plaats: gebruik de knop hierboven.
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
