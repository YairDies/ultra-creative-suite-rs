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
status-mark-end = It-tmiem immarkat fil-{ $time }.
status-transcribing = Qed isir traskrizzjoni b'Whisper — għal fajls twal dan jista' jieħu ħin…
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

error-whisper-not-found = Whisper ma nstabx. Installah b': pip install openai-whisper (jeħtieġ Python u ffmpeg).
error-whisper-start = Ma setax jinbeda l-proċess ta' Whisper.
error-whisper-no-output = Whisper spiċċa, iżda ma nħoloqx fajl .srt.
error-open-media = Ma setax jinfetaħ il-fajl: { $error }

toolbar-open-media = Iftaħ midja...
toolbar-open-media-help = Iftaħ fajl tal-midja
toolbar-transcribe = Traskrivi b'Whisper
toolbar-transcribe-help = Traskrivi l-midja b'Whisper
toolbar-import-srt = Importa .srt
toolbar-import-srt-help = Importa fajl SRT
toolbar-export-srt = Esporta .srt
toolbar-export-srt-help = Esporta fajl SRT
toolbar-new-line = Linja ġdida (Ctrl+N)
toolbar-new-line-help = Żid linja ġdida ta' sottotitlu
toolbar-delete-line = Ħassar il-linja
toolbar-delete-line-help = Ħassar il-linja ta' sottotitlu magħżula

list-captions = Linji ta' sottotitlu
column-start = Bidu
column-end = Tmiem
column-text = Test

caption-row-label = minn { $start } sa { $end }: { $text }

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
dialog-filter-srt = Sottotitli SubRip
dialog-filter-all = Il-fajls kollha

about = Dwar
about-window-title = Dwar Ultra Captions
about-close = Agħlaq it-tieqa Dwar
close = Agħlaq
about-created-by = Maħluq minn Demir Ajvazi
about-version = Verżjoni 0.1 (qafas bikri)
about-description = Editur ta' sottotitli aċċessibbli: traskrizzjoni awtomatika b'Whisper u l-issettjar tal-ħin mill-keyboard. Parti mill-familja Ultra ta' programmi aċċessibbli.
about-copyright = © 2026 Demir Ajvazi
about-license = Liċenzja: GPL-3.0

language-announce = Lingwa: { $language }
language-switch = Ibdel l-interfaċċa għal { $language }
status-label = Status

support-title = Kif tappoġġja dan il-proġett
support-open-kofi = Iftaħ Ko-fi
support-open-sponsors = Iftaħ GitHub Sponsors
support-copy-account = Ikkopja n-numru tal-kont bankarju
support-intro = { $app } huwa b'xejn u se jibqa' hekk. Jekk jgħinek u trid tappoġġja l-iżvilupp, hemm tliet modi. L-appoġġ tiegħek imur lill-familja Ultra kollha, mhux biss lil dan il-programm.
support-kofi = 1. BIL-KARD FUQ KO-FI (m'hemmx bżonn kont — l-aktar faċli)
    https://ko-fi.com/ultracreativesuite
    Agħfas Iftaħ Ko-fi, daħħal ammont, agħfas Donate u ħallas bil-kard tiegħek (Visa jew Mastercard, kreditu jew debitu) jew b'PayPal. M'hemmx bżonn kont.
support-sponsors = 2. GITHUB SPONSORS (kull xahar jew darba)
    https://github.com/sponsors/demirajvazi10-max
    Għal dawk b'kont GitHub (jew li jixtiequ jagħmlu wieħed — b'xejn). Il-ħlas isir b'kard ordinarja, mingħajr PayPal. Agħfas Iftaħ GitHub Sponsors, idħol, agħżel ammont ta' kull xahar jew ħlas wieħed, daħħal id-dettalji tal-kard u kkonferma (il-bank tiegħek jista' jitlob konferma fl-app tiegħu jew b'kodiċi SMS). L-appoġġ ta' kull xahar jista' jitwaqqaf fi kwalunkwe ħin fis-settings ta' GitHub (Settings > Billing and licensing).
support-bank = 3. TRASFERIMENT BANKARJU MIS-SERBJA
    Benefiċjarju: Demir Ajvazi
    Kont: 265-0000006185877-28
    Bank: Raiffeisen banka
    Skop: Donation for Ultra apps
    Għal trasferimenti domestiċi; it-trasferimenti internazzjonali (SWIFT) spiss jiswew aktar f'kummissjonijiet milli jiswa donazzjoni żgħira, għalhekk minn barra pajjiż Ko-fi hija l-aħjar għażla.
support-thanks = Tista' tgħin b'xejn ukoll: għid lil oħrajn dwar il-programm, irrapporta problemi jew agħti stilla lill-proġett fuq GitHub. Grazzi!
status-account-copied = In-numru tal-kont ġie kkopjat: { $account }

settings-title = Fornituri tal-AI
settings-base-url = URL bażi
settings-api-key = Ċavetta API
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