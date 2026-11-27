# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Albanian (sq).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en albanés (CLDR: one, other).

app-name = Ultra Captions
app-description = Një redaktues i aksesueshëm i titrave, që bashkon transkriptimin automatik me Whisper lokal dhe vendosjen e kohërave nga tastiera. Pjesë e familjes Ultra të programeve të aksesueshme.

status-ready = Gati.
status-loaded = U ngarkua: { $file }
status-mark-start = Fillimi u shënua në { $time }.
status-mark-end = Fundi u shënua në { $time }.
status-transcribing = Po transkriptohet me Whisper — për skedarë të gjatë kjo mund të zgjasë…
status-transcription-failed = Transkriptimi dështoi: { $error }

status-transcription-done = { $count ->
    [one] Transkriptimi përfundoi: { $count_text } rresht. Kontrollo kohët dhe rregullo sipas nevojës.
   *[other] Transkriptimi përfundoi: { $count_text } rreshta. Kontrollo kohët dhe rregullo sipas nevojës.
}

status-imported = { $count ->
    [one] U importua { $count_text } rresht nga { $file }.
   *[other] U importuan { $count_text } rreshta nga { $file }.
}

status-exported = { $count ->
    [one] U eksportua { $count_text } rresht në { $file }.
   *[other] U eksportuan { $count_text } rreshta në { $file }.
}

error-whisper-not-found = Whisper nuk u gjet. Instaloje me: pip install openai-whisper (kërkon Python + ffmpeg).
error-whisper-start = Procesi i Whisper nuk mund të nisej.
error-whisper-no-output = Whisper përfundoi, por nuk krijoi asnjë skedar .srt.
error-open-media = Skedari nuk mund të hapej: { $error }

toolbar-open-media = Hap media...
toolbar-open-media-help = Hap skedar media
toolbar-transcribe = Transkripto me Whisper
toolbar-transcribe-help = Transkripto mediat me Whisper
toolbar-import-srt = Importo .srt
toolbar-import-srt-help = Importo skedar SRT
toolbar-export-srt = Eksporto .srt
toolbar-export-srt-help = Eksporto skedar SRT
toolbar-new-line = Rresht i ri (Ctrl+N)
toolbar-new-line-help = Shto një rresht të ri titrash
toolbar-delete-line = Fshi rreshtin
toolbar-delete-line-help = Fshi rreshtin e zgjedhur të titrave

list-captions = Rreshtat e titrave
column-start = Fillimi
column-end = Fundi
column-text = Teksti

caption-row-label = nga { $start } deri { $end }: { $text }

detail-selected-line = Rreshti i zgjedhur
detail-text-label = Teksti:
detail-text-help = Teksti i titrave për rreshtin e zgjedhur
detail-start-label = Fillimi:
detail-end-label = Fundi:

mark-start = Shëno fillimin në pozicionin aktual ( [ )
mark-start-help = Shëno kohën e fillimit në pozicionin aktual të riprodhimit
mark-end = Shëno fundin në pozicionin aktual ( ] )
mark-end-help = Shëno kohën e fundit në pozicionin aktual të riprodhimit

play-pause = Luaj / Pauzë (Hapësirë)
play-pause-help = Luaj ose pauzo riprodhimin
playback-position = Pozicioni i riprodhimit

dialog-filter-media = Skedarë media
dialog-filter-srt = Titra SubRip
dialog-filter-all = Të gjithë skedarët

about = Rreth
about-window-title = Rreth Ultra Captions
about-close = Mbyll dritaren Rreth
close = Mbyll
about-created-by = Krijuar nga Demir Ajvazi
about-version = Versioni 0.1 (skelet i hershëm)
about-description = Një redaktues i aksesueshëm i titrave: transkriptim automatik me Whisper dhe vendosje e kohërave nga tastiera. Pjesë e familjes Ultra të programeve të aksesueshme.
about-copyright = © 2026 Demir Ajvazi
about-license = Licenca: GPL-3.0

language-announce = Gjuha: { $language }
language-switch = Ndrysho ndërfaqen në { $language }
status-label = Statusi

support-title = Si ta mbështesni këtë projekt
support-open-kofi = Hap Ko-fi
support-open-sponsors = Hap GitHub Sponsors
support-copy-account = Kopjo numrin e llogarisë bankare
support-intro = { $app } është falas dhe do të mbetet falas. Nëse ju ndihmon dhe dëshironi të mbështesni zhvillimin, ka tre mënyra. Mbështetja juaj shkon për të gjithë familjen Ultra, jo vetëm për këtë program.
support-kofi = 1. ME KARTË NË KO-FI (nuk nevojitet llogari — më e thjeshta)
    https://ko-fi.com/ultracreativesuite
    Shtypni Hap Ko-fi, shkruani një shumë, shtypni Donate dhe paguani me kartën tuaj (Visa ose Mastercard, kredit ose debit) ose me PayPal. Nuk ju nevojitet llogari.
support-sponsors = 2. GITHUB SPONSORS (mujore ose njëherë)
    https://github.com/sponsors/demirajvazi10-max
    Për ata që kanë llogari GitHub (ose duan të krijojnë një — është falas). Pagesa bëhet me kartë të zakonshme, pa PayPal. Shtypni Hap GitHub Sponsors, hyni, zgjidhni një shumë mujore ose një pagesë të vetme, jepni të dhënat e kartës dhe konfirmoni (banka mund të kërkojë konfirmim në aplikacionin e saj ose me kod SMS). Mbështetja mujore mund të ndërpritet në çdo kohë në cilësimet e GitHub (Settings > Billing and licensing).
support-bank = 3. TRANSFER BANKAR NGA SERBIA
    Përfituesi: Demir Ajvazi
    Llogaria: 265-0000006185877-28
    Banka: Raiffeisen banka
    Qëllimi: Donation for Ultra apps
    Për transferta vendore; transfertat ndërkombëtare (SWIFT) shpesh kushtojnë në komisione më shumë sesa vlen një donacion i vogël, prandaj nga jashtë Ko-fi është zgjedhja më e mirë.
support-thanks = Mund të ndihmoni edhe falas: tregoni për programin të tjerëve, raportoni probleme ose jepini projektit një yll në GitHub. Faleminderit!
status-account-copied = Numri i llogarisë u kopjua: { $account }

settings-title = Ofruesit e AI
settings-base-url = URL bazë
settings-api-key = Çelës API
settings-model = Modeli
settings-provider-local-whisper = Whisper lokal (nuk nevojitet çelës)
settings-save = Ruaj cilësimet
settings-hint = Lini adresën bosh për të përdorur Whisper lokal.
status-settings-saved = Cilësimet u ruajtën.
status-line-count = { $count ->
    [one] { $count_text } rresht titrash
   *[other] { $count_text } rreshta titrash
}
error-missing-key = Një ofrues në distancë kërkon një çelës API.
error-settings = Cilësimet nuk mund të ruheshin: { $error }
error-no-media = Nuk ka asnjë skedar media të hapur.

media-info = Informacione media për { $file }
media-duration = Kohëzgjatja: { $duration }
media-no-duration = Kohëzgjatja: e panjohur
media-audio = Audio: { $channels } kanale në { $rate } Hz
media-no-audio = Nuk ka pistë audio
media-has-video = Pistë video: e pranishme
media-no-video = Pistë video: mungon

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