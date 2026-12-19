# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Bosnian (bs).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. La rama [few] cubre los recuentos cuyo último dígito es 2, 3
# o 4 —salvo 12, 13 y 14—, que es la regla bosnia del genitivo singular: «1 red», «3 reda»,
# «5 redova». La forma de 5 en adelante va en la rama por defecto, que es donde Fluent la busca.

app-name = Ultra Captions
app-description = Dostupan uređivač titlova koji spaja automatsku transkripciju lokalnim Whisperom sa postavljanjem vremena sa tastature. Dio porodice Ultra dostupnih programa.

status-ready = Spremno.
status-loaded = Učitano: { $file }
status-mark-start = Početak označen u { $time }.
status-mark-snapped = Rez je pomjeren na najbližu riječ: { $time }
status-mark-snapped-start = Početak označen na { $time } (ivica riječi)
status-mark-snapped-end = Kraj označen na { $time } (ivica riječi)
status-word-no-fallback = Transkripcija na nivou riječi nema vanjsku zamjenu. Ako Groq nije dostupan, koristit će se transkripcija bez vremena riječi.
status-mark-end = Kraj označen u { $time }.
status-transcribing = Transkripcija — ovo može potrajati za duže fajlove...
status-transcription-failed = Transkripcija nije uspjela: { $error }

status-transcription-done = { $count ->
    [one] Transkripcija je gotova: { $count_text } red. Provjeri i po potrebi prilagodi vremena.
    [few] Transkripcija je gotova: { $count_text } reda. Provjeri i po potrebi prilagodi vremena.
   *[other] Transkripcija je gotova: { $count_text } redova. Provjeri i po potrebi prilagodi vremena.
}

status-imported = { $count ->
    [one] Uvezen { $count_text } red iz { $file }.
    [few] Uvezena { $count_text } reda iz { $file }.
   *[other] Uvezeno { $count_text } redova iz { $file }.
}

status-exported = { $count ->
    [one] Izvezen { $count_text } red u { $file }.
    [few] Izvezena { $count_text } reda u { $file }.
   *[other] Izvezeno { $count_text } redova u { $file }.
}

status-exported-without-words = Oznake na nivou riječi nisu pohranjene u formatu { $format }.



error-whisper-not-found = Whisper motor nije pronađen. Može se preuzeti iz prozora postavki, u Lokalnim komponentama; ovo je whisper.cpp, a ne Python verzija. Stranica projekta: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Proces Whispera se nije mogao pokrenuti.
error-whisper-no-output = Whisper je završio, ali nije napravio .srt datoteku.
error-open-media = Datoteku nije moguće otvoriti: { $error }

toolbar-open-media = Otvori medij...
toolbar-open-media-help = Otvori medijsku datoteku
toolbar-transcribe = Transkribirajte medije
toolbar-transcribe-help = Transkribirajte medijski fajl
toolbar-import-subtitles = Uvezite titlove
toolbar-import-subtitles-help = Uvezite datoteku titla
toolbar-export-subtitles = Izvezi titlove
toolbar-export-subtitles-help = Izvezite titlove u datoteku
toolbar-new-line = Novi red (Ctrl+N)
toolbar-new-line-help = Dodaj novi red titlova
toolbar-delete-line = Izbriši red
toolbar-delete-line-help = Izbriši odabrani red titlova

list-captions = Redovi titlova
column-start = Početak
column-end = Kraj
column-text = Tekst

caption-row-label = { $number } od { $total }: { $start } do { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } od { $total }: { $start } – { $end } { $text }
list-empty-line = Prazan red
list-line-shortened = { $text }…

words-show = Pokaži riječi
words-hide = Sakrij riječi
words-count = { $count } riječi
words-line = { $text } ({ $start }–{ $end })
words-announce = Riječi linije { $number }: { $words }
words-hidden = Riječi skrivene
words-none = Ova linija nema riječi.

frame-label = Kadar videa
frame-label-state = { $label }: { $state }
frame-previous = Prethodni kadar
frame-next = Sljedeći kadar
frame-position = Kadar { $number }, u { $time }
frame-playing = Video se reproducira
frame-paused = Video je pauziran na { $time }

timeline-label = Položaj reprodukcije
timeline-position = { $position } od { $duration }
timeline-position-only = Pozicija { $position }

frame-describe = Opiši kadar
frame-description = Kadar u { $time }: { $description }
section-media = Mediji
section-frame = Okvir
section-edit = Uređivanje
section-translation = Prevod
translation-language = Ciljni jezik: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formalno
translation-tone-informal = Neformalno
translation-tone-neutral = Neutralno
translation-tone-tecnico = Technical
translation-tone-literario = Literary
translation-glossary = Rečnik pojmova, po jedan u redu, kao termin: prevod
translation-requirements = Prilagođeni zahtjevi za prijevod
translation-button = Prevedi sve redove u { $language }
translation-progress = Napredak prevoda
translation-progress-text = Prevođenje, serija { $done } od { $total }
translation-empty = Još nema redaka za prevođenje.
status-translating = Prevođenje...
status-translation-done = Prijevod završen: { $translated } redaka prevedeno, { $failed } nije uspjelo.
status-translation-failed = Prijevod nije uspio: { $error }
status-no-translation-route = Nema konfiguriranih modela prijevoda. Postavite ih u Postavkama, odjeljak 3.
list-row-translation-failed = { $text } (neprevedeno)
frame-hint = { $frame }. Strelice: pomjerite jedan okvir. Kontrola D: opišite je.
frame-no-vision = Nije postavljen nijedan pružalac vida.
status-focus-failed = Fokus se nije pomerio na tu sekciju.
status-describing = Opis okvira...

detail-selected-line = Odabrani red
detail-text-label = Tekst:
detail-text-help = Tekst titlova odabranog reda
detail-start-label = Početak:
detail-end-label = Kraj:

mark-start = Označi početak na trenutnoj poziciji ( [ )
mark-start-help = Označi vrijeme početka na trenutnoj poziciji reprodukcije
mark-end = Označi kraj na trenutnoj poziciji ( ] )
mark-end-help = Označi vrijeme kraja na trenutnoj poziciji reprodukcije

play-pause = Reprodukuj / Pauza (Razmaknica)
play-pause-help = Reprodukuj ili pauziraj
playback-position = Pozicija reprodukcije

dialog-filter-media = Medijske datoteke
dialog-filter-subtitles = Fajlovi titlova
dialog-filter-all = Sve datoteke
dialog-format = Format
dialog-save-as = Sačuvaj kao { $format }

close = Zatvori

language-announce = Jezik: { $language }
language-switch = Prebaci interfejs na { $language }
menu-settings = Postavke
menu-interface-language = Jezik interfejsa: { $language }
menu-bar-name = Meni postavki
status-label = Stanje

settings-title = AI provajderi
settings-base-url = Osnovni URL
settings-api-key = API ključ
settings-test-connection = Provjeri vezu
settings-testing = Provjera veze...
settings-test-done = Gotovo
settings-test-failed = Neuspješno
settings-connection-ok = Veza je uspješna. Dostupni modeli: { $count }
settings-connection-error = Greška: { $reason }
settings-api-key-from-env = Koristi se varijabla okruženja { $name }
settings-api-key-save = Sačuvaj u sistemski privjesak ključeva
settings-api-key-forget = Ukloni iz sistemskog privjeska ključeva
settings-api-key-stored = Sačuvano u sistemskom privjesku ključeva
settings-model = Model
settings-provider-local-whisper = Lokalni Whisper (ključ nije potreban)
settings-save = Sačuvaj postavke
settings-hint = Ostavite adresu praznom za lokalni Whisper.
status-settings-saved = Postavke sačuvane.
status-line-count = { $count ->
    [one] { $count_text } red titlova
    [few] { $count_text } reda titlova
   *[other] { $count_text } redova titlova
}
error-missing-key = Udaljeni provajder treba API ključ.
error-settings = Postavke nije moguće sačuvati: { $error }
error-no-media = Nijedna medijska datoteka nije otvorena.

media-info = Podaci o mediju { $file }
media-duration = Trajanje: { $duration }
media-no-duration = Trajanje: nepoznato
media-audio = Zvuk: { $channels } kanala na { $rate } Hz
media-no-audio = Nema audio staze
media-has-video = Video staza: ima
media-no-video = Video staza: nema

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Dodaj pružatelja
settings-section-providers = 2. Postavljeni pružatelji
settings-section-chains = 3. Lanci pružatelja
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Odjeljak: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } od { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dostupno
settings-add-pending = prvo popunite obavezna polja
# El selector de modelos y su estado.
settings-model-selector = Whisper model
settings-model-pending = { $name }: čeka preuzimanje
settings-model-downloading-name = { $name }: preuzimanje... { $percent } %
settings-model-ready = { $name }: spremno za korištenje
settings-model-delete = Ukloni model { $name }
settings-model-deleted = Model { $name } uklonjen
settings-model-delete-failed = Model nije bilo moguće ukloniti: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modeli






settings-providers = Pružatelji
settings-provider = Pružatelj
settings-identifier = Identifikator
settings-name = Naziv
settings-api-flavour = API dijalekt
settings-credential-kind = Vrsta akreditiva
settings-credential-env = Varijabla okruženja
settings-credential-keyring = Sistemski privjesak ključeva
settings-credential-none = Nema (lokalna usluga)
settings-credential-name = Naziv varijable ili unosa privjeska ključeva
settings-credential-missing = Naziv akreditiva nedostaje.
settings-capabilities = Mogućnosti
settings-add-provider = Dodaj pružatelja
settings-edit = Uredi
settings-remove = Ukloni
settings-remove-confirm = Ukloniti pružatelja { $name }?
settings-cancel = Otkaži
settings-remove-yes = Da, ukloni
settings-remove-no = Ne
settings-move-up = Pomjeri gore
settings-move-down = Pomjeri dolje
settings-add-to-chain = Dodaj u lanac
settings-no-chain = Nema lanca: još ga niko ne opslužuje
settings-ready = Spremno
settings-unavailable = Nije dostupno: { $reason }
settings-status = Stanje konfiguracije
settings-saved = Konfiguracija je sačuvana.
settings-provider-saved = Pružatelj je sačuvan.
settings-provider-removed = Pružatelj je uklonjen.
settings-done = Gotovo.
# ── Componentes locales ────────────────────
settings-local-components = Lokalne komponente
settings-local-intro = Sve s ove stranice preuzima se u vašu vlastitu fasciklu. Ništa se ne instalira u sistem.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potreban za obradu zvuka i videa. Bez njega aplikacija ne može transkribovati video datoteke.
settings-ffmpeg-install = Provjeri ili instaliraj FFmpeg
settings-ffmpeg-installed = Instalirano u { $path }
settings-ffmpeg-missing = Nije pronađeno
settings-ffmpeg-downloading = Preuzimanje...
settings-ffmpeg-progress = Preuzimanje: { $percent } %
settings-ffmpeg-unpacking = Raspakivanje...
settings-whisper-engine = Whisper motor
settings-whisper-help = Motor nije uključen. Preuzmite ga pomoću dugmeta ispod ili ručno instalirajte whisper.cpp sa https://github.com/ggml-org/whisper.cpp. Aplikacija sama pronalazi whisper-cli: na PATH, pored aplikacije ili tamo gdje je već bila konfigurisana.
settings-whisper-download = Provjerite ili preuzmite whisper.cpp
settings-models = GGML modeli
settings-model-download = Preuzmi
settings-model-cached = U kešu
settings-model-downloading = Preuzimanje...
settings-tree-announce = Stablo sekcija: { $section }
settings-tree-focus-failed = Nije moguće premjestiti fokus na stablo odjeljaka.
settings-method-title = Kako ga instalirati
settings-method-ask = Odaberite način instalacije:
settings-method-download = Direktno preuzimanje
settings-method-install = Instaliraj
settings-method-none = Nijedan instalirani alat ne zna kako to učiniti sam.
settings-method-failed = { $method } ga nije mogao instalirati: { $reason }. Pokušalo je: { $command }
settings-path-added = Fascikla dodana u PATH: { $path } ({ $before } -> { $after } unosi).
settings-path-already = Fascikla { $path } je već bila na PATH ({ $before } unosi).
settings-path-restart = Odjavite se i ponovo uključite kako bi to vidjeli programi koji su već otvoreni.
settings-path-failed = Nije moguće dodati { $path } na PATH: { $reason }
settings-model-no-engine = Modeli žive u fascikli modela whisper.cpp motora, tako da je motor prvi: koristite dugme iznad.
settings-discovery-started = Otkrivanje mogućnosti modela...
settings-discovery-done = { $models } modeli, { $confirmed } sa potvrđenom sposobnošću.
settings-discovery-failed = Provajder je sačuvan, ali njegove mogućnosti nisu mogle biti otkrivene: { $reason }
settings-discovery-no-key = Provajder je sačuvan. Ne postoji ključ kojim bi se otkrile njegove mogućnosti.
settings-chain-title = Modelirajte lanac po vještini
settings-chain-capability = Vještina
settings-chain-capability-name = Lanac vještina
settings-chain-add = Dodajte model u lanac { $capability }
settings-chain-add-empty = Nisu otkriveni modeli za ovu vještinu. Konfigurirajte provajdera u Ctrl+1.
settings-chain-empty = Još nema modela u lancu { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Pomjeri { $model } od { $provider } gore, prioritet { $position }
settings-chain-down = Pomjerite { $model } od { $provider } dolje, prioritet { $position }
settings-chain-remove = Uklonite { $model } od { $provider } iz lanca
settings-chain-capability-changed = Vještina: { $capability }
settings-chain-model-added = { $model } je dodat u lanac { $capability }
settings-chain-model-removed = { $model } uklonjen iz lanca
settings-chain-default-model = p
settings-provider-added-cleared = Dodan je provajder { $id }. Obrazac je očišćen.
settings-chain-list-name = Modeli u lancu { $capability }.
settings-chain-row-accessible = Model { $model }, provajder { $provider }, prioritet { $position }
settings-saved-reloaded = Sačuvano. Usluga već koristi novu konfiguraciju (revizija { $revision }).
settings-saved-without-service = Sačuvano. Usluga ne radi; koristit će ovu konfiguraciju kada se pokrene.
settings-saved-not-applied = Sačuvano, ali usluga ga nije primijenila: { $reason }
settings-chain-add-complete = Svaki otkriveni model koji to može učiniti je već u lancu. Uklonite jedan da ga promijenite.
transcribe-dialog-title = Transkribirajte medije
transcribe-dialog-language = Audio jezik
transcribe-action = Prepiši
cancel = Otkaži
settings-api-key-add = Dodaj ključ
settings-api-key-manage = Upravljaj ključem
settings-api-key-create = Kreiraj
settings-api-key-replace = Zamijenite
settings-api-key-close = Zatvori
settings-api-key-dialog-title = API ključ
settings-api-key-target-env = Varijabla okruženja { $name } će biti kreirana
settings-api-key-target-store = Biće sačuvan u sistemskoj prodavnici kao { $name }
settings-api-key-present = Već postoji ključ u { $where }
settings-api-key-absent = U { $where } nema ključa
settings-api-key-needs-name = Prvo dajte ime vjerodajnici
settings-api-key-deleted = Ključ je izbrisan
settings-api-key-restart = Ponovo pokrenite servis da ga vidi
settings-api-key-not-needed = Ovaj provajder ne koristi ključ
