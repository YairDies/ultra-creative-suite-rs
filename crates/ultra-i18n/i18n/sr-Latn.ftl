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
status-mark-end = Kraj označen na { $time }.
status-transcribing = Transkribujem pomoću Whisper-a — za duže fajlove ovo može da potraje...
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

# ── Greške ───────────────────────────────────────────────────────────────────
error-whisper-not-found = Whisper nije pronađen. Instaliraj ga komandom: pip install openai-whisper (potrebni su Python i ffmpeg).
error-whisper-start = Whisper nije mogao da se pokrene.
error-whisper-no-output = Whisper je završio, ali nije napravio .srt fajl.
error-open-media = Nije moguće otvoriti fajl: { $error }

# ── Traka sa alatkama ────────────────────────────────────────────────────────
toolbar-open-media = Otvori medij...
toolbar-open-media-help = Otvori medijski fajl
toolbar-transcribe = Transkribuj pomoću Whisper-a
toolbar-transcribe-help = Transkribuj medij pomoću Whisper-a
toolbar-import-srt = Uvezi .srt
toolbar-import-srt-help = Uvezi SRT fajl
toolbar-export-srt = Izvezi .srt
toolbar-export-srt-help = Izvezi SRT fajl
toolbar-new-line = Novi red (Ctrl+N)
toolbar-new-line-help = Dodaj novi red titla
toolbar-delete-line = Obriši red
toolbar-delete-line-help = Obriši izabrani red titla

# ── Lista redova ─────────────────────────────────────────────────────────────
list-captions = Redovi titla
column-start = Početak
column-end = Kraj
column-text = Tekst
caption-row-label = { $start } do { $end }: { $text }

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
dialog-filter-srt = SubRip titl
dialog-filter-all = Svi fajlovi

# ── O programu ───────────────────────────────────────────────────────────────
about = O programu
about-window-title = O programu Ultra Captions
about-close = Zatvori prozor O programu
about-created-by = Autor: Demir Ajvazi
about-version = Verzija 0.1 (rana osnovna verzija)

# ── Jezici i teme ────────────────────────────────────────────────────────────
theme-label = Tema:
theme-selector = Izbor teme
theme-light = Svetla
theme-dark = Tamna
theme-high-contrast = Visok kontrast
language-announce = Jezik: { $language }
language-switch = Prebaci interfejs na { $language }
status-label = Stanje

# ── Podrška projektu ─────────────────────────────────────────────────────────
support-title = Kako podržati projekat

# ── Pružaoci veštačke inteligencije (Faza 4) ─────────────────────────────────
settings-title = Pružaoci veštačke inteligencije
settings-base-url = Osnovni URL
settings-api-key = API ključ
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
