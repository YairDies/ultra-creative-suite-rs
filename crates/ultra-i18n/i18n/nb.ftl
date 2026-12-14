# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Norwegian Bokmal (nb).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en noruego bokmål (CLDR: one, other).

app-name = Ultra Captions
app-description = En tilgjengelig undertekstredigering som kombinerer automatisk transkripsjon med lokal Whisper og tidsinnstilling fra tastaturet. Del av Ultra-familien av tilgjengelig programvare.

status-ready = Klar.
status-loaded = Lastet: { $file }
status-mark-start = Start merket ved { $time }.
status-mark-snapped = Klippet flyttet til nærmeste ord: { $time }
status-mark-snapped-start = Start merket ved { $time } (ordkant)
status-mark-snapped-end = Slutt merket ved { $time } (ordkant)
status-word-no-fallback = Transkripsjon på ordnivå har ingen ekstern erstatning. Hvis Groq ikke er tilgjengelig, brukes transkripsjon uten ordtider.
status-mark-end = Slutt merket ved { $time }.
status-transcribing = Transkribering – dette kan ta en stund for lengre filer...
status-transcription-failed = Transkripsjonen mislyktes: { $error }

status-transcription-done = { $count ->
    [one] Transkripsjon fullført: { $count_text } linje. Sjekk tidene og rett dem om nødvendig.
   *[other] Transkripsjon fullført: { $count_text } linjer. Sjekk tidene og rett dem om nødvendig.
}

status-imported = { $count ->
    [one] { $count_text } linje importert fra { $file }.
   *[other] { $count_text } linjer importert fra { $file }.
}

status-exported = { $count ->
    [one] { $count_text } linje eksportert til { $file }.
   *[other] { $count_text } linjer eksportert til { $file }.
}

status-exported-without-words = Merker på ordnivå lagres ikke i { $format }-formatet.



error-whisper-not-found = Fant ikke Whisper. Installer det med: pip install openai-whisper (krever Python + ffmpeg).
error-whisper-start = Kunne ikke starte Whisper-prosessen.
error-whisper-no-output = Whisper ble ferdig, men laget ingen .srt-fil.
error-open-media = Kunne ikke åpne filen: { $error }

toolbar-open-media = Åpne media...
toolbar-open-media-help = Åpne mediefil
toolbar-transcribe = Transkribere media
toolbar-transcribe-help = Transkriber mediefilen
toolbar-import-subtitles = Importer undertekster
toolbar-import-subtitles-help = Importer en undertekstfil
toolbar-export-subtitles = Eksporter undertekster
toolbar-export-subtitles-help = Eksporter undertekstene til en fil
toolbar-new-line = Ny linje (Ctrl+N)
toolbar-new-line-help = Legg til ny undertekstlinje
toolbar-delete-line = Slett linje
toolbar-delete-line-help = Slett den valgte undertekstlinjen

list-captions = Undertekstlinjer
column-start = Start
column-end = Slutt
column-text = Tekst

caption-row-label = { $number } av { $total }: { $start } til { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Tom linje
list-line-shortened = { $text }…

words-show = Vis ord
words-hide = Skjul ord
words-count = { $count } ord
words-line = { $text } ({ $start }–{ $end })
words-announce = Ord av linje { $number }: { $words }
words-hidden = Ord skjult
words-none = Denne linjen har ingen ord.

frame-label = Enkeltbilde
frame-label-state = { $label }: { $state }
frame-previous = Forrige enkeltbilde
frame-next = Neste enkeltbilde
frame-position = Bilde { $number }, ved { $time }
frame-playing = spilles av
frame-paused = satt på pause ved { $time }

timeline-label = Avspillingsposisjon
timeline-position = { $position } av { $duration }
timeline-position-only = Posisjon { $position }

frame-describe = Beskriv enkeltbildet
frame-description = Enkeltbilde ved { $time }: { $description }
frame-no-vision = Ingen synsleverandør er konfigurert.
status-describing = Beskriver rammen...

detail-selected-line = Valgt linje
detail-text-label = Tekst:
detail-text-help = Underteksttekst for den valgte linjen
detail-start-label = Start:
detail-end-label = Slutt:

mark-start = Merk start ved gjeldende posisjon ( [ )
mark-start-help = Merk starttiden ved gjeldende avspillingsposisjon
mark-end = Merk slutt ved gjeldende posisjon ( ] )
mark-end-help = Merk sluttiden ved gjeldende avspillingsposisjon

play-pause = Spill av / Pause (Mellomrom)
play-pause-help = Spill av eller sett på pause
playback-position = Avspillingsposisjon

dialog-filter-media = Mediafiler
dialog-filter-subtitles = Undertekstfiler
dialog-filter-all = Alle filer
dialog-format = Format
dialog-save-as = Lagre som { $format }

about = Om
about-window-title = Om Ultra Captions
about-close = Lukk Om-vinduet
close = Lukk
about-created-by = Laget av Demir Ajvazi
about-version = Versjon 0.1 (tidlig skjelett)
about-description = En tilgjengelig undertekstredigering: automatisk transkripsjon med Whisper og tidsinnstilling fra tastaturet. Del av Ultra-familien av tilgjengelige programmer.
about-copyright = © 2026 Demir Ajvazi
about-license = Lisens: GPL-3.0

language-announce = Språk: { $language }
language-switch = Bytt grensesnittet til { $language }
status-label = Status

support-title = Hvordan støtte dette prosjektet
support-open-kofi = Åpne Ko-fi
support-open-sponsors = Åpne GitHub Sponsors
support-copy-account = Kopier bankkontonummer
support-intro = { $app } er gratis og forblir gratis. Hvis det hjelper deg og du vil støtte utviklingen, finnes det tre måter. Støtten din går til hele Ultra-familien, ikke bare dette programmet.
support-kofi = 1. MED KORT PÅ KO-FI (ingen konto nødvendig — enklest)
    https://ko-fi.com/ultracreativesuite
    Trykk Åpne Ko-fi, skriv inn et beløp, trykk Donate og betal med kortet ditt (Visa eller Mastercard, kreditt eller debet) eller via PayPal. Du trenger ingen konto.
support-sponsors = 2. GITHUB SPONSORS (månedlig eller én gang)
    https://github.com/sponsors/demirajvazi10-max
    For dem med GitHub-konto (eller som vil opprette en — det er gratis). Betaling skjer med et vanlig kort, uten PayPal. Trykk Åpne GitHub Sponsors, logg inn, velg et månedlig beløp eller en engangsbetaling, skriv inn kortopplysningene og bekreft (banken din kan be om bekreftelse i appen sin eller med en SMS-kode). Månedlig støtte kan stoppes når som helst i GitHub-innstillingene (Settings > Billing and licensing).
support-bank = 3. BANKOVERFØRING FRA SERBIA
    Mottaker: Demir Ajvazi
    Konto: 265-0000006185877-28
    Bank: Raiffeisen banka
    Formål: Donation for Ultra apps
    Beregnet på innenlandske overføringer; internasjonale (SWIFT) overføringer koster ofte mer i gebyrer enn en liten donasjon er verdt, så fra utlandet er Ko-fi det bedre valget.
support-thanks = Du kan også hjelpe gratis: fortell andre om programmet, rapporter problemer eller gi prosjektet en stjerne på GitHub. Takk!
status-account-copied = Kontonummer kopiert: { $account }

settings-title = AI-leverandører
settings-base-url = Basis-URL
settings-api-key = API-nøkkel
settings-test-connection = Test tilkoblingen
settings-testing = Tester tilkoblingen...
settings-test-done = Fullført
settings-test-failed = Mislyktes
settings-connection-ok = Tilkoblingen var vellykket. Tilgjengelige modeller: { $count }
settings-connection-error = Feil: { $reason }
settings-api-key-from-env = Bruker miljøvariabelen { $name }
settings-api-key-save = Lagre i systemnøkkelringen
settings-api-key-forget = Slett fra systemnøkkelringen
settings-api-key-stored = Lagret i systemnøkkelringen
settings-model = Modell
settings-provider-local-whisper = Lokal Whisper (ingen nøkkel nødvendig)
settings-save = Lagre innstillinger
settings-hint = La adressen stå tom for å bruke lokal Whisper.
status-settings-saved = Innstillinger lagret.
status-line-count = { $count ->
    [one] { $count_text } undertekstlinje
   *[other] { $count_text } undertekstlinjer
}
error-missing-key = En ekstern leverandør krever en API-nøkkel.
error-settings = Kunne ikke lagre innstillingene: { $error }
error-no-media = Ingen mediefil er åpen.

media-info = Medieinformasjon for { $file }
media-duration = Varighet: { $duration }
media-no-duration = Varighet: ukjent
media-audio = Lyd: { $channels } kanaler ved { $rate } Hz
media-no-audio = Ingen lydspor
media-has-video = Videospor: finnes
media-no-video = Videospor: finnes ikke

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Legg til leverandør
settings-section-providers = 2. Oppsatte leverandører
settings-section-chains = 3. Leverandørkjeder
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Del: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } av { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = tilgjengelig
settings-add-pending = fyll ut de obligatoriske feltene først
# El selector de modelos y su estado.
settings-model-selector = Whisper-modell
settings-model-pending = { $name }: venter på nedlasting
settings-model-downloading-name = { $name }: laster ned... { $percent } %
settings-model-ready = { $name }: klar til bruk
settings-model-delete = Fjern modellen { $name }
settings-model-deleted = Modellen { $name } fjernet
settings-model-delete-failed = Modellen kunne ikke fjernes: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-modeller






settings-providers = Leverandører
settings-provider = Leverandør
settings-identifier = Identifikator
settings-name = Navn
settings-api-flavour = API-dialekt
settings-credential-kind = Type påloggingsinformasjon
settings-credential-env = Miljøvariabel
settings-credential-keyring = Systemnøkkelring
settings-credential-none = Ingen (lokal tjeneste)
settings-credential-name = Navn på variabel eller nøkkelringoppføring
settings-credential-missing = Navnet på påloggingsinformasjonen mangler.
settings-capabilities = Egenskaper
settings-add-provider = Legg til leverandør
settings-edit = Rediger
settings-remove = Fjern
settings-remove-confirm = Fjern leverandøren { $name }?
settings-cancel = Avbryt
settings-remove-yes = Ja, fjern
settings-remove-no = Nei
settings-move-up = Flytt opp
settings-move-down = Flytt ned
settings-add-to-chain = Legg til i kjede
settings-no-chain = Ingen kjede: ennå ingen betjener den
settings-ready = Klar
settings-unavailable = Ikke tilgjengelig: { $reason }
settings-status = Status for innstillingene
settings-saved = Innstillingene er lagret.
settings-provider-saved = Leverandøren er lagret.
settings-provider-removed = Leverandøren er fjernet.
settings-done = Ferdig.
# ── Componentes locales ────────────────────
settings-local-components = Lokale komponenter
settings-local-intro = Alt på denne siden lastes ned til din egen mappe. Ingenting installeres i systemet.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg trengs for å behandle lyd og video. Uten det kan ikke programmet transkribere videofiler.
settings-ffmpeg-install = Sjekk eller installer FFmpeg
settings-ffmpeg-installed = Installert i { $path }
settings-ffmpeg-missing = Ikke funnet
settings-ffmpeg-downloading = Laster ned...
settings-ffmpeg-progress = Laster ned: { $percent } %
settings-ffmpeg-unpacking = Pakker ut...
settings-whisper-engine = Whisper-motor
settings-whisper-path = Sti til den kjørbare filen
settings-whisper-browse = Bla gjennom...
settings-whisper-help = Motoren er ikke inkludert. Installer whisper.cpp fra pakken til distribusjonen din eller fra utgivelsessiden, og velg den kjørbare filen her.
settings-models = GGML-modeller
settings-model-download = Last ned
settings-model-cached = I hurtiglageret
settings-model-downloading = Laster ned...
settings-discovery-started = Oppdager modellfunksjoner...
settings-discovery-done = { $models }-modeller, { $confirmed } med bekreftet kapasitet.
settings-discovery-failed = Leverandøren er lagret, men dens evner kunne ikke oppdages: { $reason }
settings-discovery-no-key = Leverandøren er lagret. Det er ingen nøkkel å oppdage dens evner med.
settings-chain-title = Modellkjede etter ferdighet
settings-chain-capability = Ferdighet
settings-chain-capability-name = Kjedeferdighet
settings-chain-add = Legg til en modell til { $capability }-kjeden
settings-chain-add-empty = Ingen modeller oppdaget for denne ferdigheten. Konfigurer en leverandør i Ctrl+1.
settings-chain-empty = Ingen modell i { $capability }-kjeden ennå.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Flytt { $model } av { $provider } opp, prioritet { $position }
settings-chain-down = Flytt { $model } av { $provider } ned, prioritet { $position }
settings-chain-remove = Fjern { $model } av { $provider } fra kjeden
settings-chain-capability-changed = Ferdigheter: { $capability }
settings-chain-model-added = { $model } lagt til { $capability }-kjeden
settings-chain-model-removed = { $model } fjernet fra kjeden
settings-chain-default-model = s
settings-provider-added-cleared = Leverandør { $id } lagt til. Skjema fjernet.
settings-chain-list-name = Modeller i { $capability }-kjeden
settings-chain-row-accessible = Modell { $model }, leverandør { $provider }, prioritet { $position }
settings-saved-reloaded = Lagret. Tjenesten bruker allerede den nye konfigurasjonen (revisjon { $revision }).
settings-saved-without-service = Lagret. Tjenesten kjører ikke; den vil bruke denne konfigurasjonen når den starter.
settings-saved-not-applied = Lagret, men tjenesten brukte den ikke: { $reason }
settings-chain-add-complete = Hver oppdaget modell som kan gjøre dette er allerede i kjeden. Fjern en for å endre den.
transcribe-dialog-title = Transkribere media
transcribe-dialog-language = Lydspråk
transcribe-action = Transkribere
cancel = Kansellere
settings-api-key-add = Legg til nøkkel
settings-api-key-manage = Administrer nøkkel
settings-api-key-create = Skape
settings-api-key-replace = Bytt ut
settings-api-key-close = Lukke
settings-api-key-dialog-title = API-nøkkel
settings-api-key-target-env = Miljøvariabelen { $name } vil bli opprettet
settings-api-key-target-store = Den vil bli lagret i systembutikken som { $name }
settings-api-key-present = Det er allerede en nøkkel i { $where }
settings-api-key-absent = Det er ingen nøkkel i { $where }
settings-api-key-needs-name = Gi legitimasjonen et navn først
settings-api-key-deleted = Nøkkel slettet
settings-api-key-restart = Start tjenesten på nytt slik at den ser den
settings-api-key-not-needed = Denne leverandøren bruker ikke nøkkel
