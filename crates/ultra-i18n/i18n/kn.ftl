# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Kannada (kn).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El canarés no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = ಸ್ಥಳೀಯ Whisper ನೊಂದಿಗೆ ಸ್ವಯಂಚಾಲಿತ ಲಿಪ್ಯಂತರಣ ಮತ್ತು ಕೀಬೋರ್ಡ್‌ನಿಂದ ಸಮಯ ನಿಗದಿಯನ್ನು ಸೇರಿಸುವ ಸುಲಭಗಮ್ಯ ಉಪಶೀರ್ಷಿಕೆ ಸಂಪಾದಕ. Ultra ಸುಲಭಗಮ್ಯ ತಂತ್ರಾಂಶ ಕುಟುಂಬದ ಭಾಗ.

status-ready = ಸಿದ್ಧ.
status-loaded = ಲೋಡ್ ಆಗಿದೆ: { $file }
status-mark-start = { $time } ನಲ್ಲಿ ಆರಂಭ ಗುರುತಿಸಲಾಗಿದೆ.
status-mark-snapped = ಕಟ್ ಅನ್ನು ಹತ್ತಿರದ ಪದಕ್ಕೆ ಸರಿಸಲಾಗಿದೆ: { $time }
status-mark-snapped-start = { $time } ನಲ್ಲಿ ಗುರುತಿಸಲಾದ ಪ್ರಾರಂಭಿಸಿ (ಪದದ ಅಂಚು)
status-mark-snapped-end = { $time } ನಲ್ಲಿ ಅಂತ್ಯವನ್ನು ಗುರುತಿಸಲಾಗಿದೆ (ಪದದ ಅಂಚು)
status-word-no-fallback = ಪದ-ಮಟ್ಟದ ಪ್ರತಿಲೇಖನಕ್ಕೆ ಯಾವುದೇ ಬಾಹ್ಯ ಪರ್ಯಾಯವಿಲ್ಲ. Groq ಲಭ್ಯವಿಲ್ಲದಿದ್ದರೆ, ಪದಗಳ ಸಮಯವಿಲ್ಲದೆ ಪ್ರತಿಲೇಖನ ಮಾಡಲಾಗುತ್ತದೆ.
status-mark-end = { $time } ನಲ್ಲಿ ಅಂತ್ಯ ಗುರುತಿಸಲಾಗಿದೆ.
status-transcribing = ನಕಲು ಮಾಡಲಾಗುತ್ತಿದೆ — ದೀರ್ಘವಾದ ಫೈಲ್‌ಗಳಿಗಾಗಿ ಇದು ಸ್ವಲ್ಪ ಸಮಯ ತೆಗೆದುಕೊಳ್ಳಬಹುದು...
status-transcription-failed = ಲಿಪ್ಯಂತರಣ ವಿಫಲವಾಯಿತು: { $error }

status-transcription-done = { $count ->
    [one] ಲಿಪ್ಯಂತರಣ ಪೂರ್ಣಗೊಂಡಿದೆ: { $count_text } ಸಾಲು. ಸಮಯ ಪರಿಶೀಲಿಸಿ, ಅಗತ್ಯವಿದ್ದರೆ ಸರಿಪಡಿಸಿ.
   *[other] ಲಿಪ್ಯಂತರಣ ಪೂರ್ಣಗೊಂಡಿದೆ: { $count_text } ಸಾಲು. ಸಮಯ ಪರಿಶೀಲಿಸಿ, ಅಗತ್ಯವಿದ್ದರೆ ಸರಿಪಡಿಸಿ.
}

status-imported = { $count ->
    [one] { $file } ನಿಂದ { $count_text } ಸಾಲು ಆಮದು ಮಾಡಲಾಗಿದೆ.
   *[other] { $file } ನಿಂದ { $count_text } ಸಾಲು ಆಮದು ಮಾಡಲಾಗಿದೆ.
}

status-exported = { $count ->
    [one] { $file } ಗೆ { $count_text } ಸಾಲು ರಫ್ತು ಮಾಡಲಾಗಿದೆ.
   *[other] { $file } ಗೆ { $count_text } ಸಾಲು ರಫ್ತು ಮಾಡಲಾಗಿದೆ.
}

status-exported-without-words = ಪದ-ಮಟ್ಟದ ಗುರುತುಗಳನ್ನು { $format } ಸ್ವರೂಪದಲ್ಲಿ ಉಳಿಸಲಾಗಿಲ್ಲ.



error-whisper-not-found = ವಿಸ್ಪರ್ ಎಂಜಿನ್ ಕಂಡುಬಂದಿಲ್ಲ. ಇದನ್ನು ಸೆಟ್ಟಿಂಗ್‌ಗಳ ವಿಂಡೋದಿಂದ, ಸ್ಥಳೀಯ ಘಟಕಗಳಲ್ಲಿ ಡೌನ್‌ಲೋಡ್ ಮಾಡಬಹುದು; ಇದು whisper.cpp, ಪೈಥಾನ್ ಆವೃತ್ತಿಯಲ್ಲ. ಯೋಜನೆಯ ಪುಟ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper ಪ್ರಕ್ರಿಯೆ ಆರಂಭಿಸಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ.
error-whisper-no-output = Whisper ಮುಗಿಯಿತು, ಆದರೆ .srt ಫೈಲ್ ಸೃಷ್ಟಿಯಾಗಲಿಲ್ಲ.
error-open-media = ಫೈಲ್ ತೆರೆಯಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ: { $error }

toolbar-open-media = ಮಾಧ್ಯಮ ತೆರೆಯಿರಿ...
toolbar-open-media-help = ಮಾಧ್ಯಮ ಫೈಲ್ ತೆರೆಯಿರಿ
toolbar-transcribe = ಮಾಧ್ಯಮವನ್ನು ಲಿಪ್ಯಂತರ ಮಾಡಿ
toolbar-transcribe-help = ಮಾಧ್ಯಮ ಫೈಲ್ ಅನ್ನು ಲಿಪ್ಯಂತರ ಮಾಡಿ
toolbar-import-subtitles = ಉಪಶೀರ್ಷಿಕೆಗಳನ್ನು ಆಮದು ಮಾಡಿ
toolbar-import-subtitles-help = ಉಪಶೀರ್ಷಿಕೆ ಫೈಲ್ ಅನ್ನು ಆಮದು ಮಾಡಿ
toolbar-export-subtitles = ಉಪಶೀರ್ಷಿಕೆಗಳನ್ನು ರಫ್ತು ಮಾಡಿ
toolbar-export-subtitles-help = ಫೈಲ್‌ಗೆ ಉಪಶೀರ್ಷಿಕೆಗಳನ್ನು ರಫ್ತು ಮಾಡಿ
toolbar-new-line = ಹೊಸ ಸಾಲು (Ctrl+N)
toolbar-new-line-help = ಹೊಸ ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು ಸೇರಿಸಿ
toolbar-delete-line = ಸಾಲು ಅಳಿಸಿ
toolbar-delete-line-help = ಆಯ್ಕೆ ಮಾಡಿದ ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು ಅಳಿಸಿ

list-captions = ಉಪಶೀರ್ಷಿಕೆ ಸಾಲುಗಳು
column-start = ಆರಂಭ
column-end = ಅಂತ್ಯ
column-text = ಪಠ್ಯ

caption-row-label = { $total } ನ { $number }: { $start } ರಿಂದ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } ಆಫ್ { $total }: { $start } – { $end } { $text }
list-empty-line = ಖಾಲಿ ಸಾಲು
list-line-shortened = { $text }…

words-show = ಪದಗಳನ್ನು ತೋರಿಸಿ
words-hide = ಪದಗಳನ್ನು ಮರೆಮಾಡಿ
words-count = { $count } ಪದಗಳು
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } ಸಾಲಿನ ಪದಗಳು: { $words }
words-hidden = ಪದಗಳನ್ನು ಮರೆಮಾಡಲಾಗಿದೆ
words-none = ಈ ಸಾಲಿನಲ್ಲಿ ಪದಗಳಿಲ್ಲ.

frame-label = ವೀಡಿಯೊ ಫ್ರೇಮ್
frame-label-state = { $label }: { $state }
frame-previous = ಹಿಂದಿನ ಫ್ರೇಮ್
frame-next = ಮುಂದಿನ ಫ್ರೇಮ್
frame-position = ಫ್ರೇಮ್ { $number }, { $time }
frame-playing = ವೀಡಿಯೊ ಪ್ಲೇ ಆಗುತ್ತಿದೆ
frame-paused = { $time } ನಲ್ಲಿ ವೀಡಿಯೊವನ್ನು ವಿರಾಮಗೊಳಿಸಲಾಗಿದೆ

timeline-label = ಪ್ಲೇಬ್ಯಾಕ್ ಸ್ಥಾನ
timeline-position = { $duration } ನ { $position }
timeline-position-only = ಸ್ಥಾನ { $position }

frame-describe = ಚೌಕಟ್ಟನ್ನು ವಿವರಿಸಿ
frame-description = { $time } ನಲ್ಲಿ ಫ್ರೇಮ್: { $description }
section-media = ಮಾಧ್ಯಮ
section-frame = ಫ್ರೇಮ್
section-edit = ಸಂಪಾದನೆ
section-translation = ಅನುವಾದ
translation-language = ಉದ್ದೇಶಿತ ಭಾಷೆ: { $language }
translation-tone = ಟೋನ್: { $tone }
translation-tone-formal = ಔಪಚಾರಿಕ
translation-tone-informal = ಅನೌಪಚಾರಿಕ
translation-tone-neutral = ತಟಸ್ಥ
translation-tone-tecnico = ತಾಂತ್ರಿಕ
translation-tone-literario = ಸಾಹಿತ್ಯಿಕ
translation-glossary = ಪದಗಳ ಗ್ಲಾಸರಿ, ಪ್ರತಿ ಸಾಲಿಗೆ ಒಂದು, ಪದದಂತೆ: ಅನುವಾದ
translation-requirements = ಅನುವಾದಕ್ಕಾಗಿ ಕಸ್ಟಮ್ ಅವಶ್ಯಕತೆಗಳು
translation-button = ಎಲ್ಲಾ ಸಾಲುಗಳನ್ನು { $language } ಗೆ ಅನುವಾದಿಸಿ
translation-progress = ಅನುವಾದ ಪ್ರಗತಿ
translation-progress-text = ಅನುವಾದಿಸಲಾಗುತ್ತಿದೆ, ಬ್ಯಾಚ್ { $total } ರಲ್ಲಿ { $done }
translation-empty = ಅನುವಾದಿಸಲು ಇನ್ನೂ ಯಾವುದೇ ಸಾಲುಗಳಿಲ್ಲ.
status-translating = ಅನುವಾದಿಸಲಾಗುತ್ತಿದೆ...
status-translation-done = ಅನುವಾದ ಪೂರ್ಣಗೊಂಡಿದೆ: { $translated } ಸಾಲುಗಳನ್ನು ಅನುವಾದಿಸಲಾಗಿದೆ, { $failed } ವಿಫಲವಾಗಿದೆ.
status-translation-failed = ಅನುವಾದ ವಿಫಲವಾಗಿದೆ: { $error }
status-no-translation-route = ಯಾವುದೇ ಅನುವಾದ ಮಾದರಿಗಳನ್ನು ಕಾನ್ಫಿಗರ್ ಮಾಡಲಾಗಿಲ್ಲ. ಅವುಗಳನ್ನು ಸೆಟ್ಟಿಂಗ್‌ಗಳು, ವಿಭಾಗ 3 ರಲ್ಲಿ ಹೊಂದಿಸಿ.
list-row-translation-failed = { $text } (ಅನುವಾದಿತ)
frame-hint = { $frame }. ಬಾಣಗಳು: ಒಂದು ಚೌಕಟ್ಟನ್ನು ಸರಿಸಿ. ಕಂಟ್ರೋಲ್ ಡಿ: ಅದನ್ನು ವಿವರಿಸಿ.
frame-no-vision = ಯಾವುದೇ ದೃಷ್ಟಿ ಪೂರೈಕೆದಾರರನ್ನು ಕಾನ್ಫಿಗರ್ ಮಾಡಲಾಗಿಲ್ಲ.
status-focus-failed = ಆ ವಿಭಾಗದತ್ತ ಗಮನ ಹರಿದಿಲ್ಲ.
status-describing = ಚೌಕಟ್ಟನ್ನು ವಿವರಿಸಲಾಗುತ್ತಿದೆ...

detail-selected-line = ಆಯ್ಕೆ ಮಾಡಿದ ಸಾಲು
detail-text-label = ಪಠ್ಯ:
detail-text-help = ಆಯ್ಕೆ ಮಾಡಿದ ಸಾಲಿನ ಉಪಶೀರ್ಷಿಕೆ ಪಠ್ಯ
detail-start-label = ಆರಂಭ:
detail-end-label = ಅಂತ್ಯ:

mark-start = ಪ್ರಸ್ತುತ ಸ್ಥಾನದಲ್ಲಿ ಆರಂಭ ಗುರುತಿಸಿ ( [ )
mark-start-help = ಪ್ರಸ್ತುತ ಪ್ಲೇಬ್ಯಾಕ್ ಸ್ಥಾನದಲ್ಲಿ ಆರಂಭದ ಸಮಯ ಗುರುತಿಸಿ
mark-end = ಪ್ರಸ್ತುತ ಸ್ಥಾನದಲ್ಲಿ ಅಂತ್ಯ ಗುರುತಿಸಿ ( ] )
mark-end-help = ಪ್ರಸ್ತುತ ಪ್ಲೇಬ್ಯಾಕ್ ಸ್ಥಾನದಲ್ಲಿ ಅಂತ್ಯದ ಸಮಯ ಗುರುತಿಸಿ

play-pause = ಪ್ಲೇ / ವಿರಾಮ (ಸ್ಪೇಸ್)
play-pause-help = ಪ್ಲೇ ಮಾಡಿ ಅಥವಾ ವಿರಾಮ ಕೊಡಿ
playback-position = ಪ್ಲೇಬ್ಯಾಕ್ ಸ್ಥಾನ

dialog-filter-media = ಮಾಧ್ಯಮ ಫೈಲ್‌ಗಳು
dialog-filter-subtitles = ಉಪಶೀರ್ಷಿಕೆ ಕಡತಗಳು
dialog-filter-all = ಎಲ್ಲಾ ಫೈಲ್‌ಗಳು
dialog-format = ಫಾರ್ಮ್ಯಾಟ್
dialog-save-as = { $format } ಎಂದು ಉಳಿಸಿ

close = ಮುಚ್ಚಿ

language-announce = ಭಾಷೆ: { $language }
language-switch = ಇಂಟರ್ಫೇಸ್ ಅನ್ನು { $language } ಗೆ ಬದಲಿಸಿ
menu-settings = ಸೆಟ್ಟಿಂಗ್‌ಗಳು
menu-interface-language = ಇಂಟರ್ಫೇಸ್ ಭಾಷೆ: { $language }
menu-bar-name = ಸೆಟ್ಟಿಂಗ್‌ಗಳ ಮೆನು
status-label = ಸ್ಥಿತಿ

settings-title = AI ಪೂರೈಕೆದಾರರು
settings-base-url = ಮೂಲ URL
settings-api-key = API ಕೀ
settings-test-connection = ಸಂಪರ್ಕವನ್ನು ಪರೀಕ್ಷಿಸಿ
settings-testing = ಸಂಪರ್ಕವನ್ನು ಪರೀಕ್ಷಿಸಲಾಗುತ್ತಿದೆ...
settings-test-done = ಪೂರ್ಣಗೊಂಡಿದೆ
settings-test-failed = ವಿಫಲವಾಗಿದೆ
settings-connection-ok = ಸಂಪರ್ಕ ಯಶಸ್ವಿಯಾಗಿದೆ. ಲಭ್ಯವಿರುವ ಮಾದರಿಗಳು: { $count }
settings-connection-error = ದೋಷ: { $reason }
settings-api-key-from-env = ಪರಿಸರ ಚರ { $name } ಬಳಸಲಾಗುತ್ತಿದೆ
settings-api-key-save = ಸಿಸ್ಟಂ ಕೀರಿಂಗ್‌ನಲ್ಲಿ ಉಳಿಸಿ
settings-api-key-forget = ಸಿಸ್ಟಂ ಕೀರಿಂಗ್‌ನಿಂದ ತೆಗೆದುಹಾಕಿ
settings-api-key-stored = ಸಿಸ್ಟಂ ಕೀರಿಂಗ್‌ನಲ್ಲಿ ಉಳಿಸಲಾಗಿದೆ
settings-model = ಮಾದರಿ
settings-provider-local-whisper = ಸ್ಥಳೀಯ Whisper (ಕೀ ಬೇಕಿಲ್ಲ)
settings-save = ಸೆಟ್ಟಿಂಗ್‌ಗಳನ್ನು ಉಳಿಸಿ
settings-hint = ಸ್ಥಳೀಯ Whisper ಬಳಸಲು ವಿಳಾಸ ಖಾಲಿ ಬಿಡಿ.
status-settings-saved = ಸೆಟ್ಟಿಂಗ್‌ಗಳು ಉಳಿಸಲಾಗಿದೆ.
status-line-count = { $count ->
    [one] { $count_text } ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು
   *[other] { $count_text } ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು
}
error-missing-key = ದೂರದ ಪೂರೈಕೆದಾರರಿಗೆ API ಕೀ ಬೇಕು.
error-settings = ಸೆಟ್ಟಿಂಗ್‌ಗಳನ್ನು ಉಳಿಸಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ: { $error }
error-no-media = ಯಾವುದೇ ಮಾಧ್ಯಮ ಫೈಲ್ ತೆರೆದಿಲ್ಲ.

media-info = { $file } ನ ಮಾಧ್ಯಮ ಮಾಹಿತಿ
media-duration = ಅವಧಿ: { $duration }
media-no-duration = ಅವಧಿ: ಅಜ್ಞಾತ
media-audio = ಆಡಿಯೋ: { $channels } ಚಾನೆಲ್, { $rate } Hz
media-no-audio = ಆಡಿಯೋ ಟ್ರ್ಯಾಕ್ ಇಲ್ಲ
media-has-video = ವೀಡಿಯೊ ಟ್ರ್ಯಾಕ್: ಇದೆ
media-no-video = ವೀಡಿಯೊ ಟ್ರ್ಯಾಕ್: ಇಲ್ಲ

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ಪೂರೈಕೆದಾರರನ್ನು ಸೇರಿಸಿ
settings-section-providers = 2. ಕಾನ್ಫಿಗರ್ ಮಾಡಿದ ಪೂರೈಕೆದಾರರು
settings-section-chains = 3. ಪೂರೈಕೆದಾರ ಸರಪಳಿಗಳು
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ವಿಭಾಗ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } ರಲ್ಲಿ { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ಲಭ್ಯವಿದೆ
settings-add-pending = ಮೊದಲು ಅಗತ್ಯ ಕ್ಷೇತ್ರಗಳನ್ನು ಭರ್ತಿ ಮಾಡಿ
# El selector de modelos y su estado.
settings-model-selector = Whisper ಮಾದರಿ
settings-model-pending = { $name }: ಡೌನ್‌ಲೋಡ್ ಬಾಕಿ ಇದೆ
settings-model-downloading-name = { $name }: ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ... { $percent } %
settings-model-ready = { $name }: ಬಳಸಲು ಸಿದ್ಧ
settings-model-delete = ಮಾದರಿ { $name } ಅನ್ನು ತೆಗೆದುಹಾಕಿ
settings-model-deleted = ಮಾದರಿ { $name } ತೆಗೆದುಹಾಕಲಾಗಿದೆ
settings-model-delete-failed = ಮಾದರಿಯನ್ನು ತೆಗೆದುಹಾಕಲಾಗಲಿಲ್ಲ: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper ಮಾದರಿಗಳು






settings-providers = ಪೂರೈಕೆದಾರರು
settings-provider = ಪೂರೈಕೆದಾರ
settings-identifier = ಗುರುತಿಸುವಿಕೆ
settings-name = ಹೆಸರು
settings-api-flavour = API ಉಪಭಾಷೆ
settings-credential-kind = ರುಜುವಾತಿನ ಪ್ರಕಾರ
settings-credential-env = ಪರಿಸರ ಚರ
settings-credential-keyring = ಸಿಸ್ಟಂ ಕೀರಿಂಗ್
settings-credential-none = ಯಾವುದೂ ಇಲ್ಲ (ಸ್ಥಳೀಯ ಸೇವೆ)
settings-credential-name = ಚರ ಅಥವಾ ಕೀರಿಂಗ್ ನಮೂದಿನ ಹೆಸರು
settings-credential-missing = ರುಜುವಾತಿನ ಹೆಸರು ಕಾಣುತ್ತಿಲ್ಲ.
settings-capabilities = ಸಾಮರ್ಥ್ಯಗಳು
settings-add-provider = ಪೂರೈಕೆದಾರರನ್ನು ಸೇರಿಸಿ
settings-edit = ಸಂಪಾದಿಸಿ
settings-remove = ತೆಗೆದುಹಾಕಿ
settings-remove-confirm = ಪೂರೈಕೆದಾರ { $name} ಅನ್ನು ತೆಗೆದುಹಾಕಬೇಕೇ?
settings-cancel = ರದ್ದುಮಾಡಿ
settings-remove-yes = ಹೌದು, ತೆಗೆದುಹಾಕಿ
settings-remove-no = ಇಲ್ಲ
settings-move-up = ಮೇಲಕ್ಕೆ ಸರಿಸಿ
settings-move-down = ಕೆಳಕ್ಕೆ ಸರಿಸಿ
settings-add-to-chain = ಸರಪಳಿಗೆ ಸೇರಿಸಿ
settings-no-chain = ಸರಪಳಿ ಇಲ್ಲ: ಇನ್ನೂ ಯಾರೂ ಸೇವೆ ಸಲ್ಲಿಸುತ್ತಿಲ್ಲ
settings-ready = ಸಿದ್ಧ
settings-unavailable = ಲಭ್ಯವಿಲ್ಲ: { $reason }
settings-status = ಸೆಟ್ಟಿಂಗ್ಸ್ಗಳ ಸ್ಥಿತಿ
settings-saved = ಸೆಟ್ಟಿಂಗ್ಸ್ ಉಳಿಸಲಾಗಿದೆ.
settings-provider-saved = ಪೂರೈಕೆದಾರ ಉಳಿಸಲಾಗಿದೆ.
settings-provider-removed = ಪೂರೈಕೆದಾರ ತೆಗೆದುಹಾಕಲಾಗಿದೆ.
settings-done = ಮುಗಿದಿದೆ.
# ── Componentes locales ────────────────────
settings-local-components = ಸ್ಥಳೀಯ ಘಟಕಗಳು
settings-local-intro = ಈ ಪುಟದ ಎಲ್ಲವೂ ನಿಮ್ಮ ಸ್ವಂತ ಫೋಲ್ಡರ್‌ಗೆ ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತದೆ. ಸಿಸ್ಟಂನಲ್ಲಿ ಏನನ್ನೂ ಸ್ಥಾಪಿಸುವುದಿಲ್ಲ.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ಆಡಿಯೋ ಮತ್ತು ವಿಡಿಯೋ ಸಂಸ್ಕರಿಸಲು FFmpeg ಬೇಕು. ಅದಿಲ್ಲದೆ ಅಪ್ಲಿಕೇಶನ್ ವಿಡಿಯೋ ಫೈಲ್‌ಗಳನ್ನು ಪ್ರತಿಲೇಖನ ಮಾಡಲಾರದು.
settings-ffmpeg-install = FFmpeg ಪರಿಶೀಲಿಸಿ ಅಥವಾ ಸ್ಥಾಪಿಸಿ
settings-ffmpeg-installed = { $path } ನಲ್ಲಿ ಸ್ಥಾಪಿಸಲಾಗಿದೆ
settings-ffmpeg-missing = ಕಂಡುಬಂದಿಲ್ಲ
settings-ffmpeg-downloading = ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ...
settings-ffmpeg-progress = ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ: { $percent } %
settings-ffmpeg-unpacking = ಬಿಚ್ಚುತ್ತಿದೆ...
settings-whisper-engine = Whisper ಎಂಜಿನ್
settings-whisper-help = ಎಂಜಿನ್ ಸೇರಿಸಲಾಗಿಲ್ಲ. ಕೆಳಗಿನ ಬಟನ್‌ನೊಂದಿಗೆ ಅದನ್ನು ಡೌನ್‌ಲೋಡ್ ಮಾಡಿ ಅಥವಾ https://github.com/ggml-org/whisper.cpp ನಿಂದ ಕೈಯಿಂದ whisper.cpp ಅನ್ನು ಸ್ಥಾಪಿಸಿ. ಅಪ್ಲಿಕೇಶನ್ ಸ್ವತಃ ಪಿಸುಮಾತು-ಕ್ಲೈ ಅನ್ನು ಕಂಡುಕೊಳ್ಳುತ್ತದೆ: PATH ನಲ್ಲಿ, ಅಪ್ಲಿಕೇಶನ್‌ನ ಪಕ್ಕದಲ್ಲಿ ಅಥವಾ ಅದನ್ನು ಈಗಾಗಲೇ ಕಾನ್ಫಿಗರ್ ಮಾಡಲಾಗಿದೆ.
settings-whisper-download = whisper.cpp ಅನ್ನು ಪರಿಶೀಲಿಸಿ ಅಥವಾ ಡೌನ್‌ಲೋಡ್ ಮಾಡಿ
settings-models = GGML ಮಾದರಿಗಳು
settings-model-download = ಡೌನ್‌ಲೋಡ್
settings-model-cached = ಕ್ಯಾಶ್‌ನಲ್ಲಿ
settings-model-downloading = ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ...
settings-tree-announce = ವಿಭಾಗಗಳ ಮರ: { $section }
settings-tree-focus-failed = ವಿಭಾಗಗಳ ಮರಕ್ಕೆ ಫೋಕಸ್ ಅನ್ನು ಸರಿಸಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ.
settings-method-title = ಅದನ್ನು ಹೇಗೆ ಸ್ಥಾಪಿಸುವುದು
settings-method-ask = ಅನುಸ್ಥಾಪನಾ ವಿಧಾನವನ್ನು ಆರಿಸಿ:
settings-method-download = ನೇರ ಡೌನ್ಲೋಡ್
settings-method-install = ಸ್ಥಾಪಿಸಿ
settings-method-none = ಯಾವುದೇ ಸ್ಥಾಪಿಸಲಾದ ಉಪಕರಣವು ಇದನ್ನು ಸ್ವಂತವಾಗಿ ಹೇಗೆ ಮಾಡಬೇಕೆಂದು ತಿಳಿದಿಲ್ಲ.
settings-method-failed = { $method } ಇದನ್ನು ಸ್ಥಾಪಿಸಲಾಗಲಿಲ್ಲ: { $reason }. ಇದು ಪ್ರಯತ್ನಿಸಿದೆ: { $command }
settings-path-added = PATH ಗೆ ಫೋಲ್ಡರ್ ಸೇರಿಸಲಾಗಿದೆ: { $path } ({ $before } -> { $after } ನಮೂದುಗಳು).
settings-path-already = { $path } ಫೋಲ್ಡರ್ ಈಗಾಗಲೇ PATH ನಲ್ಲಿದೆ ({ $before } ನಮೂದುಗಳು).
settings-path-restart = ಈಗಾಗಲೇ ತೆರೆದಿರುವ ಪ್ರೋಗ್ರಾಂಗಳು ಅದನ್ನು ನೋಡುವಂತೆ ಸೈನ್ ಔಟ್ ಮಾಡಿ ಮತ್ತು ಹಿಂತಿರುಗಿ.
settings-path-failed = { $path } ಅನ್ನು PATH ಗೆ ಸೇರಿಸಲಾಗಲಿಲ್ಲ: { $reason }
settings-model-no-engine = ಮಾದರಿಗಳು whisper.cpp ಎಂಜಿನ್‌ನ ಮಾದರಿಗಳ ಫೋಲ್ಡರ್‌ನಲ್ಲಿ ವಾಸಿಸುತ್ತವೆ, ಆದ್ದರಿಂದ ಎಂಜಿನ್ ಮೊದಲು ಬರುತ್ತದೆ: ಮೇಲಿನ ಬಟನ್ ಬಳಸಿ.
settings-discovery-started = ಮಾದರಿ ಸಾಮರ್ಥ್ಯಗಳನ್ನು ಅನ್ವೇಷಿಸಲಾಗುತ್ತಿದೆ...
settings-discovery-done = { $models } ಮಾದರಿಗಳು, { $confirmed } ದೃಢಪಡಿಸಿದ ಸಾಮರ್ಥ್ಯದೊಂದಿಗೆ.
settings-discovery-failed = ಪೂರೈಕೆದಾರರನ್ನು ಉಳಿಸಲಾಗಿದೆ, ಆದರೆ ಅದರ ಸಾಮರ್ಥ್ಯಗಳನ್ನು ಕಂಡುಹಿಡಿಯಲಾಗಲಿಲ್ಲ: { $reason }
settings-discovery-no-key = ಪೂರೈಕೆದಾರರನ್ನು ಉಳಿಸಲಾಗಿದೆ. ಅದರ ಸಾಮರ್ಥ್ಯಗಳನ್ನು ಕಂಡುಹಿಡಿಯಲು ಯಾವುದೇ ಕೀಲಿಯಿಲ್ಲ.
settings-chain-title = ಕೌಶಲ್ಯದಿಂದ ಮಾದರಿ ಸರಪಳಿ
settings-chain-capability = ಕೌಶಲ್ಯ
settings-chain-capability-name = ಚೈನ್ ಕೌಶಲ್ಯ
settings-chain-add = { $capability } ಸರಣಿಗೆ ಮಾದರಿಯನ್ನು ಸೇರಿಸಿ
settings-chain-add-empty = ಈ ಕೌಶಲ್ಯಕ್ಕಾಗಿ ಯಾವುದೇ ಮಾದರಿಗಳನ್ನು ಕಂಡುಹಿಡಿಯಲಾಗಿಲ್ಲ. Ctrl+1 ನಲ್ಲಿ ಪೂರೈಕೆದಾರರನ್ನು ಕಾನ್ಫಿಗರ್ ಮಾಡಿ.
settings-chain-empty = { $capability } ಸರಣಿಯಲ್ಲಿ ಇನ್ನೂ ಯಾವುದೇ ಮಾದರಿ ಇಲ್ಲ.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } ನ { $model } ಅನ್ನು ಮೇಲಕ್ಕೆ ಸರಿಸಿ, ಆದ್ಯತೆ { $position }
settings-chain-down = { $provider } ನ { $model } ಅನ್ನು ಕೆಳಕ್ಕೆ ಸರಿಸಿ, ಆದ್ಯತೆ { $position }
settings-chain-remove = ಸರಪಳಿಯಿಂದ { $provider } ನ { $model } ಅನ್ನು ತೆಗೆದುಹಾಕಿ
settings-chain-capability-changed = ಕೌಶಲ್ಯ: { $capability }
settings-chain-model-added = { $model } { $capability } ಸರಣಿಗೆ ಸೇರಿಸಲಾಗಿದೆ
settings-chain-model-removed = { $model } ಸರಪಳಿಯಿಂದ ತೆಗೆದುಹಾಕಲಾಗಿದೆ
settings-chain-default-model = ಡ
settings-provider-added-cleared = ಪೂರೈಕೆದಾರ { $id } ಸೇರಿಸಲಾಗಿದೆ. ಫಾರ್ಮ್ ತೆರವುಗೊಳಿಸಲಾಗಿದೆ.
settings-chain-list-name = { $capability } ಸರಪಳಿಯಲ್ಲಿನ ಮಾದರಿಗಳು
settings-chain-row-accessible = ಮಾದರಿ { $model }, ಪೂರೈಕೆದಾರ { $provider }, ಆದ್ಯತೆ { $position }
settings-saved-reloaded = ಉಳಿಸಲಾಗಿದೆ. ಸೇವೆಯು ಈಗಾಗಲೇ ಹೊಸ ಸಂರಚನೆಯನ್ನು ಬಳಸುತ್ತಿದೆ (ಪರಿಷ್ಕರಣೆ { $revision }).
settings-saved-without-service = ಉಳಿಸಲಾಗಿದೆ. ಸೇವೆ ಚಾಲನೆಯಲ್ಲಿಲ್ಲ; ಅದು ಪ್ರಾರಂಭವಾದಾಗ ಈ ಸಂರಚನೆಯನ್ನು ಬಳಸುತ್ತದೆ.
settings-saved-not-applied = ಉಳಿಸಲಾಗಿದೆ, ಆದರೆ ಸೇವೆಯು ಅದನ್ನು ಅನ್ವಯಿಸಲಿಲ್ಲ: { $reason }
settings-chain-add-complete = ಇದನ್ನು ಮಾಡಬಹುದಾದ ಪ್ರತಿಯೊಂದು ಕಂಡುಹಿಡಿದ ಮಾದರಿಯು ಈಗಾಗಲೇ ಸರಪಳಿಯಲ್ಲಿದೆ. ಅದನ್ನು ಬದಲಾಯಿಸಲು ಒಂದನ್ನು ತೆಗೆದುಹಾಕಿ.
transcribe-dialog-title = ಮಾಧ್ಯಮವನ್ನು ಲಿಪ್ಯಂತರ ಮಾಡಿ
transcribe-dialog-language = ಆಡಿಯೋ ಭಾಷೆ
transcribe-action = ಲಿಪ್ಯಂತರ
cancel = ರದ್ದುಮಾಡಿ
settings-api-key-add = ಕೀ ಸೇರಿಸಿ
settings-api-key-manage = ಕೀಲಿಯನ್ನು ನಿರ್ವಹಿಸಿ
settings-api-key-create = ರಚಿಸಿ
settings-api-key-replace = ಬದಲಾಯಿಸಿ
settings-api-key-close = ಮುಚ್ಚಿ
settings-api-key-dialog-title = API ಕೀ
settings-api-key-target-env = ಪರಿಸರ ವೇರಿಯಬಲ್ { $name } ಅನ್ನು ರಚಿಸಲಾಗುತ್ತದೆ
settings-api-key-target-store = ಇದನ್ನು ಸಿಸ್ಟಂ ಸ್ಟೋರ್‌ನಲ್ಲಿ { $name } ಎಂದು ಉಳಿಸಲಾಗುತ್ತದೆ
settings-api-key-present = { $where } ನಲ್ಲಿ ಈಗಾಗಲೇ ಕೀ ಇದೆ
settings-api-key-absent = { $where } ನಲ್ಲಿ ಯಾವುದೇ ಕೀ ಇಲ್ಲ
settings-api-key-needs-name = ರುಜುವಾತುಗಳಿಗೆ ಮೊದಲು ಹೆಸರನ್ನು ನೀಡಿ
settings-api-key-deleted = ಕೀಲಿಯನ್ನು ಅಳಿಸಲಾಗಿದೆ
settings-api-key-restart = ಸೇವೆಯನ್ನು ಮರುಪ್ರಾರಂಭಿಸಿ ಆದ್ದರಿಂದ ಅದು ನೋಡುತ್ತದೆ
settings-api-key-not-needed = This provider does not use a key
