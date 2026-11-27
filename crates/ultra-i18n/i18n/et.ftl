# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Estonian (et).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El estonio tiene one/other, pero tras un numeral va el partitivo singular, así que las dos
# ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan los mismos
# mensajes.

app-name = Ultra Captions
app-description = Juurdepääsetav subtiitrite redaktor, mis ühendab automaatse transkribeerimise kohaliku Whisperiga ja aja seadmise klaviatuurilt. Osa Ultra juurdepääsetavate programmide perest.

status-ready = Valmis.
status-loaded = Laaditud: { $file }
status-mark-start = Algus märgitud kohas { $time }.
status-mark-end = Lõpp märgitud kohas { $time }.
status-transcribing = Whisper transkribeerib — pikkade failide puhul võib see aega võtta…
status-transcription-failed = Transkribeerimine ebaõnnestus: { $error }

status-transcription-done = { $count ->
    [one] Transkribeerimine valmis: { $count_text } rida. Kontrolli ajastust ja vajadusel paranda.
   *[other] Transkribeerimine valmis: { $count_text } rida. Kontrolli ajastust ja vajadusel paranda.
}

status-imported = { $count ->
    [one] { $count_text } rida imporditud failist { $file }.
   *[other] { $count_text } rida imporditud failist { $file }.
}

status-exported = { $count ->
    [one] { $count_text } rida eksporditud faili { $file }.
   *[other] { $count_text } rida eksporditud faili { $file }.
}

error-whisper-not-found = Whisperit ei leitud. Paigalda see käsuga: pip install openai-whisper (vajab Pythonit ja ffmpegi).
error-whisper-start = Whisperi protsessi ei õnnestunud käivitada.
error-whisper-no-output = Whisper lõpetas, aga ei loonud .srt-faili.
error-open-media = Faili ei õnnestunud avada: { $error }

toolbar-open-media = Ava meedia...
toolbar-open-media-help = Ava meediafail
toolbar-transcribe = Transkribeeeri Whisperiga
toolbar-transcribe-help = Transkribeeeri meedia Whisperiga
toolbar-import-srt = Impordi .srt
toolbar-import-srt-help = Impordi SRT-fail
toolbar-export-srt = Ekspordi .srt
toolbar-export-srt-help = Ekspordi SRT-fail
toolbar-new-line = Uus rida (Ctrl+N)
toolbar-new-line-help = Lisa uus subtiitri rida
toolbar-delete-line = Kustuta rida
toolbar-delete-line-help = Kustuta valitud subtiitri rida

list-captions = Subtiitri read
column-start = Algus
column-end = Lõpp
column-text = Tekst

caption-row-label = { $start } kuni { $end }: { $text }

detail-selected-line = Valitud rida
detail-text-label = Tekst:
detail-text-help = Valitud rea subtiitri tekst
detail-start-label = Algus:
detail-end-label = Lõpp:

mark-start = Märgi algus praeguses kohas ( [ )
mark-start-help = Märgi algusaeg praeguses esituse kohas
mark-end = Märgi lõpp praeguses kohas ( ] )
mark-end-help = Märgi lõpuaeg praeguses esituse kohas

play-pause = Esita / Paus (Tühik)
play-pause-help = Esita või peata esitus
playback-position = Esituse koht

dialog-filter-media = Meediafailid
dialog-filter-srt = SubRip subtiitrid
dialog-filter-all = Kõik failid

about = Teave
about-window-title = Teave: Ultra Captions
about-close = Sulge teabe aken
close = Sulge
about-created-by = Loonud Demir Ajvazi
about-version = Versioon 0.1 (varane karkass)
about-description = Juurdepääsetav subtiitrite redaktor: automaatne transkribeerimine Whisperiga ja aja seadmine klaviatuurilt. Osa Ultra juurdepääsetavate programmide perest.
about-copyright = © 2026 Demir Ajvazi
about-license = Litsents: GPL-3.0

language-announce = Keel: { $language }
language-switch = Vaheta liides keelele { $language }
status-label = Olek

support-title = Kuidas seda projekti toetada
support-open-kofi = Ava Ko-fi
support-open-sponsors = Ava GitHub Sponsors
support-copy-account = Kopeeri pangakonto number
support-intro = { $app } on tasuta ja jääb tasuta. Kui see aitab sind ja soovid arendust toetada, on kolm võimalust. Sinu toetus läheb kogu Ultra perele, mitte ainult sellele programmile.
support-kofi = 1. KAARDIGA KO-FIS (kontot pole vaja — kõige lihtsam)
    https://ko-fi.com/ultracreativesuite
    Vajuta Ava Ko-fi, sisesta summa, vajuta Donate ja maksa oma kaardiga (Visa või Mastercard, krediit või deebet) või PayPaliga. Kontot pole vaja.
support-sponsors = 2. GITHUB SPONSORS (igakuiselt või ühekordselt)
    https://github.com/sponsors/demirajvazi10-max
    Neile, kellel on GitHubi konto (või kes soovivad teha — see on tasuta). Makse toimub tavalise kaardiga, PayPal pole vajalik. Vajuta Ava GitHub Sponsors, logi sisse, vali igakuine summa või ühekordne makse, sisesta kaardiandmed ja kinnita (pank võib küsida kinnitust oma rakenduses või SMS-koodiga). Igakuise toetuse saab igal ajal peatada GitHubi seadetes (Settings > Billing and licensing).
support-bank = 3. PANGAGE ÜLEKANNE SERBIAST
    Saaja: Demir Ajvazi
    Konto: 265-0000006185877-28
    Pank: Raiffeisen banka
    Selgitus: Donation for Ultra apps
    Mõeldud riigisisesteks ülekanneteks; rahvusvahelised (SWIFT) ülekanded maksavad tasudes sageli rohkem, kui väike annetus väärt on, seega välismaalt on Ko-fi parem valik.
support-thanks = Saad aidata ka tasuta: räägi programmist teistele, teata probleemidest või anna projektile GitHubis täht. Aitäh!
status-account-copied = Kontonumber kopeeritud: { $account }

settings-title = AI-teenusepakkujad
settings-base-url = Baas-URL
settings-api-key = API-võti
settings-model = Mudel
settings-provider-local-whisper = Kohalik Whisper (võtit pole vaja)
settings-save = Salvesta seaded
settings-hint = Jäta aadress tühjaks, et kasutada kohalikku Whisperit.
status-settings-saved = Seaded salvestatud.
status-line-count = { $count ->
    [one] { $count_text } subtiitri rida
   *[other] { $count_text } subtiitri rida
}
error-missing-key = Kaugteenusepakkuja vajab API-võtit.
error-settings = Seadeid ei õnnestunud salvestada: { $error }
error-no-media = Ühtegi meediafaili pole avatud.

media-info = Meediateave: { $file }
media-duration = Kestus: { $duration }
media-no-duration = Kestus: teadmata
media-audio = Heli: { $channels } kanalit sagedusel { $rate } Hz
media-no-audio = Helirida puudub
media-has-video = Videorada: on
media-no-video = Videorada: puudub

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