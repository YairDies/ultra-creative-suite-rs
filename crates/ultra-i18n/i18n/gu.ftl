# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Gujarati (gu).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El guyaratí no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = એક સુલભ સબટાઇટલ સંપાદક, જે સ્થાનિક Whisper સાથે સ્વચાલિત ટ્રાન્સ્ક્રિપ્શન અને કીબોર્ડથી સમય નક્કી કરવાનું જોડે છે. Ultra સુલભ સૉફ્ટવેર પરિવારનો ભાગ.

status-ready = તૈયાર.
status-loaded = લોડ થયું: { $file }
status-mark-start = { $time } પર શરૂઆત ચિહ્નિત કરી.
status-mark-snapped = કટને નજીકના શબ્દ પર ખસેડ્યું: { $time }
status-mark-snapped-start = { $time } પર ચિહ્નિત પ્રારંભ (શબ્દની ધાર)
status-mark-snapped-end = અંત { $time } પર ચિહ્નિત થયેલ છે (શબ્દની ધાર)
status-word-no-fallback = શબ્દ-સ્તરીય ટ્રાન્સક્રિપ્શનમાં કોઈ બાહ્ય વિકલ્પ નથી. જો Groq ઉપલબ્ધ ન હોય, તો શબ્દ સમય વિના ટ્રાન્સક્રિપ્શન કરવામાં આવશે.
status-mark-end = { $time } પર અંત ચિહ્નિત કર્યો.
status-transcribing = ટ્રાંસ્ક્રાઇબ કરી રહ્યું છે - આમાં લાંબી ફાઇલો માટે થોડો સમય લાગી શકે છે...
status-transcription-failed = ટ્રાન્સ્ક્રિપ્શન નિષ્ફળ: { $error }

status-transcription-done = { $count ->
    [one] ટ્રાન્સ્ક્રિપ્શન પૂર્ણ: { $count_text } લીટી. સમય તપાસો અને જરૂર હોય તો સુધારો.
   *[other] ટ્રાન્સ્ક્રિપ્શન પૂર્ણ: { $count_text } લીટી. સમય તપાસો અને જરૂર હોય તો સુધારો.
}

status-imported = { $count ->
    [one] { $file } માંથી { $count_text } લીટી આયાત કરી.
   *[other] { $file } માંથી { $count_text } લીટી આયાત કરી.
}

status-exported = { $count ->
    [one] { $file } માં { $count_text } લીટી નિકાસ કરી.
   *[other] { $file } માં { $count_text } લીટી નિકાસ કરી.
}

status-exported-without-words = શબ્દ-સ્તરના ગુણ { $format } ફોર્મેટમાં સાચવવામાં આવતા નથી.



error-whisper-not-found = વ્હીસ્પર એન્જિન મળ્યું નથી. તે સેટિંગ્સ વિન્ડોમાંથી, સ્થાનિક ઘટકોમાં ડાઉનલોડ કરી શકાય છે; આ whisper.cpp છે, Python સંસ્કરણ નથી. પ્રોજેક્ટ પૃષ્ઠ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper પ્રક્રિયા શરૂ કરી શકાઈ નથી.
error-whisper-no-output = Whisper પૂર્ણ થયું, પણ કોઈ .srt ફાઇલ બની નથી.
error-open-media = ફાઇલ ખોલી શકાઈ નથી: { $error }

toolbar-open-media = મીડિયા ખોલો...
toolbar-open-media-help = મીડિયા ફાઇલ ખોલો
toolbar-transcribe = મીડિયા ટ્રાંસ્ક્રાઇબ કરો
toolbar-transcribe-help = મીડિયા ફાઇલને ટ્રાંસ્ક્રાઇબ કરો
toolbar-import-subtitles = સબટાઈટલ આયાત કરો
toolbar-import-subtitles-help = ઉપશીર્ષક ફાઇલ આયાત કરો
toolbar-export-subtitles = સબટાઈટલ નિકાસ કરો
toolbar-export-subtitles-help = ઉપશીર્ષકોને ફાઇલમાં નિકાસ કરો
toolbar-new-line = નવી લીટી (Ctrl+N)
toolbar-new-line-help = નવી સબટાઇટલ લીટી ઉમેરો
toolbar-delete-line = લીટી કાઢી નાખો
toolbar-delete-line-help = પસંદ કરેલી સબટાઇટલ લીટી કાઢી નાખો

list-captions = સબટાઇટલ લીટીઓ
column-start = શરૂઆત
column-end = અંત
column-text = ટેક્સ્ટ

caption-row-label = { $total } નું { $number }: { $start } થી { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } નું { $number }: { $start } – { $end } { $text }
list-empty-line = ખાલી લાઇન
list-line-shortened = { $text }…

words-show = શબ્દો બતાવો
words-hide = શબ્દો છુપાવો
words-count = { $count } શબ્દો
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } રેખાના શબ્દો: { $words }
words-hidden = શબ્દો છુપાયેલા
words-none = આ પંક્તિમાં કોઈ શબ્દો નથી.

frame-label = વિડિઓ ફ્રેમ
frame-label-state = { $label }: { $state }
frame-previous = પાછલી ફ્રેમ
frame-next = આગામી ફ્રેમ
frame-position = ફ્રેમ { $number }, { $time }
frame-playing = વીડિયો ચાલી રહ્યો છે
frame-paused = વીડિયો { $time } પર થોભાવવામાં આવ્યો છે

timeline-label = પ્લેબેક સ્થિતિ
timeline-position = { $duration } ના { $position }
timeline-position-only = પોઝિશન { $position }

frame-describe = ફ્રેમનું વર્ણન કરો
frame-description = { $time } પર ફ્રેમ: { $description }
section-media = મીડિયા
section-frame = ફ્રેમ
section-edit = સંપાદન
section-translation = અનુવાદ
translation-language = લક્ષ્ય ભાષા: { $language }
translation-tone = સ્વર: { $tone }
translation-tone-formal = ઔપચારિક
translation-tone-informal = અનૌપચારિક
translation-tone-neutral = તટસ્થ
translation-tone-tecnico = ટેકનિકલ
translation-tone-literario = સાહિત્યિક
translation-glossary = શબ્દોની ગ્લોસરી, એક લીટી દીઠ, શબ્દ તરીકે: અનુવાદ
translation-requirements = અનુવાદ માટે કસ્ટમ આવશ્યકતાઓ
translation-button = બધી લાઈનો { $language } માં અનુવાદિત કરો
translation-progress = અનુવાદ પ્રગતિ
translation-progress-text = અનુવાદ, { $total } ની બેચ { $done }
translation-empty = હજુ સુધી અનુવાદ કરવા માટે કોઈ રેખાઓ નથી.
status-translating = અનુવાદ કરી રહ્યાં છીએ...
status-translation-done = અનુવાદ સમાપ્ત: { $translated } લાઇન્સ અનુવાદિત, { $failed } નિષ્ફળ.
status-translation-failed = અનુવાદ નિષ્ફળ ગયો: { $error }
status-no-translation-route = ત્યાં કોઈ અનુવાદ મોડલ ગોઠવેલ નથી. તેમને સેટિંગ્સ, વિભાગ 3 માં સેટ કરો.
list-row-translation-failed = { $text } (અનુવાદિત)
frame-hint = { $frame }. તીરો: એક ફ્રેમ ખસેડો. નિયંત્રણ ડી: તેનું વર્ણન કરો.
frame-no-vision = કોઈ વિઝન પ્રોવાઈડર ગોઠવેલ નથી.
status-focus-failed = ફોકસ તે વિભાગ તરફ ન ગયું.
status-describing = ફ્રેમનું વર્ણન...

detail-selected-line = પસંદ કરેલી લીટી
detail-text-label = ટેક્સ્ટ:
detail-text-help = પસંદ કરેલી લીટીનો સબટાઇટલ ટેક્સ્ટ
detail-start-label = શરૂઆત:
detail-end-label = અંત:

mark-start = વર્તમાન સ્થાન પર શરૂઆત ચિહ્નિત કરો ( [ )
mark-start-help = વર્તમાન પ્લેબેક સ્થાન પર શરૂઆતનો સમય ચિહ્નિત કરો
mark-end = વર્તમાન સ્થાન પર અંત ચિહ્નિત કરો ( ] )
mark-end-help = વર્તમાન પ્લેબેક સ્થાન પર અંતનો સમય ચિહ્નિત કરો

play-pause = ચલાવો / થોભાવો (સ્પેસ)
play-pause-help = ચલાવો અથવા થોભાવો
playback-position = પ્લેબેક સ્થાન

dialog-filter-media = મીડિયા ફાઇલો
dialog-filter-subtitles = ઉપશીર્ષક ફાઇલો
dialog-filter-all = બધી ફાઇલો
dialog-format = ફોર્મેટ
dialog-save-as = { $format } તરીકે સાચવો

close = બંધ કરો

language-announce = ભાષા: { $language }
language-switch = ઇન્ટરફેસ { $language } માં બદલો
menu-settings = સેટિંગ્સ
menu-interface-language = ઇન્ટરફેસ ભાષા: { $language }
menu-bar-name = સેટિંગ્સ મેનૂ
status-label = સ્થિતિ

settings-title = AI પ્રદાતાઓ
settings-base-url = આધાર URL
settings-api-key = API કી
settings-test-connection = કનેક્શન ચકાસો
settings-testing = કનેક્શન ચકાસાઈ રહ્યું છે...
settings-test-done = પૂર્ણ
settings-test-failed = નિષ્ફળ
settings-connection-ok = કનેક્શન સફળ. ઉપલબ્ધ મોડેલ: { $count }
settings-connection-error = ભૂલ: { $reason }
settings-api-key-from-env = પર્યાવરણ ચલ { $name } વપરાઈ રહ્યું છે
settings-api-key-save = સિસ્ટમ કીરિંગમાં સાચવો
settings-api-key-forget = સિસ્ટમ કીરિંગમાંથી દૂર કરો
settings-api-key-stored = સિસ્ટમ કીરિંગમાં સાચવ્યું
settings-model = મોડેલ
settings-provider-local-whisper = સ્થાનિક Whisper (કી જરૂરી નથી)
settings-save = સેટિંગ્સ સાચવો
settings-hint = સ્થાનિક Whisper વાપરવા સરનામું ખાલી રાખો.
status-settings-saved = સેટિંગ્સ સાચવી.
status-line-count = { $count ->
    [one] { $count_text } સબટાઇટલ લીટી
   *[other] { $count_text } સબટાઇટલ લીટી
}
error-missing-key = દૂરસ્થ પ્રદાતાને API કી જરૂરી છે.
error-settings = સેટિંગ્સ સાચવી શકાઈ નથી: { $error }
error-no-media = કોઈ મીડિયા ફાઇલ ખુલ્લી નથી.

media-info = { $file } ની મીડિયા માહિતી
media-duration = અવધિ: { $duration }
media-no-duration = અવધિ: અજ્ઞાત
media-audio = ઑડિયો: { $channels } ચેનલ, { $rate } Hz
media-no-audio = કોઈ ઑડિયો ટ્રેક નથી
media-has-video = વિડિયો ટ્રેક: છે
media-no-video = વિડિયો ટ્રેક: નથી

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. પ્રદાતા ઉમેરો
settings-section-providers = 2. રૂપરેખાંકિત પ્રદાતાઓ
settings-section-chains = 3. પ્રદાતા શૃંખલાઓ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = વિભાગ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } માંથી { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ઉપલબ્ધ
settings-add-pending = પહેલાં જરૂરી ક્ષેત્રો ભરો
# El selector de modelos y su estado.
settings-model-selector = Whisper મોડેલ
settings-model-pending = { $name }: ડાઉનલોડ બાકી
settings-model-downloading-name = { $name }: ડાઉનલોડ થઈ રહ્યું છે... { $percent } %
settings-model-ready = { $name }: વાપરવા માટે તૈયાર
settings-model-delete = મોડેલ { $name } દૂર કરો
settings-model-deleted = મોડેલ { $name } દૂર કર્યું
settings-model-delete-failed = મોડેલ દૂર કરી શકાયું નહીં: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper મોડેલો






settings-providers = પ્રદાતાઓ
settings-provider = પ્રદાતા
settings-identifier = ઓળખકર્તા
settings-name = નામ
settings-api-flavour = API બોલી
settings-credential-kind = ઓળખપત્રનો પ્રકાર
settings-credential-env = પર્યાવરણ ચલ
settings-credential-keyring = સિસ્ટમ કીરિંગ
settings-credential-none = કોઈ નહીં (સ્થાનિક સેવા)
settings-credential-name = ચલ અથવા કીરિંગ એન્ટ્રીનું નામ
settings-credential-missing = ઓળખપત્રનું નામ ખૂટે છે.
settings-capabilities = ક્ષમતાઓ
settings-add-provider = પ્રદાતા ઉમેરો
settings-edit = સંપાદિત કરો
settings-remove = દૂર કરો
settings-remove-confirm = પ્રદાતા { $name } દૂર કરવો?
settings-cancel = રદ કરો
settings-remove-yes = હા, દૂર કરો
settings-remove-no = ના
settings-move-up = ઉપર ખસેડો
settings-move-down = નીચે ખસેડો
settings-add-to-chain = શૃંખલામાં ઉમેરો
settings-no-chain = શૃંખલા નથી: હજી કોઈ સેવા આપતું નથી
settings-ready = તૈયાર
settings-unavailable = ઉપલબ્ધ નથી: { $reason }
settings-status = સેટિંગ્સની સ્થિતિ
settings-saved = સેટિંગ્સ સાચવ્યાં.
settings-provider-saved = પ્રદાતા સાચવ્યો.
settings-provider-removed = પ્રદાતા દૂર કર્યો.
settings-done = થઈ ગયું.
# ── Componentes locales ────────────────────
settings-local-components = સ્થાનિક ઘટકો
settings-local-intro = આ પૃષ્ઠનું બધું તમારા પોતાના ફોલ્ડરમાં ડાઉનલોડ થાય છે. સિસ્ટમમાં કંઈ ઇન્સ્ટોલ થતું નથી.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ઑડિયો અને વિડિયો પ્રક્રિયા કરવા FFmpeg જરૂરી છે. તેના વિના એપ્લિકેશન વિડિયો ફાઇલોનું લેખન કરી શકતી નથી.
settings-ffmpeg-install = FFmpeg ચકાસો અથવા ઇન્સ્ટોલ કરો
settings-ffmpeg-installed = { $path } માં ઇન્સ્ટોલ થયું
settings-ffmpeg-missing = મળ્યું નથી
settings-ffmpeg-downloading = ડાઉનલોડ થઈ રહ્યું છે...
settings-ffmpeg-progress = ડાઉનલોડ થઈ રહ્યું છે: { $percent } %
settings-ffmpeg-unpacking = ખોલી રહ્યું છે...
settings-whisper-engine = Whisper એન્જિન
settings-whisper-help = એન્જિન શામેલ નથી. તેને નીચેના બટન વડે ડાઉનલોડ કરો અથવા https://github.com/ggml-org/whisper.cpp પરથી whisper.cpp હાથથી ઇન્સ્ટોલ કરો. એપ્લિકેશન જાતે જ વ્હીસ્પર-ક્લી શોધે છે: PATH પર, એપ્લિકેશનની બાજુમાં, અથવા જ્યાં તે પહેલેથી જ ગોઠવેલું હતું.
settings-whisper-download = whisper.cpp તપાસો અથવા ડાઉનલોડ કરો
settings-models = GGML મોડેલો
settings-model-download = ડાઉનલોડ કરો
settings-model-cached = કૅશમાં
settings-model-downloading = ડાઉનલોડ થઈ રહ્યું છે...
settings-tree-announce = વિભાગો વૃક્ષ: { $section }
settings-tree-focus-failed = ફોકસને સેક્શન ટ્રી પર ખસેડી શકાયું નથી.
settings-method-title = તેને કેવી રીતે ઇન્સ્ટોલ કરવું
settings-method-ask = ઇન્સ્ટોલેશન પદ્ધતિ પસંદ કરો:
settings-method-download = ડાયરેક્ટ ડાઉનલોડ
settings-method-install = ઇન્સ્ટોલ કરો
settings-method-none = કોઈ ઇન્સ્ટોલ કરેલ સાધન જાણતું નથી કે આ તેના પોતાના પર કેવી રીતે કરવું.
settings-method-failed = { $method } તેને ઇન્સ્ટોલ કરી શક્યું નથી: { $reason }. તે પ્રયાસ કર્યો: { $command }
settings-path-added = PATH માં ફોલ્ડર ઉમેર્યું: { $path } ({ $before } -> { $after } એન્ટ્રીઓ).
settings-path-already = ફોલ્ડર { $path } પહેલેથી જ PATH ({ $before } એન્ટ્રીઓ) પર હતું.
settings-path-restart = સાઇન આઉટ કરો અને પાછા ઇન કરો જેથી જે પ્રોગ્રામ્સ પહેલાથી જ ખુલ્લા છે તે તેને જુએ.
settings-path-failed = { $path } ને PATH માં ઉમેરી શકાયું નથી: { $reason }
settings-model-no-engine = મોડેલો whisper.cpp એન્જિનના મોડલ્સ ફોલ્ડરમાં રહે છે, તેથી એન્જિન પ્રથમ આવે છે: ઉપરના બટનનો ઉપયોગ કરો.
settings-discovery-started = મોડલ ક્ષમતાઓ શોધી રહ્યાં છીએ...
settings-discovery-done = { $models } મોડલ, { $confirmed } પુષ્ટિ થયેલ ક્ષમતા સાથે.
settings-discovery-failed = પ્રદાતા સાચવ્યું, પરંતુ તેની ક્ષમતાઓ શોધી શકાઈ નથી: { $reason }
settings-discovery-no-key = પ્રદાતા સાચવ્યું. સાથે તેની ક્ષમતાઓ શોધવા માટે કોઈ ચાવી નથી.
settings-chain-title = કૌશલ્ય દ્વારા મોડેલ સાંકળ
settings-chain-capability = કૌશલ્ય
settings-chain-capability-name = સાંકળ કુશળતા
settings-chain-add = { $capability } સાંકળમાં એક મોડેલ ઉમેરો
settings-chain-add-empty = આ કુશળતા માટે કોઈ મોડેલ શોધ્યું નથી. Ctrl+1 માં પ્રદાતાને ગોઠવો.
settings-chain-empty = { $capability } સાંકળમાં હજુ સુધી કોઈ મોડલ નથી.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } માંથી { $model } ઉપર ખસેડો, પ્રાથમિકતા { $position }
settings-chain-down = { $provider } ના { $model } ને નીચે ખસેડો, પ્રાથમિકતા { $position }
settings-chain-remove = સાંકળમાંથી { $provider } ના { $model } દૂર કરો
settings-chain-capability-changed = કૌશલ્ય: { $capability }
settings-chain-model-added = { $model } { $capability } સાંકળમાં ઉમેર્યું
settings-chain-model-removed = { $model } સાંકળમાંથી દૂર કર્યું
settings-chain-default-model = મ
settings-provider-added-cleared = પ્રદાતા { $id } ઉમેર્યું. ફોર્મ સાફ કર્યું.
settings-chain-list-name = { $capability } શૃંખલામાં મોડલ્સ
settings-chain-row-accessible = મોડલ { $model }, પ્રદાતા { $provider }, અગ્રતા { $position }
settings-saved-reloaded = સાચવેલ. સેવા પહેલેથી જ નવી ગોઠવણીનો ઉપયોગ કરી રહી છે (પુનરાવર્તન { $revision }).
settings-saved-without-service = સાચવેલ. સેવા ચાલી રહી નથી; જ્યારે તે શરૂ થશે ત્યારે તે આ રૂપરેખાંકનનો ઉપયોગ કરશે.
settings-saved-not-applied = સાચવેલ, પરંતુ સેવાએ તે લાગુ કર્યું નથી: { $reason }
settings-chain-add-complete = દરેક શોધાયેલ મોડેલ જે આ કરી શકે છે તે પહેલાથી જ સાંકળમાં છે. તેને બદલવા માટે એક કાઢી નાખો.
transcribe-dialog-title = મીડિયાની નકલ કરો
transcribe-dialog-language = ઓડિયો ભાષા
transcribe-action = ટ્રાંસ્ક્રાઇબ કરો
cancel = રદ કરો
settings-api-key-add = કી ઉમેરો
settings-api-key-manage = કી મેનેજ કરો
settings-api-key-create = બનાવો
settings-api-key-replace = બદલો
settings-api-key-close = બંધ કરો
settings-api-key-dialog-title = API કી
settings-api-key-target-env = પર્યાવરણ ચલ { $name } બનાવવામાં આવશે
settings-api-key-target-store = તે સિસ્ટમ સ્ટોરમાં { $name } તરીકે સાચવવામાં આવશે
settings-api-key-present = { $where } માં પહેલેથી જ એક કી છે
settings-api-key-absent = { $where } માં કોઈ કી નથી
settings-api-key-needs-name = ઓળખપત્રને પહેલા નામ આપો
settings-api-key-deleted = કી કાઢી નાખી
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = આ પ્રદાતા કીનો ઉપયોગ કરતા નથી
