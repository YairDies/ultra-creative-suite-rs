# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Lithuanian (lt).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/many/other. La rama [few] cubre el nominativo plural («3 eilutės»)
# y la rama por defecto el genitivo plural («10 eilučių»). Nota honesta: con 1234 la biblioteca
# elige la rama por defecto; la regla CLDR del lituano lo llevaría a [few], así que lo dejo
# anotado como observado y no como verificado.

app-name = Ultra Captions
app-description = Prieinamas subtitrų redaktorius, jungiantis automatinį perrašymą su vietiniu Whisper ir laiko nustatymą klaviatūra. Ultra prieinamos programinės įrangos šeimos dalis.

status-ready = Paruošta.
status-loaded = Įkelta: { $file }
status-mark-start = Pradžia pažymėta { $time }.
status-mark-snapped = Kirpimas perkeltas prie artimiausio žodžio: { $time }
status-mark-snapped-start = Pradžia pažymėta { $time } (žodžio kraštas)
status-mark-snapped-end = Pabaiga pažymėta { $time } (žodžio kraštas)
status-word-no-fallback = Žodžių lygio transkribavimas neturi išorinės atsarginės galimybės. Jei Groq nepasiekiamas, transkribuojama be žodžių laikų.
status-mark-end = Pabaiga pažymėta { $time }.
status-transcribing = Transkribuojama – tai gali užtrukti ilgesniems failams...
status-transcription-failed = Perrašymas nepavyko: { $error }

status-transcription-done = { $count ->
    [one] Perrašymas baigtas: { $count_text } eilutė. Patikrinkite laikus ir prireikus pataisykite.
    [few] Perrašymas baigtas: { $count_text } eilutės. Patikrinkite laikus ir prireikus pataisykite.
   *[other] Perrašymas baigtas: { $count_text } eilučių. Patikrinkite laikus ir prireikus pataisykite.
}

status-imported = { $count ->
    [one] Importuota { $count_text } eilutė iš { $file }.
    [few] Importuotos { $count_text } eilutės iš { $file }.
   *[other] Importuota { $count_text } eilučių iš { $file }.
}

status-exported = { $count ->
    [one] Eksportuota { $count_text } eilutė į { $file }.
    [few] Eksportuotos { $count_text } eilutės į { $file }.
   *[other] Eksportuota { $count_text } eilučių į { $file }.
}

status-exported-without-words = Žodžių lygio ženklai neišsaugomi { $format } formatu.



error-whisper-not-found = Šnabždesio variklis nerastas. Jį galima atsisiųsti iš nustatymų lango, skiltyje Vietiniai komponentai; tai whisper.cpp, o ne Python versija. Projekto puslapis: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Nepavyko paleisti Whisper proceso.
error-whisper-no-output = Whisper baigė darbą, bet nesukūrė .srt failo.
error-open-media = Nepavyko atidaryti failo: { $error }

toolbar-open-media = Atidaryti mediją...
toolbar-open-media-help = Atidaryti medijos failą
toolbar-transcribe = Transkribuoti laikmeną
toolbar-transcribe-help = Transkribuokite medijos failą
toolbar-import-subtitles = Importuoti subtitrus
toolbar-import-subtitles-help = Importuokite subtitrų failą
toolbar-export-subtitles = Eksportuoti subtitrus
toolbar-export-subtitles-help = Eksportuokite subtitrus į failą
toolbar-new-line = Nauja eilutė (Ctrl+N)
toolbar-new-line-help = Pridėti naują subtitrų eilutę
toolbar-delete-line = Ištrinti eilutę
toolbar-delete-line-help = Ištrinti pasirinktą subtitrų eilutę

list-captions = Subtitrų eilutės
column-start = Pradžia
column-end = Pabaiga
column-text = Tekstas

caption-row-label = { $number } iš { $total }: { $start } į { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } iš { $total }: { $start } – { $end } { $text }
list-empty-line = Tuščia eilutė
list-line-shortened = { $text }…

words-show = Rodyti žodžius
words-hide = Slėpti žodžius
words-count = { $count } žodžiai
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } eilutės žodžiai: { $words }
words-hidden = Paslėpti žodžiai
words-none = Šioje eilutėje nėra žodžių.

frame-label = Vaizdo kadras
frame-label-state = { $label }: { $state }
frame-previous = Ankstesnis kadras
frame-next = Kitas kadras
frame-position = Kadras { $number }, { $time }
frame-playing = Vaizdo įrašas leidžiamas
frame-paused = Vaizdo įrašas pristabdytas ties { $time }

timeline-label = Atkūrimo padėtis
timeline-position = { $position } iš { $duration }
timeline-position-only = Padėtis { $position }

frame-describe = Apibūdinti kadrą
frame-description = Kadras { $time }: { $description }
section-media = Žiniasklaida
section-frame = Rėmas
section-edit = Redagavimas
section-translation = Vertimas
translation-language = Kalba, į kurią verčiama: { $language }
translation-tone = Tonas: { $tone }
translation-tone-formal = Oficialus
translation-tone-informal = Neformalus
translation-tone-neutral = Neutralus
translation-tone-tecnico = Techninė
translation-tone-literario = Literatūrinis
translation-glossary = Terminų žodynas, po vieną eilutėje, kaip terminas: vertimas
translation-requirements = Individualūs vertimo reikalavimai
translation-button = Išverskite visas eilutes į { $language }
translation-progress = Vertimo eiga
translation-progress-text = Vertimas, partija { $done } iš { $total }
translation-empty = Dar nėra eilučių, kurias būtų galima išversti.
status-translating = Verčiama...
status-translation-done = Vertimas baigtas: išversta { $translated } eilutės, nepavyko { $failed }.
status-translation-failed = Vertimas nepavyko: { $error }
status-no-translation-route = Nėra sukonfigūruotų vertimo modelių. Nustatykite juos nustatymų 3 skiltyje.
list-row-translation-failed = { $text } (neišversta)
frame-hint = { $frame }. Rodyklės: perkelkite vieną kadrą. Kontrolė D: aprašykite.
frame-no-vision = Nėra sukonfigūruotas joks regėjimo teikėjas.
status-focus-failed = Dėmesys nenukrypo į tą skyrių.
status-describing = Apibūdinant rėmelį...

detail-selected-line = Pasirinkta eilutė
detail-text-label = Tekstas:
detail-text-help = Pasirinktos eilutės subtitrų tekstas
detail-start-label = Pradžia:
detail-end-label = Pabaiga:

mark-start = Pažymėti pradžią dabartinėje pozicijoje ( [ )
mark-start-help = Pažymėti pradžios laiką dabartinėje atkūrimo pozicijoje
mark-end = Pažymėti pabaigą dabartinėje pozicijoje ( ] )
mark-end-help = Pažymėti pabaigos laiką dabartinėje atkūrimo pozicijoje

play-pause = Groti / Pristabdyti (Tarpas)
play-pause-help = Groti arba pristabdyti
playback-position = Atkūrimo pozicija

dialog-filter-media = Medijos failai
dialog-filter-subtitles = Subtitrų failai
dialog-filter-all = Visi failai
dialog-format = Formatas
dialog-save-as = Išsaugoti kaip { $format }

close = Uždaryti

language-announce = Kalba: { $language }
language-switch = Perjungti sąsają į { $language }
menu-settings = Nustatymai
menu-interface-language = Sąsajos kalba: { $language }
menu-bar-name = Nustatymų meniu
status-label = Būsena

settings-title = AI teikėjai
settings-base-url = Bazinis URL
settings-api-key = API raktas
settings-test-connection = Išbandyti ryšį
settings-testing = Bandomas ryšys...
settings-test-done = Baigta
settings-test-failed = Nepavyko
settings-connection-ok = Ryšys sėkmingas. Galimi modeliai: { $count }
settings-connection-error = Klaida: { $reason }
settings-api-key-from-env = Naudojamas aplinkos kintamasis { $name }
settings-api-key-save = Išsaugoti sistemos raktų saugykloje
settings-api-key-forget = Pašalinti iš sistemos raktų saugyklos
settings-api-key-stored = Išsaugota sistemos raktų saugykloje
settings-model = Modelis
settings-provider-local-whisper = Vietinis Whisper (rakto nereikia)
settings-save = Išsaugoti nustatymus
settings-hint = Palikite adresą tuščią, jei norite naudoti vietinį Whisper.
status-settings-saved = Nustatymai išsaugoti.
status-line-count = { $count ->
    [one] { $count_text } subtitrų eilutė
    [few] { $count_text } subtitrų eilutės
   *[other] { $count_text } subtitrų eilučių
}
error-missing-key = Nuotoliniam teikėjui reikia API rakto.
error-settings = Nustatymų išsaugoti nepavyko: { $error }
error-no-media = Nėra atidaryto medijos failo.

media-info = Medijos informacija: { $file }
media-duration = Trukmė: { $duration }
media-no-duration = Trukmė: nežinoma
media-audio = Garsas: { $channels } kanalų, { $rate } Hz
media-no-audio = Nėra garso takelio
media-has-video = Vaizdo takelis: yra
media-no-video = Vaizdo takelio nėra

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Pridėti teikėją
settings-section-providers = 2. Nustatyti teikėjai
settings-section-chains = 3. Teikėjų grandinės
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Skiltis: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } iš { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = pasiekiama
settings-add-pending = pirmiausia užpildykite privalomus laukus
# El selector de modelos y su estado.
settings-model-selector = Whisper modelis
settings-model-pending = { $name }: laukia atsisiuntimo
settings-model-downloading-name = { $name }: atsisiunčiama... { $percent } %
settings-model-ready = { $name }: paruošta naudoti
settings-model-delete = Pašalinti modelį { $name }
settings-model-deleted = Modelis { $name } pašalintas
settings-model-delete-failed = Modelio pašalinti nepavyko: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modeliai






settings-providers = Teikėjai
settings-provider = Teikėjas
settings-identifier = Identifikatorius
settings-name = Pavadinimas
settings-api-flavour = API dialektas
settings-credential-kind = Prisijungimo duomenų tipas
settings-credential-env = Aplinkos kintamasis
settings-credential-keyring = Sistemos raktų saugykla
settings-credential-none = Nėra (vietinė paslauga)
settings-credential-name = Kintamojo arba raktų saugyklos įrašo pavadinimas
settings-credential-missing = Trūksta prisijungimo duomenų pavadinimo.
settings-capabilities = Galimybės
settings-add-provider = Pridėti teikėją
settings-edit = Redaguoti
settings-remove = Pašalinti
settings-remove-confirm = Pašalinti teikėją { $name }?
settings-cancel = Atšaukti
settings-remove-yes = Taip, pašalinti
settings-remove-no = Ne
settings-move-up = Perkelti aukštyn
settings-move-down = Perkelti žemyn
settings-add-to-chain = Pridėti prie grandinės
settings-no-chain = Nėra grandinės: kol kas niekas jos neaptarnauja
settings-ready = Paruošta
settings-unavailable = Nepasiekiama: { $reason }
settings-status = Nustatymų būsena
settings-saved = Nustatymai išsaugoti.
settings-provider-saved = Teikėjas išsaugotas.
settings-provider-removed = Teikėjas pašalintas.
settings-done = Atlikta.
# ── Componentes locales ────────────────────
settings-local-components = Vietiniai komponentai
settings-local-intro = Viskas šiame puslapyje atsisiunčiama į tavo paties aplanką. Sistemoje nieko neįdiegiama.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg reikalingas garso ir vaizdo apdorojimui. Be jo programėlė negali perrašyti vaizdo failų tekstu.
settings-ffmpeg-install = Patikrinti arba įdiegti FFmpeg
settings-ffmpeg-installed = Įdiegta { $path }
settings-ffmpeg-missing = Nerasta
settings-ffmpeg-downloading = Atsiunčiama...
settings-ffmpeg-progress = Atsiunčiama: { $percent } %
settings-ffmpeg-unpacking = Išpakuojama...
settings-whisper-engine = Whisper variklis
settings-whisper-help = Variklis neįeina. Atsisiųskite jį naudodami toliau pateiktą mygtuką arba įdiekite whisper.cpp ranka iš https://github.com/ggml-org/whisper.cpp. Programa pati suranda whisper-cli: PATH, šalia programos arba ten, kur ji jau buvo sukonfigūruota.
settings-whisper-download = Patikrinkite arba atsisiųskite whisper.cpp
settings-models = GGML modeliai
settings-model-download = Atsisiųsti
# «Podėlis» contrastado con el Wikcionario (en-lt de Matthias Buchmeier), que da «podėlis {m},
# talpykla {f}» para la acepción informática. Aquí va en locativo —«podėlyje», en la caché—, que
# es el caso que pide la frase.
settings-model-cached = Podėlyje
settings-model-downloading = Atsiunčiama...
settings-tree-announce = Sekcijos medis: { $section }
settings-tree-focus-failed = Nepavyko perkelti židinio į sekcijų medį.
settings-method-title = Kaip jį įdiegti
settings-method-ask = Pasirinkite diegimo būdą:
settings-method-download = Tiesioginis atsisiuntimas
settings-method-install = Įdiegti
settings-method-none = Nė vienas įdiegtas įrankis nežino, kaip tai padaryti pats.
settings-method-failed = { $method } nepavyko jo įdiegti: { $reason }. Jis bandė: { $command }
settings-path-added = Aplankas pridėtas prie PATH: { $path } ({ $before } -> { $after } įrašai).
settings-path-already = Aplankas { $path } jau buvo PATH ({ $before } įrašai).
settings-path-restart = Atsijunkite ir vėl prisijunkite, kad tai matytų jau atidarytos programos.
settings-path-failed = Nepavyko pridėti { $path } prie PATH: { $reason }
settings-model-no-engine = Modeliai yra whisper.cpp variklio modelių aplanke, todėl variklis yra pirmiausia: naudokite aukščiau esantį mygtuką.
settings-discovery-started = Atraskite modelio galimybes...
settings-discovery-done = { $models } modeliai, { $confirmed } su patvirtintomis galimybėmis.
settings-discovery-failed = Teikėjas išsaugotas, bet nepavyko aptikti jo galimybių: { $reason }
settings-discovery-no-key = Teikėjas išsaugotas. Nėra rakto, kuriuo būtų galima atrasti jo galimybes.
settings-chain-title = Modelio grandinė pagal įgūdžius
settings-chain-capability = Įgūdis
settings-chain-capability-name = Grandinės įgūdis
settings-chain-add = Pridėkite modelį prie { $capability } grandinės
settings-chain-add-empty = Nerasta šio įgūdžio modelių. Konfigūruokite teikėją naudodami Ctrl+1.
settings-chain-empty = Dar nėra modelio { $capability } grandinėje.
settings-chain-row = { $model } – { $provider }
settings-chain-up = Perkelkite { $model } iš { $provider } aukštyn, pirmenybė { $position }
settings-chain-down = Perkelkite { $model } iš { $provider } žemyn, pirmenybė { $position }
settings-chain-remove = Nuimkite { $model } iš { $provider } nuo grandinės
settings-chain-capability-changed = Įgūdžiai: { $capability }
settings-chain-model-added = { $model } pridėtas prie { $capability } grandinės
settings-chain-model-removed = { $model } nuimtas nuo grandinės
settings-chain-default-model = n
settings-provider-added-cleared = Teikėjas { $id } pridėtas. Forma išvalyta.
settings-chain-list-name = Modeliai { $capability } grandinėje
settings-chain-row-accessible = Modelis { $model }, teikėjas { $provider }, prioritetas { $position }
settings-saved-reloaded = Išsaugota. Paslauga jau naudoja naują konfigūraciją (pataisa { $revision }).
settings-saved-without-service = Išsaugota. Paslauga neveikia; ji naudos šią konfigūraciją, kai bus paleista.
settings-saved-not-applied = Išsaugota, bet paslauga jo nepritaikė: { $reason }
settings-chain-add-complete = Kiekvienas atrastas modelis, galintis tai padaryti, jau yra grandinėje. Pašalinkite vieną, kad jį pakeistumėte.
transcribe-dialog-title = Perrašyti žiniasklaidą
transcribe-dialog-language = Garso kalba
transcribe-action = Transkribuoti
cancel = Atšaukti
settings-api-key-add = Pridėti raktą
settings-api-key-manage = Tvarkyti raktą
settings-api-key-create = Sukurti
settings-api-key-replace = Pakeiskite
settings-api-key-close = Uždaryti
settings-api-key-dialog-title = API raktas
settings-api-key-target-env = Bus sukurtas aplinkos kintamasis { $name }
settings-api-key-target-store = Sistemos saugykloje jis bus išsaugotas kaip { $name }
settings-api-key-present = { $where } raktas jau yra
settings-api-key-absent = { $where } rakto nėra
settings-api-key-needs-name = Pirmiausia suteikite kredencialui pavadinimą
settings-api-key-deleted = Raktas ištrintas
settings-api-key-restart = Iš naujo paleiskite paslaugą, kad ji ją matytų
settings-api-key-not-needed = Šis teikėjas nenaudoja rakto
