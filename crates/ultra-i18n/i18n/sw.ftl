# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Swahili (sw).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en suajili (CLDR: one, other).

app-name = Ultra Captions
app-description = Kihariri cha manukuu kinachopatikana, kinachounganisha unukuzi wa kiotomatiki kwa Whisper ya ndani na kuweka nyakati kwa kibodi. Sehemu ya familia ya Ultra ya programu zinazopatikana.

status-ready = Tayari.
status-loaded = Imepakiwa: { $file }
status-mark-start = Mwanzo umewekwa alama saa { $time }.
status-mark-snapped = Mkato umehamishwa hadi neno lililo karibu zaidi: { $time }
status-mark-snapped-start = Anza kuweka alama kwa { $time } (makali ya neno)
status-mark-snapped-end = Mwisho umewekwa alama kwa { $time } (makali ya neno)
status-word-no-fallback = Unukuzi wa kiwango cha neno hauna njia mbadala ya nje. Ikiwa Groq haipatikani, utatumika unukuzi bila nyakati za maneno.
status-mark-end = Mwisho umewekwa alama saa { $time }.
status-transcribing = Inanukuu - hii inaweza kuchukua muda kwa faili ndefu...
status-transcription-failed = Unukuzi umeshindikana: { $error }

status-transcription-done = { $count ->
    [one] Unukuzi umekamilika: { $count_text } mstari. Angalia nyakati na urekebishe ikihitajika.
   *[other] Unukuzi umekamilika: { $count_text } mistari. Angalia nyakati na urekebishe ikihitajika.
}

status-imported = { $count ->
    [one] { $count_text } mstari umeingizwa kutoka { $file }.
   *[other] { $count_text } mistari imeingizwa kutoka { $file }.
}

status-exported = { $count ->
    [one] { $count_text } mstari umetolewa kwenda { $file }.
   *[other] { $count_text } mistari imetolewa kwenda { $file }.
}

status-exported-without-words = Alama za kiwango cha neno hazijahifadhiwa katika umbizo la { $format }.



error-whisper-not-found = Injini ya kunong'ona haikupatikana. Inaweza kupakuliwa kutoka kwa dirisha la mipangilio, katika vipengele vya Mitaa; hii ni whisper.cpp, sio toleo la Python. Ukurasa wa mradi: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Haikuwezekana kuanzisha mchakato wa Whisper.
error-whisper-no-output = Whisper imekamilika, lakini haikuunda faili ya .srt.
error-open-media = Haikuwezekana kufungua faili: { $error }

toolbar-open-media = Fungua midia...
toolbar-open-media-help = Fungua faili ya midia
toolbar-transcribe = Nakili media
toolbar-transcribe-help = Nakili faili ya midia
toolbar-import-subtitles = Ingiza manukuu
toolbar-import-subtitles-help = Ingiza faili ya manukuu
toolbar-export-subtitles = Hamisha manukuu
toolbar-export-subtitles-help = Hamisha manukuu kwa faili
toolbar-new-line = Mstari mpya (Ctrl+N)
toolbar-new-line-help = Ongeza mstari mpya wa manukuu
toolbar-delete-line = Futa mstari
toolbar-delete-line-help = Futa mstari wa manukuu uliochaguliwa

list-captions = Mistari ya manukuu
column-start = Mwanzo
column-end = Mwisho
column-text = Maandishi

caption-row-label = { $number } ya { $total }: { $start } hadi { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } ya { $total }: { $start } – { $end } { $text }
list-empty-line = Mstari tupu
list-line-shortened = { $text }…

words-show = Onyesha maneno
words-hide = Ficha maneno
words-count = Maneno ya { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Maneno ya mstari { $number }: { $words }
words-hidden = Maneno yaliyofichwa
words-none = Mstari huu hauna maneno.

frame-label = Fremu ya video
frame-label-state = { $label }: { $state }
frame-previous = Fremu iliyopita
frame-next = Fremu inayofuata
frame-position = Fremu { $number }, saa { $time }
frame-playing = Video inacheza
frame-paused = Video imesitishwa kwa { $time }

timeline-label = Nafasi ya kucheza
timeline-position = { $position } ya { $duration }
timeline-position-only = Nafasi { $position }

frame-describe = Eleza fremu
frame-description = Fremu kwa { $time }: { $description }
section-media = Vyombo vya habari
section-frame = Fremu
section-edit = Kuhariri
section-translation = Tafsiri
translation-language = Lugha inayolengwa: { $language }
translation-tone = Toni: { $tone }
translation-tone-formal = Rasmi
translation-tone-informal = Isiyo rasmi
translation-tone-neutral = Si upande wowote
translation-tone-tecnico = Kiufundi
translation-tone-literario = Kifasihi
translation-glossary = Kamusi ya maneno, moja kwa kila mstari, kama neno: tafsiri
translation-requirements = Mahitaji maalum ya tafsiri
translation-button = Tafsiri mistari yote kwa { $language }
translation-progress = Maendeleo ya tafsiri
translation-progress-text = Kutafsiri, kundi { $done } la { $total }
translation-empty = Bado hakuna mistari ya kutafsiri.
status-translating = Inatafsiri...
status-translation-done = Tafsiri imekamilika: mistari { $translated } iliyotafsiriwa, { $failed } imeshindwa.
status-translation-failed = Tafsiri imeshindwa: { $error }
status-no-translation-route = Hakuna miundo ya tafsiri iliyosanidiwa. Ziweke katika Mipangilio, sehemu ya 3.
list-row-translation-failed = { $text } (haijatafsiriwa)
frame-hint = { $frame }. Mishale: sogeza fremu moja. Dhibiti D: ielezee.
frame-no-vision = Hakuna mtoa huduma wa maono aliyesanidiwa.
status-focus-failed = Focus haikuhamia sehemu hiyo.
status-describing = Inaelezea fremu...

detail-selected-line = Mstari uliochaguliwa
detail-text-label = Maandishi:
detail-text-help = Maandishi ya manukuu ya mstari uliochaguliwa
detail-start-label = Mwanzo:
detail-end-label = Mwisho:

mark-start = Weka alama ya mwanzo kwenye nafasi ya sasa ( [ )
mark-start-help = Weka alama ya muda wa kuanza kwenye nafasi ya uchezaji ya sasa
mark-end = Weka alama ya mwisho kwenye nafasi ya sasa ( ] )
mark-end-help = Weka alama ya muda wa kumaliza kwenye nafasi ya uchezaji ya sasa

play-pause = Cheza / Simamisha (Nafasi)
play-pause-help = Cheza au simamisha
playback-position = Nafasi ya uchezaji

dialog-filter-media = Faili za midia
dialog-filter-subtitles = Faili za manukuu
dialog-filter-all = Faili zote
dialog-format = Umbizo
dialog-save-as = Hifadhi kama { $format }

close = Funga

language-announce = Lugha: { $language }
language-switch = Badilisha kiolesura kuwa { $language }
menu-settings = Mipangilio
menu-interface-language = Lugha ya kiolesura: { $language }
menu-bar-name = Menyu ya mipangilio
status-label = Hali

settings-title = Watoa huduma wa AI
settings-base-url = URL ya msingi
settings-api-key = Ufunguo wa API
settings-test-connection = Jaribu muunganisho
settings-testing = Inajaribu muunganisho...
settings-test-done = Imekamilika
settings-test-failed = Imeshindikana
settings-connection-ok = Muunganisho umefanikiwa. Modeli zinazopatikana: { $count }
settings-connection-error = Hitilafu: { $reason }
settings-api-key-from-env = Inatumia kibadilika cha mazingira { $name }
settings-api-key-save = Hifadhi katika pete ya funguo ya mfumo
settings-api-key-forget = Ondoa kutoka pete ya funguo ya mfumo
settings-api-key-stored = Imehifadhiwa katika pete ya funguo ya mfumo
settings-model = Modeli
settings-provider-local-whisper = Whisper ya ndani (hauhitaji ufunguo)
settings-save = Hifadhi mipangilio
settings-hint = Acha anwani wazi ili kutumia Whisper ya ndani.
status-settings-saved = Mipangilio imehifadhiwa.
status-line-count = { $count ->
    [one] { $count_text } mstari wa manukuu
   *[other] { $count_text } mistari ya manukuu
}
error-missing-key = Mtoa huduma wa mbali anahitaji ufunguo wa API.
error-settings = Haikuwezekana kuhifadhi mipangilio: { $error }
error-no-media = Hakuna faili ya midia iliyofunguliwa.

media-info = Taarifa za midia kwa { $file }
media-duration = Muda: { $duration }
media-no-duration = Muda: haijulikani
media-audio = Sauti: chaneli { $channels } kwa { $rate } Hz
media-no-audio = Hakuna wimbo wa sauti
media-has-video = Wimbo wa video: upo
media-no-video = Wimbo wa video: haupo

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ongeza mtoa huduma
settings-section-providers = 2. Watoa huduma waliowekwa
settings-section-chains = 3. Minyororo ya watoa huduma
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sehemu: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } kati ya { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = inapatikana
settings-add-pending = jaza kwanza sehemu zinazohitajika
# El selector de modelos y su estado.
settings-model-selector = Modeli ya Whisper
settings-model-pending = { $name }: inasubiri kupakuliwa
settings-model-downloading-name = { $name }: inapakua... { $percent } %
settings-model-ready = { $name }: tayari kutumika
settings-model-delete = Ondoa modeli { $name }
settings-model-deleted = Modeli { $name } imeondolewa
settings-model-delete-failed = Imeshindikana kuondoa modeli: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modeli za Whisper






settings-providers = Watoa huduma
settings-provider = Mtoa huduma
settings-identifier = Kitambulisho
settings-name = Jina
settings-api-flavour = Lahaja ya API
settings-credential-kind = Aina ya kitambulisho cha kuingia
settings-credential-env = Kigezo cha mazingira
settings-credential-keyring = Pete ya funguo ya mfumo
settings-credential-none = Hakuna (huduma ya ndani)
settings-credential-name = Jina la kigezo au kiingilio cha pete ya funguo
settings-credential-missing = Jina la kitambulisho cha kuingia halipo.
settings-capabilities = Uwezo
settings-add-provider = Ongeza mtoa huduma
settings-edit = Hariri
settings-remove = Ondoa
settings-remove-confirm = Ondoa mtoa huduma { $name }?
settings-cancel = Ghairi
settings-remove-yes = Ndiyo, ondoa
settings-remove-no = Hapana
settings-move-up = Sogeza juu
settings-move-down = Sogeza chini
settings-add-to-chain = Ongeza kwenye mnyororo
settings-no-chain = Hakuna mnyororo: bado hakuna anayeihudumia
settings-ready = Tayari
settings-unavailable = Haipatikani: { $reason }
settings-status = Hali ya mipangilio
settings-saved = Mipangilio imehifadhiwa.
settings-provider-saved = Mtoa huduma amehifadhiwa.
settings-provider-removed = Mtoa huduma ameondolewa.
settings-done = Imekamilika.
# ── Componentes locales ────────────────────
settings-local-components = Vipengele vya ndani
settings-local-intro = Kila kitu kwenye ukurasa huu kinapakuliwa kwenye folda yako mwenyewe. Hakuna kinachosakinishwa kwenye mfumo.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg inahitajika kuchakata sauti na video. Bila hiyo, programu haiwezi kunakili maandishi ya faili za video.
settings-ffmpeg-install = Angalia au sakinisha FFmpeg
settings-ffmpeg-installed = Imesakinishwa katika { $path }
settings-ffmpeg-missing = Haipatikani
settings-ffmpeg-downloading = Inapakua...
settings-ffmpeg-progress = Inapakua: { $percent } %
settings-ffmpeg-unpacking = Inafungua...
settings-whisper-engine = Injini ya Whisper
settings-whisper-help = Injini haijajumuishwa. Ipakue kwa kitufe kilicho hapa chini, au usakinishe whisper.cpp kwa mkono kutoka https://github.com/ggml-org/whisper.cpp. Programu hupata whisper-cli yenyewe: kwenye NJIA, karibu na programu, au ambapo ilikuwa tayari imesanidiwa.
settings-whisper-download = Angalia au pakua whisper.cpp
settings-models = Modeli za GGML
settings-model-download = Pakua
settings-model-cached = Ipo kwenye kashe
settings-model-downloading = Inapakua...
settings-tree-announce = Mti wa sehemu: { $section }
settings-tree-focus-failed = Haikuweza kusogeza lengo kwenye mti wa sehemu.
settings-method-title = Jinsi ya kuiweka
settings-method-ask = Chagua njia ya ufungaji:
settings-method-download = Upakuaji wa moja kwa moja
settings-method-install = Sakinisha
settings-method-none = Hakuna zana iliyosanikishwa inayojua jinsi ya kufanya hivi peke yake.
settings-method-failed = { $method } haikuweza kusakinisha: { $reason }. Ilijaribu: { $command }
settings-path-added = Folda imeongezwa kwa PATH: { $path } ({ $before } -> { $after } maingizo).
settings-path-already = Folda { $path } ilikuwa tayari kwenye PATH (viingizo { $before }).
settings-path-restart = Ondoka na uingie tena ili programu ambazo tayari zimefunguliwa ziione.
settings-path-failed = Haikuweza kuongeza { $path } kwenye PATH: { $reason }
settings-model-no-engine = Mifano huishi katika folda ya mifano ya injini ya whisper.cpp, kwa hivyo injini inakuja kwanza: tumia kitufe kilicho hapo juu.
settings-discovery-started = Inagundua uwezo wa kielelezo...
settings-discovery-done = Aina za { $models }, { $confirmed } zenye uwezo uliothibitishwa.
settings-discovery-failed = Mtoa huduma amehifadhiwa, lakini uwezo wake haukuweza kugunduliwa: { $reason }
settings-discovery-no-key = Mtoa huduma amehifadhiwa. Hakuna ufunguo wa kugundua uwezo wake na.
settings-chain-title = Mfano wa mnyororo kwa ujuzi
settings-chain-capability = Ujuzi
settings-chain-capability-name = Ustadi wa mnyororo
settings-chain-add = Ongeza mfano kwenye mnyororo wa { $capability }
settings-chain-add-empty = Hakuna miundo iliyogunduliwa kwa ujuzi huu. Sanidi mtoaji katika Ctrl+1.
settings-chain-empty = Bado hakuna muundo katika msururu wa { $capability }.
settings-chain-row = { $model } - { $provider }
settings-chain-up = Sogeza { $model } ya { $provider } juu, kipaumbele { $position }
settings-chain-down = Sogeza { $model } ya { $provider } chini, kipaumbele { $position }
settings-chain-remove = Ondoa { $model } ya { $provider } kutoka kwa mnyororo
settings-chain-capability-changed = Ujuzi: { $capability }
settings-chain-model-added = { $model } imeongezwa kwenye mnyororo wa { $capability }
settings-chain-model-removed = { $model } imeondolewa kwenye mnyororo
settings-chain-default-model = m
settings-provider-added-cleared = Mtoa huduma { $id } ameongezwa. Fomu imefutwa.
settings-chain-list-name = Miundo katika msururu wa { $capability }.
settings-chain-row-accessible = Mfano { $model }, mtoaji { $provider }, kipaumbele { $position }
settings-saved-reloaded = Imehifadhiwa. Huduma tayari inatumia usanidi mpya (marekebisho { $revision }).
settings-saved-without-service = Imehifadhiwa. Huduma haifanyiki; itatumia usanidi huu itakapoanza.
settings-saved-not-applied = Imehifadhiwa, lakini huduma haikuitumia: { $reason }
settings-chain-add-complete = Kila mtindo uliogunduliwa ambao unaweza kufanya hivi tayari uko kwenye mnyororo. Ondoa moja ili kuibadilisha.
transcribe-dialog-title = Nakili vyombo vya habari
transcribe-dialog-language = Lugha ya sauti
transcribe-action = Nakili
cancel = Ghairi
settings-api-key-add = Ongeza ufunguo
settings-api-key-manage = Dhibiti ufunguo
settings-api-key-create = Unda
settings-api-key-replace = Badilisha
settings-api-key-close = Funga
settings-api-key-dialog-title = Kitufe cha API
settings-api-key-target-env = Tofauti ya mazingira { $name } itaundwa
settings-api-key-target-store = Itahifadhiwa kwenye hifadhi ya mfumo kama { $name }
settings-api-key-present = Tayari kuna ufunguo katika { $where }
settings-api-key-absent = Hakuna ufunguo katika { $where }
settings-api-key-needs-name = Ipe kitambulisho jina kwanza
settings-api-key-deleted = Ufunguo umefutwa
settings-api-key-restart = Anzisha tena huduma ili iweze kuiona
settings-api-key-not-needed = Mtoa huduma huyu hatumii ufunguo
