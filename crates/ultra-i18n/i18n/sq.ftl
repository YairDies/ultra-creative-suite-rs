# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Albanian (sq).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en albanés (CLDR: one, other).

app-name = Ultra Captions
app-description = Një redaktues i aksesueshëm i titrave, që bashkon transkriptimin automatik me Whisper lokal dhe vendosjen e kohërave nga tastiera. Pjesë e familjes Ultra të programeve të aksesueshme.

status-ready = Gati.
status-loaded = U ngarkua: { $file }
status-mark-start = Fillimi u shënua në { $time }.
status-mark-snapped = Prerja u zhvendos te fjala më e afërt: { $time }
status-mark-snapped-start = Fillimi i shënuar në { $time } (buza e fjalës)
status-mark-snapped-end = Fundi i shënuar në { $time } (buza e fjalës)
status-word-no-fallback = Transkriptimi në nivel fjale nuk ka rezervë të jashtme. Nëse Groq nuk është i disponueshëm, transkriptimi do të bëhet pa kohët e fjalëve.
status-mark-end = Fundi u shënua në { $time }.
status-transcribing = Transkriptimi - kjo mund të marrë pak kohë për skedarë më të gjatë...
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

status-exported-without-words = Shenjat e nivelit të fjalës nuk ruhen në formatin { $format }.



error-whisper-not-found = Whisper nuk u gjet. Instaloje me: pip install openai-whisper (kërkon Python + ffmpeg).
error-whisper-start = Procesi i Whisper nuk mund të nisej.
error-whisper-no-output = Whisper përfundoi, por nuk krijoi asnjë skedar .srt.
error-open-media = Skedari nuk mund të hapej: { $error }

toolbar-open-media = Hap media...
toolbar-open-media-help = Hap skedar media
toolbar-transcribe = Transkripto media
toolbar-transcribe-help = Transkriptoni skedarin mediatik
toolbar-import-subtitles = Importoni titrat
toolbar-import-subtitles-help = Importoni një skedar titrash
toolbar-export-subtitles = Eksporto titrat
toolbar-export-subtitles-help = Eksporto titrat në një skedar
toolbar-new-line = Rresht i ri (Ctrl+N)
toolbar-new-line-help = Shto një rresht të ri titrash
toolbar-delete-line = Fshi rreshtin
toolbar-delete-line-help = Fshi rreshtin e zgjedhur të titrave

list-captions = Rreshtat e titrave
column-start = Fillimi
column-end = Fundi
column-text = Teksti

caption-row-label = { $number } nga { $total }: { $start } në { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Linjë bosh
list-line-shortened = { $text }…

words-show = Trego fjalët
words-hide = Fshih fjalët
words-count = { $count } fjalë
words-line = { $text } ({ $start }–{ $end })
words-announce = Fjalë të linjës { $number }: { $words }
words-hidden = Fjalët e fshehura
words-none = Kjo rresht nuk ka fjalë.

frame-label = Kuader video
frame-label-state = { $label }: { $state }
frame-previous = Kuadri i mëparshëm
frame-next = Kuadri tjetër
frame-position = Kuadri { $number }, në { $time }
frame-playing = Videoja po luhet
frame-paused = Videoja është ndërprerë në { $time }

timeline-label = Pozicioni i luajtjes
timeline-position = { $position } e { $duration }
timeline-position-only = Pozicioni { $position }

frame-describe = Përshkruaj kuadrin
frame-description = Kuadri në { $time }: { $description }
frame-no-vision = Nuk është konfiguruar asnjë ofrues vizioni.
status-describing = Duke përshkruar kornizën...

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
dialog-filter-subtitles = Skedarët e titrave
dialog-filter-all = Të gjithë skedarët
dialog-format = Formati
dialog-save-as = Ruaje si { $format }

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
settings-test-connection = Testo lidhjen
settings-testing = Po testohet lidhja...
settings-test-done = Përfundoi
settings-test-failed = Dështoi
settings-connection-ok = Lidhja u krye me sukses. Modelet e disponueshme: { $count }
settings-connection-error = Gabim: { $reason }
settings-api-key-from-env = Po përdoret variabla e mjedisit { $name }
settings-api-key-save = Ruaj në vargun e çelësave të sistemit
settings-api-key-forget = Hiq nga vargu i çelësave të sistemit
settings-api-key-stored = U ruajt në vargun e çelësave të sistemit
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Shto një ofrues
settings-section-providers = 2. Ofruesit e konfiguruar
settings-section-chains = 3. Zinxhirët e ofruesve
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Seksioni: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } nga { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = i disponueshëm
settings-add-pending = plotëso fillimisht fushat e detyrueshme
# El selector de modelos y su estado.
settings-model-selector = Modeli Whisper
settings-model-pending = { $name }: në pritje të shkarkimit
settings-model-downloading-name = { $name }: duke shkarkuar... { $percent } %
settings-model-ready = { $name }: gati për përdorim
settings-model-delete = Hiq modelin { $name }
settings-model-deleted = Modeli { $name } u hoq
settings-model-delete-failed = Modeli nuk mund të hiqej: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelet Whisper






settings-providers = Ofruesit
settings-provider = Ofruesi
settings-identifier = Identifikuesi
settings-name = Emri
settings-api-flavour = Dialekti i API-së
settings-credential-kind = Lloji i kredencialit
settings-credential-env = Variabla e mjedisit
settings-credential-keyring = Varg çelësash i sistemit
settings-credential-none = Asnjë (shërbim lokal)
settings-credential-name = Emri i variablës ose i zërit të vargut të çelësave
settings-credential-missing = Mungon emri i kredencialit.
settings-capabilities = Aftësitë
settings-add-provider = Shto ofrues
settings-edit = Ndrysho
settings-remove = Hiq
settings-remove-confirm = Të hiqet ofruesi { $name }?
settings-cancel = Anulo
settings-remove-yes = Po, hiq
settings-remove-no = Jo
settings-move-up = Zhvendos lart
settings-move-down = Zhvendos poshtë
settings-add-to-chain = Shto në zinxhir
settings-no-chain = Pa zinxhir: askush nuk e shërben ende
settings-ready = Gati
settings-unavailable = I padisponueshëm: { $reason }
settings-status = Gjendja e konfigurimit
settings-saved = Konfigurimi u ruajt.
settings-provider-saved = Ofruesi u ruajt.
settings-provider-removed = Ofruesi u hoq.
settings-done = U krye.
# ── Componentes locales ────────────────────
settings-local-components = Komponentë lokalë
settings-local-intro = Gjithçka në këtë faqe shkarkohet në dosjen tuaj. Asgjë nuk instalohet në sistem.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg nevojitet për të përpunuar audio dhe video. Pa të, aplikacioni nuk mund të transkriptojë skedarë video.
settings-ffmpeg-install = Kontrollo ose instalo FFmpeg
settings-ffmpeg-installed = Instaluar në { $path }
settings-ffmpeg-missing = Nuk u gjet
settings-ffmpeg-downloading = Po shkarkohet...
settings-ffmpeg-progress = Po shkarkohet: { $percent } %
settings-ffmpeg-unpacking = Po zbërthehet...
settings-whisper-engine = Motori Whisper
settings-whisper-path = Rruga drejt ekzekutuesit
settings-whisper-browse = Shfleto...
settings-whisper-help = Motori nuk përfshihet. Instalo whisper.cpp nga paketa e shpërndarjes tënde ose nga faqja e lëshimeve, dhe zgjidh ekzekutuesin këtu.
settings-models = Modelet GGML
settings-model-download = Shkarko
settings-model-cached = Në memorje
settings-model-downloading = Po shkarkohet...
settings-discovery-started = Zbulimi i aftësive të modelit...
settings-discovery-done = Modelet { $models }, { $confirmed } me një aftësi të konfirmuar.
settings-discovery-failed = Ofruesi u ruajt, por aftësitë e tij nuk mund të zbuloheshin: { $reason }
settings-discovery-no-key = Ofruesi u ruajt. Nuk ka asnjë çelës për të zbuluar aftësitë e tij.
settings-chain-title = Modelimi i zinxhirit sipas aftësisë
settings-chain-capability = Shkathtësi
settings-chain-capability-name = Shkathtësi zinxhir
settings-chain-add = Shtoni një model në zinxhirin { $capability }
settings-chain-add-empty = Nuk u zbuluan modele për këtë aftësi. Konfiguro një ofrues në Ctrl+1.
settings-chain-empty = Ende asnjë model në zinxhirin { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Zhvendos { $model } nga { $provider } lart, prioritet { $position }
settings-chain-down = Zhvendos { $model } nga { $provider } poshtë, prioritet { $position }
settings-chain-remove = Hiqni { $model } të { $provider } nga zinxhiri
settings-chain-capability-changed = Aftësia: { $capability }
settings-chain-model-added = { $model } shtuar në zinxhirin { $capability }
settings-chain-model-removed = { $model } hiqet nga zinxhiri
settings-chain-default-model = m
settings-provider-added-cleared = U shtua ofruesi { $id }. Formulari u pastrua.
settings-chain-list-name = Modelet në zinxhirin { $capability }.
settings-chain-row-accessible = Modeli { $model }, ofruesi { $provider }, prioriteti { $position }
settings-saved-reloaded = U ruajt. Shërbimi tashmë po përdor konfigurimin e ri (rishikimi { $revision }).
settings-saved-without-service = U ruajt. Shërbimi nuk funksionon; ai do të përdorë këtë konfigurim kur të fillojë.
settings-saved-not-applied = U ruajt, por shërbimi nuk e zbatoi: { $reason }
settings-chain-add-complete = Çdo model i zbuluar që mund ta bëjë këtë është tashmë në zinxhir. Hiq një për ta ndryshuar.
transcribe-dialog-title = Transkriptoni mediat
transcribe-dialog-language = Gjuha audio
transcribe-action = Transkriptoj
cancel = Anulo
settings-api-key-add = Shto çelës
settings-api-key-manage = Menaxho çelësin
settings-api-key-create = Krijo
settings-api-key-replace = Zëvendësoni
settings-api-key-close = Mbylle
settings-api-key-dialog-title = Tasti API
settings-api-key-target-env = Variabli i mjedisit { $name } do të krijohet
settings-api-key-target-store = Do të ruhet në dyqanin e sistemit si { $name }
settings-api-key-present = Tashmë ka një çelës në { $where }
settings-api-key-absent = Nuk ka asnjë çelës në { $where }
settings-api-key-needs-name = Jepini kredencialit një emër fillimisht
settings-api-key-deleted = Çelësi u fshi
settings-api-key-restart = Rinisni shërbimin që ta shohë atë
settings-api-key-not-needed = Ky ofrues nuk përdor çelës
