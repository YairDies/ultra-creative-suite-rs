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
status-mark-end = Deireadh marcáilte ag { $time }.
status-transcribing = Tá trascríobh á dhéanamh le Whisper — i gcás comhad fada is féidir leis a bheith ina ghlac…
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

error-whisper-not-found = Níor aimsíodh Whisper. Suiteáil é le: pip install openai-whisper (teastaíonn Python + ffmpeg).
error-whisper-start = Níorbh fhéidir próiseas Whisper a thosú.
error-whisper-no-output = Chríochnaigh Whisper ach níor chruthaigh sé aon chomhad .srt.
error-open-media = Níorbh fhéidir an comhad a oscailt: { $error }

toolbar-open-media = Oscail meán...
toolbar-open-media-help = Oscail comhad meáin
toolbar-transcribe = Trascríobh le Whisper
toolbar-transcribe-help = Trascríobh meán le Whisper
toolbar-import-srt = Iompórtáil .srt
toolbar-import-srt-help = Iompórtáil comhad SRT
toolbar-export-srt = Easpórtáil .srt
toolbar-export-srt-help = Easpórtáil comhad SRT
toolbar-new-line = Líne nua (Ctrl+N)
toolbar-new-line-help = Cuir líne fotheideil nua leis
toolbar-delete-line = Scrios an líne
toolbar-delete-line-help = Scrios an líne fotheideil roghnaithe

list-captions = Línte fotheideal
column-start = Tús
column-end = Deireadh
column-text = Téacs

caption-row-label = ó { $start } go { $end }: { $text }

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
dialog-filter-srt = Fotheidil SubRip
dialog-filter-all = Gach comhad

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
# PENDIENTE DE TRADUCIR. Estas claves están en inglés a propósito: el traductor
# recurre al inglés cuando falta una clave, y la prueba de paridad exige que todos
# los idiomas tengan las mismas. Se traducen por tandas.
settings-providers = Providers
settings-provider = Provider
settings-identifier = Identifier
settings-name = Name
settings-api-flavour = API dialect
settings-credential-kind = Credential type
settings-credential-env = Environment variable
settings-credential-keyring = System keyring
settings-credential-none = None (local service)
settings-credential-name = Variable or keyring entry name
settings-credential-missing = The credential name is missing.
settings-capabilities = Capabilities
settings-add-provider = Add provider
settings-edit = Edit
settings-remove = Remove
settings-move-up = Move up
settings-move-down = Move down
settings-add-to-chain = Add to chain
settings-no-chain = No chain: nobody serves it yet
settings-ready = Ready
settings-unavailable = Not available: { $reason }
settings-status = Configuration status
settings-saved = Configuration saved.
settings-provider-saved = Provider saved.
settings-provider-removed = Provider removed.
settings-done = Done.