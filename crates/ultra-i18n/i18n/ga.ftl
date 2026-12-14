# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Irish (ga).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/two/few/many/other, las cinco formas del irlandés. El dual (2) y el
# «many» (7-10) vuelven al singular, y solo de 3 a 6 va el plural: «1 líne», «2 líne», «3 línte»,
# «7 líne». La rama por defecto cubre de 11 en adelante, también en singular.
# Nota: con la comprobación de esta aplicación solo puedo ver 1, 3 y 1234 en ejecución, así que
# las ramas [two] y [many] están escritas con criterio pero no vistas funcionar.

app-name = Ultra Captions
app-description = Eagarthóir fotheideal inrochtana a chomhcheanglaíonn trascríobh uathoibríoch le Whisper áitiúil agus socruithe ama ón méarchlár. Cuid de theaghlach Ultra de bhogearra inrochtana.

status-ready = Réidh.
status-loaded = Luchtaithe: { $file }
status-mark-start = Tús marcáilte ag { $time }.
status-mark-snapped = Bogadh an gearradh chuig an bhfocal is gaire: { $time }
status-mark-snapped-start = Tosaigh marcáilte ag { $time } (imeall focal)
status-mark-snapped-end = Críoch marcáilte ag { $time } (imeall focal)
status-word-no-fallback = Níl aon rogha sheachtrach ag tras-scríobh ar leibhéal focal. Mura bhfuil Groq ar fáil, déanfar tras-scríobh gan amanna focal.
status-mark-end = Deireadh marcáilte ag { $time }.
status-transcribing = Trascríobh - d'fhéadfadh go dtógfaidh sé seo tamall le comhaid níos faide ...
status-transcription-failed = Theip ar an trascríobh: { $error }

status-transcription-done = { $count ->
    [one] Trascríobh críochnaithe: { $count_text } líne. Seiceáil na hamanna agus coigeartaigh más gá.
    [two] Trascríobh críochnaithe: { $count_text } líne. Seiceáil na hamanna agus coigeartaigh más gá.
    [few] Trascríobh críochnaithe: { $count_text } línte. Seiceáil na hamanna agus coigeartaigh más gá.
    [many] Trascríobh críochnaithe: { $count_text } líne. Seiceáil na hamanna agus coigeartaigh más gá.
   *[other] Trascríobh críochnaithe: { $count_text } líne. Seiceáil na hamanna agus coigeartaigh más gá.
}

status-imported = { $count ->
    [one] { $count_text } líne iompórtáilte ó { $file }.
    [two] { $count_text } líne iompórtáilte ó { $file }.
    [few] { $count_text } línte iompórtáilte ó { $file }.
    [many] { $count_text } líne iompórtáilte ó { $file }.
   *[other] { $count_text } líne iompórtáilte ó { $file }.
}

status-exported = { $count ->
    [one] { $count_text } líne easpórtáilte chuig { $file }.
    [two] { $count_text } líne easpórtáilte chuig { $file }.
    [few] { $count_text } línte easpórtáilte chuig { $file }.
    [many] { $count_text } líne easpórtáilte chuig { $file }.
   *[other] { $count_text } líne easpórtáilte chuig { $file }.
}

status-exported-without-words = Ní shábháiltear marcanna ar leibhéal na bhfocal san fhormáid { $format }.



error-whisper-not-found = Níor aimsíodh Whisper. Suiteáil é le: pip install openai-whisper (teastaíonn Python + ffmpeg).
error-whisper-start = Níorbh fhéidir próiseas Whisper a thosú.
error-whisper-no-output = Chríochnaigh Whisper ach níor chruthaigh sé aon chomhad .srt.
error-open-media = Níorbh fhéidir an comhad a oscailt: { $error }

toolbar-open-media = Oscail meán...
toolbar-open-media-help = Oscail comhad meáin
toolbar-transcribe = Meáin a thrascríobh
toolbar-transcribe-help = Trascríobh an comhad meán
toolbar-import-subtitles = Iompórtáil fotheidil
toolbar-import-subtitles-help = Iompórtáil comhad fotheideal
toolbar-export-subtitles = Easpórtáil fotheidil
toolbar-export-subtitles-help = Easpórtáil na fotheidil go comhad
toolbar-new-line = Líne nua (Ctrl+N)
toolbar-new-line-help = Cuir líne fotheideil nua leis
toolbar-delete-line = Scrios an líne
toolbar-delete-line-help = Scrios an líne fotheideil roghnaithe

list-captions = Línte fotheideal
column-start = Tús
column-end = Deireadh
column-text = Téacs

caption-row-label = { $number } de { $total }: { $start } go { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Líne folamh
list-line-shortened = { $text }…

words-show = Taispeáin focail
words-hide = Folaigh focail
words-count = focail { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Focail na líne { $number }: { $words }
words-hidden = Focail i bhfolach
words-none = Níl focail ar bith ag an líne seo.

frame-label = Fráma físe
frame-label-state = { $label }: { $state }
frame-previous = An fráma roimhe
frame-next = An chéad fhráma eile
frame-position = Fráma { $number }, ag { $time }
frame-playing = Tá an físeán ag imirt
frame-paused = Tá an físeán ar sos ag { $time }

timeline-label = Seasamh athsheinm
timeline-position = { $position } de { $duration }
timeline-position-only = Seasamh { $position }

frame-describe = Déan cur síos ar an bhfráma
frame-description = Fráma ag { $time }: { $description }
frame-no-vision = Níl aon soláthraí físe cumraithe.
status-describing = Ag cur síos ar an bhfráma...

detail-selected-line = Líne roghnaithe
detail-text-label = Téacs:
detail-text-help = Téacs fotheideal na líne roghnaithe
detail-start-label = Tús:
detail-end-label = Deireadh:

mark-start = Marcáil an tús ag an suíomh reatha ( [ )
mark-start-help = Marcáil am an tosaithe ag an suíomh athsheinm reatha
mark-end = Marcáil an deireadh ag an suíomh reatha ( ] )
mark-end-help = Marcáil am an deiridh ag an suíomh athsheinm reatha

play-pause = Seinn / Sos (Spás)
play-pause-help = Seinn nó cuir ar sos
playback-position = Suíomh athsheinm

dialog-filter-media = Comhaid mheáin
dialog-filter-subtitles = Comhaid fotheideal
dialog-filter-all = Gach comhad
dialog-format = Formáid
dialog-save-as = Sábháil mar { $format }

about = Maidir le
about-window-title = Maidir le Ultra Captions
about-close = Dún fuinneog Maidir le
close = Dún
about-created-by = Cruthaithe ag Demir Ajvazi
about-version = Leagan 0.1 (creatlach luath)
about-description = Eagarthóir fotheideal inrochtana: trascríobh uathoibríoch le Whisper agus socruithe ama ón méarchlár. Cuid de theaghlach Ultra de bhogearraí inrochtana.
about-copyright = © 2026 Demir Ajvazi
about-license = Ceadúnas: GPL-3.0

language-announce = Teanga: { $language }
language-switch = Athraigh an comhéadan go { $language }
status-label = Stádas

support-title = Conas tacú leis an tionscadal seo
support-open-kofi = Oscail Ko-fi
support-open-sponsors = Oscail GitHub Sponsors
support-copy-account = Cóipeáil uimhir an chuntais bhainc
support-intro = Tá { $app } saor in aisce agus fanfaidh sé amhlaidh. Má chabhraíonn sé leat agus más mian leat tacú leis an bhforbairt, tá trí bhealach ann. Téann do thacaíocht chuig teaghlach iomlán Ultra, ní hamháin an clár seo.
support-kofi = 1. LE CÁRTA AR KO-FI (níl cuntas ag teastáil — an ceann is éasca)
    https://ko-fi.com/ultracreativesuite
    Brúigh Oscail Ko-fi, cuir isteach méid, brúigh Donate agus íoc le do chárta (Visa nó Mastercard, creidmheas nó dochair) nó le PayPal. Níl cuntas ag teastáil.
support-sponsors = 2. GITHUB SPONSORS (míosúil nó uair amháin)
    https://github.com/sponsors/demirajvazi10-max
    Dóibh siúd a bhfuil cuntas GitHub acu (nó ar mian leo ceann a chruthú — tá sé saor in aisce). Íoctar le cárta rialta, gan PayPal. Brúigh Oscail GitHub Sponsors, sínigh isteach, roghnaigh méid míosúil nó íocaíocht aonuaire, cuir isteach sonraí an chárta agus deimhnigh (féadfaidh do bhanc deimhniú a iarraidh ina aip nó le cód SMS). Is féidir an tacaíocht mhíosúil a stopadh am ar bith i socruithe GitHub (Settings > Billing and licensing).
support-bank = 3. AISTRIÚ BANCA ÓN SEIRBIA
    Faighteoir: Demir Ajvazi
    Cuntas: 265-0000006185877-28
    Banc: Raiffeisen banka
    Cuspóir: Donation for Ultra apps
    Le haghaidh aistrithe baile; is minic a chosnaíonn aistrithe idirnáisiúnta (SWIFT) níos mó i dtáillí ná mar is fiú síntiús beag, mar sin ó thar lear is fearr Ko-fi.
support-thanks = Is féidir leat cabhrú saor in aisce freisin: inis do dhaoine eile faoin gclár, tuairiscigh fadhbanna nó tabhair réalta don tionscadal ar GitHub. Go raibh maith agat!
status-account-copied = Cóipeáladh uimhir an chuntais: { $account }

settings-title = Soláthraithe AI
settings-base-url = URL bonn
settings-api-key = Eochair API
settings-test-connection = Tástáil an naisc
settings-testing = An nasc á thástáil...
settings-test-done = Críochnaithe
settings-test-failed = Theip air
settings-connection-ok = D'éirigh leis an nasc. Múnlaí ar fáil: { $count }
settings-connection-error = Earráid: { $reason }
settings-api-key-from-env = Ag úsáid an athróg chomhshaoil { $name }
settings-api-key-save = Sábháil i bhfáinne eochracha an chórais
settings-api-key-forget = Bain de fháinne eochracha an chórais
settings-api-key-stored = Sábháilte i bhfáinne eochracha an chórais
settings-model = Múnla
settings-provider-local-whisper = Whisper áitiúil (níl eochair ag teastáil)
settings-save = Sábháil na socruithe
settings-hint = Fág an seoladh folamh chun Whisper áitiúil a úsáid.
status-settings-saved = Socruithe sábháilte.
status-line-count = { $count ->
    [one] { $count_text } líne fotheideil
    [two] { $count_text } líne fotheideil
    [few] { $count_text } línte fotheideil
    [many] { $count_text } líne fotheideil
   *[other] { $count_text } líne fotheideil
}
error-missing-key = Teastaíonn eochair API ó sholáthraí cianda.
error-settings = Níorbh fhéidir na socruithe a shábháil: { $error }
error-no-media = Níl aon chomhad meáin oscailte.

media-info = Eolas meáin do { $file }
media-duration = Fad: { $duration }
media-no-duration = Fad: anaithnid
media-audio = Fuaim: { $channels } cainéal ag { $rate } Hz
media-no-audio = Níl aon rian fuaime
media-has-video = Rian físe: ann
media-no-video = Rian físe: as láthair

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Cuir soláthraí leis
settings-section-providers = 2. Soláthraithe cumraithe
settings-section-chains = 3. Slabhraí soláthraithe
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Roinn: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } as { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ar fáil
settings-add-pending = líon isteach na réimsí éigeantacha ar dtús
# El selector de modelos y su estado.
settings-model-selector = Múnla Whisper
settings-model-pending = { $name }: ag fanacht le híoslódáil
settings-model-downloading-name = { $name }: á íoslódáil... { $percent } %
settings-model-ready = { $name }: réidh le húsáid
settings-model-delete = Bain an múnla { $name }
settings-model-deleted = Múnla { $name } bainte
settings-model-delete-failed = Níorbh fhéidir an múnla a bhaint: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Múnlaí Whisper






settings-providers = Soláthraithe
settings-provider = Soláthraí
settings-identifier = Aitheantóir
settings-name = Ainm
settings-api-flavour = Canúint API
settings-credential-kind = Cineál dintiúir
settings-credential-env = Athróg timpeallachta
settings-credential-keyring = Fáinne eochracha an chórais
settings-credential-none = Ceann ar bith (seirbhís áitiúil)
settings-credential-name = Ainm na hathróige nó iontrála na fáinne eochracha
settings-credential-missing = Tá ainm an dintiúir ar iarraidh.
settings-capabilities = Cumais
settings-add-provider = Cuir soláthraí leis
settings-edit = Cuir in eagar
settings-remove = Bain
settings-remove-confirm = Bain an soláthraí { $name }?
settings-cancel = Cealaigh
settings-remove-yes = Tá, bain
settings-remove-no = Níl
settings-move-up = Bog suas
settings-move-down = Bog síos
settings-add-to-chain = Cuir leis an slabhra
settings-no-chain = Gan slabhra: ní thugann aon duine fós é
settings-ready = Réidh
settings-unavailable = Níl sé ar fáil: { $reason }
settings-status = Staid na socruithe
settings-saved = Socruithe sábháilte.
settings-provider-saved = Soláthraí sábháilte.
settings-provider-removed = Soláthraí bainte.
settings-done = Déanta.
# ── Componentes locales ────────────────────
settings-local-components = Comhpháirteanna áitiúla
settings-local-intro = Déantar gach rud ar an leathanach seo a íoslódáil i do fhillteán féin. Ní shuiteáiltear aon rud sa chóras.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Tá FFmpeg de dhíth chun fuaim agus físeán a phróiseáil. Gan é, ní féidir leis an bhfeidhmchlár comhaid físeáin a thrascríobh.
settings-ffmpeg-install = Seiceáil nó suiteáil FFmpeg
settings-ffmpeg-installed = Suiteáilte i { $path }
settings-ffmpeg-missing = Ní bhfuarthas
settings-ffmpeg-downloading = Á íoslódáil...
settings-ffmpeg-progress = Á íoslódáil: { $percent } %
settings-ffmpeg-unpacking = Á dhíphacáil...
settings-whisper-engine = Inneall Whisper
settings-whisper-path = Conair chuig an inrite
settings-whisper-browse = Brabhsáil...
settings-whisper-help = Níl an t-inneall san áireamh. Suiteáil whisper.cpp ó phacáiste do dháileacháin nó óna leathanach eisiúintí, agus roghnaigh an t-inrite anseo.
settings-models = Samhlacha GGML
settings-model-download = Íoslódáil
settings-model-cached = Sa taisce
settings-model-downloading = Á íoslódáil...
settings-discovery-started = Cumais mhúnla á bhfionnadh...
settings-discovery-done = Samhlacha { $models }, { $confirmed } le cumas deimhnithe.
settings-discovery-failed = Shábháil an soláthraí, ach níorbh fhéidir a chumais a fháil amach: { $reason }
settings-discovery-no-key = Soláthraí sábháilte. Níl aon eochair chun a chumais a fháil amach le.
settings-chain-title = Slabhra samhail de réir scile
settings-chain-capability = Scil
settings-chain-capability-name = Scil slabhra
settings-chain-add = Cuir múnla leis an slabhra { $capability }
settings-chain-add-empty = Níor aimsíodh aon mhúnlaí don scil seo. Cumraigh soláthraí in Ctrl+1.
settings-chain-empty = Níl aon mhúnla sa slabhra { $capability } fós.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Bog { $model } de { $provider } suas, tosaíocht { $position }
settings-chain-down = Bog { $model } de { $provider } síos, tosaíocht { $position }
settings-chain-remove = Bain { $model } de { $provider } den slabhra
settings-chain-capability-changed = Scil: { $capability }
settings-chain-model-added = { $model } curtha leis an slabhra { $capability }
settings-chain-model-removed = { $model } bhaint as an slabhra
settings-chain-default-model = s
settings-provider-added-cleared = Cuireadh an soláthraí { $id } leis. Glanadh an fhoirm.
settings-chain-list-name = Múnlaí sa slabhra { $capability }
settings-chain-row-accessible = Múnla { $model }, soláthraí { $provider }, tosaíocht { $position }
settings-saved-reloaded = Shábháil. Tá an chumraíocht nua in úsáid ag an tseirbhís cheana féin (athbhreithniú { $revision }).
settings-saved-without-service = Shábháil. Níl an tseirbhís ar siúl; úsáidfidh sé an chumraíocht seo nuair a thosaíonn sé.
settings-saved-not-applied = Sábháilte, ach níor chuir an tseirbhís i bhfeidhm é: { $reason }
settings-chain-add-complete = Tá gach múnla a fuarthas amach is féidir é seo a dhéanamh sa slabhra cheana féin. Bain ceann amháin chun é a athrú.
transcribe-dialog-title = Trascríobh na meáin
transcribe-dialog-language = Teanga fuaime
transcribe-action = Trascríobh
cancel = Cealaigh
settings-api-key-add = Cuir eochair leis
settings-api-key-manage = Bainistigh eochair
settings-api-key-create = Cruthaigh
settings-api-key-replace = Ionadaigh
settings-api-key-close = Dún
settings-api-key-dialog-title = Eochair API
settings-api-key-target-env = Cruthófar an athróg timpeallachta { $name }
settings-api-key-target-store = Déanfar é a shábháil i stór an chórais mar { $name }
settings-api-key-present = Tá eochair i { $where } cheana féin
settings-api-key-absent = Níl aon eochair i { $where }
settings-api-key-needs-name = Tabhair an t-ainm ar dtús
settings-api-key-deleted = Scriosadh an eochair
settings-api-key-restart = Atosaigh an tseirbhís ionas go bhfeiceann sé é
settings-api-key-not-needed = Ní úsáideann an soláthraí seo eochair
