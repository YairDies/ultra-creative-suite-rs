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



error-whisper-not-found = Kāore i kitea a Whisper. Whakaurua mā: pip install openai-whisper (me whai Python + ffmpeg).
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
frame-no-vision = Kaore he kaiwhakarato tirohanga i whirihora.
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

about = Mō te papatono
about-window-title = Mō Ultra Captions
about-close = Katia te matapihi Mō te papatono
close = Katia
about-created-by = I hangaia e Demir Ajvazi
about-version = Putanga 0.1 (tātainga tīmatanga)
about-description = He ētita hauraro wātea: tuhi aunoa ki Whisper me te whakarite wā mā te papapātuhi. He wāhanga o te whānau Ultra o ngā papatono wātea.
about-copyright = © 2026 Demir Ajvazi
about-license = Raihana: GPL-3.0

language-announce = Reo: { $language }
language-switch = Hurihia te atanga ki { $language }
status-label = Tūnga

support-title = Me pēhea te tautoko i tēnei kaupapa
support-open-kofi = Huaki Ko-fi
support-open-sponsors = Huaki GitHub Sponsors
support-copy-account = Tāruatia te nama pūkete pēke
support-intro = He kore utu a { $app } ā ka noho tonu. Mēnā he āwhina ki a koe ā e hiahia ana koe ki te tautoko i te whanaketanga, e toru ngā huarahi. Ka haere tō tautoko ki te whānau Ultra katoa, ehara i te papatono nei anake.
support-kofi = 1. KI TE KĀRI I KO-FI (kāore he pūkete — te mea ngāwari rawa)
    https://ko-fi.com/ultracreativesuite
    Pēhia Huaki Ko-fi, tuhia he moni, pēhia Donate, ā utua ki tō kāri (Visa, Mastercard rānei, whiwhinga, nama rānei) mā PayPal rānei. Kāore he pūkete.
support-sponsors = 2. GITHUB SPONSORS (ia marama, kotahi wā rānei)
    https://github.com/sponsors/demirajvazi10-max
    Mā te hunga whai pūkete GitHub (e hiahia ana rānei ki te hanga — he kore utu). Ka utua ki te kāri noa, kāore he PayPal. Pēhia Huaki GitHub Sponsors, takiuru, kōwhiria he moni ia marama, kotahi utunga rānei, tuhia ngā taipitopito kāri, ā whakaūngia (tērā pea ka tono tō pēke kia whakaūngia i tana taupānga, mā te waehere SMS rānei). Ka taea te whakamutu te tautoko ia marama i ngā tautuhinga GitHub (Settings > Billing and licensing).
support-bank = 3. WHAKAWHITI PĒKE MAI I SERBIA
    Kaiwhiwhi: Demir Ajvazi
    Pūkete: 265-0000006185877-28
    Pēke: Raiffeisen banka
    Take: Donation for Ultra apps
    Mō ngā whakawhiti ā-rohe; he nui ake ngā utu o ngā whakawhiti ā-ao (SWIFT) i te uara o tētahi koha iti, nō reira mā Ko-fi te huarahi pai mai i tāwāhi.
support-thanks = Ka taea hoki te āwhina kore utu: kōrerohia te papatono ki ētahi atu, pānuitia ngā raru, hoatu rānei he whetū ki te kaupapa i GitHub. Ngā mihi!
status-account-copied = Kua tāruatia te nama pūkete: { $account }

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
settings-whisper-path = Ara ki te kōnae whakahaere
settings-whisper-browse = Tirotiro...
settings-whisper-help = Kāore te pūrere i te whakauru. Tāutahia a whisper.cpp mai i te pōkai o tō tuari, mai i tana whārangi tuku rānei, kātahi ka kōwhiri i te kōnae whakahaere ki konei.
settings-models = Ngā tauira GGML
settings-model-download = Tikiake
settings-model-cached = Kei te keteroki
settings-model-downloading = E tikiake ana...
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
