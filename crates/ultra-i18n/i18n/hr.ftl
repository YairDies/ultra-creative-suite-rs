# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Croatian (hr).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. La rama [few] cubre los recuentos cuyo último dígito es 2, 3
# o 4 —salvo 12, 13 y 14—, que es la regla croata del genitivo singular: «1 redak», «3 retka»,
# «5 redaka». La forma de 5 en adelante va en la rama por defecto, que es donde Fluent la busca.

app-name = Ultra Captions
app-description = Dostupan uređivač titlova koji spaja automatsku transkripciju lokalnim Whisperom s postavljanjem vremena s tipkovnice. Dio obitelji Ultra dostupnih programa.

status-ready = Spremno.
status-loaded = Učitano: { $file }
status-mark-start = Početak označen u { $time }.
status-mark-snapped = Rez je pomaknut na najbližu riječ: { $time }
status-mark-snapped-start = Početak označen na { $time } (rub riječi)
status-mark-snapped-end = Kraj označen na { $time } (rub riječi)
status-word-no-fallback = Transkripcija na razini riječi nema vanjsku zamjenu. Ako Groq nije dostupan, koristit će se transkripcija bez vremena riječi.
status-mark-end = Kraj označen u { $time }.
status-transcribing = Transkripcija — ovo može potrajati neko vrijeme za duže datoteke...
status-transcription-failed = Transkripcija nije uspjela: { $error }

status-transcription-done = { $count ->
    [one] Transkripcija je gotova: { $count_text } redak. Provjeri i po potrebi prilagodi vremena.
    [few] Transkripcija je gotova: { $count_text } retka. Provjeri i po potrebi prilagodi vremena.
   *[other] Transkripcija je gotova: { $count_text } redaka. Provjeri i po potrebi prilagodi vremena.
}

status-imported = { $count ->
    [one] Uvezen { $count_text } redak iz { $file }.
    [few] Uvezena { $count_text } retka iz { $file }.
   *[other] Uvezeno { $count_text } redaka iz { $file }.
}

status-exported = { $count ->
    [one] Izvezen { $count_text } redak u { $file }.
    [few] Izvezena { $count_text } retka u { $file }.
   *[other] Izvezeno { $count_text } redaka u { $file }.
}

status-exported-without-words = Oznake na razini riječi ne spremaju se u formatu { $format }.



error-whisper-not-found = Whisper motor nije pronađen. Može se preuzeti iz prozora postavki, u Lokalnim komponentama; ovo je whisper.cpp, a ne Python verzija. Stranica projekta: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Proces Whispera nije se mogao pokrenuti.
error-whisper-no-output = Whisper je završio, ali nije stvorio .srt datoteku.
error-open-media = Datoteku nije moguće otvoriti: { $error }

toolbar-open-media = Otvori medij...
toolbar-open-media-help = Otvori medijsku datoteku
toolbar-transcribe = Prijepis medija
toolbar-transcribe-help = Prepišite medijsku datoteku
toolbar-import-subtitles = Uvezi titlove
toolbar-import-subtitles-help = Uvezite datoteku titlova
toolbar-export-subtitles = Izvoz titlova
toolbar-export-subtitles-help = Eksportirajte titlove u datoteku
toolbar-new-line = Novi redak (Ctrl+N)
toolbar-new-line-help = Dodaj novi redak titlova
toolbar-delete-line = Izbriši redak
toolbar-delete-line-help = Izbriši odabrani redak titlova

list-captions = Redci titlova
column-start = Početak
column-end = Kraj
column-text = Tekst

caption-row-label = { $number } od { $total }: { $start } do { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } od { $total }: { $start } – { $end } { $text }
list-empty-line = Prazna linija
list-line-shortened = { $text }…

words-show = Pokaži riječi
words-hide = Sakrij riječi
words-count = { $count } riječi
words-line = { $text } ({ $start }–{ $end })
words-announce = Riječi retka { $number }: { $words }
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
timeline-position-only = Položaj { $position }

frame-describe = Opiši kadar
frame-description = Kadar u { $time }: { $description }
section-media = Mediji
section-frame = Okvir
section-edit = Uređivanje
section-translation = Prijevod
translation-language = Ciljni jezik: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formalno
translation-tone-informal = Neformalno
translation-tone-neutral = Neutralan
translation-tone-tecnico = tehnički
translation-tone-literario = Literarni
translation-glossary = Rječnik pojmova, jedan po redu, kao pojam: prijevod
translation-requirements = Prilagođeni zahtjevi za prijevod
translation-button = Prevedite sve retke u { $language }
translation-progress = Napredak prijevoda
translation-progress-text = Prevođenje, serija { $done } od { $total }
translation-empty = Još nema redaka za prijevod.
status-translating = Prevođenje...
status-translation-done = Prijevod završen: { $translated } redaka prevedeno, { $failed } nije uspjelo.
status-translation-failed = Prijevod nije uspio: { $error }
status-no-translation-route = Nema konfiguriranih modela prijevoda. Postavite ih u Postavkama, odjeljak 3.
list-row-translation-failed = { $text } (neprevedeno)
frame-hint = { $frame }. Strelice: pomicanje za jedan okvir. Kontrola D: opišite je.
frame-no-vision = Nije postavljen nijedan pružatelj vida.
status-focus-failed = Fokus se nije pomaknuo na taj dio.
status-describing = Opis okvira...

detail-selected-line = Odabrani redak
detail-text-label = Tekst:
detail-text-help = Tekst titlova odabranog retka
detail-start-label = Početak:
detail-end-label = Kraj:

mark-start = Označi početak na trenutačnom položaju ( [ )
mark-start-help = Označi vrijeme početka na trenutačnom položaju reprodukcije
mark-end = Označi kraj na trenutačnom položaju ( ] )
mark-end-help = Označi vrijeme kraja na trenutačnom položaju reprodukcije

play-pause = Reproduciraj / Pauza (Razmaknica)
play-pause-help = Reproduciraj ili pauziraj
playback-position = Položaj reprodukcije

dialog-filter-media = Medijske datoteke
dialog-filter-subtitles = Datoteke titlova
dialog-filter-all = Sve datoteke
dialog-format = Format
dialog-save-as = Spremi kao { $format }

close = Zatvori

language-announce = Jezik: { $language }
language-switch = Prebaci sučelje na { $language }
menu-settings = postavke
menu-interface-language = Jezik sučelja: { $language }
menu-bar-name = Izbornik postavki
status-label = Stanje

settings-title = AI pružatelji
settings-base-url = Osnovni URL
settings-api-key = API ključ
settings-test-connection = Provjeri vezu
settings-testing = Provjera veze...
settings-test-done = Gotovo
settings-test-failed = Neuspješno
settings-connection-ok = Veza je uspješna. Dostupni modeli: { $count }
settings-connection-error = Greška: { $reason }
settings-api-key-from-env = Koristi se varijabla okruženja { $name }
settings-api-key-save = Spremi u sustavni privjesak ključeva
settings-api-key-forget = Ukloni iz sustavnog privjeska ključeva
settings-api-key-stored = Spremljeno u sustavnom privjesku ključeva
settings-model = Model
settings-provider-local-whisper = Lokalni Whisper (ključ nije potreban)
settings-save = Spremi postavke
settings-hint = Ostavite adresu praznom za lokalni Whisper.
status-settings-saved = Postavke spremljene.
status-line-count = { $count ->
    [one] { $count_text } redak titlova
    [few] { $count_text } retka titlova
   *[other] { $count_text } redaka titlova
}
error-missing-key = Udaljeni pružatelj treba API ključ.
error-settings = Postavke nije moguće spremiti: { $error }
error-no-media = Nijedna medijska datoteka nije otvorena.

media-info = Podaci o mediju { $file }
media-duration = Trajanje: { $duration }
media-no-duration = Trajanje: nepoznato
media-audio = Zvuk: { $channels } kanala na { $rate } Hz
media-no-audio = Nema zvučne staze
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
settings-add-pending = najprije ispunite obavezna polja
# El selector de modelos y su estado.
settings-model-selector = Whisper model
settings-model-pending = { $name }: čeka preuzimanje
settings-model-downloading-name = { $name }: preuzimanje... { $percent } %
settings-model-ready = { $name }: spremno za uporabu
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
settings-api-flavour = Dijalekt API-ja
settings-credential-kind = Vrsta vjerodajnice
settings-credential-env = Varijabla okruženja
settings-credential-keyring = Sustavni privjesak ključeva
settings-credential-none = Nema (lokalna usluga)
settings-credential-name = Naziv varijable ili unosa privjeska ključeva
settings-credential-missing = Nedostaje naziv vjerodajnice.
settings-capabilities = Mogućnosti
settings-add-provider = Dodaj pružatelja
settings-edit = Uredi
settings-remove = Ukloni
settings-remove-confirm = Ukloniti pružatelja { $name }?
settings-cancel = Odustani
settings-remove-yes = Da, ukloni
settings-remove-no = Ne
settings-move-up = Pomakni gore
settings-move-down = Pomakni dolje
settings-add-to-chain = Dodaj u lanac
settings-no-chain = Nema lanca: još ga nitko ne poslužuje
settings-ready = Spremno
settings-unavailable = Nije dostupno: { $reason }
settings-status = Stanje postavki
settings-saved = Postavke su spremljene.
settings-provider-saved = Pružatelj je spremljen.
settings-provider-removed = Pružatelj je uklonjen.
settings-done = Gotovo.
# ── Componentes locales ────────────────────
settings-local-components = Lokalne komponente
settings-local-intro = Sve s ove stranice preuzima se u vašu vlastitu mapu. Ništa se ne instalira u sustav.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potreban za obradu zvuka i videa. Bez njega aplikacija ne može transkribirati video datoteke.
settings-ffmpeg-install = Provjeri ili instaliraj FFmpeg
settings-ffmpeg-installed = Instalirano u { $path }
settings-ffmpeg-missing = Nije pronađeno
settings-ffmpeg-downloading = Preuzimanje...
settings-ffmpeg-progress = Preuzimanje: { $percent } %
settings-ffmpeg-unpacking = Raspakiravanje...
settings-whisper-engine = Whisper motor
settings-whisper-help = Motor nije uključen. Preuzmite ga gumbom ispod ili ručno instalirajte whisper.cpp s https://github.com/ggml-org/whisper.cpp. Aplikacija sama pronalazi whisper-cli: na PATH-u, pored aplikacije ili tamo gdje je već konfigurirana.
settings-whisper-download = Provjerite ili preuzmite whisper.cpp
settings-models = GGML modeli
settings-model-download = Preuzmi
settings-model-cached = U predmemoriji
settings-model-downloading = Preuzimanje...
settings-tree-announce = Stablo sekcija: { $section }
settings-tree-focus-failed = Nije moguće premjestiti fokus na stablo odjeljaka.
settings-method-title = Kako ga instalirati
settings-method-ask = Odaberite način instalacije:
settings-method-download = Izravno preuzimanje
settings-method-install = Instalirati
settings-method-none = Nijedan instalirani alat ne zna kako to učiniti sam.
settings-method-failed = { $method } nije mogao instalirati: { $reason }. Pokušao je: { $command }
settings-path-added = Mapa je dodana u PATH: { $path } (unosi { $before } -> { $after }).
settings-path-already = Mapa { $path } je već bila na PATH (unosi { $before }).
settings-path-restart = Odjavite se i ponovno prijavite kako bi ga vidjeli programi koji su već otvoreni.
settings-path-failed = Nije moguće dodati { $path } u PATH: { $reason }
settings-model-no-engine = Modeli žive u mapi modela mehanizma whisper.cpp, tako da je motor na prvom mjestu: upotrijebite gornji gumb.
settings-discovery-started = Otkrivanje mogućnosti modela...
settings-discovery-done = { $models } modeli, { $confirmed } s potvrđenom sposobnošću.
settings-discovery-failed = Davatelj je spremljen, ali se njegove mogućnosti ne mogu otkriti: { $reason }
settings-discovery-no-key = Davatelj spremljen. Ne postoji ključ pomoću kojeg bi se otkrile njegove mogućnosti.
settings-chain-title = Model lanac po vještini
settings-chain-capability = Vještina
settings-chain-capability-name = Lančana vještina
settings-chain-add = Dodajte model lancu { $capability }
settings-chain-add-empty = Nema otkrivenih modela za ovu vještinu. Konfigurirajte davatelja u Ctrl+1.
settings-chain-empty = Još nema modela u lancu { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Pomakni { $model } od { $provider } gore, prioritet { $position }
settings-chain-down = Pomakni { $model } od { $provider } dolje, prioritet { $position }
settings-chain-remove = Uklonite { $model } od { $provider } iz lanca
settings-chain-capability-changed = Vještina: { $capability }
settings-chain-model-added = { $model } dodan lancu { $capability }
settings-chain-model-removed = { $model } skinut s lanca
settings-chain-default-model = z
settings-provider-added-cleared = Dodan pružatelj { $id }. Obrazac očišćen.
settings-chain-list-name = Modeli u lancu { $capability }.
settings-chain-row-accessible = Model { $model }, pružatelj { $provider }, prioritet { $position }
settings-saved-reloaded = Spremljeno. Usluga već koristi novu konfiguraciju (revizija { $revision }).
settings-saved-without-service = Spremljeno. Usluga ne radi; koristit će ovu konfiguraciju kada se pokrene.
settings-saved-not-applied = Spremljeno, ali usluga ga nije primijenila: { $reason }
settings-chain-add-complete = Svaki otkriveni model koji to može već je u lancu. Uklonite jedan da biste ga promijenili.
transcribe-dialog-title = Prijepis medija
transcribe-dialog-language = Audio jezik
transcribe-action = Transkribirati
cancel = Otkazati
settings-api-key-add = Dodaj ključ
settings-api-key-manage = Upravljanje ključem
settings-api-key-create = Stvoriti
settings-api-key-replace = Zamijeniti
settings-api-key-close = Zatvoriti
settings-api-key-dialog-title = API ključ
settings-api-key-target-env = Bit će kreirana varijabla okruženja { $name }
settings-api-key-target-store = Bit će spremljen u pohrani sustava kao { $name }
settings-api-key-present = Već postoji ključ u { $where }
settings-api-key-absent = U { $where } nema ključa
settings-api-key-needs-name = Prvo dodijelite naziv vjerodajnici
settings-api-key-deleted = Ključ izbrisan
settings-api-key-restart = Ponovno pokrenite uslugu kako bi je vidjela
settings-api-key-not-needed = Ovaj pružatelj usluga ne koristi ključ
