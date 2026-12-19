# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Maori (mi).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El maorí no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = He ētita hauraro wātea, e hono ana i te tuhi aunoa ki te Whisper ā-rohe me te whakarite wā mā te papapātuhi. He wāhanga o te whānau Ultra o ngā pūmanawa wātea.

status-ready = Rite.
status-loaded = Kua utaina: { $file }
status-mark-start = Kua tohua te tīmatanga i { $time }.
status-mark-snapped = Kua nukuhia te tapahi ki te kupu tata: { $time }
status-mark-snapped-start = Tīmata kua tohua ki te { $time } (te taha kupu)
status-mark-snapped-end = Whakamutunga kua tohua ki te { $time } (te taha kupu)
status-word-no-fallback = Kāore he kōwhiringa waho mō te tuhinga ā-kupu. Ki te kore a Groq e wātea, ka mahia te tuhinga ā-kupu kāore he wā o ngā kupu.
status-mark-end = Kua tohua te mutunga i { $time }.
status-transcribing = Te tuhi — ka roa pea tenei mo nga konae roa...
status-transcription-failed = I rahua te tuhi aunoa: { $error }

status-transcription-done = { $count ->
    [one] Kua oti te tuhi aunoa: { $count_text } rārangi. Tirohia ngā wā, whakatikaina mēnā e tika ana.
   *[other] Kua oti te tuhi aunoa: { $count_text } rārangi. Tirohia ngā wā, whakatikaina mēnā e tika ana.
}

status-imported = { $count ->
    [one] Kua kōkuhuna { $count_text } rārangi mai i { $file }.
   *[other] Kua kōkuhuna { $count_text } rārangi mai i { $file }.
}

status-exported = { $count ->
    [one] Kua kaweakea { $count_text } rārangi ki { $file }.
   *[other] Kua kaweakea { $count_text } rārangi ki { $file }.
}

status-exported-without-words = Kaore nga tohu taumata-kupu e tiakina ki te whakatakotoranga { $format }.



error-whisper-not-found = Kaore i kitea te miihini whisper. Ka taea te tango mai i te matapihi tautuhinga, i nga waahanga o te rohe; ko whisper.cpp tenei, ehara i te putanga Python. Te wharangi kaupapa: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Kāore i taea te tīmata te tukanga Whisper.
error-whisper-no-output = Kua mutu a Whisper, engari kāore i hanga he kōnae .srt.
error-open-media = Kāore i taea te huaki te kōnae: { $error }

toolbar-open-media = Huaki pāpāho...
toolbar-open-media-help = Huaki kōnae pāpāho
toolbar-transcribe = Tuhia te pāpāho
toolbar-transcribe-help = Tuhia te kōnae pāpāho
toolbar-import-subtitles = Kawemai kupu hauraro
toolbar-import-subtitles-help = Kawemai he kōnae taitararoto
toolbar-export-subtitles = Kaweake hauraro
toolbar-export-subtitles-help = Kaweake i nga kupu hauraro ki tetahi konae
toolbar-new-line = Rārangi hou (Ctrl+N)
toolbar-new-line-help = Tāpirihia he rārangi hauraro hou
toolbar-delete-line = Mukua te rārangi
toolbar-delete-line-help = Mukua te rārangi hauraro kua tīpakohia

list-captions = Ngā rārangi hauraro
column-start = Tīmatanga
column-end = Mutunga
column-text = Kuputuhi

caption-row-label = { $number } o { $total }: { $start } ki { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } o { $total }: { $start } – { $end } { $text }
list-empty-line = Raina kau
list-line-shortened = { $text }…

words-show = Whakaatu kupu
words-hide = Huna kupu
words-count = { $count } kupu
words-line = { $text } ({ $start }–{ $end })
words-announce = Nga kupu raina { $number }: { $words }
words-hidden = Nga kupu huna
words-none = Karekau he kupu o tenei rarangi.

frame-label = Anga ataata
frame-label-state = { $label }: { $state }
frame-previous = Anga o mua
frame-next = Anga muri
frame-position = Tāpare { $number }, { $time }
frame-playing = Kei te purei te ataata
frame-paused = Kua whakataa te ataata ki { $time }

timeline-label = Te tuunga purei
timeline-position = { $position } o { $duration }
timeline-position-only = Tūnga { $position }

frame-describe = Whakaahuahia te anga
frame-description = Tāpare i { $time }: { $description }
section-media = Media
section-frame = Tāpare
section-edit = Whakatikatika
section-translation = Whakamaoritanga
translation-language = Reo whainga: { $language }
translation-tone = Oro: { $tone }
translation-tone-formal = Okawa
translation-tone-informal = Opaki
translation-tone-neutral = kūpapa
translation-tone-tecnico = Hangarau
translation-tone-literario = Tuhituhi
translation-glossary = Papakupu o nga kupu, kotahi mo ia rarangi, hei kupu: whakamaoritanga
translation-requirements = Nga whakaritenga ritenga mo te whakamaoritanga
translation-button = Whakamaorihia nga rarangi katoa ki te { $language }
translation-progress = Te ahunga whakamua o te whakamaoritanga
translation-progress-text = Whakamaori, puranga { $done } o { $total }
translation-empty = Karekau he rarangi hei whakamaori.
status-translating = Whakamaori ana...
status-translation-done = Kua oti te whakamaoritanga: { $translated } rarangi i whakamaoritia, { $failed } i rahua.
status-translation-failed = I rahua te whakamaoritanga: { $error }
status-no-translation-route = Karekau he tauira whakamaori i whirihorahia. Whakaritehia ki Tautuhinga, te wahanga 3.
list-row-translation-failed = { $text } (kaore i whakamaoritia)
frame-hint = { $frame }. Pere: nukuhia tetahi anga. Mana D: whakaahuatia.
frame-no-vision = Kaore he kaiwhakarato tirohanga i whirihora.
status-focus-failed = Karekau te aro i neke ki tera wahanga.
status-describing = Te whakaahua i te anga...

detail-selected-line = Rārangi kua tīpakohia
detail-text-label = Kuputuhi:
detail-text-help = Kuputuhi hauraro o te rārangi kua tīpakohia
detail-start-label = Tīmatanga:
detail-end-label = Mutunga:

mark-start = Tohua te tīmatanga i te tūnga o nāianei ( [ )
mark-start-help = Tohua te wā tīmata i te tūnga purei o nāianei
mark-end = Tohua te mutunga i te tūnga o nāianei ( ] )
mark-end-help = Tohua te wā mutunga i te tūnga purei o nāianei

play-pause = Purei / Whakatā (Mokowā)
play-pause-help = Purei, whakatā rānei
playback-position = Tūnga purei

dialog-filter-media = Ngā kōnae pāpāho
dialog-filter-subtitles = Ngā kōnae taitararoto
dialog-filter-all = Ngā kōnae katoa
dialog-format = Whakahōputu
dialog-save-as = Tiaki kia { $format }

close = Katia

language-announce = Reo: { $language }
language-switch = Hurihia te atanga ki { $language }
menu-settings = Tautuhinga
menu-interface-language = Reo atanga: { $language }
menu-bar-name = Tahua Tautuhinga
status-label = Tūnga

settings-title = Ngā kaiwhakarato AI
settings-base-url = URL tūāpapa
settings-api-key = Kī API
settings-test-connection = Whakamātauria te hononga
settings-testing = Kei te whakamātautau i te hononga...
settings-test-done = Kua oti
settings-test-failed = I rahua
settings-connection-ok = I angitu te hononga. Ngā tauira e wātea ana: { $count }
settings-connection-error = Hapa: { $reason }
settings-api-key-from-env = Kei te whakamahi i te taurangi taiao { $name }
settings-api-key-save = Tiakina ki te mōkihi kī o te pūnaha
settings-api-key-forget = Tangohia mai i te mōkihi kī o te pūnaha
settings-api-key-stored = Kua tiakina ki te mōkihi kī o te pūnaha
settings-model = Tauira
settings-provider-local-whisper = Whisper ā-rohe (kāore he kī)
settings-save = Tiakina ngā tautuhinga
settings-hint = Waiho te wāhitau kia wātea hei whakamahi i te Whisper ā-rohe.
status-settings-saved = Kua tiakina ngā tautuhinga.
status-line-count = { $count ->
    [one] { $count_text } rārangi hauraro
   *[other] { $count_text } rārangi hauraro
}
error-missing-key = Me whai kī API te kaiwhakarato mamao.
error-settings = Kāore i taea ngā tautuhinga te tiaki: { $error }
error-no-media = Kāore he kōnae pāpāho e huakina ana.

media-info = Mōhiohio pāpāho mō { $file }
media-duration = Roanga: { $duration }
media-no-duration = Roanga: kāore i te mōhiotia
media-audio = Oro: { $channels } hongere i { $rate } Hz
media-no-audio = Kāore he ara oro
media-has-video = Ara ataata: kei konei
media-no-video = Ara ataata: kāore

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Tāpiri kaiwhakarato
settings-section-providers = 2. Ngā kaiwhakarato kua tautuhia
settings-section-chains = 3. Ngā mekameka kaiwhakarato
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Wāhanga: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } o { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = e wātea ana
settings-add-pending = whakakīia ngā āpure e hiahiatia ana i te tuatahi
# El selector de modelos y su estado.
settings-model-selector = Tauira Whisper
settings-model-pending = { $name }: tārewa te tikiake
settings-model-downloading-name = { $name }: e tikiake ana... { $percent } %
settings-model-ready = { $name }: kua rite ki te whakamahi
settings-model-delete = Tango tauira { $name }
settings-model-deleted = Kua tangohia te tauira { $name }
settings-model-delete-failed = Kāore i taea te tango te tauira: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Ngā tauira Whisper






settings-providers = Ngā kaiwhakarato
settings-provider = Kaiwhakarato
settings-identifier = Pūtohu
settings-name = Ingoa
settings-api-flavour = Reo ā-rohe API
settings-credential-kind = Momo taipitopito whakauru
settings-credential-env = Taurangi taiao
settings-credential-keyring = Mōkihi kī o te pūnaha
settings-credential-none = Kore (ratonga ā-rohe)
settings-credential-name = Ingoa o te taurangi, o te urunga rānei o te mōkihi kī
settings-credential-missing = Kei te ngaro te ingoa o te taipitopito whakauru.
settings-capabilities = Āheinga
settings-add-provider = Tāpiri kaiwhakarato
settings-edit = Whakatika
settings-remove = Tango
settings-remove-confirm = Tango te kaiwhakarato { $name }?
settings-cancel = Whakakore
settings-remove-yes = Āe, tango
settings-remove-no = Kāo
settings-move-up = Nuku ki runga
settings-move-down = Nuku ki raro
settings-add-to-chain = Tāpiri ki te mekameka
settings-no-chain = Kāore he mekameka: kāore anō tētahi e mahi ana i a ia
settings-ready = Rite
settings-unavailable = Kāore i te wātea: { $reason }
settings-status = Tūnga o ngā tautuhinga
settings-saved = Kua tiakina ngā tautuhinga.
settings-provider-saved = Kua tiakina te kaiwhakarato.
settings-provider-removed = Kua tangohia te kaiwhakarato.
settings-done = Kua oti.
# ── Componentes locales ────────────────────
settings-local-components = Ngā wāhanga ā-rohe
settings-local-intro = Ka tikiake katoa ngā mea o tēnei whārangi ki tō ake kōpaki. Kāore he mea e tāuta ana ki te pūnaha.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = E hiahiatia ana a FFmpeg hei tukatuka oro me te ataata. Ki te kore, kāore e taea e te taupānga te tuhi kupu mai i ngā kōnae ataata.
settings-ffmpeg-install = Tirohia, tāutahia rānei a FFmpeg
settings-ffmpeg-installed = Kua tāuta ki { $path }
settings-ffmpeg-missing = Kāore i kitea
settings-ffmpeg-downloading = E tikiake ana...
settings-ffmpeg-progress = E tikiake ana: { $percent } %
settings-ffmpeg-unpacking = E wetewete ana...
settings-whisper-engine = Pūrere Whisper
settings-whisper-help = Kaore i te whakauruhia te miihini. Tikiake me te paatene i raro nei, whakauruhia ranei whisper.cpp ma te ringaringa mai i https://github.com/ggml-org/whisper.cpp. Ka kitea e te tono komuhumuhu-cli anake: i runga i te PATH, i te taha o te tono, i te waahi ranei kua oti te whirihora.
settings-whisper-download = Tirohia, tikiake ranei whisper.cpp
settings-models = Ngā tauira GGML
settings-model-download = Tikiake
settings-model-cached = Kei te keteroki
settings-model-downloading = E tikiake ana...
settings-tree-announce = Nga waahanga rakau: { $section }
settings-tree-focus-failed = Kāore i taea te nuku te arotahi ki te rākau wāhanga.
settings-method-title = Me pehea te whakauru
settings-method-ask = Kōwhiria te tikanga tāuta:
settings-method-download = Tikina tika
settings-method-install = Tāuta
settings-method-none = Kaore he taputapu kua whakauruhia e mohio ki te mahi i tenei.
settings-method-failed = Kaore i taea e { $method } te whakauru: { $reason }. I whakamatauria: { $command }
settings-path-added = Kōpaki tāpiri ki te PATH: { $path } ({ $before } -> { $after } tāurunga).
settings-path-already = Ko te kōpaki { $path } kei runga kē i te PATH ({ $before } tāurunga).
settings-path-restart = Waitohu ki waho ka hoki mai kia kite ai nga papatono kua tuwhera.
settings-path-failed = Kāore i taea te tāpiri { $path } ki te PATH: { $reason }
settings-model-no-engine = Ka noho nga tauira ki te kōpaki tauira o te miihini whisper.cpp, no reira ko te miihini te tuatahi: whakamahia te paatene kei runga.
settings-discovery-started = Te kite i nga kaha tauira...
settings-discovery-done = { $models } tauira, { $confirmed } me te kaha whakapumau.
settings-discovery-failed = I tiakina te kaiwhakarato, engari kaore i kitea ona kaha: { $reason }
settings-discovery-no-key = Kua tiakina te kaiwhakarato. Karekau he matua hei kimi i ona kaha.
settings-chain-title = Tauira mekameka ma te pukenga
settings-chain-capability = Pukenga
settings-chain-capability-name = Pūkenga mekameka
settings-chain-add = Tāpirihia he tauira ki te mekameka { $capability }
settings-chain-add-empty = Karekau he tauira i kitea mo tenei pukenga. Whirihorahia he kaiwhakarato ki Ctrl+1.
settings-chain-empty = Kaore ano he tauira i roto i te mekameka { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Nuku { $model } o { $provider } ki runga, { $position } matua
settings-chain-down = Nuku { $model } o { $provider } ki raro, { $position } matua
settings-chain-remove = Tangohia te { $model } o { $provider } mai i te mekameka
settings-chain-capability-changed = Pukenga: { $capability }
settings-chain-model-added = { $model } kua taapiri atu ki te mekameka { $capability }
settings-chain-model-removed = { $model } i tangohia mai i te mekameka
settings-chain-default-model = t
settings-provider-added-cleared = Kaiwhakarato { $id } kua taapiri. Kua whakakorehia te puka.
settings-chain-list-name = Nga tauira kei roto i te mekameka { $capability }.
settings-chain-row-accessible = Tauira { $model }, kaiwhakarato { $provider }, kaupapa matua { $position }
settings-saved-reloaded = Whakaorangia. Kei te whakamahi kē te ratonga i te whirihoranga hou (whakaarohanga { $revision }).
settings-saved-without-service = Whakaorangia. Kaore te ratonga e rere ana; ka whakamahia tenei whirihoranga ina timata ana.
settings-saved-not-applied = I tiakina, engari kaore i whakamahia e te ratonga: { $reason }
settings-chain-add-complete = Ko nga tauira katoa kua kitea ka taea tenei kei roto i te mekameka. Tangohia tetahi hei huri.
transcribe-dialog-title = Tuhia te pāpāho
transcribe-dialog-language = Te reo ororongo
transcribe-action = Tuhia
cancel = Whakakore
settings-api-key-add = Add key
settings-api-key-manage = Manage key
settings-api-key-create = Create
settings-api-key-replace = Replace
settings-api-key-close = Close
settings-api-key-dialog-title = API key
settings-api-key-target-env = The environment variable { $name } will be created
settings-api-key-target-store = It will be saved in the system store as { $name }
settings-api-key-present = There is already a key in { $where }
settings-api-key-absent = There is no key in { $where }
settings-api-key-needs-name = Give the credential a name first
settings-api-key-deleted = Key deleted
settings-api-key-restart = Tīmataria anō te ratonga kia kite ai
settings-api-key-not-needed = Karekau tenei kaiwhakarato e whakamahi ana i te taviri
