# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Afrikaans (af).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en afrikáans (CLDR: one, other).

app-name = Ultra Captions
app-description = 'n Toeganklike onderskrifredigeerder wat outomatiese transkripsie met plaaslike Whisper kombineer met tydsinstelling vanaf die sleutelbord. Deel van die Ultra-familie van toeganklike sagteware.

status-ready = Gereed.
status-loaded = Gelaai: { $file }
status-mark-start = Begin gemerk by { $time }.
status-mark-snapped = Sny na die naaste woord geskuif: { $time }
status-mark-snapped-start = Begin gemerk by { $time } (woordrand)
status-mark-snapped-end = Einde gemerk by { $time } (woordrand)
status-word-no-fallback = Woordvlak-transkripsie het geen eksterne fallback nie. As Groq nie beskikbaar is nie, word transkripsie sonder woordtye gebruik.
status-mark-end = Einde gemerk by { $time }.
status-transcribing = Transkribeer – dit kan 'n rukkie neem vir langer lêers...
status-transcription-failed = Transkripsie het misluk: { $error }

status-transcription-done = { $count ->
    [one] Transkripsie voltooi: { $count_text } reël. Gaan die tydsberekening na en pas dit aan indien nodig.
   *[other] Transkripsie voltooi: { $count_text } reëls. Gaan die tydsberekening na en pas dit aan indien nodig.
}

status-imported = { $count ->
    [one] { $count_text } reël ingevoer uit { $file }.
   *[other] { $count_text } reëls ingevoer uit { $file }.
}

status-exported = { $count ->
    [one] { $count_text } reël uitgevoer na { $file }.
   *[other] { $count_text } reëls uitgevoer na { $file }.
}

status-exported-without-words = Woordvlakmerke word nie in die { $format }-formaat gestoor nie.



error-whisper-not-found = Fluister-enjin nie gevind nie. Dit kan afgelaai word vanaf die instellingsvenster, in Plaaslike komponente; dit is whisper.cpp, nie die Python-weergawe nie. Projekbladsy: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Die Whisper-proses kon nie begin nie.
error-whisper-no-output = Whisper het klaar geword, maar geen .srt-lêer geskep nie.
error-open-media = Die lêer kon nie oopgemaak word nie: { $error }

toolbar-open-media = Maak media oop...
toolbar-open-media-help = Maak medialêer oop
toolbar-transcribe = Transkribeer media
toolbar-transcribe-help = Transkribeer die medialêer
toolbar-import-subtitles = Voer onderskrifte in
toolbar-import-subtitles-help = Voer 'n onderskriflêer in
toolbar-export-subtitles = Voer onderskrifte uit
toolbar-export-subtitles-help = Voer die onderskrifte uit na 'n lêer
toolbar-new-line = Nuwe reël (Ctrl+N)
toolbar-new-line-help = Voeg nuwe onderskrifreël by
toolbar-delete-line = Vee reël uit
toolbar-delete-line-help = Vee die gekose onderskrifreël uit

list-captions = Onderskrifreëls
column-start = Begin
column-end = Einde
column-text = Teks

caption-row-label = { $number } van { $total }: { $start } na { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } van { $total }: { $start } – { $end } { $text }
list-empty-line = Leë lyn
list-line-shortened = { $text }…

words-show = Wys woorde
words-hide = Versteek woorde
words-count = { $count } woorde
words-line = { $text } ({ $start }–{ $end })
words-announce = Woorde van reël { $number }: { $words }
words-hidden = Woorde versteek
words-none = Hierdie reël het nie woorde nie.

frame-label = Videoraam
frame-label-state = { $label }: { $state }
frame-previous = Vorige raam
frame-next = Volgende raam
frame-position = Raam { $number }, by { $time }
frame-playing = Die video speel
frame-paused = Die video word onderbreek by { $time }

timeline-label = Afspeel posisie
timeline-position = { $position } van { $duration }
timeline-position-only = Posisie { $position }

frame-describe = Beskryf die raam
frame-description = Raam by { $time }: { $description }
section-media = Media
section-frame = Raam
section-edit = Redigering
section-translation = Vertaling
translation-language = Doeltaal: { $language }
translation-tone = Toon: { $tone }
translation-tone-formal = Formeel
translation-tone-informal = Informeel
translation-tone-neutral = Neutraal
translation-tone-tecnico = Tegnies
translation-tone-literario = Literêr
translation-glossary = Woordelys van terme, een per reël, as term: vertaling
translation-requirements = Pasgemaakte vereistes vir die vertaling
translation-button = Vertaal alle reëls in { $language }
translation-progress = Vertaling vordering
translation-progress-text = Vertaal, bondel { $done } van { $total }
translation-empty = Daar is nog geen reëls om te vertaal nie.
status-translating = Vertaal tans …
status-translation-done = Vertaling voltooi: { $translated } reëls vertaal, { $failed } het misluk.
status-translation-failed = Die vertaling het misluk: { $error }
status-no-translation-route = Daar is geen vertaalmodelle opgestel nie. Stel hulle op in Instellings, afdeling 3.
list-row-translation-failed = { $text } (onvertaal)
frame-hint = { $frame }. Pyltjies: beweeg een raam. Beheer D: beskryf dit.
frame-no-vision = Geen visieverskaffer is opgestel nie.
status-focus-failed = Fokus het nie na daardie afdeling beweeg nie.
status-describing = Beskryf tans die raam...

detail-selected-line = Gekose reël
detail-text-label = Teks:
detail-text-help = Onderskrifteks van die gekose reël
detail-start-label = Begin:
detail-end-label = Einde:

mark-start = Merk begin by huidige posisie ( [ )
mark-start-help = Merk begintyd by die huidige afspeelposisie
mark-end = Merk einde by huidige posisie ( ] )
mark-end-help = Merk eindtyd by die huidige afspeelposisie

play-pause = Speel / Pouse (Spatie)
play-pause-help = Speel of pouseer
playback-position = Afspeelposisie

dialog-filter-media = Medialêers
dialog-filter-subtitles = Onderskrif lêers
dialog-filter-all = Alle lêers
dialog-format = Formaat
dialog-save-as = Stoor as { $format }

close = Sluit

language-announce = Taal: { $language }
language-switch = Verander die koppelvlak na { $language }
menu-settings = Instellings
menu-interface-language = Interface taal: { $language }
menu-bar-name = Instellings-kieslys
status-label = Status

settings-title = KI-verskaffers
settings-base-url = Basis-URL
settings-api-key = API-sleutel
settings-test-connection = Toets die verbinding
settings-testing = Die verbinding word getoets...
settings-test-done = Voltooid
settings-test-failed = Misluk
settings-connection-ok = Verbinding suksesvol. Beskikbare modelle: { $count }
settings-connection-error = Fout: { $reason }
settings-api-key-from-env = Die omgewingsveranderlike { $name } word gebruik
settings-api-key-save = Stoor in die stelselsleutelring
settings-api-key-forget = Verwyder uit die stelselsleutelring
settings-api-key-stored = In die stelselsleutelring gestoor
settings-model = Model
settings-provider-local-whisper = Plaaslike Whisper (geen sleutel nodig)
settings-save = Stoor instellings
settings-hint = Laat die adres leeg om plaaslike Whisper te gebruik.
status-settings-saved = Instellings gestoor.
status-line-count = { $count ->
    [one] { $count_text } onderskrifreël
   *[other] { $count_text } onderskrifreëls
}
error-missing-key = 'n Afgeleë verskaffer benodig 'n API-sleutel.
error-settings = Die instellings kon nie gestoor word nie: { $error }
error-no-media = Geen medialêer is oop nie.

media-info = Media-inligting vir { $file }
media-duration = Duur: { $duration }
media-no-duration = Duur: onbekend
media-audio = Klank: { $channels } kanale teen { $rate } Hz
media-no-audio = Geen klankspoor nie
media-has-video = Videospoor: teenwoordig
media-no-video = Videospoor: afwesig

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Voeg 'n verskaffer by
settings-section-providers = 2. Opgestelde verskaffers
settings-section-chains = 3. Verskafferketens
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Afdeling: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } van { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = beskikbaar
settings-add-pending = vul eers die verpligte velde in
# El selector de modelos y su estado.
settings-model-selector = Whisper-model
settings-model-pending = { $name }: wag op aflaai
settings-model-downloading-name = { $name }: laai af... { $percent } %
settings-model-ready = { $name }: gereed vir gebruik
settings-model-delete = Verwyder model { $name }
settings-model-deleted = Model { $name } verwyder
settings-model-delete-failed = Die model kon nie verwyder word nie: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-modelle






settings-providers = Verskaffers
settings-provider = Verskaffer
settings-identifier = Identifiseerder
settings-name = Naam
settings-api-flavour = API-dialek
settings-credential-kind = Tipe geloofsbrief
settings-credential-env = Omgewingsveranderlike
settings-credential-keyring = Stelselsleutelring
settings-credential-none = Geen (plaaslike diens)
settings-credential-name = Naam van veranderlike of sleutelringinskrywing
settings-credential-missing = Die naam van die geloofsbrief ontbreek.
settings-capabilities = Vermoëns
settings-add-provider = Voeg verskaffer by
settings-edit = Wysig
settings-remove = Verwyder
settings-remove-confirm = Verwyder die verskaffer { $name }?
settings-cancel = Kanselleer
settings-remove-yes = Ja, verwyder
settings-remove-no = Nee
settings-move-up = Skuif op
settings-move-down = Skuif af
settings-add-to-chain = Voeg by ketting
settings-no-chain = Geen ketting: niemand bedien dit nog nie
settings-ready = Gereed
settings-unavailable = Nie beskikbaar nie: { $reason }
settings-status = Status van die opstelling
settings-saved = Opstelling gestoor.
settings-provider-saved = Verskaffer gestoor.
settings-provider-removed = Verskaffer verwyder.
settings-done = Klaar.
# ── Componentes locales ────────────────────
settings-local-components = Plaaslike komponente
settings-local-intro = Alles op hierdie bladsy word na jou eie gids afgelaai. Niks word stelselwyd geïnstalleer nie.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is nodig om klank en video te verwerk. Daarsonder kan die program nie videolêers transkribeer nie.
settings-ffmpeg-install = Kontroleer of installeer FFmpeg
settings-ffmpeg-installed = Geïnstalleer in { $path }
settings-ffmpeg-missing = Nie gevind nie
settings-ffmpeg-downloading = Laai af...
settings-ffmpeg-progress = Laai af: { $percent } %
settings-ffmpeg-unpacking = Pak uit...
settings-whisper-engine = Whisper-enjin
settings-whisper-help = Die enjin is nie ingesluit nie. Laai dit af met die knoppie hieronder, of installeer whisper.cpp met die hand vanaf https://github.com/ggml-org/whisper.cpp. Die toepassing vind fluister-cli vanself: op die PAD, langs die toepassing, of waar dit reeds opgestel is.
settings-whisper-download = Kontroleer of laai whisper.cpp af
settings-models = GGML-modelle
settings-model-download = Laai af
settings-model-cached = In kas
settings-model-downloading = Laai af...
settings-tree-announce = Afdelingsboom: { $section }
settings-tree-focus-failed = Kon nie die fokus na die afdelingsboom skuif nie.
settings-method-title = Hoe om dit te installeer
settings-method-ask = Kies die installasie metode:
settings-method-download = Direkte aflaai
settings-method-install = Installeer
settings-method-none = Geen geïnstalleerde instrument weet hoe om dit op sy eie te doen nie.
settings-method-failed = { $method } kon dit nie installeer nie: { $reason }. Dit het probeer: { $command }
settings-path-added = Vouer bygevoeg tot die PATH: { $path } ({ $before } -> { $after } inskrywings).
settings-path-already = Die gids { $path } was reeds op die PATH ({ $before }-inskrywings).
settings-path-restart = Meld af en weer in sodat die programme wat reeds oop is dit sien.
settings-path-failed = Kon nie { $path } by die PATH voeg nie: { $reason }
settings-model-no-engine = Die modelle woon in die modelle-lêergids van die whisper.cpp-enjin, so die enjin kom eerste: gebruik die knoppie hierbo.
settings-discovery-started = Ontdek tans modelvermoëns...
settings-discovery-done = { $models }-modelle, { $confirmed } met 'n bevestigde vermoë.
settings-discovery-failed = Verskaffer gestoor, maar sy vermoëns kon nie ontdek word nie: { $reason }
settings-discovery-no-key = Verskaffer gestoor. Daar is geen sleutel om sy vermoëns mee te ontdek nie.
settings-chain-title = Modelketting volgens vaardigheid
settings-chain-capability = Vaardigheid
settings-chain-capability-name = Ketting vaardigheid
settings-chain-add = Voeg 'n model by die { $capability }-ketting
settings-chain-add-empty = Geen modelle vir hierdie vaardigheid ontdek nie. Stel 'n verskaffer op in Ctrl+1.
settings-chain-empty = Nog geen model in die { $capability }-ketting nie.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Skuif { $model } van { $provider } op, prioriteit { $position }
settings-chain-down = Skuif { $model } van { $provider } af, prioriteit { $position }
settings-chain-remove = Verwyder { $model } van { $provider } uit die ketting
settings-chain-capability-changed = Vaardigheid: { $capability }
settings-chain-model-added = { $model } bygevoeg tot die { $capability }-ketting
settings-chain-model-removed = { $model } van die ketting verwyder
settings-chain-default-model = v
settings-provider-added-cleared = Verskaffer { $id } bygevoeg. Vorm uitgevee.
settings-chain-list-name = Modelle in die { $capability }-ketting
settings-chain-row-accessible = Model { $model }, verskaffer { $provider }, prioriteit { $position }
settings-saved-reloaded = Gestoor. Die diens gebruik reeds die nuwe konfigurasie (hersiening { $revision }).
settings-saved-without-service = Gestoor. Die diens loop nie; dit sal hierdie konfigurasie gebruik wanneer dit begin.
settings-saved-not-applied = Gestoor, maar die diens het dit nie toegepas nie: { $reason }
settings-chain-add-complete = Elke ontdekte model wat dit kan doen, is reeds in die ketting. Verwyder een om dit te verander.
transcribe-dialog-title = Transkribeer die media
transcribe-dialog-language = Oudiotaal
transcribe-action = Transkribeer
cancel = Kanselleer
settings-api-key-add = Voeg sleutel by
settings-api-key-manage = Bestuur sleutel
settings-api-key-create = Skep
settings-api-key-replace = Vervang
settings-api-key-close = Maak toe
settings-api-key-dialog-title = API sleutel
settings-api-key-target-env = Die omgewingsveranderlike { $name } sal geskep word
settings-api-key-target-store = Dit sal in die stelselwinkel gestoor word as { $name }
settings-api-key-present = Daar is reeds 'n sleutel in { $where }
settings-api-key-absent = Daar is geen sleutel in { $where } nie
settings-api-key-needs-name = Gee eers die geloofsbrief 'n naam
settings-api-key-deleted = Sleutel uitgevee
settings-api-key-restart = Herbegin die diens sodat dit dit sien
settings-api-key-not-needed = Hierdie verskaffer gebruik nie 'n sleutel nie
