# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Filipino (fil).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El filipino no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = Isang naa-access na editor ng subtitle na pinagsasama ang awtomatikong transkripsyon gamit ang lokal na Whisper at ang pagtatakda ng oras mula sa keyboard. Bahagi ng pamilyang Ultra ng naa-access na software.

status-ready = Handa na.
status-loaded = Naikarga: { $file }
status-mark-start = Minarkahan ang simula sa { $time }.
status-mark-snapped = Inilipat ang hiwa sa pinakamalapit na salita: { $time }
status-mark-snapped-start = Magsimulang minarkahan sa { $time } (word edge)
status-mark-snapped-end = Ang pagtatapos ay minarkahan sa { $time } (word edge)
status-word-no-fallback = Walang panlabas na reserba ang transkripsyon sa antas ng salita. Kung hindi available ang Groq, gagamitin ang transkripsyon na walang oras ng mga salita.
status-mark-end = Minarkahan ang wakas sa { $time }.
status-transcribing = Pag-transcribe — maaari itong magtagal para sa mas mahabang file...
status-transcription-failed = Nabigo ang transkripsyon: { $error }

status-transcription-done = { $count ->
    [one] Tapos na ang transkripsyon: { $count_text } linya. Suriin ang mga oras at itama kung kailangan.
   *[other] Tapos na ang transkripsyon: { $count_text } linya. Suriin ang mga oras at itama kung kailangan.
}

status-imported = { $count ->
    [one] { $count_text } linya ang na-import mula sa { $file }.
   *[other] { $count_text } linya ang na-import mula sa { $file }.
}

status-exported = { $count ->
    [one] { $count_text } linya ang na-export sa { $file }.
   *[other] { $count_text } linya ang na-export sa { $file }.
}

status-exported-without-words = Ang mga marka sa antas ng salita ay hindi nai-save sa format na { $format }.



error-whisper-not-found = Hindi natagpuan ang Whisper. I-install ito gamit ang: pip install openai-whisper (kailangan ang Python at ffmpeg).
error-whisper-start = Hindi masimulan ang proseso ng Whisper.
error-whisper-no-output = Natapos ang Whisper, ngunit walang .srt file na nagawa.
error-open-media = Hindi mabuksan ang file: { $error }

toolbar-open-media = Buksan ang media...
toolbar-open-media-help = Buksan ang media file
toolbar-transcribe = I-transcribe ang media
toolbar-transcribe-help = I-transcribe ang media file
toolbar-import-subtitles = Mag-import ng mga subtitle
toolbar-import-subtitles-help = Mag-import ng subtitle na file
toolbar-export-subtitles = I-export ang mga subtitle
toolbar-export-subtitles-help = I-export ang mga subtitle sa isang file
toolbar-new-line = Bagong linya (Ctrl+N)
toolbar-new-line-help = Magdagdag ng bagong linya ng subtitle
toolbar-delete-line = Burahin ang linya
toolbar-delete-line-help = Burahin ang napiling linya ng subtitle

list-captions = Mga linya ng subtitle
column-start = Simula
column-end = Wakas
column-text = Teksto

caption-row-label = { $number } ng { $total }: { $start } hanggang { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Walang laman na linya
list-line-shortened = { $text }…

words-show = Ipakita ang mga salita
words-hide = Itago ang mga salita
words-count = { $count } salita
words-line = { $text } ({ $start }–{ $end })
words-announce = Mga salita ng linya { $number }: { $words }
words-hidden = Mga salitang nakatago
words-none = Walang salita ang linyang ito.

frame-label = Frame ng video
frame-label-state = { $label }: { $state }
frame-previous = Nakaraang frame
frame-next = Susunod na frame
frame-position = Frame { $number }, { $time }
frame-playing = Nagpe-play ang video
frame-paused = Naka-pause ang video sa { $time }

timeline-label = Posisyon ng playback
timeline-position = { $position } ng { $duration }
timeline-position-only = Posisyon { $position }

frame-describe = Ilarawan ang frame
frame-description = Frame sa { $time }: { $description }
frame-no-vision = Walang vision provider ang naka-configure.
status-describing = Inilalarawan ang frame...

detail-selected-line = Napiling linya
detail-text-label = Teksto:
detail-text-help = Teksto ng subtitle ng napiling linya
detail-start-label = Simula:
detail-end-label = Wakas:

mark-start = Markahan ang simula sa kasalukuyang posisyon ( [ )
mark-start-help = Markahan ang oras ng simula sa kasalukuyang posisyon ng pag-play
mark-end = Markahan ang wakas sa kasalukuyang posisyon ( ] )
mark-end-help = Markahan ang oras ng wakas sa kasalukuyang posisyon ng pag-play

play-pause = I-play / I-pause (Space)
play-pause-help = I-play o i-pause
playback-position = Posisyon ng pag-play

dialog-filter-media = Mga media file
dialog-filter-subtitles = Mga subtitle na file
dialog-filter-all = Lahat ng file
dialog-format = Format
dialog-save-as = I-save bilang { $format }

about = Tungkol
about-window-title = Tungkol sa Ultra Captions
about-close = Isara ang bintana ng Tungkol
close = Isara
about-created-by = Ginawa ni Demir Ajvazi
about-version = Bersyon 0.1 (maagang balangkas)
about-description = Isang naa-access na editor ng subtitle: awtomatikong transkripsyon gamit ang Whisper at pagtatakda ng oras mula sa keyboard. Bahagi ng pamilyang Ultra ng mga naa-access na programa.
about-copyright = © 2026 Demir Ajvazi
about-license = Lisensya: GPL-3.0

language-announce = Wika: { $language }
language-switch = Ilipat ang interface sa { $language }
status-label = Katayuan

support-title = Paano suportahan ang proyektong ito
support-open-kofi = Buksan ang Ko-fi
support-open-sponsors = Buksan ang GitHub Sponsors
support-copy-account = Kopyahin ang numero ng bank account
support-intro = Ang { $app } ay libre at mananatiling libre. Kung nakakatulong ito sa iyo at gusto mong suportahan ang pagpapaunlad, may tatlong paraan. Ang suporta mo ay napupunta sa buong pamilyang Ultra, hindi lamang sa programang ito.
support-kofi = 1. SA CARD SA KO-FI (hindi kailangan ng account — pinakamadali)
    https://ko-fi.com/ultracreativesuite
    Pindutin ang Buksan ang Ko-fi, maglagay ng halaga, pindutin ang Donate at magbayad gamit ang iyong card (Visa o Mastercard, credit o debit) o sa pamamagitan ng PayPal. Hindi kailangan ng account.
support-sponsors = 2. GITHUB SPONSORS (buwanan o isang beses)
    https://github.com/sponsors/demirajvazi10-max
    Para sa mga may GitHub account (o gustong gumawa — libre ito). Ang bayad ay sa ordinaryong card, hindi kailangan ang PayPal. Pindutin ang Buksan ang GitHub Sponsors, mag-sign in, pumili ng buwanang halaga o isang beses na bayad, ilagay ang detalye ng card at kumpirmahin (maaaring humiling ang iyong bangko ng kumpirmasyon sa app nito o sa SMS code). Ang buwanang suporta ay maaaring ihinto anumang oras sa mga setting ng GitHub (Settings > Billing and licensing).
support-bank = 3. BANK TRANSFER MULA SERBIA
    Tatanggap: Demir Ajvazi
    Account: 265-0000006185877-28
    Bangko: Raiffeisen banka
    Layunin: Donation for Ultra apps
    Para sa mga lokal na transfer; ang mga internasyonal (SWIFT) na transfer ay kadalasang mas malaki ang bayarin kaysa halaga ng maliit na donasyon, kaya mula sa ibang bansa ang Ko-fi ang mas mabuting pagpipilian.
support-thanks = Makakatulong ka rin nang libre: sabihin sa iba ang tungkol sa programa, iulat ang mga problema o bigyan ng bituin ang proyekto sa GitHub. Salamat!
status-account-copied = Nakopya ang numero ng account: { $account }

settings-title = Mga provider ng AI
settings-base-url = Batayang URL
settings-api-key = Susi ng API
settings-test-connection = Subukan ang koneksyon
settings-testing = Sinusubukan ang koneksyon...
settings-test-done = Tapos na
settings-test-failed = Nabigo
settings-connection-ok = Matagumpay ang koneksyon. Mga modelong available: { $count }
settings-connection-error = Error: { $reason }
settings-api-key-from-env = Ginagamit ang environment variable na { $name }
settings-api-key-save = I-save sa keyring ng system
settings-api-key-forget = Alisin mula sa keyring ng system
settings-api-key-stored = Na-save sa keyring ng system
settings-model = Modelo
settings-provider-local-whisper = Lokal na Whisper (hindi kailangan ng key)
settings-save = I-save ang mga setting
settings-hint = Iwanang blangko ang address para gamitin ang lokal na Whisper.
status-settings-saved = Nai-save ang mga setting.
status-line-count = { $count ->
    [one] { $count_text } linya ng subtitle
   *[other] { $count_text } linya ng subtitle
}
error-missing-key = Ang malayong provider ay nangangailangan ng API key.
error-settings = Hindi mai-save ang mga setting: { $error }
error-no-media = Walang nakabukas na media file.

media-info = Impormasyon ng media para sa { $file }
media-duration = Tagal: { $duration }
media-no-duration = Tagal: hindi alam
media-audio = Audio: { $channels } channel sa { $rate } Hz
media-no-audio = Walang audio track
media-has-video = Video track: mayroon
media-no-video = Video track: wala

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Magdagdag ng provider
settings-section-providers = 2. Mga naka-configure na provider
settings-section-chains = 3. Mga chain ng provider
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Seksyon: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } ng { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = magagamit
settings-add-pending = punan muna ang mga kinakailangang field
# El selector de modelos y su estado.
settings-model-selector = Modelong Whisper
settings-model-pending = { $name }: nakabinbin ang pag-download
settings-model-downloading-name = { $name }: dina-download... { $percent } %
settings-model-ready = { $name }: handa nang gamitin
settings-model-delete = Alisin ang modelong { $name }
settings-model-deleted = Naalis ang modelong { $name }
settings-model-delete-failed = Hindi naalis ang modelo: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Mga modelong Whisper






settings-providers = Mga provider
settings-provider = Provider
settings-identifier = Identifier
settings-name = Pangalan
settings-api-flavour = Dialect ng API
settings-credential-kind = Uri ng credential
settings-credential-env = Variable ng kapaligiran
settings-credential-keyring = Keyring ng system
settings-credential-none = Wala (lokal na serbisyo)
settings-credential-name = Pangalan ng variable o entry sa keyring
settings-credential-missing = Kulang ang pangalan ng credential.
settings-capabilities = Mga kakayahan
settings-add-provider = Magdagdag ng provider
settings-edit = I-edit
settings-remove = Alisin
settings-remove-confirm = Alisin ang provider na { $name }?
settings-cancel = Kanselahin
settings-remove-yes = Oo, alisin
settings-remove-no = Hindi
settings-move-up = Ilipat pataas
settings-move-down = Ilipat pababa
settings-add-to-chain = Idagdag sa chain
settings-no-chain = Walang chain: wala pang nagsisilbi nito
settings-ready = Handa
settings-unavailable = Hindi available: { $reason }
settings-status = Katayuan ng mga setting
settings-saved = Nai-save ang mga setting.
settings-provider-saved = Nai-save ang provider.
settings-provider-removed = Naalis ang provider.
settings-done = Tapos na.
# ── Componentes locales ────────────────────
settings-local-components = Mga lokal na component
settings-local-intro = Lahat ng nasa pahinang ito ay dina-download sa sarili mong folder. Walang ini-install sa system.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Kailangan ang FFmpeg para iproseso ang audio at video. Kung wala ito, hindi ma-transcribe ng application ang mga video file.
settings-ffmpeg-install = Suriin o i-install ang FFmpeg
settings-ffmpeg-installed = Naka-install sa { $path }
settings-ffmpeg-missing = Hindi natagpuan
settings-ffmpeg-downloading = Dina-download...
settings-ffmpeg-progress = Dina-download: { $percent } %
settings-ffmpeg-unpacking = Binubuksan...
settings-whisper-engine = Engine ng Whisper
settings-whisper-path = Landas papunta sa executable
settings-whisper-browse = Mag-browse...
settings-whisper-help = Hindi kasama ang engine. I-install ang whisper.cpp mula sa package ng iyong distribution o sa pahina ng mga release, at piliin dito ang executable.
settings-models = Mga modelong GGML
settings-model-download = I-download
settings-model-cached = Nasa cache
settings-model-downloading = Dina-download...
settings-discovery-started = Pagtuklas ng mga kakayahan ng modelo...
settings-discovery-done = Mga modelong { $models }, { $confirmed } na may kumpirmadong kakayahan.
settings-discovery-failed = Nai-save ang provider, ngunit hindi matuklasan ang mga kakayahan nito: { $reason }
settings-discovery-no-key = Na-save ang provider. Walang susi upang matuklasan ang mga kakayahan nito.
settings-chain-title = Magmodelo ng chain ayon sa kasanayan
settings-chain-capability = Kasanayan
settings-chain-capability-name = Kakayahan sa kadena
settings-chain-add = Magdagdag ng modelo sa { $capability } chain
settings-chain-add-empty = Walang natuklasang mga modelo para sa kasanayang ito. Mag-configure ng provider sa Ctrl+1.
settings-chain-empty = Wala pang modelo sa { $capability } chain.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Itaas ang { $model } ng { $provider }, priority { $position }
settings-chain-down = Ilipat ang { $model } ng { $provider } pababa, priority { $position }
settings-chain-remove = Alisin ang { $model } ng { $provider } mula sa chain
settings-chain-capability-changed = Kasanayan: { $capability }
settings-chain-model-added = Idinagdag ang { $model } sa { $capability } chain
settings-chain-model-removed = Inalis ang { $model } sa chain
settings-chain-default-model = d
settings-provider-added-cleared = Idinagdag ang provider na { $id }. Na-clear ang form.
settings-chain-list-name = Mga modelo sa { $capability } chain
settings-chain-row-accessible = Modelo { $model }, provider { $provider }, priyoridad { $position }
settings-saved-reloaded = Nai-save. Ginagamit na ng serbisyo ang bagong configuration (rebisyon { $revision }).
settings-saved-without-service = Nai-save. Ang serbisyo ay hindi tumatakbo; gagamitin nito ang pagsasaayos na ito kapag nagsimula ito.
settings-saved-not-applied = Nai-save, ngunit hindi ito inilapat ng serbisyo: { $reason }
settings-chain-add-complete = Ang bawat natuklasang modelo na maaaring gawin ito ay nasa kadena na. Alisin ang isa para baguhin ito.
transcribe-dialog-title = I-transcribe ang media
transcribe-dialog-language = Wika ng audio
transcribe-action = I-transcribe
cancel = Kanselahin
settings-api-key-add = Magdagdag ng susi
settings-api-key-manage = Pamahalaan ang susi
settings-api-key-create = Lumikha
settings-api-key-replace = Palitan
settings-api-key-close = Isara
settings-api-key-dialog-title = API key
settings-api-key-target-env = Gagawin ang environment variable na { $name }
settings-api-key-target-store = Ise-save ito sa system store bilang { $name }
settings-api-key-present = Mayroon nang susi sa { $where }
settings-api-key-absent = Walang susi sa { $where }
settings-api-key-needs-name = Bigyan muna ng pangalan ang kredensyal
settings-api-key-deleted = Tinanggal ang susi
settings-api-key-restart = I-restart ang serbisyo para makita nito
settings-api-key-not-needed = Ang provider na ito ay hindi gumagamit ng susi
