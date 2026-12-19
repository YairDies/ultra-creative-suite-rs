# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Scottish Gaelic (gd).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/two/few/other. El dual (2) y la rama por defecto (11 en adelante)
# vuelven al singular, y solo de 3 a 10 va el plural: «1 loidhne», «2 loidhne», «3 loidhnichean».
# Nota: con la comprobación de esta aplicación solo puedo ver 1, 3 y 1234 en ejecución, así que
# la rama [two] está escrita con criterio pero no vista funcionar.
# REVISIÓN NATIVA RECOMENDADA para la terminología de interfaz, como se dijo al traducirlo.
# imperfectos. Las formas gaélicas completas son mejora futura.

app-name = Ultra Captions
app-description = Deasaiche fo-thiotalan ruigsinneach a tha a' càradh tar-sgrìobhadh fèin-obrachail le Whisper ionadail agus suidheachadh ùine bhon mheur-chlàr. Pàirt de theaghlach Ultra de bhathar-bog ruigsinneach.

status-ready = Deiseil.
status-loaded = Luchdaichte: { $file }
status-mark-start = Tòiseachadh air a chomharrachadh aig { $time }.
status-mark-snapped = Chaidh an gearradh a ghluasad chun an fhacail as fhaisge: { $time }
status-mark-snapped-start = Tòisich air a chomharrachadh aig { $time } (iomall facal)
status-mark-snapped-end = Deireadh air a chomharrachadh aig { $time } (iomall facal)
status-word-no-fallback = Chan eil roghainn sheòrsa eile aig tar-sgrìobhadh aig ìre fhacal. Mura h-eil Groq rim fhaighinn, thèid tar-sgrìobhadh a dhèanamh gun amannan fhacal.
status-mark-end = Deireadh air a chomharrachadh aig { $time }.
status-transcribing = Ath-sgrìobhadh - faodaidh seo ùine a thoirt airson faidhlichean nas fhaide ...
status-transcription-failed = Dh'fhàillig an tar-sgrìobhadh: { $error }

status-transcription-done = { $count ->
    [one] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhne. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
    [two] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhne. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
    [few] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhnichean. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
   *[other] Tha an tar-sgrìobhadh deiseil: { $count_text } loidhne. Thoir sùil air na h-amannan agus ceartaich ma tha sin riatanach.
}

status-imported = { $count ->
    [one] Chaidh { $count_text } loidhne a thoirt a-steach à { $file }.
    [two] Chaidh { $count_text } loidhne a thoirt a-steach à { $file }.
    [few] Chaidh { $count_text } loidhnichean a thoirt a-steach à { $file }.
   *[other] Chaidh { $count_text } loidhne a thoirt a-steach à { $file }.
}

status-exported = { $count ->
    [one] Chaidh { $count_text } loidhne a thoirt a-mach gu { $file }.
    [two] Chaidh { $count_text } loidhne a thoirt a-mach gu { $file }.
    [few] Chaidh { $count_text } loidhnichean a thoirt a-mach gu { $file }.
   *[other] Chaidh { $count_text } loidhne a thoirt a-mach gu { $file }.
}

status-exported-without-words = Chan eil comharran ìre facal air an sàbhaladh san fhòrmat { $format }.



error-whisper-not-found = Cha deach einnsean uisge-beatha a lorg. Faodar a luchdachadh a-nuas bho uinneag nan roghainnean, ann an co-phàirtean ionadail; is e seo whisper.cpp, chan e an tionndadh Python. Duilleag a’ phròiseict: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Cha b' urrainn dhuinn pròiseas Whisper a thòiseachadh.
error-whisper-no-output = Chrìochnaich Whisper, ach cha deach faidhle .srt a chruthachadh.
error-open-media = Cha b' urrainn dhuinn am faidhle fhosgladh: { $error }

toolbar-open-media = Fosgail meadhan...
toolbar-open-media-help = Fosgail faidhle meadhan
toolbar-transcribe = Tar-sgrìobhadh meadhanan
toolbar-transcribe-help = Ath-sgrìobh am faidhle meadhanan
toolbar-import-subtitles = Cuir a-steach fo-thiotalan
toolbar-import-subtitles-help = Cuir a-steach faidhle fo-thiotal
toolbar-export-subtitles = Às-mhalairt fo-thiotalan
toolbar-export-subtitles-help = Às-mhalairt na fo-thiotalan gu faidhle
toolbar-new-line = Loidhne ùr (Ctrl+N)
toolbar-new-line-help = Cuir loidhne fo-thiotal ùr ris
toolbar-delete-line = Sguab às an loidhne
toolbar-delete-line-help = Sguab às an loidhne fo-thiotal a thagh thu

list-captions = Loidhnichean fo-thiotal
column-start = Tòiseachadh
column-end = Deireadh
column-text = Teacsa

caption-row-label = { $number } de { $total }: { $start } gu { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } à { $total }: { $start } – { $end } { $text }
list-empty-line = Loidhne falamh
list-line-shortened = { $text }…

words-show = Seall faclan
words-hide = Falaich faclan
words-count = { $count } faclan
words-line = { $text } ({ $start }–{ $end })
words-announce = Faclan na loidhne { $number }: { $words }
words-hidden = Faclan falaichte
words-none = Chan eil faclan aig an loidhne seo.

frame-label = Framaid bhidio
frame-label-state = { $label }: { $state }
frame-previous = Am framaid roimhe
frame-next = An ath-framaid
frame-position = Framaid { $number }, aig { $time }
frame-playing = Tha a’ bhidio a’ cluich
frame-paused = Tha a’ bhidio air a stad aig { $time }

timeline-label = Suidheachadh ath-chluich
timeline-position = { $position } de { $duration }
timeline-position-only = Suidheachadh { $position }

frame-describe = Dèan tuairisgeul air an fhramaid
frame-description = Framaid aig { $time }: { $description }
section-media = Na meadhanan
section-frame = Frèam
section-edit = Deasachadh
section-translation = Eadar-theangachadh
translation-language = Cànan targaid: { $language }
translation-tone = Tòn: { $tone }
translation-tone-formal = Foirmeil
translation-tone-informal = Neo-fhoirmeil
translation-tone-neutral = Neodrach
translation-tone-tecnico = Teicnigeach
translation-tone-literario = Litreachail
translation-glossary = Beag-fhaclair teirmean, aon airson gach loidhne, mar theirm: eadar-theangachadh
translation-requirements = Custom riatanasan airson an eadar-theangachadh
translation-button = Eadar-theangaich a h-uile loidhne gu { $language }
translation-progress = Adhartas eadar-theangachaidh
translation-progress-text = Ag eadar-theangachadh, baidse { $done } à { $total }
translation-empty = Chan eil loidhnichean ri eadar-theangachadh fhathast.
status-translating = Ag eadar-theangachadh...
status-translation-done = Eadar-theangachadh crìochnaichte: { $translated } loidhnichean air an eadar-theangachadh, dh'fhàillig { $failed }.
status-translation-failed = Dh'fhàillig an eadar-theangachadh: { $error }
status-no-translation-route = Chan eil modalan eadar-theangachaidh air an rèiteachadh. Suidhich iad ann an Settings, earrann 3.
list-row-translation-failed = { $text } (gun eadar-theangachadh)
frame-hint = { $frame }. Saighdean: gluais aon fhrèam. Smachd D: thoir cunntas air.
frame-no-vision = Chan eil solaraiche lèirsinn air a rèiteachadh.
status-focus-failed = Cha do ghluais fòcas chun roinn sin.
status-describing = A 'toirt cunntas air am frèam ...

detail-selected-line = An loidhne a thagh thu
detail-text-label = Teacsa:
detail-text-help = Teacsa fo-thiotal na loidhne a thagh thu
detail-start-label = Tòiseachadh:
detail-end-label = Deireadh:

mark-start = Comharraich an tòiseachadh aig an àite làithreach ( [ )
mark-start-help = Comharraich àm an tòiseachaidh aig an àite cluiche làithreach
mark-end = Comharraich an deireadh aig an àite làithreach ( ] )
mark-end-help = Comharraich àm an deiridh aig an àite cluiche làithreach

play-pause = Cluich / Stad (Beàrn)
play-pause-help = Cluich no cuir stad air
playback-position = Àite cluiche

dialog-filter-media = Faidhlichean meadhan
dialog-filter-subtitles = Faidhlichean fo-thiotal
dialog-filter-all = A h-uile faidhle
dialog-format = Cruth
dialog-save-as = Sàbhail mar { $format }

close = Dùin

language-announce = Cànan: { $language }
language-switch = Atharraich an eadar-aghaidh gu { $language }
menu-settings = Suidhichidhean
menu-interface-language = Cànan eadar-aghaidh: { $language }
menu-bar-name = Clàr-taice roghainnean
status-label = Inbhe

settings-title = Solaraichean AI
settings-base-url = URL bunaiteach
settings-api-key = Iuchair API
settings-test-connection = Dèan deuchainn air a' cheangal
settings-testing = A' dèanamh deuchainn air a' cheangal...
settings-test-done = Coileanta
settings-test-failed = Dh'fhàillig e
settings-connection-ok = Dh'obraich a' cheangal. Modailean rim faighinn: { $count }
settings-connection-error = Mearachd: { $reason }
settings-api-key-from-env = A' cleachdadh a' chaochladair àrainneachd { $name }
settings-api-key-save = Sàbhail ann am fàinne-iuchrach an t-siostaim
settings-api-key-forget = Thoir air falbh bho fhàinne-iuchrach an t-siostaim
settings-api-key-stored = Air a shàbhaladh ann am fàinne-iuchrach an t-siostaim
settings-model = Modail
settings-provider-local-whisper = Whisper ionadail (chan fheum iuchair)
settings-save = Sàbhail roghainnean
settings-hint = Fàg an seòladh bàn gus Whisper ionadail a chleachdadh.
status-settings-saved = Chaidh na roghainnean a shàbhaladh.
status-line-count = { $count ->
    [one] { $count_text } loidhne fo-thiotal
    [two] { $count_text } loidhne fo-thiotal
    [few] { $count_text } loidhnichean fo-thiotal
   *[other] { $count_text } loidhne fo-thiotal
}
error-missing-key = Feumaidh solaraiche air astar iuchair API.
error-settings = Cha b' urrainn dhuinn na roghainnean a shàbhaladh: { $error }
error-no-media = Chan eil faidhle meadhan fosgailte.

media-info = Fiosrachadh meadhan airson { $file }
media-duration = Fad: { $duration }
media-no-duration = Fad: neo-aithnichte
media-audio = Fuaim: { $channels } seanail aig { $rate } Hz
media-no-audio = Gun rian fuaime
media-has-video = Rian bhidio: ann
media-no-video = Rian bhidio: chan ann

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Cuir solaraiche ris
settings-section-providers = 2. Solaraichean suidhichte
settings-section-chains = 3. Seallaidhean solaraichean
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Earrann: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } de { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ri fhaighinn
settings-add-pending = lìon na raointean èigneachail an toiseach
# El selector de modelos y su estado.
settings-model-selector = Modal Whisper
settings-model-pending = { $name }: a' feitheamh ri luchdadh
settings-model-downloading-name = { $name }: a' luchdadh... { $percent } %
settings-model-ready = { $name }: deiseil airson cleachdaidh
settings-model-delete = Thoir air falbh am modal { $name }
settings-model-deleted = Modal { $name } air a thoirt air falbh
settings-model-delete-failed = Cha b' urrainn am modal a thoirt air falbh: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modailean Whisper






settings-providers = Solaraichean
settings-provider = Solaraiche
settings-identifier = Aithnichear
settings-name = Ainm
settings-api-flavour = Dualchainnt API
settings-credential-kind = Seòrsa teisteanais
settings-credential-env = Caochladair na h-àrainne
settings-credential-keyring = Fàinne-iuchrach an t-siostaim
settings-credential-none = Chan eil gin (seirbheis ionadail)
settings-credential-name = Ainm a' chaochladair no inntrig an fhàinne-iuchrach
settings-credential-missing = Tha ainm an teisteanais a dhìth.
settings-capabilities = Comasan
settings-add-provider = Cuir solaraiche ris
settings-edit = Deasaich
settings-remove = Thoir air falbh
settings-remove-confirm = Thoir air falbh an solaraiche { $name }?
settings-cancel = Sguir dheth
settings-remove-yes = Tha, thoir air falbh
settings-remove-no = Chan eil
settings-move-up = Gluais suas
settings-move-down = Gluais sìos
settings-add-to-chain = Cuir ris an t-sèine
settings-no-chain = Gun t-sèine: chan eil duine ga fhrithealadh fhathast
settings-ready = Deiseil
settings-unavailable = Chan eil e ri fhaighinn: { $reason }
settings-status = Staid nan roghainnean
settings-saved = Roghainnean air an sàbhaladh.
settings-provider-saved = Solaraiche air a shàbhaladh.
settings-provider-removed = Solaraiche air a thoirt air falbh.
settings-done = Deiseil.
# ── Componentes locales ────────────────────
settings-local-components = Co-phàirtean ionadail
settings-local-intro = Thèid gach rud air an duilleag seo a luchdachadh a-nuas dhan phasgan agad fhèin. Cha tèid dad a stàladh san t-siostam.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Tha feum air FFmpeg gus fuaim is bhidio a ghiullachd. Às aonais, chan urrainn don aplacaid faidhlichean bhidio a sgrìobhadh.
settings-ffmpeg-install = Thoir sùil air no stàlaich FFmpeg
settings-ffmpeg-installed = Air a stàladh ann an { $path }
settings-ffmpeg-missing = Cha deach a lorg
settings-ffmpeg-downloading = A' luchdachadh a-nuas...
settings-ffmpeg-progress = A' luchdachadh a-nuas: { $percent } %
settings-ffmpeg-unpacking = A' fuasgladh...
settings-whisper-engine = Einnsean Whisper
settings-whisper-help = Chan eil an t-einnsean air a thoirt a-steach. Luchdaich sìos e leis a 'phutan gu h-ìosal, no stàlaich whisper.cpp le làimh bho https://github.com/ggml-org/whisper.cpp. Lorgaidh an aplacaid whisper-cli leis fhèin: air an PATH, ri taobh an tagraidh, no far an deach a rèiteachadh mu thràth.
settings-whisper-download = Thoir sùil air no luchdaich sìos whisper.cpp
settings-models = Modailean GGML
settings-model-download = Luchdaich a-nuas
settings-model-cached = San tasgadan
settings-model-downloading = A' luchdachadh a-nuas...
settings-tree-announce = Craobh earrannan: { $section }
settings-tree-focus-failed = Cha b' urrainn dhuinn am fòcas a ghluasad gu craobh nan earrannan.
settings-method-title = Ciamar a is a stàladh
settings-method-ask = Tagh an dòigh stàlaidh:
settings-method-download = Luchdaich sìos gu dìreach
settings-method-install = Stàladh
settings-method-none = Chan eil fios aig inneal stàlaichte mar a nì thu seo leis fhèin.
settings-method-failed = Cha b' urrainn do { $method } a stàladh: { $reason }. Dh'fheuch e: { $command }
settings-path-added = Pasgan air a chur ris an PATH: { $path } ({ $before } -> inntrigidhean { $after }).
settings-path-already = Bha am pasgan { $path } mu thràth air an PATH (inntrigidhean { $before }).
settings-path-restart = Clàraich a-mach agus air ais a-steach gus am faic na prògraman a tha fosgailte mar-thà e.
settings-path-failed = Cha b' urrainn dhuinn { $path } a chur ris a' PATH: { $reason }
settings-model-no-engine = Bidh na modailean a 'fuireach ann am pasgan modailean an einnsean whisper.cpp, agus mar sin thig an einnsean an toiseach: cleachd am putan gu h-àrd.
settings-discovery-started = A’ faighinn a-mach comasan modail...
settings-discovery-done = Modalan { $models }, { $confirmed } le comas dearbhte.
settings-discovery-failed = Shàbhail an solaraiche, ach cha deach na comasan aige a lorg: { $reason }
settings-discovery-no-key = Solaraiche air a shàbhaladh. Chan eil iuchair ann gus na comasan aige a lorg le.
settings-chain-title = Slabhraidh modail le sgil
settings-chain-capability = Sgil
settings-chain-capability-name = Sgil slabhraidh
settings-chain-add = Cuir modail ris an t-sreath { $capability }
settings-chain-add-empty = Cha deach modalan a lorg airson an sgil seo. Dèan rèiteachadh air solaraiche ann an Ctrl+1.
settings-chain-empty = Chan eil modail san t-sreath { $capability } fhathast.
settings-chain-row = { $model } - { $provider }
settings-chain-up = Gluais { $model } de { $provider } suas, prìomhachas { $position }
settings-chain-down = Gluais { $model } de { $provider } sìos, prìomhachas { $position }
settings-chain-remove = Thoir air falbh { $model } de { $provider } bhon t-seine
settings-chain-capability-changed = Sgil: { $capability }
settings-chain-model-added = { $model } air a chur ris an t-sreath { $capability }
settings-chain-model-removed = { $model } air a thoirt air falbh bhon t-sreath
settings-chain-default-model = m
settings-provider-added-cleared = Solaraiche { $id } air a chur ris. Foirm air a ghlanadh.
settings-chain-list-name = Modalan anns an t-sreath { $capability }
settings-chain-row-accessible = Modail { $model }, solaraiche { $provider }, prìomhachas { $position }
settings-saved-reloaded = Air a shàbhaladh. Tha an t-seirbheis mu thràth a’ cleachdadh an rèiteachaidh ùr (ath-sgrùdadh { $revision }).
settings-saved-without-service = Air a shàbhaladh. Chan eil an t-seirbheis a 'ruith; cleachdaidh e an rèiteachadh seo nuair a thòisicheas e.
settings-saved-not-applied = Air a shàbhaladh, ach cha do chuir an t-seirbheis an sàs e: { $reason }
settings-chain-add-complete = Tha a h-uile modal a chaidh a lorg a nì seo mar-thà anns an t-sreath. Thoir air falbh fear airson atharrachadh.
transcribe-dialog-title = Tar-sgrìobhadh na meadhanan
transcribe-dialog-language = Cànain fuaim
transcribe-action = Ath-sgrìobhadh
cancel = Sguir dheth
settings-api-key-add = Cuir iuchair ris
settings-api-key-manage = Stiùirich iuchair
settings-api-key-create = Cruthaich
settings-api-key-replace = Cuir na àite
settings-api-key-close = Dùin
settings-api-key-dialog-title = Iuchair API
settings-api-key-target-env = Thèid an caochladair àrainneachd { $name } a chruthachadh
settings-api-key-target-store = Thèid a shàbhaladh ann an stòr an t-siostaim mar { $name }
settings-api-key-present = Tha iuchair ann an { $where } mu thràth
settings-api-key-absent = Chan eil iuchair ann an { $where }
settings-api-key-needs-name = Thoir ainm don teisteanas an toiseach
settings-api-key-deleted = Iuchair air a sguabadh às
settings-api-key-restart = Ath-thòisich an t-seirbheis gus am faic e i
settings-api-key-not-needed = Chan eil an solaraiche seo a’ cleachdadh iuchair
