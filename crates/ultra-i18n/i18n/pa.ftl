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
status-mark-end = { $time } 'ਤੇ ਅੰਤ ਨਿਸ਼ਾਨਿਤ ਕੀਤਾ।
status-transcribing = Whisper ਨਾਲ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਹੋ ਰਿਹਾ ਹੈ — ਲੰਮੀਆਂ ਫਾਈਲਾਂ ਵਿੱਚ ਸਮਾਂ ਲੱਗ ਸਕਦਾ ਹੈ…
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

error-whisper-not-found = Whisper ਨਹੀਂ ਮਿਲਿਆ। ਇਸ ਤਰ੍ਹਾਂ ਸਥਾਪਿਤ ਕਰੋ: pip install openai-whisper (Python ਅਤੇ ffmpeg ਲੋੜੀਂਦੇ ਹਨ)।
error-whisper-start = Whisper ਪ੍ਰਕਿਰਿਆ ਸ਼ੁਰੂ ਨਹੀਂ ਹੋ ਸਕੀ।
error-whisper-no-output = Whisper ਖਤਮ ਹੋਇਆ, ਪਰ .srt ਫਾਈਲ ਨਹੀਂ ਬਣੀ।
error-open-media = ਫਾਈਲ ਖੋਲ੍ਹੀ ਨਹੀਂ ਜਾ ਸਕੀ: { $error }

toolbar-open-media = ਮੀਡੀਆ ਖੋਲ੍ਹੋ...
toolbar-open-media-help = ਮੀਡੀਆ ਫਾਈਲ ਖੋਲ੍ਹੋ
toolbar-transcribe = Whisper ਨਾਲ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਕਰੋ
toolbar-transcribe-help = Whisper ਨਾਲ ਮੀਡੀਆ ਟ੍ਰਾਂਸਕ੍ਰਾਈਬ ਕਰੋ
toolbar-import-srt = .srt ਆਯਾਤ ਕਰੋ
toolbar-import-srt-help = SRT ਫਾਈਲ ਆਯਾਤ ਕਰੋ
toolbar-export-srt = .srt ਨਿਰਯਾਤ ਕਰੋ
toolbar-export-srt-help = SRT ਫਾਈਲ ਨਿਰਯਾਤ ਕਰੋ
toolbar-new-line = ਨਵੀਂ ਲਾਈਨ (Ctrl+N)
toolbar-new-line-help = ਨਵੀਂ ਸਬਟਾਈਟਲ ਲਾਈਨ ਸ਼ਾਮਲ ਕਰੋ
toolbar-delete-line = ਲਾਈਨ ਮਿਟਾਓ
toolbar-delete-line-help = ਚੁਣੀ ਹੋਈ ਸਬਟਾਈਟਲ ਲਾਈਨ ਮਿਟਾਓ

list-captions = ਸਬਟਾਈਟਲ ਲਾਈਨਾਂ
column-start = ਸ਼ੁਰੂਆਤ
column-end = ਅੰਤ
column-text = ਟੈਕਸਟ

caption-row-label = { $start } ਤੋਂ { $end } ਤੱਕ: { $text }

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
dialog-filter-srt = SubRip ਸਬਟਾਈਟਲ
dialog-filter-all = ਸਾਰੀਆਂ ਫਾਈਲਾਂ

about = ਬਾਰੇ
about-window-title = Ultra Captions ਬਾਰੇ
about-close = ਬਾਰੇ ਵਿੰਡੋ ਬੰਦ ਕਰੋ
close = ਬੰਦ ਕਰੋ
about-created-by = ਬਣਾਉਣ ਵਾਲਾ: Demir Ajvazi
about-version = ਵਰਜਨ 0.1 (ਸ਼ੁਰੂਆਤੀ ਢਾਂਚਾ)
about-description = ਪਹੁੰਚਯੋਗ ਸਬਟਾਈਟਲ ਸੰਪਾਦਕ: Whisper ਨਾਲ ਸਵੈਚਾਲਿਤ ਟ੍ਰਾਂਸਕ੍ਰਿਪਸ਼ਨ ਅਤੇ ਕੀਬੋਰਡ ਤੋਂ ਸਮਾਂ ਨਿਰਧਾਰਨ। Ultra ਪਹੁੰਚਯੋਗ ਪ੍ਰੋਗਰਾਮਾਂ ਦੇ ਪਰਿਵਾਰ ਦਾ ਹਿੱਸਾ।
about-copyright = © 2026 Demir Ajvazi
about-license = ਲਾਇਸੰਸ: GPL-3.0

language-announce = ਭਾਸ਼ਾ: { $language }
language-switch = ਇੰਟਰਫੇਸ ਨੂੰ { $language } ਵਿੱਚ ਬਦਲੋ
status-label = ਸਥਿਤੀ

support-title = ਇਸ ਪ੍ਰੋਜੈਕਟ ਦਾ ਸਮਰਥਨ ਕਿਵੇਂ ਕਰੀਏ
support-open-kofi = Ko-fi ਖੋਲ੍ਹੋ
support-open-sponsors = GitHub Sponsors ਖੋਲ੍ਹੋ
support-copy-account = ਬੈਂਕ ਖਾਤਾ ਨੰਬਰ ਕਾਪੀ ਕਰੋ
support-intro = { $app } ਮੁਫਤ ਹੈ ਅਤੇ ਮੁਫਤ ਰਹੇਗਾ। ਜੇ ਇਹ ਤੁਹਾਡੀ ਮਦਦ ਕਰਦਾ ਹੈ ਅਤੇ ਤੁਸੀਂ ਵਿਕਾਸ ਦਾ ਸਮਰਥਨ ਕਰਨਾ ਚਾਹੁੰਦੇ ਹੋ, ਤਾਂ ਤਿੰਨ ਤਰੀਕੇ ਹਨ। ਤੁਹਾਡਾ ਸਮਰਥਨ ਪੂਰੇ Ultra ਪਰਿਵਾਰ ਨੂੰ ਜਾਂਦਾ ਹੈ, ਸਿਰਫ ਇਸ ਪ੍ਰੋਗਰਾਮ ਨੂੰ ਨਹੀਂ।
support-kofi = 1. KO-FI 'ਤੇ ਕਾਰਡ ਨਾਲ (ਖਾਤਾ ਲੋੜੀਂਦਾ ਨਹੀਂ — ਸਭ ਤੋਂ ਸੌਖਾ)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ਖੋਲ੍ਹੋ ਦਬਾਓ, ਰਕਮ ਲਿਖੋ, Donate ਦਬਾਓ ਅਤੇ ਆਪਣੇ ਕਾਰਡ (Visa ਜਾਂ Mastercard, ਕ੍ਰੈਡਿਟ ਜਾਂ ਡੈਬਿਟ) ਜਾਂ PayPal ਨਾਲ ਭੁਗਤਾਨ ਕਰੋ। ਖਾਤਾ ਲੋੜੀਂਦਾ ਨਹੀਂ।
support-sponsors = 2. GITHUB SPONSORS (ਮਹੀਨਾਵਾਰ ਜਾਂ ਇੱਕ ਵਾਰ)
    https://github.com/sponsors/demirajvazi10-max
    ਉਨ੍ਹਾਂ ਲਈ ਜਿਨ੍ਹਾਂ ਕੋਲ GitHub ਖਾਤਾ ਹੈ (ਜਾਂ ਖੋਲ੍ਹਣਾ ਚਾਹੁੰਦੇ ਹਨ — ਮੁਫਤ ਹੈ)। ਭੁਗਤਾਨ ਆਮ ਕਾਰਡ ਨਾਲ ਹੁੰਦਾ ਹੈ, PayPal ਲੋੜੀਂਦਾ ਨਹੀਂ। GitHub Sponsors ਖੋਲ੍ਹੋ ਦਬਾਓ, ਸਾਈਨ ਇਨ ਕਰੋ, ਮਹੀਨਾਵਾਰ ਰਕਮ ਜਾਂ ਇੱਕ ਵਾਰ ਦਾ ਭੁਗਤਾਨ ਚੁਣੋ, ਕਾਰਡ ਦੀ ਜਾਣਕਾਰੀ ਭਰੋ ਅਤੇ ਪੁਸ਼ਟੀ ਕਰੋ (ਤੁਹਾਡਾ ਬੈਂਕ ਆਪਣੀ ਐਪ ਵਿੱਚ ਜਾਂ SMS ਕੋਡ ਨਾਲ ਪੁਸ਼ਟੀ ਮੰਗ ਸਕਦਾ ਹੈ)। ਮਹੀਨਾਵਾਰ ਸਮਰਥਨ GitHub ਦੀਆਂ ਸੈਟਿੰਗਾਂ ਵਿੱਚ ਕਦੇ ਵੀ ਬੰਦ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ (Settings > Billing and licensing)।
support-bank = 3. ਸਰਬੀਆ ਤੋਂ ਬੈਂਕ ਟ੍ਰਾਂਸਫਰ
    ਪ੍ਰਾਪਤਕਰਤਾ: Demir Ajvazi
    ਖਾਤਾ: 265-0000006185877-28
    ਬੈਂਕ: Raiffeisen banka
    ਮਕਸਦ: Donation for Ultra apps
    ਦੇਸੀ ਟ੍ਰਾਂਸਫਰ ਲਈ; ਅੰਤਰਰਾਸ਼ਟਰੀ (SWIFT) ਟ੍ਰਾਂਸਫਰ ਵਿੱਚ ਫੀਸ ਛੋਟੇ ਦਾਨ ਤੋਂ ਵੱਧ ਹੁੰਦੀ ਹੈ, ਇਸ ਲਈ ਵਿਦੇਸ਼ ਤੋਂ Ko-fi ਬਿਹਤਰ ਹੈ।
support-thanks = ਮੁਫਤ ਵੀ ਮਦਦ ਕਰ ਸਕਦੇ ਹੋ: ਪ੍ਰੋਗਰਾਮ ਬਾਰੇ ਦੂਜਿਆਂ ਨੂੰ ਦੱਸੋ, ਸਮੱਸਿਆਵਾਂ ਦੱਸੋ ਜਾਂ GitHub 'ਤੇ ਪ੍ਰੋਜੈਕਟ ਨੂੰ ਸਟਾਰ ਦਿਓ। ਧੰਨਵਾਦ!
status-account-copied = ਖਾਤਾ ਨੰਬਰ ਕਾਪੀ ਹੋਇਆ: { $account }

settings-title = AI ਪ੍ਰਦਾਤਾ
settings-base-url = ਆਧਾਰ URL
settings-api-key = API ਕੁੰਜੀ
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