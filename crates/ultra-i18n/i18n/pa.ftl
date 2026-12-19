# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Punjabi (pa).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El panyabí no marca el plural tras un numeral, así que las dos ramas dicen lo mismo; se conserva
# la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = ਇੱਕ ਪਹੁੰਚਯੋਗ ਸਬਟਾਈਟਲ ਸੰਪਾਦਕ, ਜੋ ਸਥਾਨਕ Whisper ਨਾਲ ਸਵੈਚਾਲਿਤ ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਅਤੇ ਕੀਬੋਰਡ ਤੋਂ ਸਮਾਂ ਨਿਰਧਾਰਨ ਨੂੰ ਜੋੜਦਾ ਹੈ। Ultra ਪਹੁੰਚਯੋਗ ਸਾਫਟਵੇਅਰ ਪਰਿਵਾਰ ਦਾ ਹਿੱਸਾ।

status-ready = ਤਿਆਰ।
status-loaded = ਲੋਡ ਹੋਇਆ: { $file }
status-mark-start = { $time } 'ਤੇ ਸ਼ੁਰੂਆਤ ਨਿਸ਼ਾਨਿਤ ਕੀਤੀ।
status-mark-snapped = ਕਟ ਨੂੰ ਸਭ ਤੋਂ ਨੇੜਲੇ ਸ਼ਬਦ 'ਤੇ ਭੇਜਿਆ ਗਿਆ: { $time }
status-mark-snapped-start = { $time } (ਸ਼ਬਦ ਦਾ ਕਿਨਾਰਾ) 'ਤੇ ਮਾਰਕ ਕੀਤਾ ਸ਼ੁਰੂ ਕਰੋ
status-mark-snapped-end = { $time } (ਸ਼ਬਦ ਦਾ ਕਿਨਾਰਾ) 'ਤੇ ਅੰਤ ਚਿੰਨ੍ਹਿਤ ਕੀਤਾ ਗਿਆ ਹੈ
status-word-no-fallback = ਸ਼ਬਦ-ਪੱਧਰੀ ਲਿਪੀਅੰਤਰਨ ਦਾ ਕੋਈ ਬਾਹਰੀ ਬਦਲ ਨਹੀਂ ਹੈ। ਜੇ Groq ਉਪਲਬਧ ਨਹੀਂ ਹੈ, ਤਾਂ ਸ਼ਬਦਾਂ ਦੇ ਸਮੇਂ ਤੋਂ ਬਿਨਾਂ ਲਿਪੀਅੰਤਰਨ ਕੀਤਾ ਜਾਵੇਗਾ।
status-mark-end = { $time } 'ਤੇ ਅੰਤ ਨਿਸ਼ਾਨਿਤ ਕੀਤਾ।
status-transcribing = ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਕਰਨਾ — ਲੰਬੀਆਂ ਫਾਈਲਾਂ ਲਈ ਇਸ ਵਿੱਚ ਕੁਝ ਸਮਾਂ ਲੱਗ ਸਕਦਾ ਹੈ...
status-transcription-failed = ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਅਸਫਲ: { $error }

status-transcription-done = { $count ->
    [one] ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਪੂਰਾ: { $count_text } ਲਾਈਨ। ਸਮਾਂ ਜਾਂਚੋ ਅਤੇ ਲੋੜ ਹੋਵੇ ਤਾਂ ਸੁਧਾਰੋ।
   *[other] ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਪੂਰਾ: { $count_text } ਲਾਈਨ। ਸਮਾਂ ਜਾਂਚੋ ਅਤੇ ਲੋੜ ਹੋਵੇ ਤਾਂ ਸੁਧਾਰੋ।
}

status-imported = { $count ->
    [one] { $file } ਤੋਂ { $count_text } ਲਾਈਨ ਆਯਾਤ ਕੀਤੀ।
   *[other] { $file } ਤੋਂ { $count_text } ਲਾਈਨ ਆਯਾਤ ਕੀਤੀ।
}

status-exported = { $count ->
    [one] { $file } ਵਿੱਚ { $count_text } ਲਾਈਨ ਨਿਰਯਾਤ ਕੀਤੀ।
   *[other] { $file } ਵਿੱਚ { $count_text } ਲਾਈਨ ਨਿਰਯਾਤ ਕੀਤੀ।
}

status-exported-without-words = ਸ਼ਬਦ-ਪੱਧਰ ਦੇ ਚਿੰਨ੍ਹ { $format } ਫਾਰਮੈਟ ਵਿੱਚ ਸੁਰੱਖਿਅਤ ਨਹੀਂ ਕੀਤੇ ਗਏ ਹਨ।



error-whisper-not-found = ਵਿਸਪਰ ਇੰਜਣ ਨਹੀਂ ਮਿਲਿਆ। ਇਸਨੂੰ ਸੈਟਿੰਗ ਵਿੰਡੋ ਤੋਂ ਲੋਕਲ ਕੰਪੋਨੈਂਟਸ ਵਿੱਚ ਡਾਊਨਲੋਡ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ; ਇਹ whisper.cpp ਹੈ, ਪਾਈਥਨ ਸੰਸਕਰਣ ਨਹੀਂ। ਪ੍ਰੋਜੈਕਟ ਪੰਨਾ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper ਪ੍ਰਕਿਰਿਆ ਸ਼ੁਰੂ ਨਹੀਂ ਹੋ ਸਕੀ।
error-whisper-no-output = Whisper ਖਤਮ ਹੋਇਆ, ਪਰ .srt ਫਾਈਲ ਨਹੀਂ ਬਣੀ।
error-open-media = ਫਾਈਲ ਖੋਲ੍ਹੀ ਨਹੀਂ ਜਾ ਸਕੀ: { $error }

toolbar-open-media = ਮੀਡੀਆ ਖੋਲ੍ਹੋ...
toolbar-open-media-help = ਮੀਡੀਆ ਫਾਈਲ ਖੋਲ੍ਹੋ
toolbar-transcribe = ਮੀਡੀਆ ਪ੍ਰਤੀਲਿਪੀ
toolbar-transcribe-help = ਮੀਡੀਆ ਫਾਈਲ ਨੂੰ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਕਰੋ
toolbar-import-subtitles = ਉਪਸਿਰਲੇਖ ਆਯਾਤ ਕਰੋ
toolbar-import-subtitles-help = ਇੱਕ ਉਪਸਿਰਲੇਖ ਫਾਈਲ ਆਯਾਤ ਕਰੋ
toolbar-export-subtitles = ਉਪਸਿਰਲੇਖ ਨਿਰਯਾਤ ਕਰੋ
toolbar-export-subtitles-help = ਉਪਸਿਰਲੇਖਾਂ ਨੂੰ ਇੱਕ ਫਾਈਲ ਵਿੱਚ ਨਿਰਯਾਤ ਕਰੋ
toolbar-new-line = ਨਵੀਂ ਲਾਈਨ (Ctrl+N)
toolbar-new-line-help = ਨਵੀਂ ਸਬਟਾਈਟਲ ਲਾਈਨ ਸ਼ਾਮਲ ਕਰੋ
toolbar-delete-line = ਲਾਈਨ ਮਿਟਾਓ
toolbar-delete-line-help = ਚੁਣੀ ਹੋਈ ਸਬਟਾਈਟਲ ਲਾਈਨ ਮਿਟਾਓ

list-captions = ਸਬਟਾਈਟਲ ਲਾਈਨਾਂ
column-start = ਸ਼ੁਰੂਆਤ
column-end = ਅੰਤ
column-text = ਟੈਕਸਟ

caption-row-label = { $total } ਦਾ { $number }: { $start } ਤੋਂ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total } ਦਾ { $number }: { $start } – { $end } { $text }
list-empty-line = ਖਾਲੀ ਲਾਈਨ
list-line-shortened = { $text }…

words-show = ਸ਼ਬਦ ਦਿਖਾਓ
words-hide = ਸ਼ਬਦ ਲੁਕਾਓ
words-count = { $count } ਸ਼ਬਦ
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } ਲਾਈਨ ਦੇ ਸ਼ਬਦ: { $words }
words-hidden = ਲਫ਼ਜ਼ ਲੁਕਾਏ ਗਏ
words-none = ਇਸ ਲਾਈਨ ਵਿੱਚ ਕੋਈ ਸ਼ਬਦ ਨਹੀਂ ਹਨ।

frame-label = ਵੀਡੀਓ ਫਰੇਮ
frame-label-state = { $label }: { $state }
frame-previous = ਪਿਛਲਾ ਫਰੇਮ
frame-next = ਅਗਲਾ ਫਰੇਮ
frame-position = ਫ੍ਰੇਮ { $number }, { $time }
frame-playing = ਵੀਡੀਓ ਚੱਲ ਰਿਹਾ ਹੈ
frame-paused = ਵੀਡੀਓ ਨੂੰ { $time } 'ਤੇ ਰੋਕਿਆ ਗਿਆ ਹੈ

timeline-label = ਪਲੇਬੈਕ ਸਥਿਤੀ
timeline-position = { $duration } ਦਾ { $position }
timeline-position-only = ਸਥਿਤੀ { $position }

frame-describe = ਫਰੇਮ ਦਾ ਵਰਣਨ ਕਰੋ
frame-description = { $time } 'ਤੇ ਫ੍ਰੇਮ: { $description }
section-media = ਮੀਡੀਆ
section-frame = ਫਰੇਮ
section-edit = ਸੰਪਾਦਨ
section-translation = ਅਨੁਵਾਦ
translation-language = ਟੀਚਾ ਭਾਸ਼ਾ: { $language }
translation-tone = ਟੋਨ: { $tone }
translation-tone-formal = ਰਸਮੀ
translation-tone-informal = ਗੈਰ ਰਸਮੀ
translation-tone-neutral = ਨਿਰਪੱਖ
translation-tone-tecnico = ਤਕਨੀਕੀ
translation-tone-literario = ਸਾਹਿਤਕ
translation-glossary = ਸ਼ਬਦਾਂ ਦੀ ਸ਼ਬਦਾਵਲੀ, ਇੱਕ ਪ੍ਰਤੀ ਲਾਈਨ, ਸ਼ਬਦ ਦੇ ਰੂਪ ਵਿੱਚ: ਅਨੁਵਾਦ
translation-requirements = ਅਨੁਵਾਦ ਲਈ ਕਸਟਮ ਲੋੜਾਂ
translation-button = ਸਾਰੀਆਂ ਲਾਈਨਾਂ ਦਾ { $language } ਵਿੱਚ ਅਨੁਵਾਦ ਕਰੋ
translation-progress = ਅਨੁਵਾਦ ਦੀ ਪ੍ਰਗਤੀ
translation-progress-text = ਅਨੁਵਾਦ ਕਰਨਾ, { $total } ਦਾ ਬੈਚ { $done }
translation-empty = ਅਜੇ ਤੱਕ ਅਨੁਵਾਦ ਕਰਨ ਲਈ ਕੋਈ ਲਾਈਨਾਂ ਨਹੀਂ ਹਨ।
status-translating = ਅਨੁਵਾਦ ਕੀਤਾ ਜਾ ਰਿਹਾ ਹੈ...
status-translation-done = ਅਨੁਵਾਦ ਸਮਾਪਤ: { $translated } ਲਾਈਨਾਂ ਅਨੁਵਾਦ, { $failed } ਅਸਫਲ।
status-translation-failed = ਅਨੁਵਾਦ ਅਸਫਲ ਹੋਇਆ: { $error }
status-no-translation-route = ਇੱਥੇ ਕੋਈ ਅਨੁਵਾਦ ਮਾਡਲ ਕੌਂਫਿਗਰ ਨਹੀਂ ਕੀਤੇ ਗਏ ਹਨ। ਉਹਨਾਂ ਨੂੰ ਸੈਟਿੰਗਾਂ, ਸੈਕਸ਼ਨ 3 ਵਿੱਚ ਸੈੱਟ ਕਰੋ।
list-row-translation-failed = { $text } (ਅਨੁਵਾਦਿਤ)
frame-hint = { $frame }। ਤੀਰ: ਇੱਕ ਫਰੇਮ ਨੂੰ ਹਿਲਾਓ। ਕੰਟਰੋਲ ਡੀ: ਇਸਦਾ ਵਰਣਨ ਕਰੋ।
frame-no-vision = ਕੋਈ ਦਰਸ਼ਨ ਪ੍ਰਦਾਤਾ ਕੌਂਫਿਗਰ ਨਹੀਂ ਕੀਤਾ ਗਿਆ ਹੈ।
status-focus-failed = ਫੋਕਸ ਉਸ ਭਾਗ ਵੱਲ ਨਹੀਂ ਗਿਆ।
status-describing = ਫਰੇਮ ਦਾ ਵਰਣਨ...

detail-selected-line = ਚੁਣੀ ਹੋਈ ਲਾਈਨ
detail-text-label = ਟੈਕਸਟ:
detail-text-help = ਚੁਣੀ ਹੋਈ ਲਾਈਨ ਦਾ ਸਬਟਾਈਟਲ ਟੈਕਸਟ
detail-start-label = ਸ਼ੁਰੂਆਤ:
detail-end-label = ਅੰਤ:

mark-start = ਮੌਜੂਦਾ ਸਥਾਨ 'ਤੇ ਸ਼ੁਰੂਆਤ ਨਿਸ਼ਾਨਿਤ ਕਰੋ ( [ )
mark-start-help = ਮੌਜੂਦਾ ਪਲੇਬੈਕ ਸਥਾਨ 'ਤੇ ਸ਼ੁਰੂਆਤ ਦਾ ਸਮਾਂ ਨਿਸ਼ਾਨਿਤ ਕਰੋ
mark-end = ਮੌਜੂਦਾ ਸਥਾਨ 'ਤੇ ਅੰਤ ਨਿਸ਼ਾਨਿਤ ਕਰੋ ( ] )
mark-end-help = ਮੌਜੂਦਾ ਪਲੇਬੈਕ ਸਥਾਨ 'ਤੇ ਅੰਤ ਦਾ ਸਮਾਂ ਨਿਸ਼ਾਨਿਤ ਕਰੋ

play-pause = ਚਲਾਓ / ਰੋਕੋ (ਸਪੇਸ)
play-pause-help = ਚਲਾਓ ਜਾਂ ਰੋਕੋ
playback-position = ਪਲੇਬੈਕ ਸਥਾਨ

dialog-filter-media = ਮੀਡੀਆ ਫਾਈਲਾਂ
dialog-filter-subtitles = ਉਪਸਿਰਲੇਖ ਫਾਈਲਾਂ
dialog-filter-all = ਸਾਰੀਆਂ ਫਾਈਲਾਂ
dialog-format = ਫਾਰਮੈਟ
dialog-save-as = { $format } ਵਜੋਂ ਸੁਰੱਖਿਅਤ ਕਰੋ

close = ਬੰਦ ਕਰੋ

language-announce = ਭਾਸ਼ਾ: { $language }
language-switch = ਇੰਟਰਫੇਸ ਨੂੰ { $language } ਵਿੱਚ ਬਦਲੋ
menu-settings = ਸੈਟਿੰਗਾਂ
menu-interface-language = ਇੰਟਰਫੇਸ ਭਾਸ਼ਾ: { $language }
menu-bar-name = ਸੈਟਿੰਗਾਂ ਮੀਨੂ
status-label = ਸਥਿਤੀ

settings-title = AI ਪ੍ਰਦਾਤਾ
settings-base-url = ਆਧਾਰ URL
settings-api-key = API ਕੁੰਜੀ
settings-test-connection = ਕਨੈਕਸ਼ਨ ਦੀ ਜਾਂਚ ਕਰੋ
settings-testing = ਕਨੈਕਸ਼ਨ ਦੀ ਜਾਂਚ ਹੋ ਰਹੀ ਹੈ...
settings-test-done = ਪੂਰਾ ਹੋਇਆ
settings-test-failed = ਅਸਫਲ
settings-connection-ok = ਕਨੈਕਸ਼ਨ ਸਫਲ। ਉਪਲਬਧ ਮਾਡਲ: { $count }
settings-connection-error = ਗਲਤੀ: { $reason }
settings-api-key-from-env = ਵਾਤਾਵਰਣ ਵੇਰੀਏਬਲ { $name } ਵਰਤਿਆ ਜਾ ਰਿਹਾ ਹੈ
settings-api-key-save = ਸਿਸਟਮ ਕੀਰਿੰਗ ਵਿੱਚ ਸੰਭਾਲੋ
settings-api-key-forget = ਸਿਸਟਮ ਕੀਰਿੰਗ ਤੋਂ ਹਟਾਓ
settings-api-key-stored = ਸਿਸਟਮ ਕੀਰਿੰਗ ਵਿੱਚ ਸੰਭਾਲਿਆ ਗਿਆ
settings-model = ਮਾਡਲ
settings-provider-local-whisper = ਸਥਾਨਕ Whisper (ਕੁੰਜੀ ਲੋੜੀਂਦੀ ਨਹੀਂ)
settings-save = ਸੈਟਿੰਗਾਂ ਸੰਭਾਲੋ
settings-hint = ਸਥਾਨਕ Whisper ਵਰਤਣ ਲਈ ਪਤਾ ਖਾਲੀ ਛੱਡੋ।
status-settings-saved = ਸੈਟਿੰਗਾਂ ਸੰਭਾਲੀਆਂ।
status-line-count = { $count ->
    [one] { $count_text } ਸਬਟਾਈਟਲ ਲਾਈਨ
   *[other] { $count_text } ਸਬਟਾਈਟਲ ਲਾਈਨ
}
error-missing-key = ਦੂਰਲੇ ਪ੍ਰਦਾਤਾ ਨੂੰ API ਕੁੰਜੀ ਲੋੜੀਂਦੀ ਹੈ।
error-settings = ਸੈਟਿੰਗਾਂ ਸੰਭਾਲੀਆਂ ਨਹੀਂ ਜਾ ਸਕੀਆਂ: { $error }
error-no-media = ਕੋਈ ਮੀਡੀਆ ਫਾਈਲ ਖੁੱਲ੍ਹੀ ਨਹੀਂ।

media-info = { $file } ਦੀ ਮੀਡੀਆ ਜਾਣਕਾਰੀ
media-duration = ਸਮਾਂ: { $duration }
media-no-duration = ਸਮਾਂ: ਅਣਜਾਣ
media-audio = ਆਡੀਓ: { $channels } ਚੈਨਲ, { $rate } Hz
media-no-audio = ਆਡੀਓ ਟ੍ਰੈਕ ਨਹੀਂ
media-has-video = ਵੀਡੀਓ ਟ੍ਰੈਕ: ਹੈ
media-no-video = ਵੀਡੀਓ ਟ੍ਰੈਕ: ਨਹੀਂ

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ਪ੍ਰਦਾਤਾ ਸ਼ਾਮਲ ਕਰੋ
settings-section-providers = 2. ਕੌਂਫਿਗਰ ਕੀਤੇ ਪ੍ਰਦਾਤਾ
settings-section-chains = 3. ਪ੍ਰਦਾਤਾ ਲੜੀਆਂ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ਭਾਗ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } ਵਿੱਚੋਂ { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ਉਪਲਬਧ
settings-add-pending = ਪਹਿਲਾਂ ਲੋੜੀਂਦੇ ਖੇਤਰ ਭਰੋ
# El selector de modelos y su estado.
settings-model-selector = Whisper ਮਾਡਲ
settings-model-pending = { $name }: ਡਾਊਨਲੋਡ ਬਾਕੀ ਹੈ
settings-model-downloading-name = { $name }: ਡਾਊਨਲੋਡ ਹੋ ਰਿਹਾ ਹੈ... { $percent } %
settings-model-ready = { $name }: ਵਰਤੋਂ ਲਈ ਤਿਆਰ
settings-model-delete = ਮਾਡਲ { $name } ਹਟਾਓ
settings-model-deleted = ਮਾਡਲ { $name } ਹਟਾਇਆ ਗਿਆ
settings-model-delete-failed = ਮਾਡਲ ਹਟਾਇਆ ਨਹੀਂ ਜਾ ਸਕਿਆ: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper ਮਾਡਲ






settings-providers = ਪ੍ਰਦਾਤਾ
settings-provider = ਪ੍ਰਦਾਤਾ
settings-identifier = ਪਛਾਣਕਰਤਾ
settings-name = ਨਾਮ
settings-api-flavour = API ਬੋਲੀ
settings-credential-kind = ਪ੍ਰਮਾਣ ਦੀ ਕਿਸਮ
settings-credential-env = ਵਾਤਾਵਰਣ ਚਰ
settings-credential-keyring = ਸਿਸਟਮ ਕੀਰਿੰਗ
settings-credential-none = ਕੋਈ ਨਹੀਂ (ਸਥਾਨਕ ਸੇਵਾ)
settings-credential-name = ਚਰ ਜਾਂ ਕੀਰਿੰਗ ਐਂਟਰੀ ਦਾ ਨਾਮ
settings-credential-missing = ਪ੍ਰਮਾਣ ਦਾ ਨਾਮ ਗੁੰਮ ਹੈ।
settings-capabilities = ਸਮਰੱਥਾਵਾਂ
settings-add-provider = ਪ੍ਰਦਾਤਾ ਸ਼ਾਮਲ ਕਰੋ
settings-edit = ਸੋਧੋ
settings-remove = ਹਟਾਓ
settings-remove-confirm = ਪ੍ਰਦਾਤਾ { $name } ਹਟਾਉਣਾ ਹੈ?
settings-cancel = ਰੱਦ ਕਰੋ
settings-remove-yes = ਹਾਂ, ਹਟਾਓ
settings-remove-no = ਨਹੀਂ
settings-move-up = ਉੱਪਰ ਭੇਜੋ
settings-move-down = ਹੇਠਾਂ ਭੇਜੋ
settings-add-to-chain = ਲੜੀ ਵਿੱਚ ਸ਼ਾਮਲ ਕਰੋ
settings-no-chain = ਕੋਈ ਲੜੀ ਨਹੀਂ: ਅਜੇ ਕੋਈ ਸੇਵਾ ਨਹੀਂ ਦੇ ਰਿਹਾ
settings-ready = ਤਿਆਰ
settings-unavailable = ਉਪਲਬਧ ਨਹੀਂ: { $reason }
settings-status = ਸੈਟਿੰਗਾਂ ਦੀ ਸਥਿਤੀ
settings-saved = ਸੈਟਿੰਗਾਂ ਸੰਭਾਲੀਆਂ ਗਈਆਂ।
settings-provider-saved = ਪ੍ਰਦਾਤਾ ਸੰਭਾਲਿਆ ਗਿਆ।
settings-provider-removed = ਪ੍ਰਦਾਤਾ ਹਟਾਇਆ ਗਿਆ।
settings-done = ਹੋ ਗਿਆ।
# ── Componentes locales ────────────────────
settings-local-components = ਸਥਾਨਕ ਹਿੱਸੇ
settings-local-intro = ਇਸ ਪੰਨੇ ਦਾ ਸਭ ਕੁਝ ਤੁਹਾਡੇ ਆਪਣੇ ਫੋਲਡਰ ਵਿੱਚ ਡਾਊਨਲੋਡ ਹੁੰਦਾ ਹੈ। ਸਿਸਟਮ ਵਿੱਚ ਕੁਝ ਵੀ ਇੰਸਟਾਲ ਨਹੀਂ ਹੁੰਦਾ।
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ਆਡੀਓ ਅਤੇ ਵੀਡੀਓ ਪਰੋਸੈਸ ਕਰਨ ਲਈ FFmpeg ਦੀ ਲੋੜ ਹੈ। ਇਸ ਤੋਂ ਬਿਨਾਂ ਐਪ ਵੀਡੀਓ ਫਾਈਲਾਂ ਦਾ ਲਿਖਤਾਂਤਰਨ ਨਹੀਂ ਕਰ ਸਕਦੀ।
settings-ffmpeg-install = FFmpeg ਜਾਂਚੋ ਜਾਂ ਇੰਸਟਾਲ ਕਰੋ
settings-ffmpeg-installed = { $path } ਵਿੱਚ ਇੰਸਟਾਲ ਹੈ
settings-ffmpeg-missing = ਨਹੀਂ ਮਿਲਿਆ
settings-ffmpeg-downloading = ਡਾਊਨਲੋਡ ਹੋ ਰਿਹਾ ਹੈ...
settings-ffmpeg-progress = ਡਾਊਨਲੋਡ ਹੋ ਰਿਹਾ ਹੈ: { $percent } %
settings-ffmpeg-unpacking = ਖੋਲ੍ਹਿਆ ਜਾ ਰਿਹਾ ਹੈ...
settings-whisper-engine = Whisper ਇੰਜਣ
settings-whisper-help = ਇੰਜਣ ਸ਼ਾਮਲ ਨਹੀਂ ਹੈ। ਇਸਨੂੰ ਹੇਠਾਂ ਦਿੱਤੇ ਬਟਨ ਨਾਲ ਡਾਊਨਲੋਡ ਕਰੋ, ਜਾਂ https://github.com/ggml-org/whisper.cpp ਤੋਂ ਹੱਥੀਂ whisper.cpp ਸਥਾਪਤ ਕਰੋ। ਐਪਲੀਕੇਸ਼ਨ ਆਪਣੇ ਆਪ whisper-cli ਲੱਭਦੀ ਹੈ: PATH 'ਤੇ, ਐਪਲੀਕੇਸ਼ਨ ਦੇ ਅੱਗੇ, ਜਾਂ ਜਿੱਥੇ ਇਹ ਪਹਿਲਾਂ ਤੋਂ ਹੀ ਕੌਂਫਿਗਰ ਕੀਤਾ ਗਿਆ ਸੀ।
settings-whisper-download = whisper.cpp ਦੀ ਜਾਂਚ ਕਰੋ ਜਾਂ ਡਾਊਨਲੋਡ ਕਰੋ
settings-models = GGML ਮਾਡਲ
settings-model-download = ਡਾਊਨਲੋਡ ਕਰੋ
settings-model-cached = ਕੈਸ਼ ਵਿੱਚ
settings-model-downloading = ਡਾਊਨਲੋਡ ਹੋ ਰਿਹਾ ਹੈ...
settings-tree-announce = ਸੈਕਸ਼ਨ ਟ੍ਰੀ: { $section }
settings-tree-focus-failed = ਫੋਕਸ ਨੂੰ ਸੈਕਸ਼ਨ ਟ੍ਰੀ ਵੱਲ ਨਹੀਂ ਲਿਜਾਇਆ ਜਾ ਸਕਿਆ।
settings-method-title = ਇਸਨੂੰ ਕਿਵੇਂ ਸਥਾਪਿਤ ਕਰਨਾ ਹੈ
settings-method-ask = ਇੰਸਟਾਲੇਸ਼ਨ ਵਿਧੀ ਚੁਣੋ:
settings-method-download = ਸਿੱਧਾ ਡਾਊਨਲੋਡ
settings-method-install = ਇੰਸਟਾਲ ਕਰੋ
settings-method-none = ਕੋਈ ਵੀ ਸਥਾਪਿਤ ਟੂਲ ਨਹੀਂ ਜਾਣਦਾ ਕਿ ਇਸਨੂੰ ਆਪਣੇ ਆਪ ਕਿਵੇਂ ਕਰਨਾ ਹੈ।
settings-method-failed = { $method } ਇਸਨੂੰ ਇੰਸਟੌਲ ਨਹੀਂ ਕਰ ਸਕਿਆ: { $reason }। ਇਹ ਕੋਸ਼ਿਸ਼ ਕੀਤੀ: { $command }
settings-path-added = ਫੋਲਡਰ ਨੂੰ PATH ਵਿੱਚ ਜੋੜਿਆ ਗਿਆ: { $path } ({ $before } -> { $after } ਐਂਟਰੀਆਂ)।
settings-path-already = ਫੋਲਡਰ { $path } ਪਹਿਲਾਂ ਹੀ PATH ({ $before } ਐਂਟਰੀਆਂ) 'ਤੇ ਸੀ।
settings-path-restart = ਸਾਈਨ ਆਉਟ ਕਰੋ ਅਤੇ ਵਾਪਸ ਇਨ ਕਰੋ ਤਾਂ ਜੋ ਪ੍ਰੋਗਰਾਮ ਜੋ ਪਹਿਲਾਂ ਹੀ ਖੁੱਲੇ ਹਨ ਉਹ ਇਸਨੂੰ ਵੇਖ ਸਕਣ।
settings-path-failed = { $path } ਨੂੰ PATH ਵਿੱਚ ਸ਼ਾਮਲ ਨਹੀਂ ਕੀਤਾ ਜਾ ਸਕਿਆ: { $reason }
settings-model-no-engine = ਮਾਡਲ whisper.cpp ਇੰਜਣ ਦੇ ਮਾਡਲ ਫੋਲਡਰ ਵਿੱਚ ਰਹਿੰਦੇ ਹਨ, ਇਸਲਈ ਇੰਜਣ ਪਹਿਲਾਂ ਆਉਂਦਾ ਹੈ: ਉੱਪਰ ਦਿੱਤੇ ਬਟਨ ਦੀ ਵਰਤੋਂ ਕਰੋ।
settings-discovery-started = ਮਾਡਲ ਸਮਰੱਥਾਵਾਂ ਦੀ ਖੋਜ ਕੀਤੀ ਜਾ ਰਹੀ ਹੈ...
settings-discovery-done = { $models } ਮਾਡਲ, { $confirmed } ਇੱਕ ਪੁਸ਼ਟੀ ਕੀਤੀ ਸਮਰੱਥਾ ਦੇ ਨਾਲ।
settings-discovery-failed = ਪ੍ਰਦਾਤਾ ਨੂੰ ਸੁਰੱਖਿਅਤ ਕੀਤਾ ਗਿਆ, ਪਰ ਇਸ ਦੀਆਂ ਸਮਰੱਥਾਵਾਂ ਨੂੰ ਖੋਜਿਆ ਨਹੀਂ ਜਾ ਸਕਿਆ: { $reason }
settings-discovery-no-key = ਪ੍ਰਦਾਨਕ ਨੂੰ ਸੁਰੱਖਿਅਤ ਕੀਤਾ ਗਿਆ। ਨਾਲ ਇਸ ਦੀਆਂ ਸਮਰੱਥਾਵਾਂ ਨੂੰ ਖੋਜਣ ਲਈ ਕੋਈ ਕੁੰਜੀ ਨਹੀਂ ਹੈ.
settings-chain-title = ਹੁਨਰ ਦੁਆਰਾ ਮਾਡਲ ਚੇਨ
settings-chain-capability = ਹੁਨਰ
settings-chain-capability-name = ਚੇਨ ਹੁਨਰ
settings-chain-add = { $capability } ਚੇਨ ਵਿੱਚ ਇੱਕ ਮਾਡਲ ਸ਼ਾਮਲ ਕਰੋ
settings-chain-add-empty = ਇਸ ਹੁਨਰ ਲਈ ਕੋਈ ਮਾਡਲ ਨਹੀਂ ਲੱਭੇ। Ctrl+1 ਵਿੱਚ ਇੱਕ ਪ੍ਰਦਾਤਾ ਨੂੰ ਕੌਂਫਿਗਰ ਕਰੋ।
settings-chain-empty = { $capability } ਚੇਨ ਵਿੱਚ ਹਾਲੇ ਤੱਕ ਕੋਈ ਮਾਡਲ ਨਹੀਂ ਹੈ।
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } ਦੇ { $model } ਨੂੰ ਉੱਪਰ ਲੈ ਜਾਓ, ਤਰਜੀਹ { $position }
settings-chain-down = { $provider } ਵਿੱਚੋਂ { $model } ਨੂੰ ਹੇਠਾਂ ਲੈ ਜਾਓ, ਤਰਜੀਹ { $position }
settings-chain-remove = { $provider } ਦੇ { $model } ਨੂੰ ਚੇਨ ਤੋਂ ਹਟਾਓ
settings-chain-capability-changed = ਹੁਨਰ: { $capability }
settings-chain-model-added = { $model } ਨੂੰ { $capability } ਚੇਨ ਵਿੱਚ ਸ਼ਾਮਲ ਕੀਤਾ ਗਿਆ
settings-chain-model-removed = { $model } ਚੇਨ ਤੋਂ ਹਟਾਇਆ ਗਿਆ
settings-chain-default-model = ਡ
settings-provider-added-cleared = ਪ੍ਰਦਾਤਾ { $id } ਸ਼ਾਮਲ ਕੀਤਾ ਗਿਆ। ਫਾਰਮ ਕਲੀਅਰ ਕੀਤਾ ਗਿਆ।
settings-chain-list-name = { $capability } ਚੇਨ ਵਿੱਚ ਮਾਡਲ
settings-chain-row-accessible = ਮਾਡਲ { $model }, ਪ੍ਰਦਾਤਾ { $provider }, ਤਰਜੀਹ { $position }
settings-saved-reloaded = ਸੰਭਾਲਿਆ। ਸੇਵਾ ਪਹਿਲਾਂ ਤੋਂ ਹੀ ਨਵੀਂ ਸੰਰਚਨਾ (ਸੰਸ਼ੋਧਨ { $revision }) ਦੀ ਵਰਤੋਂ ਕਰ ਰਹੀ ਹੈ।
settings-saved-without-service = ਸੰਭਾਲਿਆ। ਸੇਵਾ ਨਹੀਂ ਚੱਲ ਰਹੀ ਹੈ; ਇਹ ਇਸ ਸੰਰਚਨਾ ਦੀ ਵਰਤੋਂ ਕਰੇਗਾ ਜਦੋਂ ਇਹ ਸ਼ੁਰੂ ਹੁੰਦਾ ਹੈ।
settings-saved-not-applied = ਸੁਰੱਖਿਅਤ ਕੀਤਾ ਗਿਆ, ਪਰ ਸੇਵਾ ਨੇ ਇਸਨੂੰ ਲਾਗੂ ਨਹੀਂ ਕੀਤਾ: { $reason }
settings-chain-add-complete = ਹਰ ਖੋਜਿਆ ਮਾਡਲ ਜੋ ਅਜਿਹਾ ਕਰ ਸਕਦਾ ਹੈ ਉਹ ਪਹਿਲਾਂ ਹੀ ਚੇਨ ਵਿੱਚ ਹੈ। ਇਸਨੂੰ ਬਦਲਣ ਲਈ ਇੱਕ ਨੂੰ ਹਟਾਓ।
transcribe-dialog-title = ਮੀਡੀਆ ਨੂੰ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਕਰੋ
transcribe-dialog-language = ਆਡੀਓ ਭਾਸ਼ਾ
transcribe-action = ਪ੍ਰਤੀਲਿਪੀ
cancel = ਰੱਦ ਕਰੋ
settings-api-key-add = ਕੁੰਜੀ ਸ਼ਾਮਲ ਕਰੋ
settings-api-key-manage = ਕੁੰਜੀ ਦਾ ਪ੍ਰਬੰਧਨ ਕਰੋ
settings-api-key-create = ਬਣਾਓ
settings-api-key-replace = ਬਦਲੋ
settings-api-key-close = ਬੰਦ ਕਰੋ
settings-api-key-dialog-title = API ਕੁੰਜੀ
settings-api-key-target-env = ਵਾਤਾਵਰਨ ਵੇਰੀਏਬਲ { $name } ਬਣਾਇਆ ਜਾਵੇਗਾ
settings-api-key-target-store = ਇਹ ਸਿਸਟਮ ਸਟੋਰ ਵਿੱਚ { $name } ਦੇ ਰੂਪ ਵਿੱਚ ਸੁਰੱਖਿਅਤ ਕੀਤਾ ਜਾਵੇਗਾ
settings-api-key-present = { $where } ਵਿੱਚ ਪਹਿਲਾਂ ਹੀ ਇੱਕ ਕੁੰਜੀ ਹੈ
settings-api-key-absent = { $where } ਵਿੱਚ ਕੋਈ ਕੁੰਜੀ ਨਹੀਂ ਹੈ
settings-api-key-needs-name = ਪ੍ਰਮਾਣ ਪੱਤਰ ਨੂੰ ਪਹਿਲਾਂ ਇੱਕ ਨਾਮ ਦਿਓ
settings-api-key-deleted = ਕੁੰਜੀ ਮਿਟਾਈ ਗਈ
settings-api-key-restart = ਸੇਵਾ ਨੂੰ ਰੀਸਟਾਰਟ ਕਰੋ ਤਾਂ ਜੋ ਇਹ ਇਸਨੂੰ ਦੇਖ ਸਕੇ
settings-api-key-not-needed = ਇਹ ਪ੍ਰਦਾਤਾ ਕੁੰਜੀ ਦੀ ਵਰਤੋਂ ਨਹੀਂ ਕਰਦਾ ਹੈ
