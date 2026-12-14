# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Malayalam (ml).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El malabar no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = സ്ഥാനിക Whisper ഉപയോഗിച്ചുള്ള സ്വയംചാലിത ട്രാൻസ്ക്രിപ്ഷനും കീബോർഡിൽ നിന്നുള്ള സമയ ക്രമീകരണവും സംയോജിപ്പിക്കുന്ന ആക്സസ് ചെയ്യാവുന്ന സബ്‌ടൈറ്റിൽ എഡിറ്റർ. Ultra ആക്സസ് ചെയ്യാവുന്ന സോഫ്റ്റ്‌വെയർ കുടുംബത്തിന്റെ ഭാഗം.

status-ready = തയ്യാർ.
status-loaded = ലോഡ് ചെയ്തു: { $file }
status-mark-start = { $time } ന് തുടക്കം അടയാളപ്പെടുത്തി.
status-mark-snapped = കട്ട് അടുത്തുള്ള വാക്കിലേക്ക് നീക്കി: { $time }
status-mark-snapped-start = { $time }-ൽ അടയാളപ്പെടുത്തിയത് ആരംഭിക്കുക (പദത്തിൻ്റെ എഡ്ജ്)
status-mark-snapped-end = അവസാനം { $time }-ൽ അടയാളപ്പെടുത്തി (പദത്തിൻ്റെ അഗ്രം)
status-word-no-fallback = വാക്ക്-തല ട്രാൻസ്ക്രിപ്ഷന് ബാഹ്യ ബദലില്ല. Groq ലഭ്യമല്ലെങ്കിൽ, വാക്കുകളുടെ സമയമില്ലാതെ ട്രാൻസ്ക്രിപ്ഷൻ നടത്തും.
status-mark-end = { $time } ന് അവസാനം അടയാളപ്പെടുത്തി.
status-transcribing = ട്രാൻസ്‌ക്രൈബുചെയ്യുന്നു - ദൈർഘ്യമേറിയ ഫയലുകൾക്ക് ഇത് കുറച്ച് സമയമെടുത്തേക്കാം...
status-transcription-failed = ട്രാൻസ്ക്രിപ്ഷൻ പരാജയപ്പെട്ടു: { $error }

status-transcription-done = { $count ->
    [one] ട്രാൻസ്ക്രിപ്ഷൻ പൂർത്തിയായി: { $count_text } വരി. സമയം പരിശോധിച്ച് ആവശ്യമെങ്കിൽ ശരിയാക്കുക.
   *[other] ട്രാൻസ്ക്രിപ്ഷൻ പൂർത്തിയായി: { $count_text } വരി. സമയം പരിശോധിച്ച് ആവശ്യമെങ്കിൽ ശരിയാക്കുക.
}

status-imported = { $count ->
    [one] { $file } ൽ നിന്ന് { $count_text } വരി ഇറക്കുമതി ചെയ്തു.
   *[other] { $file } ൽ നിന്ന് { $count_text } വരി ഇറക്കുമതി ചെയ്തു.
}

status-exported = { $count ->
    [one] { $file } ലേക്ക് { $count_text } വരി കയറ്റുമതി ചെയ്തു.
   *[other] { $file } ലേക്ക് { $count_text } വരി കയറ്റുമതി ചെയ്തു.
}

status-exported-without-words = വേഡ്-ലെവൽ മാർക്കുകൾ { $format } ഫോർമാറ്റിൽ സംരക്ഷിക്കപ്പെടുന്നില്ല.



error-whisper-not-found = Whisper കണ്ടെത്തിയില്ല. ഇതിലൂടെ ഇൻസ്റ്റാൾ ചെയ്യുക: pip install openai-whisper (Python-ഉം ffmpeg-ഉം ആവശ്യം).
error-whisper-start = Whisper പ്രോസസ്സ് ആരംഭിക്കാനായില്ല.
error-whisper-no-output = Whisper അവസാനിച്ചു, പക്ഷേ .srt ഫയൽ ഉണ്ടാക്കിയില്ല.
error-open-media = ഫയൽ തുറക്കാനായില്ല: { $error }

toolbar-open-media = മീഡിയ തുറക്കുക...
toolbar-open-media-help = മീഡിയ ഫയൽ തുറക്കുക
toolbar-transcribe = മീഡിയ ട്രാൻസ്ക്രൈബ് ചെയ്യുക
toolbar-transcribe-help = മീഡിയ ഫയൽ ട്രാൻസ്ക്രൈബ് ചെയ്യുക
toolbar-import-subtitles = സബ്ടൈറ്റിലുകൾ ഇറക്കുമതി ചെയ്യുക
toolbar-import-subtitles-help = ഒരു സബ്ടൈറ്റിൽ ഫയൽ ഇറക്കുമതി ചെയ്യുക
toolbar-export-subtitles = സബ്ടൈറ്റിലുകൾ കയറ്റുമതി ചെയ്യുക
toolbar-export-subtitles-help = ഒരു ഫയലിലേക്ക് സബ്‌ടൈറ്റിലുകൾ എക്‌സ്‌പോർട്ടുചെയ്യുക
toolbar-new-line = പുതിയ വരി (Ctrl+N)
toolbar-new-line-help = പുതിയ സബ്‌ടൈറ്റിൽ വരി ചേർക്കുക
toolbar-delete-line = വരി ഇല്ലാതാക്കുക
toolbar-delete-line-help = തിരഞ്ഞെടുത്ത സബ്‌ടൈറ്റിൽ വരി ഇല്ലാതാക്കുക

list-captions = സബ്‌ടൈറ്റിൽ വരികൾ
column-start = തുടക്കം
column-end = അവസാനം
column-text = വാചകം

caption-row-label = { $number } / { $total }: { $start } മുതൽ { $end } വരെ: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = ശൂന്യമായ ലൈൻ
list-line-shortened = { $text }…

words-show = വാക്കുകൾ കാണിക്കുക
words-hide = വാക്കുകൾ മറയ്ക്കുക
words-count = { $count } വാക്കുകൾ
words-line = { $text } ({ $start }–{ $end })
words-announce = വരിയുടെ വാക്കുകൾ { $number }: { $words }
words-hidden = വാക്കുകൾ മറച്ചു
words-none = ഈ വരിയിൽ വാക്കുകളില്ല.

frame-label = വീഡിയോ ഫ്രെയിം
frame-label-state = { $label }: { $state }
frame-previous = മുമ്പത്തെ ഫ്രെയിം
frame-next = അടുത്ത ഫ്രെയിം
frame-position = ഫ്രെയിം { $number }, { $time }
frame-playing = വീഡിയോ പ്ലേ ചെയ്യുന്നു
frame-paused = { $time }-ൽ വീഡിയോ താൽക്കാലികമായി നിർത്തി

timeline-label = പ്ലേബാക്ക് സ്ഥാനം
timeline-position = { $duration }-ൻ്റെ { $position }
timeline-position-only = സ്ഥാനം { $position }

frame-describe = ഫ്രെയിം വിവരിക്കുക
frame-description = { $time }-ലെ ഫ്രെയിം: { $description }
frame-no-vision = ഒരു വിഷൻ പ്രൊവൈഡറും കോൺഫിഗർ ചെയ്തിട്ടില്ല.
status-describing = ഫ്രെയിം വിവരിക്കുന്നു...

detail-selected-line = തിരഞ്ഞെടുത്ത വരി
detail-text-label = വാചകം:
detail-text-help = തിരഞ്ഞെടുത്ത വരിയുടെ സബ്‌ടൈറ്റിൽ വാചകം
detail-start-label = തുടക്കം:
detail-end-label = അവസാനം:

mark-start = നിലവിലെ സ്ഥാനത്ത് തുടക്കം അടയാളപ്പെടുത്തുക ( [ )
mark-start-help = നിലവിലെ പ്ലേബാക്ക് സ്ഥാനത്ത് തുടക്ക സമയം അടയാളപ്പെടുത്തുക
mark-end = നിലവിലെ സ്ഥാനത്ത് അവസാനം അടയാളപ്പെടുത്തുക ( ] )
mark-end-help = നിലവിലെ പ്ലേബാക്ക് സ്ഥാനത്ത് അവസാന സമയം അടയാളപ്പെടുത്തുക

play-pause = പ്ലേ / താൽക്കാലിക നിർത്തുക (സ്പേസ്)
play-pause-help = പ്ലേ ചെയ്യുക അല്ലെങ്കിൽ നിർത്തുക
playback-position = പ്ലേബാക്ക് സ്ഥാനം

dialog-filter-media = മീഡിയ ഫയലുകൾ
dialog-filter-subtitles = സബ്ടൈറ്റിൽ ഫയലുകൾ
dialog-filter-all = എല്ലാ ഫയലുകളും
dialog-format = ഫോർമാറ്റ്
dialog-save-as = { $format } ആയി സംരക്ഷിക്കുക

about = കുറിച്ച്
about-window-title = Ultra Captions-നെ കുറിച്ച്
about-close = കുറിച്ചുള്ള വിൻഡോ അടയ്ക്കുക
close = അടയ്ക്കുക
about-created-by = നിർമ്മിച്ചത്: Demir Ajvazi
about-version = പതിപ്പ് 0.1 (ആദ്യ ഘടന)
about-description = ആക്സസ് ചെയ്യാവുന്ന സബ്‌ടൈറ്റിൽ എഡിറ്റർ: Whisper ഉപയോഗിച്ചുള്ള സ്വയംചാലിത ട്രാൻസ്ക്രിപ്ഷനും കീബോർഡിൽ നിന്നുള്ള സമയ ക്രമീകരണവും. Ultra ആക്സസ് ചെയ്യാവുന്ന പ്രോഗ്രാമുകളുടെ കുടുംബത്തിന്റെ ഭാഗം.
about-copyright = © 2026 Demir Ajvazi
about-license = അനുമതി: GPL-3.0

language-announce = ഭാഷ: { $language }
language-switch = ഇന്റർഫേസ് { $language } ലേക്ക് മാറ്റുക
status-label = നില

support-title = ഈ പ്രോജക്ടിനെ എങ്ങനെ പിന്തുണയ്ക്കാം
support-open-kofi = Ko-fi തുറക്കുക
support-open-sponsors = GitHub Sponsors തുറക്കുക
support-copy-account = ബാങ്ക് അക്കൗണ്ട് നമ്പർ പകർത്തുക
support-intro = { $app } സൗജന്യമാണ്, സൗജന്യമായി തുടരും. അത് നിങ്ങൾക്ക് സഹായകരമാണെങ്കിൽ, വികസനത്തെ പിന്തുണയ്ക്കാൻ ആഗ്രഹിക്കുന്നെങ്കിൽ, മൂന്ന് വഴികളുണ്ട്. നിങ്ങളുടെ പിന്തുണ മുഴുവൻ Ultra കുടുംബത്തിനുമാണ്, ഈ പ്രോഗ്രാമിന് മാത്രമല്ല.
support-kofi = 1. KO-FI-യിൽ കാർഡ് ഉപയോഗിച്ച് (അക്കൗണ്ട് ആവശ്യമില്ല — ഏറ്റവും എളുപ്പം)
    https://ko-fi.com/ultracreativesuite
    Ko-fi തുറക്കുക അമർത്തുക, തുക നൽകുക, Donate അമർത്തുക, നിങ്ങളുടെ കാർഡ് (Visa അല്ലെങ്കിൽ Mastercard, ക്രെഡിറ്റ് അല്ലെങ്കിൽ ഡെബിറ്റ്) അല്ലെങ്കിൽ PayPal ഉപയോഗിച്ച് പണമടയ്ക്കുക. അക്കൗണ്ട് ആവശ്യമില്ല.
support-sponsors = 2. GITHUB SPONSORS (മാസംതോറും അല്ലെങ്കിൽ ഒരിക്കൽ)
    https://github.com/sponsors/demirajvazi10-max
    GitHub അക്കൗണ്ട് ഉള്ളവർക്ക് (അല്ലെങ്കിൽ തുടങ്ങാൻ ആഗ്രഹിക്കുന്നവർക്ക് — സൗജന്യമാണ്). സാധാരണ കാർഡ് ഉപയോഗിച്ച് പണമടയ്ക്കാം, PayPal ആവശ്യമില്ല. GitHub Sponsors തുറക്കുക അമർത്തുക, സൈൻ ഇൻ ചെയ്യുക, മാസ തുക അല്ലെങ്കിൽ ഒറ്റത്തവണ പേയ്മെന്റ് തിരഞ്ഞെടുക്കുക, കാർഡ് വിവരങ്ങൾ നൽകി സ്ഥിരീകരിക്കുക (നിങ്ങളുടെ ബാങ്ക് അതിന്റെ ആപ്പിലോ SMS കോഡ് ഉപയോഗിച്ചോ സ്ഥിരീകരണം ആവശ്യപ്പെട്ടേക്കാം). മാസ പിന്തുണ GitHub ക്രമീകരണങ്ങളിൽ എപ്പോൾ വേണമെങ്കിലും നിർത്താം (Settings > Billing and licensing).
support-bank = 3. സെർബിയയിൽ നിന്ന് ബാങ്ക് ട്രാൻസ്ഫർ
    സ്വീകർത്താവ്: Demir Ajvazi
    അക്കൗണ്ട്: 265-0000006185877-28
    ബാങ്ക്: Raiffeisen banka
    ഉദ്ദേശ്യം: Donation for Ultra apps
    ആഭ്യന്തര കൈമാറ്റങ്ങൾക്ക്; അന്താരാഷ്ട്ര (SWIFT) കൈമാറ്റങ്ങളിൽ ഫീസ് ചെറിയ സംഭാവനയേക്കാൾ കൂടുതലാകും, അതിനാൽ വിദേശത്തുനിന്ന് Ko-fi നല്ലതാണ്.
support-thanks = സൗജന്യമായും സഹായിക്കാം: പ്രോഗ്രാമിനെക്കുറിച്ച് മറ്റുള്ളവരോട് പറയുക, പ്രശ്നങ്ങൾ അറിയിക്കുക, അല്ലെങ്കിൽ GitHub-ൽ പ്രോജക്ടിന് സ്റ്റാർ നൽകുക. നന്ദി!
status-account-copied = അക്കൗണ്ട് നമ്പർ പകർത്തി: { $account }

settings-title = AI ദാതാക്കൾ
settings-base-url = അടിസ്ഥാന URL
settings-api-key = API കീ
settings-test-connection = കണക്ഷൻ പരിശോധിക്കുക
settings-testing = കണക്ഷൻ പരിശോധിക്കുന്നു...
settings-test-done = പൂർത്തിയായി
settings-test-failed = പരാജയപ്പെട്ടു
settings-connection-ok = കണക്ഷൻ വിജയിച്ചു. ലഭ്യമായ മോഡലുകൾ: { $count }
settings-connection-error = പിശക്: { $reason }
settings-api-key-from-env = പരിസ്ഥിതി ചരം { $name } ഉപയോഗിക്കുന്നു
settings-api-key-save = സിസ്റ്റം കീറിംഗിൽ സംരക്ഷിക്കുക
settings-api-key-forget = സിസ്റ്റം കീറിംഗിൽ നിന്ന് നീക്കുക
settings-api-key-stored = സിസ്റ്റം കീറിംഗിൽ സംരക്ഷിച്ചു
settings-model = മോഡൽ
settings-provider-local-whisper = പ്രാദേശിക Whisper (കീ ആവശ്യമില്ല)
settings-save = ക്രമീകരണങ്ങൾ സംരക്ഷിക്കുക
settings-hint = പ്രാദേശിക Whisper ഉപയോഗിക്കാൻ വിലാസം ശൂന്യമായി വിടുക.
status-settings-saved = ക്രമീകരണങ്ങൾ സംരക്ഷിച്ചു.
status-line-count = { $count ->
    [one] { $count_text } സബ്‌ടൈറ്റിൽ വരി
   *[other] { $count_text } സബ്‌ടൈറ്റിൽ വരി
}
error-missing-key = വിദൂര ദാതാവിന് API കീ ആവശ്യമാണ്.
error-settings = ക്രമീകരണങ്ങൾ സംരക്ഷിക്കാനായില്ല: { $error }
error-no-media = മീഡിയ ഫയൽ തുറന്നിട്ടില്ല.

media-info = { $file } ന്റെ മീഡിയ വിവരങ്ങൾ
media-duration = ദൈർഘ്യം: { $duration }
media-no-duration = ദൈർഘ്യം: അജ്ഞാതം
media-audio = ഓഡിയോ: { $rate } Hz-ൽ { $channels } ചാനൽ
media-no-audio = ഓഡിയോ ട്രാക്ക് ഇല്ല
media-has-video = വീഡിയോ ട്രാക്ക്: ഉണ്ട്
media-no-video = വീഡിയോ ട്രാക്ക്: ഇല്ല

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ദാതാവിനെ ചേർക്കുക
settings-section-providers = 2. ക്രമീകരിച്ച ദാതാക്കൾ
settings-section-chains = 3. ദാതാവ് ശൃംഖലകൾ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = വിഭാഗം: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total }-ൽ { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ലഭ്യമാണ്
settings-add-pending = ആദ്യം ആവശ്യമായ ഫീൽഡുകൾ പൂരിപ്പിക്കുക
# El selector de modelos y su estado.
settings-model-selector = Whisper മോഡൽ
settings-model-pending = { $name }: ഡൗൺലോഡ് ബാക്കിയുണ്ട്
settings-model-downloading-name = { $name }: ഡൗൺലോഡ് ചെയ്യുന്നു... { $percent } %
settings-model-ready = { $name }: ഉപയോഗിക്കാൻ തയ്യാർ
settings-model-delete = മോഡൽ { $name } നീക്കുക
settings-model-deleted = മോഡൽ { $name } നീക്കി
settings-model-delete-failed = മോഡൽ നീക്കാനായില്ല: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper മോഡലുകൾ






settings-providers = ദാതാക്കൾ
settings-provider = ദാതാവ്
settings-identifier = ഐഡന്റിഫയർ
settings-name = പേര്
settings-api-flavour = API ഭാഷാഭേദം
settings-credential-kind = ക്രെഡൻഷ്യൽ തരം
settings-credential-env = പരിസ്ഥിതി ചരം
settings-credential-keyring = സിസ്റ്റം കീറിംഗ്
settings-credential-none = ഒന്നുമില്ല (പ്രാദേശിക സേവനം)
settings-credential-name = ചരത്തിന്റെയോ കീറിംഗ് എൻട്രിയുടെയോ പേര്
settings-credential-missing = ക്രെഡൻഷ്യലിന്റെ പേര് ഇല്ല.
settings-capabilities = കഴിവുകൾ
settings-add-provider = ദാതാവിനെ ചേർക്കുക
settings-edit = എഡിറ്റ് ചെയ്യുക
settings-remove = നീക്കുക
settings-remove-confirm = ദാതാവ് { $name } നീക്കണോ?
settings-cancel = റദ്ദാക്കുക
settings-remove-yes = അതെ, നീക്കുക
settings-remove-no = ഇല്ല
settings-move-up = മുകളിലേക്ക് നീക്കുക
settings-move-down = താഴേക്ക് നീക്കുക
settings-add-to-chain = ശൃംഖലയിലേക്ക് ചേർക്കുക
settings-no-chain = ശൃംഖലയില്ല: ഇതുവരെ ആരും സേവനം നൽകുന്നില്ല
settings-ready = തയ്യാർ
settings-unavailable = ലഭ്യമല്ല: { $reason }
settings-status = ക്രമീകരണത്തിന്റെ അവസ്ഥ
settings-saved = ക്രമീകരണം സംരക്ഷിച്ചു.
settings-provider-saved = ദാതാവ് സംരക്ഷിച്ചു.
settings-provider-removed = ദാതാവിനെ നീക്കി.
settings-done = പൂർത്തിയായി.
# ── Componentes locales ────────────────────
settings-local-components = പ്രാദേശിക ഘടകങ്ങൾ
settings-local-intro = ഈ പേജിലുള്ളതെല്ലാം നിങ്ങളുടെ സ്വന്തം ഫോൾഡറിലേക്ക് ഡൗൺലോഡ് ചെയ്യുന്നു. സിസ്റ്റത്തിൽ ഒന്നും ഇൻസ്റ്റാൾ ചെയ്യുന്നില്ല.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ഓഡിയോയും വീഡിയോയും പ്രോസസ്സ് ചെയ്യാൻ FFmpeg ആവശ്യമാണ്. അതില്ലാതെ ആപ്ലിക്കേഷന് വീഡിയോ ഫയലുകൾ എഴുത്താക്കാൻ കഴിയില്ല.
settings-ffmpeg-install = FFmpeg പരിശോധിക്കുക അല്ലെങ്കിൽ ഇൻസ്റ്റാൾ ചെയ്യുക
settings-ffmpeg-installed = { $path } ൽ ഇൻസ്റ്റാൾ ചെയ്തു
settings-ffmpeg-missing = കണ്ടെത്തിയില്ല
settings-ffmpeg-downloading = ഡൗൺലോഡ് ചെയ്യുന്നു...
settings-ffmpeg-progress = ഡൗൺലോഡ് ചെയ്യുന്നു: { $percent } %
settings-ffmpeg-unpacking = പുറത്തെടുക്കുന്നു...
settings-whisper-engine = Whisper എൻജിൻ
settings-whisper-path = എക്സിക്യൂട്ടബിളിലേക്കുള്ള പാത
settings-whisper-browse = ബ്രൗസ് ചെയ്യുക...
settings-whisper-help = എൻജിൻ ഉൾപ്പെടുത്തിയിട്ടില്ല. നിങ്ങളുടെ വിതരണത്തിന്റെ പാക്കേജിൽ നിന്നോ അതിന്റെ റിലീസ് പേജിൽ നിന്നോ whisper.cpp ഇൻസ്റ്റാൾ ചെയ്ത്, ഇവിടെ എക്സിക്യൂട്ടബിൾ തിരഞ്ഞെടുക്കുക.
settings-models = GGML മോഡലുകൾ
settings-model-download = ഡൗൺലോഡ്
settings-model-cached = കാഷെയിൽ
settings-model-downloading = ഡൗൺലോഡ് ചെയ്യുന്നു...
settings-discovery-started = മോഡൽ കഴിവുകൾ കണ്ടെത്തുന്നു...
settings-discovery-done = { $models } മോഡലുകൾ, സ്ഥിരീകരിച്ച ശേഷിയുള്ള { $confirmed }.
settings-discovery-failed = ദാതാവ് സംരക്ഷിച്ചു, പക്ഷേ അതിൻ്റെ കഴിവുകൾ കണ്ടെത്താനായില്ല: { $reason }
settings-discovery-no-key = ദാതാവ് സംരക്ഷിച്ചു. അതിൻ്റെ കഴിവുകൾ കണ്ടെത്താൻ ഒരു താക്കോലും ഇല്ല.
settings-chain-title = നൈപുണ്യത്താൽ മോഡൽ ചെയിൻ
settings-chain-capability = വൈദഗ്ധ്യം
settings-chain-capability-name = ചെയിൻ വൈദഗ്ദ്ധ്യം
settings-chain-add = { $capability } ശൃംഖലയിലേക്ക് ഒരു മോഡൽ ചേർക്കുക
settings-chain-add-empty = ഈ വൈദഗ്ധ്യത്തിന് മോഡലുകളൊന്നും കണ്ടെത്തിയില്ല. Ctrl+1-ൽ ഒരു ദാതാവിനെ കോൺഫിഗർ ചെയ്യുക.
settings-chain-empty = { $capability } ശൃംഖലയിൽ ഇതുവരെ ഒരു മോഡലും ഇല്ല.
settings-chain-row = { $model } - { $provider }
settings-chain-up = { $provider }-ൻ്റെ { $model } മുകളിലേക്ക് നീക്കുക, മുൻഗണന { $position }
settings-chain-down = { $model } / { $provider } താഴേക്ക് നീക്കുക, മുൻഗണന { $position }
settings-chain-remove = ചെയിനിൽ നിന്ന് { $provider }-ൻ്റെ { $model } നീക്കം ചെയ്യുക
settings-chain-capability-changed = വൈദഗ്ദ്ധ്യം: { $capability }
settings-chain-model-added = { $model } { $capability } ചെയിനിലേക്ക് ചേർത്തു
settings-chain-model-removed = { $model } ചെയിനിൽ നിന്ന് നീക്കം ചെയ്തു
settings-chain-default-model = സ
settings-provider-added-cleared = ദാതാവ് { $id } ചേർത്തു. ഫോം മായ്ച്ചു.
settings-chain-list-name = { $capability } ശൃംഖലയിലെ മോഡലുകൾ
settings-chain-row-accessible = മോഡൽ { $model }, ദാതാവ് { $provider }, മുൻഗണന { $position }
settings-saved-reloaded = സംരക്ഷിച്ചു. സേവനം ഇതിനകം തന്നെ പുതിയ കോൺഫിഗറേഷൻ ഉപയോഗിക്കുന്നു (റിവിഷൻ { $revision }).
settings-saved-without-service = സംരക്ഷിച്ചു. സേവനം പ്രവർത്തിക്കുന്നില്ല; അത് ആരംഭിക്കുമ്പോൾ ഈ കോൺഫിഗറേഷൻ ഉപയോഗിക്കും.
settings-saved-not-applied = സംരക്ഷിച്ചു, പക്ഷേ സേവനം ഇത് ബാധകമാക്കിയില്ല: { $reason }
settings-chain-add-complete = ഇത് ചെയ്യാൻ കഴിയുന്ന എല്ലാ കണ്ടെത്തിയ മോഡലുകളും ഇതിനകം തന്നെ ശൃംഖലയിലാണ്. അത് മാറ്റാൻ ഒരെണ്ണം നീക്കം ചെയ്യുക.
transcribe-dialog-title = മീഡിയ ട്രാൻസ്ക്രൈബ് ചെയ്യുക
transcribe-dialog-language = ഓഡിയോ ഭാഷ
transcribe-action = ട്രാൻസ്ക്രൈബ് ചെയ്യുക
cancel = റദ്ദാക്കുക
settings-api-key-add = കീ ചേർക്കുക
settings-api-key-manage = കീ കൈകാര്യം ചെയ്യുക
settings-api-key-create = സൃഷ്ടിക്കുക
settings-api-key-replace = മാറ്റിസ്ഥാപിക്കുക
settings-api-key-close = അടയ്ക്കുക
settings-api-key-dialog-title = API കീ
settings-api-key-target-env = പരിസ്ഥിതി വേരിയബിൾ { $name } സൃഷ്ടിക്കപ്പെടും
settings-api-key-target-store = ഇത് സിസ്റ്റം സ്റ്റോറിൽ { $name } ആയി സംരക്ഷിക്കപ്പെടും
settings-api-key-present = { $where }-ൽ ഇതിനകം ഒരു കീ ഉണ്ട്
settings-api-key-absent = { $where }-ൽ കീ ഒന്നുമില്ല
settings-api-key-needs-name = ക്രെഡൻഷ്യലിന് ആദ്യം ഒരു പേര് നൽകുക
settings-api-key-deleted = കീ ഇല്ലാതാക്കി
settings-api-key-restart = അത് കാണുന്നതിന് സേവനം പുനരാരംഭിക്കുക
settings-api-key-not-needed = ഈ ദാതാവ് ഒരു കീ ഉപയോഗിക്കുന്നില്ല
