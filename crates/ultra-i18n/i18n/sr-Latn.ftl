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
close = Zatvori
about-created-by = Autor: Demir Ajvazi
about-version = Verzija 0.1 (rana osnovna verzija)
about-description = Pristupačan uređivač titlova: automatska transkripcija pomoću Whisper-a i podešavanje vremena tastaturom. Deo Ultra porodice pristupačnih programa.
about-copyright = © 2026 Demir Ajvazi
about-license = Licenca: GPL-3.0

# ── Jezici i teme ────────────────────────────────────────────────────────────
language-announce = Jezik: { $language }
language-switch = Prebaci interfejs na { $language }
status-label = Stanje

# ── Podrška projektu ─────────────────────────────────────────────────────────
support-title = Kako podržati projekat
support-open-kofi = Otvori Ko-fi
support-open-sponsors = Otvori GitHub Sponsors
support-copy-account = Kopiraj broj računa
support-intro = { $app } je besplatan i takav će i ostati. Ako ti pomaže i želiš da podržiš razvoj, evo tri načina. Podrška ide celoj Ultra porodici programa, ne samo ovom.
support-kofi = 1. KARTICOM PREKO KO-FI (bez naloga)
    https://ko-fi.com/ultracreativesuite
    Pritisni "Otvori Ko-fi", upiši iznos, pritisni "Donate" i plati karticom (Visa ili Mastercard, kreditna ili debitna) ili PayPal-om. Nalog ti ne treba.
support-sponsors = 2. GITHUB SPONSORS (mesečno ili jednokratno)
    https://github.com/sponsors/demirajvazi10-max
    Za one koji imaju GitHub nalog (ili žele da ga naprave — besplatno je). Plaća se običnom platnom karticom, PayPal ne treba. Pritisni "Otvori GitHub Sponsors", prijavi se, izaberi mesečni iznos ili jednokratnu uplatu, upiši podatke sa kartice i potvrdi (banka će možda tražiti potvrdu u aplikaciji ili SMS kodom). Mesečna podrška se otkazuje kad god hoćeš u GitHub podešavanjima (Settings > Billing and licensing).
support-bank = 3. IZ SRBIJE — UPLATA NA TEKUĆI RAČUN
    Primalac: Demir Ajvazi
    Račun: 265-0000006185877-28
    Banka: Raiffeisen banka
    Svrha uplate: Donacija za Ultra programe
    Uplati iz mobilnog ili elektronskog bankarstva, kao bilo koji račun. Dugme "Kopiraj broj računa" ispod stavlja broj u međuspremnik, pa ga samo nalepiš. Ne treba nikakav nalog ni kartica za internet.
support-thanks = Možeš da pomogneš i besplatno: preporuči program drugima, prijavi problem ili daj projektu zvezdicu na GitHub-u. Hvala!
status-account-copied = Broj računa je kopiran: { $account }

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

# ── Ventana de configuración del servicio de IA ──────────────────────────────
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
settings-done = Gotovo.
# ── Componentes locales ────────────────────
settings-local-components = Local components
settings-local-intro = Everything on this page is downloaded to your own folder. Nothing is installed system-wide.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is needed to process audio and video. Without it, the application cannot transcribe video files.
settings-ffmpeg-install = Check or install FFmpeg
settings-ffmpeg-installed = Installed at { $path }
settings-ffmpeg-missing = Not found
settings-ffmpeg-downloading = Downloading...
settings-ffmpeg-unpacking = Unpacking...
settings-whisper-engine = Whisper engine
settings-whisper-path = Path to the executable
settings-whisper-browse = Browse...
settings-whisper-help = The engine is not included. Install whisper.cpp from your distribution's package or from its releases page, then choose the executable here.
settings-models = GGML models
settings-model-download = Download
settings-model-cached = In cache
settings-model-downloading = Downloading...
settings-ffmpeg-progress = Downloading: { $percent }%

