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
status-mark-end = { $time } ನಲ್ಲಿ ಅಂತ್ಯ ಗುರುತಿಸಲಾಗಿದೆ.
status-transcribing = Whisper ನೊಂದಿಗೆ ಲಿಪ್ಯಂತರಣ ನಡೆಯುತ್ತಿದೆ — ದೊಡ್ಡ ಫೈಲ್‌ಗಳಲ್ಲಿ ಸಮಯ ತಗಲಬಹುದು…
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

error-whisper-not-found = Whisper ಸಿಗಲಿಲ್ಲ. ಇದರಿಂದ ಸ್ಥಾಪಿಸಿ: pip install openai-whisper (Python ಮತ್ತು ffmpeg ಬೇಕು).
error-whisper-start = Whisper ಪ್ರಕ್ರಿಯೆ ಆರಂಭಿಸಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ.
error-whisper-no-output = Whisper ಮುಗಿಯಿತು, ಆದರೆ .srt ಫೈಲ್ ಸೃಷ್ಟಿಯಾಗಲಿಲ್ಲ.
error-open-media = ಫೈಲ್ ತೆರೆಯಲು ಸಾಧ್ಯವಾಗಲಿಲ್ಲ: { $error }

toolbar-open-media = ಮಾಧ್ಯಮ ತೆರೆಯಿರಿ...
toolbar-open-media-help = ಮಾಧ್ಯಮ ಫೈಲ್ ತೆರೆಯಿರಿ
toolbar-transcribe = Whisper ನೊಂದಿಗೆ ಲಿಪ್ಯಂತರಿಸಿ
toolbar-transcribe-help = Whisper ನೊಂದಿಗೆ ಮಾಧ್ಯಮ ಲಿಪ್ಯಂತರಿಸಿ
toolbar-import-srt = .srt ಆಮದು ಮಾಡಿ
toolbar-import-srt-help = SRT ಫೈಲ್ ಆಮದು ಮಾಡಿ
toolbar-export-srt = .srt ರಫ್ತು ಮಾಡಿ
toolbar-export-srt-help = SRT ಫೈಲ್ ರಫ್ತು ಮಾಡಿ
toolbar-new-line = ಹೊಸ ಸಾಲು (Ctrl+N)
toolbar-new-line-help = ಹೊಸ ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು ಸೇರಿಸಿ
toolbar-delete-line = ಸಾಲು ಅಳಿಸಿ
toolbar-delete-line-help = ಆಯ್ಕೆ ಮಾಡಿದ ಉಪಶೀರ್ಷಿಕೆ ಸಾಲು ಅಳಿಸಿ

list-captions = ಉಪಶೀರ್ಷಿಕೆ ಸಾಲುಗಳು
column-start = ಆರಂಭ
column-end = ಅಂತ್ಯ
column-text = ಪಠ್ಯ

caption-row-label = { $start } ರಿಂದ { $end } ವರೆಗೆ: { $text }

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
dialog-filter-srt = SubRip ಉಪಶೀರ್ಷಿಕೆಗಳು
dialog-filter-all = ಎಲ್ಲಾ ಫೈಲ್‌ಗಳು

about = ಬಗ್ಗೆ
about-window-title = Ultra Captions ಬಗ್ಗೆ
about-close = ಬಗ್ಗೆ ವಿಂಡೋ ಮುಚ್ಚಿ
close = ಮುಚ್ಚಿ
about-created-by = ರಚಿಸಿದವರು: Demir Ajvazi
about-version = ಆವೃತ್ತಿ 0.1 (ಆರಂಭಿಕ ಚೌಕಟ್ಟು)
about-description = ಸುಲಭಗಮ್ಯ ಉಪಶೀರ್ಷಿಕೆ ಸಂಪಾದಕ: Whisper ನೊಂದಿಗೆ ಸ್ವಯಂಚಾಲಿತ ಲಿಪ್ಯಂತರಣ ಮತ್ತು ಕೀಬೋರ್ಡ್‌ನಿಂದ ಸಮಯ ನಿಗದಿ. Ultra ಸುಲಭಗಮ್ಯ ಕಾರ್ಯಕ್ರಮಗಳ ಕುಟುಂಬದ ಭಾಗ.
about-copyright = © 2026 Demir Ajvazi
about-license = ಪರವಾನಗಿ: GPL-3.0

language-announce = ಭಾಷೆ: { $language }
language-switch = ಇಂಟರ್ಫೇಸ್ ಅನ್ನು { $language } ಗೆ ಬದಲಿಸಿ
status-label = ಸ್ಥಿತಿ

support-title = ಈ ಯೋಜನೆಯನ್ನು ಹೇಗೆ ಬೆಂಬಲಿಸುವುದು
support-open-kofi = Ko-fi ತೆರೆಯಿರಿ
support-open-sponsors = GitHub Sponsors ತೆರೆಯಿರಿ
support-copy-account = ಬ್ಯಾಂಕ್ ಖಾತೆ ಸಂಖ್ಯೆ ನಕಲಿಸಿ
support-intro = { $app } ಉಚಿತವಾಗಿದೆ ಮತ್ತು ಉಚಿತವಾಗಿಯೇ ಇರುತ್ತದೆ. ಅದು ನಿಮಗೆ ಸಹಾಯ ಮಾಡಿದರೆ ಮತ್ತು ಅಭಿವೃದ್ಧಿಯನ್ನು ಬೆಂಬಲಿಸಲು ಬಯಸಿದರೆ, ಮೂರು ಮಾರ್ಗಗಳಿವೆ. ನಿಮ್ಮ ಬೆಂಬಲ ಇಡೀ Ultra ಕುಟುಂಬಕ್ಕೆ ಹೋಗುತ್ತದೆ, ಈ ಕಾರ್ಯಕ್ರಮಕ್ಕೆ ಮಾತ್ರವಲ್ಲ.
support-kofi = 1. KO-FI ನಲ್ಲಿ ಕಾರ್ಡ್‌ನಿಂದ (ಖಾತೆ ಬೇಕಿಲ್ಲ — ಅತ್ಯಂತ ಸುಲಭ)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ತೆರೆಯಿರಿ ಒತ್ತಿ, ಮೊತ್ತ ಬರೆಯಿರಿ, Donate ಒತ್ತಿ ಮತ್ತು ನಿಮ್ಮ ಕಾರ್ಡ್ (Visa ಅಥವಾ Mastercard, ಕ್ರೆಡಿಟ್ ಅಥವಾ ಡೆಬಿಟ್) ಅಥವಾ PayPal ನಿಂದ ಪಾವತಿಸಿ. ಖಾತೆ ಬೇಕಿಲ್ಲ.
support-sponsors = 2. GITHUB SPONSORS (ಮಾಸಿಕ ಅಥವಾ ಒಮ್ಮೆ)
    https://github.com/sponsors/demirajvazi10-max
    GitHub ಖಾತೆ ಇರುವವರಿಗೆ (ಅಥವಾ ತೆರೆಯಲು ಬಯಸುವವರಿಗೆ — ಉಚಿತ). ಸಾಮಾನ್ಯ ಕಾರ್ಡ್‌ನಿಂದ ಪಾವತಿ, PayPal ಬೇಕಿಲ್ಲ. GitHub Sponsors ತೆರೆಯಿರಿ ಒತ್ತಿ, ಸೈನ್ ಇನ್ ಮಾಡಿ, ಮಾಸಿಕ ಮೊತ್ತ ಅಥವಾ ಒಂದು ಬಾರಿಯ ಪಾವತಿ ಆಯ್ಕೆ ಮಾಡಿ, ಕಾರ್ಡ್ ವಿವರ ನಮೂದಿಸಿ ಮತ್ತು ದೃಢೀಕರಿಸಿ (ನಿಮ್ಮ ಬ್ಯಾಂಕ್ ಅದರ ಆಪ್‌ನಲ್ಲಿ ಅಥವಾ SMS ಕೋಡ್‌ನಿಂದ ದೃಢೀಕರಣ ಕೇಳಬಹುದು). ಮಾಸಿಕ ಬೆಂಬಲವನ್ನು GitHub ಸೆಟ್ಟಿಂಗ್‌ಗಳಲ್ಲಿ ಯಾವಾಗ ಬೇಕಾದರೂ ನಿಲ್ಲಿಸಬಹುದು (Settings > Billing and licensing).
support-bank = 3. ಸೆರ್ಬಿಯಾದಿಂದ ಬ್ಯಾಂಕ್ ವರ್ಗಾವಣೆ
    ಸ್ವೀಕರಿಸುವವರು: Demir Ajvazi
    ಖಾತೆ: 265-0000006185877-28
    ಬ್ಯಾಂಕ್: Raiffeisen banka
    ಉದ್ದೇಶ: Donation for Ultra apps
    ದೇಶೀಯ ವರ್ಗಾವಣೆಗಳಿಗೆ; ಅಂತಾರಾಷ್ಟ್ರೀಯ (SWIFT) ವರ್ಗಾವಣೆಗಳಲ್ಲಿ ಶುಲ್ಕ ಸಣ್ಣ ದೇಣಿಗೆಗಿಂತ ಹೆಚ್ಚಾಗುತ್ತದೆ, ಆದ್ದರಿಂದ ವಿದೇಶದಿಂದ Ko-fi ಉತ್ತಮ ಆಯ್ಕೆ.
support-thanks = ಉಚಿತವಾಗಿಯೂ ಸಹಾಯ ಮಾಡಬಹುದು: ಕಾರ್ಯಕ್ರಮದ ಬಗ್ಗೆ ಇತರರಿಗೆ ಹೇಳಿ, ಸಮಸ್ಯೆಗಳನ್ನು ತಿಳಿಸಿ, ಅಥವಾ GitHub ನಲ್ಲಿ ಯೋಜನೆಗೆ ಸ್ಟಾರ್ ನೀಡಿ. ಧನ್ಯವಾದಗಳು!
status-account-copied = ಖಾತೆ ಸಂಖ್ಯೆ ನಕಲಿಸಲಾಗಿದೆ: { $account }

settings-title = AI ಪೂರೈಕೆದಾರರು
settings-base-url = ಮೂಲ URL
settings-api-key = API ಕೀ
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