# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Maltese (mt).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# REVISIÓN NATIVA RECOMENDADA: el maltés es una lengua semítica escrita en alfabeto latino, con
# plurales propios, y es la única del proyecto en esa situación.
#
# Las CUATRO formas del maltés (one/few/many/other): [few] cubre el 0 y los acabados en 2-10, y
# ahí el sustantivo va en plural («2 linji»); el 1 y de 11 en adelante van en singular («linja»),
# que es lo que llevan [one], [many] y la rama por defecto.

app-name = Ultra Captions
app-description = Editur ta' sottotitli aċċessibbli li jgħaqqad it-traskrizzjoni awtomatika ma' Whisper lokali u l-issettjar tal-ħin mill-keyboard. Parti mill-familja Ultra ta' software aċċessibbli.

status-ready = Lest.
status-loaded = Imtellgħa: { $file }
status-mark-start = Il-bidu mmarkat fil-{ $time }.
status-mark-snapped = Il-qatgħa tmexxiet għall-eqreb kelma: { $time }
status-mark-snapped-start = Bidu mmarkat fi { $time } (tarf tal-kelma)
status-mark-snapped-end = Tarf immarkat fi { $time } (tarf tal-kelma)
status-word-no-fallback = It-traskrizzjoni fil-livell tal-kelma m'għandhiex alternattiva esterna. Jekk Groq mhix disponibbli, it-traskrizzjoni ssir mingħajr il-ħinijiet tal-kliem.
status-mark-end = It-tmiem immarkat fil-{ $time }.
status-transcribing = Traskrizzjoni — dan jista' jieħu ftit żmien għal fajls itwal...
status-transcription-failed = It-traskrizzjoni falliet: { $error }

status-transcription-done = { $count ->
    [one] Traskrizzjoni lesta: { $count_text } linja. Iċċekkja l-ħinijiet u kkoreġi jekk meħtieġ.
    [few] Traskrizzjoni lesta: { $count_text } linji. Iċċekkja l-ħinijiet u kkoreġi jekk meħtieġ.
    [many] Traskrizzjoni lesta: { $count_text } linja. Iċċekkja l-ħinijiet u kkoreġi jekk meħtieġ.
   *[other] Traskrizzjoni lesta: { $count_text } linja. Iċċekkja l-ħinijiet u kkoreġi jekk meħtieġ.
}

status-imported = { $count ->
    [one] { $count_text } linja impurtata minn { $file }.
    [few] { $count_text } linji impurtati minn { $file }.
    [many] { $count_text } linja impurtata minn { $file }.
   *[other] { $count_text } linja impurtata minn { $file }.
}

status-exported = { $count ->
    [one] { $count_text } linja esportata f' { $file }.
    [few] { $count_text } linji esportati f' { $file }.
    [many] { $count_text } linja esportata f' { $file }.
   *[other] { $count_text } linja esportata f' { $file }.
}

status-exported-without-words = Marki fil-livell tal-kelma ma jiġux salvati fil-format { $format }.



error-whisper-not-found = Magna Whisper ma nstabitx. Jista 'jitniżżel mit-tieqa tas-settings, f'Komponenti Lokali; din hija whisper.cpp, mhux il-verżjoni Python. Paġna tal-proġett: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Ma setax jinbeda l-proċess ta' Whisper.
error-whisper-no-output = Whisper spiċċa, iżda ma nħoloqx fajl .srt.
error-open-media = Ma setax jinfetaħ il-fajl: { $error }

toolbar-open-media = Iftaħ midja...
toolbar-open-media-help = Iftaħ fajl tal-midja
toolbar-transcribe = Traskrivi midja
toolbar-transcribe-help = Traskrivi l-fajl tal-midja
toolbar-import-subtitles = Importa sottotitli
toolbar-import-subtitles-help = Importa fajl tas-sottotitoli
toolbar-export-subtitles = Esportazzjoni sottotitli
toolbar-export-subtitles-help = Esportazzjoni tas-sottotitli għal fajl
toolbar-new-line = Linja ġdida (Ctrl+N)
toolbar-new-line-help = Żid linja ġdida ta' sottotitlu
toolbar-delete-line = Ħassar il-linja
toolbar-delete-line-help = Ħassar il-linja ta' sottotitlu magħżula

list-captions = Linji ta' sottotitlu
column-start = Bidu
column-end = Tmiem
column-text = Test

caption-row-label = { $number } ta' { $total }: { $start } sa { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } ta' { $total }: { $start } – { $end } { $text }
list-empty-line = Linja vojta
list-line-shortened = { $text }…

words-show = Uri kliem
words-hide = Aħbi l-kliem
words-count = { $count } kliem
words-line = { $text } ({ $start }–{ $end })
words-announce = Kliem tal-linja { $number }: { $words }
words-hidden = Kliem moħbi
words-none = Din il-linja m'għandhiex kliem.

frame-label = Frejm tal-vidjow
frame-label-state = { $label }: { $state }
frame-previous = Frejm preċedenti
frame-next = Frejm li jmiss
frame-position = Frejm { $number }, fi { $time }
frame-playing = Il-video qed jilgħab
frame-paused = Il-video huwa waqfa f'{ $time }

timeline-label = Pożizzjoni tal-daqq
timeline-position = { $position } ta' { $duration }
timeline-position-only = Pożizzjoni { $position }

frame-describe = Iddeskrivi l-frejm
frame-description = Frejm fi { $time }: { $description }
section-media = Midja
section-frame = Qafas
section-edit = Editjar
section-translation = Traduzzjoni
translation-language = Lingwa fil-mira: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formali
translation-tone-informal = Informali
translation-tone-neutral = Newtrali
translation-tone-tecnico = Tekniku
translation-tone-literario = Letterarju
translation-glossary = Glossarju tat-termini, wieħed għal kull linja, bħala terminu: traduzzjoni
translation-requirements = Rekwiżiti tad-dwana għat-traduzzjoni
translation-button = Ittraduċi l-linji kollha f'{ $language }
translation-progress = Progress tat-traduzzjoni
translation-progress-text = Traduzzjoni, lott { $done } ta { $total }
translation-empty = Għad m'hemmx linji biex tittraduċi.
status-translating = Qed tittraduċi...
status-translation-done = Traduzzjoni lesta: { $translated } linji tradotti, { $failed } fallew.
status-translation-failed = It-traduzzjoni falliet: { $error }
status-no-translation-route = M'hemm l-ebda mudelli ta' traduzzjoni kkonfigurati. Issettjahom fis-Settings, taqsima 3.
list-row-translation-failed = { $text } (mhux tradott)
frame-hint = { $frame }. Vleġeġ: ċċaqlaq qafas wieħed. Kontroll D: iddeskrivih.
frame-no-vision = M'hemmx fornitur tal-vista.
status-focus-failed = Focus ma ċċaqlaqx għal dik it-taqsima.
status-describing = Jiddeskrivi l-qafas...

detail-selected-line = Il-linja magħżula
detail-text-label = Test:
detail-text-help = Test tas-sottotitlu tal-linja magħżula
detail-start-label = Bidu:
detail-end-label = Tmiem:

mark-start = Immarka l-bidu fil-pożizzjoni attwali ( [ )
mark-start-help = Immarka l-ħin tal-bidu fil-pożizzjoni attwali tad-daqq
mark-end = Immarka t-tmiem fil-pożizzjoni attwali ( ] )
mark-end-help = Immarka l-ħin tat-tmiem fil-pożizzjoni attwali tad-daqq

play-pause = Iddoqq / Pawża (Spazju)
play-pause-help = Iddoqq jew ippawża
playback-position = Pożizzjoni tad-daqq

dialog-filter-media = Fajls tal-midja
dialog-filter-subtitles = Fajls tas-sottotitoli
dialog-filter-all = Il-fajls kollha
dialog-format = Format
dialog-save-as = Ħlief bħala { $format }

close = Agħlaq

language-announce = Lingwa: { $language }
language-switch = Ibdel l-interfaċċa għal { $language }
menu-settings = Settings
menu-interface-language = Lingwa tal-interface: { $language }
menu-bar-name = Menu tas-settings
status-label = Status

settings-title = Fornituri tal-AI
settings-base-url = URL bażi
settings-api-key = Ċavetta API
settings-test-connection = Ittestja l-konnessjoni
settings-testing = Qed tiġi ttestjata l-konnessjoni...
settings-test-done = Lest
settings-test-failed = Falliet
settings-connection-ok = Il-konnessjoni rnexxiet. Mudelli disponibbli: { $count }
settings-connection-error = Żball: { $reason }
settings-api-key-from-env = Qed tintuża l-varjabbli tal-ambjent { $name }
settings-api-key-save = Issejvja fiċ-ċirku taċ-ċwievet tas-sistema
settings-api-key-forget = Neħħi miċ-ċirku taċ-ċwievet tas-sistema
settings-api-key-stored = Issejvjat fiċ-ċirku taċ-ċwievet tas-sistema
settings-model = Mudell
settings-provider-local-whisper = Whisper lokali (m'hemmx bżonn ċavetta)
settings-save = Issejvja s-settings
settings-hint = Ħalli l-indirizz vojta biex tuża Whisper lokali.
status-settings-saved = Is-settings ġew issejvjati.
status-line-count = { $count ->
    [one] { $count_text } linja ta' sottotitlu
    [few] { $count_text } linji ta' sottotitlu
    [many] { $count_text } linja ta' sottotitlu
   *[other] { $count_text } linja ta' sottotitlu
}
error-missing-key = Fornitur remot jeħtieġ ċavetta API.
error-settings = Is-settings ma setgħux jiġu ssejvjati: { $error }
error-no-media = M'hemm l-ebda fajl tal-midja miftuħ.

media-info = Informazzjoni dwar il-midja għal { $file }
media-duration = Tul: { $duration }
media-no-duration = Tul: mhux magħruf
media-audio = Awdjo: { $channels } kanal f' { $rate } Hz
media-no-audio = M'hemm l-ebda traċċa awdjo
media-has-video = Traċċa tal-vidjo: hemm
media-no-video = Traċċa tal-vidjo: m'hemmx

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Żid fornitur
settings-section-providers = 2. Fornituri kkonfigurati
settings-section-chains = 3. Ktajjen ta' fornituri
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Taqsima: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } minn { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponibbli
settings-add-pending = imla l-ewwel l-oqsma obbligatorji
# El selector de modelos y su estado.
settings-model-selector = Mudell Whisper
settings-model-pending = { $name }: jistenna t-tniżżil
settings-model-downloading-name = { $name }: qed iniżżel... { $percent } %
settings-model-ready = { $name }: lest għall-użu
settings-model-delete = Neħħi l-mudell { $name }
settings-model-deleted = Il-mudell { $name } tneħħa
settings-model-delete-failed = Il-mudell ma setax jitneħħa: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Mudelli Whisper






settings-providers = Fornituri
settings-provider = Fornitur
settings-identifier = Identifikatur
settings-name = Isem
settings-api-flavour = Djalett tal-API
settings-credential-kind = Tip ta' kredenzjali
settings-credential-env = Varjabbli tal-ambjent
settings-credential-keyring = Ċirku taċ-ċwievet tas-sistema
settings-credential-none = Xejn (servizz lokali)
settings-credential-name = Isem tal-varjabbli jew tal-entrata taċ-ċirku taċ-ċwievet
settings-credential-missing = L-isem tal-kredenzjali huwa nieqes.
settings-capabilities = Kapaċitajiet
settings-add-provider = Żid fornitur
settings-edit = Editja
settings-remove = Neħħi
settings-remove-confirm = Tneħħi l-fornitur { $name }?
settings-cancel = Ikkanċella
settings-remove-yes = Iva, neħħi
settings-remove-no = Le
settings-move-up = Mexxi 'l fuq
settings-move-down = Mexxi 'l isfel
settings-add-to-chain = Żid mal-katina
settings-no-chain = L-ebda katina: għad ħadd ma jaqdiha
settings-ready = Lest
settings-unavailable = Mhux disponibbli: { $reason }
settings-status = L-istat tas-settings
settings-saved = Is-settings ġew salvati.
settings-provider-saved = Il-fornitur ġie salvat.
settings-provider-removed = Il-fornitur tneħħa.
settings-done = Lest.
# ── Componentes locales ────────────────────
settings-local-components = Komponenti lokali
settings-local-intro = Kollox f'din il-paġna jinġibed fil-folder tiegħek stess. Xejn ma jiġi installat fis-sistema.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg hu meħtieġ biex jiġu pproċessati l-awdjo u l-vidjo. Mingħajru l-applikazzjoni ma tistax tittraskrivi fajls tal-vidjo.
settings-ffmpeg-install = Iċċekkja jew installa FFmpeg
settings-ffmpeg-installed = Installat fi { $path }
settings-ffmpeg-missing = Ma nstabx
settings-ffmpeg-downloading = Qed jinġibed...
settings-ffmpeg-progress = Qed jinġibed: { $percent } %
settings-ffmpeg-unpacking = Qed jinħall...
settings-whisper-engine = Magna Whisper
settings-whisper-help = Il-magna mhix inkluża. Niżżelha bil-buttuna hawn taħt, jew installa whisper.cpp bl-idejn minn https://github.com/ggml-org/whisper.cpp. L-applikazzjoni ssib whisper-cli waħedha: fuq il-PATH, ħdejn l-applikazzjoni, jew fejn kienet diġà kkonfigurata.
settings-whisper-download = Iċċekkja jew tniżżel whisper.cpp
settings-models = Mudelli GGML
settings-model-download = Niżżel
settings-model-cached = Fil-cache
settings-model-downloading = Qed jinġibed...
settings-tree-announce = Siġra tas-sezzjonijiet: { $section }
settings-tree-focus-failed = Ma setgħetx tmexxi l-fokus lejn is-siġra tas-sezzjonijiet.
settings-method-title = Kif tinstallah
settings-method-ask = Agħżel il-metodu ta 'installazzjoni:
settings-method-download = Tniżżil dirett
settings-method-install = Installa
settings-method-none = L-ebda għodda installata ma tkun taf kif tagħmel dan waħedha.
settings-method-failed = { $method } ma setgħetx tinstallah: { $reason }. Ipprova: { $command }
settings-path-added = Folder miżjud mal-PATH: { $path } ({ $before } -> { $after } entrati).
settings-path-already = Il-folder { $path } kien diġà fuq il-PATH (daħliet { $before }).
settings-path-restart = Sign out u lura biex il-programmi li huma diġà miftuħa jarawha.
settings-path-failed = Ma setgħetx iżid { $path } mal-PATH: { $reason }
settings-model-no-engine = Il-mudelli jgħixu fil-folder tal-mudelli tal-magna whisper.cpp, għalhekk il-magna tiġi l-ewwel: uża l-buttuna ta 'hawn fuq.
settings-discovery-started = Niskopru l-kapaċitajiet tal-mudell...
settings-discovery-done = Mudelli { $models }, { $confirmed } b'kapaċità konfermata.
settings-discovery-failed = Fornitur salvat, iżda l-kapaċitajiet tiegħu ma setgħux jiġu skoperti: { $reason }
settings-discovery-no-key = Fornitur salvat. M'hemm l-ebda ċavetta biex tiskopri l-kapaċitajiet tagħha.
settings-chain-title = Mudell tal-katina mill-ħila
settings-chain-capability = Ħila
settings-chain-capability-name = Ħila tal-katina
settings-chain-add = Żid mudell mal-katina { $capability }
settings-chain-add-empty = Ebda mudelli skoperti għal din is-sengħa. Ikkonfigura fornitur f'Ctrl+1.
settings-chain-empty = S'issa l-ebda mudell fil-katina { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mexxi { $model } ta' { $provider } 'il fuq, prijorità { $position }
settings-chain-down = Ċaqlaq { $model } ta' { $provider } 'l isfel, prijorità { $position }
settings-chain-remove = Neħħi { $model } ta' { $provider } mill-katina
settings-chain-capability-changed = Ħila: { $capability }
settings-chain-model-added = { $model } miżjud mal-katina { $capability }
settings-chain-model-removed = { $model } imneħħija mill-katina
settings-chain-default-model = m
settings-provider-added-cleared = Fornitur { $id } miżjud. Formola approvata.
settings-chain-list-name = Mudelli fil-katina { $capability }.
settings-chain-row-accessible = Mudell { $model }, fornitur { $provider }, prijorità { $position }
settings-saved-reloaded = Salvat. Is-servizz diġà qed juża l-konfigurazzjoni l-ġdida (reviżjoni { $revision }).
settings-saved-without-service = Salvat. Is-servizz mhux qed jaħdem; se juża din il-konfigurazzjoni meta tibda.
settings-saved-not-applied = Salvat, iżda s-servizz ma applikax: { $reason }
settings-chain-add-complete = Kull mudell skopert li jista 'jagħmel dan huwa diġà fil-katina. Neħħi waħda biex tibdelha.
transcribe-dialog-title = Traskrivi l-midja
transcribe-dialog-language = Lingwa awdjo
transcribe-action = Traskrivi
cancel = Ikkanċella
settings-api-key-add = Żid ċavetta
settings-api-key-manage = Immaniġġja ċ-ċavetta
settings-api-key-create = Oħloq
settings-api-key-replace = Ibdel
settings-api-key-close = Agħlaq
settings-api-key-dialog-title = Ċavetta API
settings-api-key-target-env = Il-varjabbli ambjentali { $name } se tinħoloq
settings-api-key-target-store = Se jiġi ffrankat fil-maħżen tas-sistema bħala { $name }
settings-api-key-present = Diġà hemm ċavetta f'{ $where }
settings-api-key-absent = M'hemm l-ebda ċavetta f'{ $where }
settings-api-key-needs-name = L-ewwel agħti isem lill-kredenzjali
settings-api-key-deleted = Ċavetta mħassra
settings-api-key-restart = Erġa' ibda s-servizz sabiex jarah
settings-api-key-not-needed = Dan il-fornitur ma jużax ċavetta
