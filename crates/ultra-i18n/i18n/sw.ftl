# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Swahili (sw).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en suajili (CLDR: one, other).

app-name = Ultra Captions
app-description = Kihariri cha manukuu kinachopatikana, kinachounganisha unukuzi wa kiotomatiki kwa Whisper ya ndani na kuweka nyakati kwa kibodi. Sehemu ya familia ya Ultra ya programu zinazopatikana.

status-ready = Tayari.
status-loaded = Imepakiwa: { $file }
status-mark-start = Mwanzo umewekwa alama saa { $time }.
status-mark-end = Mwisho umewekwa alama saa { $time }.
status-transcribing = Inanukuliwa kwa Whisper — kwa faili ndefu hii inaweza kuchukua muda…
status-transcription-failed = Unukuzi umeshindikana: { $error }

status-transcription-done = { $count ->
    [one] Unukuzi umekamilika: { $count_text } mstari. Angalia nyakati na urekebishe ikihitajika.
   *[other] Unukuzi umekamilika: { $count_text } mistari. Angalia nyakati na urekebishe ikihitajika.
}

status-imported = { $count ->
    [one] { $count_text } mstari umeingizwa kutoka { $file }.
   *[other] { $count_text } mistari imeingizwa kutoka { $file }.
}

status-exported = { $count ->
    [one] { $count_text } mstari umetolewa kwenda { $file }.
   *[other] { $count_text } mistari imetolewa kwenda { $file }.
}

error-whisper-not-found = Whisper haipatikani. Isakinishe kwa: pip install openai-whisper (inahitaji Python + ffmpeg).
error-whisper-start = Haikuwezekana kuanzisha mchakato wa Whisper.
error-whisper-no-output = Whisper imekamilika, lakini haikuunda faili ya .srt.
error-open-media = Haikuwezekana kufungua faili: { $error }

toolbar-open-media = Fungua midia...
toolbar-open-media-help = Fungua faili ya midia
toolbar-transcribe = Nukua kwa Whisper
toolbar-transcribe-help = Nukua midia kwa Whisper
toolbar-import-srt = Ingiza .srt
toolbar-import-srt-help = Ingiza faili ya SRT
toolbar-export-srt = Toa .srt
toolbar-export-srt-help = Toa faili ya SRT
toolbar-new-line = Mstari mpya (Ctrl+N)
toolbar-new-line-help = Ongeza mstari mpya wa manukuu
toolbar-delete-line = Futa mstari
toolbar-delete-line-help = Futa mstari wa manukuu uliochaguliwa

list-captions = Mistari ya manukuu
column-start = Mwanzo
column-end = Mwisho
column-text = Maandishi

caption-row-label = kutoka { $start } hadi { $end }: { $text }

detail-selected-line = Mstari uliochaguliwa
detail-text-label = Maandishi:
detail-text-help = Maandishi ya manukuu ya mstari uliochaguliwa
detail-start-label = Mwanzo:
detail-end-label = Mwisho:

mark-start = Weka alama ya mwanzo kwenye nafasi ya sasa ( [ )
mark-start-help = Weka alama ya muda wa kuanza kwenye nafasi ya uchezaji ya sasa
mark-end = Weka alama ya mwisho kwenye nafasi ya sasa ( ] )
mark-end-help = Weka alama ya muda wa kumaliza kwenye nafasi ya uchezaji ya sasa

play-pause = Cheza / Simamisha (Nafasi)
play-pause-help = Cheza au simamisha
playback-position = Nafasi ya uchezaji

dialog-filter-media = Faili za midia
dialog-filter-srt = Manukuu ya SubRip
dialog-filter-all = Faili zote

about = Kuhusu
about-window-title = Kuhusu Ultra Captions
about-close = Funga dirisha la Kuhusu
close = Funga
about-created-by = Imeundwa na Demir Ajvazi
about-version = Toleo 0.1 (muundo wa awali)
about-description = Kihariri cha manukuu kinachopatikana: unukuzi wa kiotomatiki kwa Whisper na kuweka nyakati kwa kibodi. Sehemu ya familia ya Ultra ya programu zinazopatikana.
about-copyright = © 2026 Demir Ajvazi
about-license = Leseni: GPL-3.0

language-announce = Lugha: { $language }
language-switch = Badilisha kiolesura kuwa { $language }
status-label = Hali

support-title = Jinsi ya kusaidia mradi huu
support-open-kofi = Fungua Ko-fi
support-open-sponsors = Fungua GitHub Sponsors
support-copy-account = Nakili namba ya akaunti ya benki
support-intro = { $app } ni bure na itabaki kuwa bure. Ikiwa inakusaidia na unataka kusaidia maendeleo, kuna njia tatu. Msaada wako unaenda kwa familia yote ya Ultra, sio programu hii pekee.
support-kofi = 1. KWA KADI KWENYE KO-FI (hakuna akaunti inayohitajika — rahisi zaidi)
    https://ko-fi.com/ultracreativesuite
    Bonyeza Fungua Ko-fi, andika kiasi, bonyeza Donate na lipa kwa kadi yako (Visa au Mastercard, mikopo au debit) au kwa PayPal. Huhitaji akaunti.
support-sponsors = 2. GITHUB SPONSORS (kila mwezi au mara moja)
    https://github.com/sponsors/demirajvazi10-max
    Kwa wale walio na akaunti ya GitHub (au wanaotaka kufungua — ni bure). Malipo hufanywa kwa kadi ya kawaida, PayPal haihitajiki. Bonyeza Fungua GitHub Sponsors, ingia, chagua kiasi cha kila mwezi au malipo ya mara moja, weka taarifa za kadi na thibitisha (benki yako inaweza kuomba uthibitisho katika programu yake au kwa msimbo wa SMS). Msaada wa kila mwezi unaweza kusimamishwa wakati wowote katika mipangilio ya GitHub (Settings > Billing and licensing).
support-bank = 3. UHAMISHAJI WA BENKI KUTOKA SERBIA
    Mpokeaji: Demir Ajvazi
    Akaunti: 265-0000006185877-28
    Benki: Raiffeisen banka
    Madhumuni: Donation for Ultra apps
    Kwa uhamishaji wa ndani; uhamishaji wa kimataifa (SWIFT) mara nyingi hugharimu zaidi kwa ada kuliko thamani ya mchango mdogo, kwa hivyo kutoka nje ya nchi Ko-fi ni chaguo bora.
support-thanks = Unaweza kusaidia bure pia: waambie wengine kuhusu programu, ripoti matatizo au ipe mradi nyota kwenye GitHub. Asante!
status-account-copied = Namba ya akaunti imenakiliwa: { $account }

settings-title = Watoa huduma wa AI
settings-base-url = URL ya msingi
settings-api-key = Ufunguo wa API
settings-model = Modeli
settings-provider-local-whisper = Whisper ya ndani (hauhitaji ufunguo)
settings-save = Hifadhi mipangilio
settings-hint = Acha anwani wazi ili kutumia Whisper ya ndani.
status-settings-saved = Mipangilio imehifadhiwa.
status-line-count = { $count ->
    [one] { $count_text } mstari wa manukuu
   *[other] { $count_text } mistari ya manukuu
}
error-missing-key = Mtoa huduma wa mbali anahitaji ufunguo wa API.
error-settings = Haikuwezekana kuhifadhi mipangilio: { $error }
error-no-media = Hakuna faili ya midia iliyofunguliwa.

media-info = Taarifa za midia kwa { $file }
media-duration = Muda: { $duration }
media-no-duration = Muda: haijulikani
media-audio = Sauti: chaneli { $channels } kwa { $rate } Hz
media-no-audio = Hakuna wimbo wa sauti
media-has-video = Wimbo wa video: upo
media-no-video = Wimbo wa video: haupo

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