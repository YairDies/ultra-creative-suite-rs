# Ultra Captions — srpski (latinica).
#
# Las traducciones de este fichero provienen del diccionario original de la
# aplicación (Loc.cs, obra de Demir Ajvazi) y se conservan tal cual, para no
# perder el trabajo de traducción ya hecho ni el criterio de su autor.

app-name = Ultra Captions
app-description = Pristupačan uređivač titlova: automatska transkripcija pomoću lokalnog Whisper-a i ručno određivanje vremena sa tastature. Deo Ultra porodice pristupačnih programa.

# ── Stanje i najave ──────────────────────────────────────────────────────────
status-ready = Spremno.
status-loaded = Učitano: { $file }
status-mark-start = Početak označen na { $time }.
status-mark-snapped = Rez je pomeren na najbližu reč: { $time }
status-mark-snapped-start = Početak označen na { $time } (ivica reči)
status-mark-snapped-end = Kraj označen na { $time } (ivica reči)
status-word-no-fallback = Transkripcija na nivou reči nema spoljnu rezervu. Ako Groq nije dostupan, koristiće se transkripcija bez vremena reči.
status-mark-end = Kraj označen na { $time }.
status-transcribing = Transkribujem — za duže fajlove ovo može da potraje...
status-transcription-failed = Transkripcija nije uspela: { $error }

# U porukama sa brojem, `$count` bira oblik množenine, a `$count_text` je broj
# koji je već formatirao ICU4X i koji se ispisuje.
status-transcription-done = { $count ->
    [one] Transkripcija je gotova: { $count_text } red. Pregledaj ga i po potrebi doteraj vreme.
    [few] Transkripcija je gotova: { $count_text } reda. Pregledaj ih i po potrebi doteraj vreme.
   *[other] Transkripcija je gotova: { $count_text } redova. Pregledaj ih i po potrebi doteraj vreme.
  }

status-imported = { $count ->
    [one] Uvezena { $count_text } linija iz { $file }.
    [few] Uvezene { $count_text } linije iz { $file }.
   *[other] Uvezeno { $count_text } linija iz { $file }.
  }

status-exported = { $count ->
    [one] Izvezena { $count_text } linija u { $file }.
    [few] Izvezene { $count_text } linije u { $file }.
   *[other] Izvezeno { $count_text } linija u { $file }.
  }

status-exported-without-words = Oznake po rečima se ne čuvaju u formatu { $format }.

# ── Greške ───────────────────────────────────────────────────────────────────
error-whisper-not-found = Motor Whisper nije pronađen. Može se preuzeti iz prozora podešavanja, u «Lokalne komponente»; to je whisper.cpp, a ne Python verzija. Stranica projekta: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper nije mogao da se pokrene.
error-whisper-no-output = Whisper je završio, ali nije napravio .srt fajl.
error-open-media = Nije moguće otvoriti fajl: { $error }

# ── Traka sa alatkama ────────────────────────────────────────────────────────
toolbar-open-media = Otvori medij...
toolbar-open-media-help = Otvori medijski fajl
toolbar-transcribe = Transkribuj medij
toolbar-transcribe-help = Transkribuj otvoreni medij
toolbar-import-subtitles = Uvezi titlove
toolbar-import-subtitles-help = Uvezi fajl sa titlovima
toolbar-export-subtitles = Izvezi titlove
toolbar-export-subtitles-help = Izvezi titlove u fajl
toolbar-new-line = Novi red (Ctrl+N)
toolbar-new-line-help = Dodaj novi red titla
toolbar-delete-line = Obriši red
toolbar-delete-line-help = Obriši izabrani red titla

# ── Lista redova ─────────────────────────────────────────────────────────────
list-captions = Redovi titla
column-start = Početak
column-end = Kraj
column-text = Tekst
caption-row-label = { $number } od { $total }: { $start } do { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } od { $total }: { $start } – { $end }  { $text }
list-empty-line = Prazna linija
list-line-shortened = { $text }…

words-show = Prikaži reči
words-hide = Sakrij reči
words-count = { $count } reči
words-line = { $text } ({ $start }–{ $end })
words-announce = Reči linije { $number }: { $words }
words-hidden = Reči skrivene
words-none = Ova linija nema reči.

frame-label = Kadar videa
frame-label-state = { $label }: { $state }
frame-previous = Prethodni kadar
frame-next = Sledeći kadar
frame-position = Kadar { $number }, na { $time }
frame-playing = reprodukuje se
frame-paused = pauzirano na { $time }

timeline-label = Pozicija reprodukcije
timeline-position = { $position } od { $duration }
timeline-position-only = Pozicija { $position }

frame-describe = Opiši kadar
frame-description = Kadar na { $time }: { $description }

# ── Las secciones de la ventana ─────────────────────────────────────────────
section-media = Medij
section-frame = Kadar
section-edit = Uređivanje
section-translation = Prevođenje

# ── La sección de traducción ────────────────────────────────────────────────
translation-language = Ciljni jezik: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formalan
translation-tone-informal = Neformalan
translation-tone-neutral = Neutralan
translation-tone-tecnico = Tehnički
translation-tone-literario = Književni
translation-glossary = Pojmovi, jedan po redu, u obliku pojam: prevod
translation-requirements = Posebni zahtevi za prevođenje
translation-button = Prevedi sve redove na { $language }
translation-progress = Napredak prevođenja
translation-progress-text = Prevođenje, serija { $done } od { $total }
translation-empty = Još nema redova za prevođenje.
status-translating = Prevođenje...
status-translation-done = Prevođenje završeno: { $translated } prevedenih redova, { $failed } neuspešnih.
status-translation-failed = Prevođenje nije uspelo: { $error }
status-no-translation-route = Nema podešenih modela za prevođenje. Podesi ih u Podešavanjima, odeljak 3.
list-row-translation-failed = { $text } (nije prevedeno)
frame-hint = { $frame }. Strelice: pomeri jedan kadar. Control D: opiši ga.
frame-no-vision = Nijedan provajder vida nije podešen.
status-focus-failed = Fokus nije prešao na taj odeljak.
status-describing = Opisujem kadar...

# ── Panel sa detaljima ───────────────────────────────────────────────────────
detail-selected-line = Izabrani red
detail-text-label = Tekst:
detail-text-help = Tekst titla za izabrani red
detail-start-label = Početak:
detail-end-label = Kraj:

# ── Ručno određivanje vremena ────────────────────────────────────────────────
mark-start = Označi početak na trenutnoj poziciji ( [ )
mark-start-help = Označi vreme početka na trenutnoj poziciji reprodukcije
mark-end = Označi kraj na trenutnoj poziciji ( ] )
mark-end-help = Označi vreme kraja na trenutnoj poziciji reprodukcije

# ── Reprodukcija ─────────────────────────────────────────────────────────────
play-pause = Pusti / pauza (razmak)
play-pause-help = Pusti ili pauziraj reprodukciju
playback-position = Pozicija reprodukcije

# ── Dijalozi za fajlove ──────────────────────────────────────────────────────
dialog-filter-media = Medijski fajlovi
dialog-filter-subtitles = Fajlovi sa titlovima
dialog-filter-all = Svi fajlovi
dialog-format = Format
dialog-save-as = Sačuvaj kao { $format }

close = Zatvori

# ── Jezici i teme ────────────────────────────────────────────────────────────
language-announce = Jezik: { $language }
language-switch = Prebaci interfejs na { $language }
menu-settings = Podešavanja
menu-interface-language = Jezik interfejsa: { $language }
menu-bar-name = Meni podešavanja
status-label = Stanje

# ── Pružaoci veštačke inteligencije (Faza 4) ─────────────────────────────────
settings-title = Pružaoci veštačke inteligencije
settings-base-url = Osnovni URL
settings-api-key = API ključ
settings-test-connection = Proveri vezu
settings-testing = Provera veze...
settings-test-done = Gotovo
settings-test-failed = Neuspešno
settings-connection-ok = Veza je uspešna. Dostupni modeli: { $count }
settings-connection-error = Greška: { $reason }
settings-api-key-from-env = Koristi se promenljiva okruženja { $name }
settings-api-key-save = Sačuvaj u sistemski privezak ključeva
settings-api-key-forget = Ukloni iz sistemskog priveska ključeva
settings-api-key-stored = Sačuvano u sistemskom privesku ključeva
settings-api-key-add = Dodaj ključ
settings-api-key-manage = Upravljaj ključem
settings-api-key-create = Napravi
settings-api-key-replace = Zameni
settings-api-key-close = Zatvori
settings-api-key-dialog-title = API ključ
settings-api-key-target-env = Biće napravljena promenljiva okruženja { $name }
settings-api-key-target-store = Biće sačuvano u sistemskom skladištu kao { $name }
settings-api-key-present = Ključ već postoji u { $where }
settings-api-key-absent = Nema ključa u { $where }
settings-api-key-needs-name = Prvo daj naziv akreditivu
settings-api-key-deleted = Ključ je obrisan
settings-api-key-restart = Ponovo pokreni servis da ga vidi
settings-api-key-not-needed = Ovaj provajder ne koristi ključ
settings-model = Model
settings-provider-local-whisper = Lokalni Whisper (nije potreban ključ)
settings-save = Sačuvaj podešavanja
settings-hint = Ostavi adresu praznu da se koristi lokalni Whisper.
status-settings-saved = Podešavanja su sačuvana.
status-line-count = { $count ->
    [one] { $count_text } linija titla
    [few] { $count_text } linije titla
   *[other] { $count_text } linija titla
}


error-missing-key = Udaljeni pružalac zahteva API ključ.
error-settings = Nije moguće sačuvati podešavanja: { $error }
error-no-media = Nijedan medijski fajl nije otvoren.

# ── Mediji (Faza 3) ──────────────────────────────────────────────────────────
media-info = Podaci o mediju za { $file }
media-duration = Trajanje: { $duration }
media-no-duration = Trajanje: nepoznato
media-audio = Zvuk: { $channels } kanala na { $rate } Hz
media-no-audio = Nema zvučne trake
media-has-video = Video traka: postoji
media-no-video = Video traka: ne postoji

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Dodaj pružaoca
settings-section-providers = 2. Podešeni pružaoci
settings-section-chains = 3. Lanci pružalaca
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Odeljak: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } od { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dostupno
settings-add-pending = prvo popunite obavezna polja
# El selector de modelos y su estado.
settings-model-selector = Whisper model
settings-model-pending = { $name }: čeka preuzimanje
settings-model-downloading-name = { $name }: preuzimanje... { $percent } %
settings-model-ready = { $name }: spreman za upotrebu
settings-model-delete = Ukloni model { $name }
settings-model-deleted = Model { $name } je uklonjen
settings-model-delete-failed = Nije uspelo uklanjanje modela: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modeli






settings-providers = Pružaoci
settings-provider = Pružalac
settings-identifier = Identifikator
settings-name = Naziv
settings-api-flavour = Dijalekat API-ja
settings-credential-kind = Vrsta akreditiva
settings-credential-env = Promenljiva okruženja
settings-credential-keyring = Sistemski privezak ključeva
settings-credential-none = Nema (lokalna usluga)
settings-credential-name = Naziv promenljive ili unosa priveska ključeva
settings-credential-missing = Nedostaje naziv akreditiva.
settings-capabilities = Mogućnosti
settings-add-provider = Dodaj pružaoca
settings-edit = Uredi
settings-remove = Ukloni
settings-remove-confirm = Ukloniti pružaoca { $name }?
settings-cancel = Otkaži
settings-remove-yes = Da, ukloni
settings-remove-no = Ne
settings-move-up = Pomeri gore
settings-move-down = Pomeri dole
settings-add-to-chain = Dodaj u lanac
settings-no-chain = Nema lanca: još ga niko ne opslužuje
settings-ready = Spremno
settings-unavailable = Nije dostupno: { $reason }
settings-status = Stanje podešavanja
settings-saved = Podešavanja su sačuvana.
settings-provider-saved = Pružalac je sačuvan.
settings-provider-removed = Pružalac je uklonjen.
# Prijava ostavlja obrazac praznim za sledećeg.
settings-provider-added-cleared = Pružalac { $id } je dodat. Obrazac je očišćen.
# Otkrivanje ide uz prijavu: pružalac se prvo sačuva, a ovo je izveštaj posle.
settings-discovery-started = Otkrivam mogućnosti modela...
settings-discovery-done = { $models } modela, { $confirmed } sa potvrđenom mogućnošću.
settings-discovery-failed = Pružalac je sačuvan, ali njegove mogućnosti nisu mogle da se otkriju: { $reason }
settings-discovery-no-key = Pružalac je sačuvan. Nema ključa sa kojim bi se otkrile njegove mogućnosti.
# ── Lanac po veštini ────────────────────
# Ime veštine je njeno ugovoreno ime —speech-to-text+word— i ne prevodi se: to je ista reč
# koju koristi datoteka sa podešavanjima.
settings-chain-title = Lanac modela po veštini
settings-chain-capability = Veština
settings-chain-capability-name = Veština lanca
settings-chain-add = Dodaj model u lanac za { $capability }
settings-chain-add-empty = Nijedan model nije otkriven za ovu veštinu. Podesi pružaoca u Ctrl+1.
# Dugme za dodavanje je isključeno jer je sve već postavljeno, što je suprotno od toga da
# ništa nije otkriveno. Zato ima svoju poruku.
settings-chain-add-complete = Svi otkriveni modeli koji ovo mogu već su u lancu. Ukloni jedan da ga promeniš.
settings-chain-empty = Još nema nijednog modela u lancu za { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Pomeri { $model } od { $provider } nagore, prioritet { $position }
settings-chain-down = Pomeri { $model } od { $provider } nadole, prioritet { $position }
settings-chain-remove = Ukloni { $model } od { $provider } iz lanca
# Korak lanca može da ne imenuje model: tada se koristi onaj od pružaoca.
settings-chain-default-model = podrazumevani model
# Čuvanje i šta je servis uradio sa sačuvanim.
settings-saved-reloaded = Sačuvano. Servis već koristi novu konfiguraciju (revizija { $revision }).
settings-saved-without-service = Sačuvano. Servis ne radi; koristiće ovu konfiguraciju kada se pokrene.
settings-saved-not-applied = Sačuvano, ali servis je nije primenio: { $reason }
# ── Lista lanca ────────────────────────
# Naziv liste i naziv svakog reda za čitač ekrana.
settings-chain-list-name = Modeli u lancu za { $capability }
settings-chain-row-accessible = Model { $model }, pružalac { $provider }, prioritet { $position }
settings-chain-capability-changed = Veština: { $capability }
settings-chain-model-added = { $model } je dodat u lanac za { $capability }
settings-chain-model-removed = { $model } je uklonjen iz lanca
settings-done = Gotovo.
# ── Componentes locales ────────────────────
settings-local-components = Lokalne komponente
settings-local-intro = Sve na ovoj stranici preuzima se u vašu sopstvenu fasciklu. U sistem se ništa ne instalira.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg je potreban za obradu zvuka i videa. Bez njega aplikacija ne može da transkribuje video datoteke.
settings-ffmpeg-install = Proveri ili instaliraj FFmpeg
settings-ffmpeg-installed = Instalirano u { $path }
settings-ffmpeg-missing = Nije pronađeno
settings-ffmpeg-downloading = Preuzimanje...
settings-ffmpeg-progress = Preuzimanje: { $percent } %
settings-ffmpeg-unpacking = Raspakivanje...
settings-whisper-engine = Whisper motor
settings-whisper-help = Motor nije uključen. Preuzmi ga dugmetom ispod, ili instaliraj whisper.cpp ručno sa https://github.com/ggml-org/whisper.cpp. Aplikacija sama nalazi whisper-cli: u PATH-u, pored aplikacije ili tamo gde je već bio podešen.
settings-whisper-download = Proveri ili preuzmi whisper.cpp
settings-models = GGML modeli
settings-model-download = Preuzmi
settings-model-cached = U kešu
settings-model-downloading = Preuzimanje...
settings-tree-announce = Stablo sekcija: { $section }
settings-tree-focus-failed = Fokus nije mogao da se prebaci na stablo sekcija.
settings-method-title = Kako ga instalirati
settings-method-ask = Izaberi način instalacije:
settings-method-download = Direktno preuzimanje
settings-method-install = Instaliraj
settings-method-none = Nijedan instalirani alat ne ume to sam.
settings-method-failed = { $method } nije mogao da ga instalira: { $reason }. Pokušano je: { $command }
settings-path-added = Fascikla dodata u PATH: { $path } (unosi { $before } -> { $after }).
settings-path-already = Fascikla { $path } je već bila u PATH ({ $before } unosa).
settings-path-restart = Odjavi se i prijavi ponovo da bi to videli programi koji su već otvoreni.
settings-path-failed = Nije moglo da se doda { $path } u PATH: { $reason }
settings-model-no-engine = Modeli stoje u fascikli models whisper.cpp motora, pa je motor prvi: koristi dugme iznad.

# Dijalog koji pita jezik zvuka pre transkripcije.
transcribe-dialog-title = Transkribuj medij
transcribe-dialog-language = Jezik zvuka
transcribe-action = Transkribuj
cancel = Otkaži
