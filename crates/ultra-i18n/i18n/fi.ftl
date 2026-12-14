# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Finnish (fi).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en finlandés (CLDR: one, other).

app-name = Ultra Captions
app-description = Saavutettava tekstityksen muokkain, joka yhdistää automaattisen litteroinnin paikallisella Whisperillä ja ajoituksen asettamisen näppäimistöllä. Osa Ultra-saavutettavien ohjelmien perhettä.

status-ready = Valmis.
status-loaded = Ladattu: { $file }
status-mark-start = Alku merkitty kohtaan { $time }.
status-mark-snapped = Leikkaus siirretty lähimpään sanaan: { $time }
status-mark-snapped-start = Alku merkitty { $time } (sanan reuna)
status-mark-snapped-end = Loppu merkitty { $time } (sanan reuna)
status-word-no-fallback = Sanatason litteroinnilla ei ole ulkoista varavaihtoehtoa. Jos Groq ei ole käytettävissä, litterointi tehdään ilman sanojen aikoja.
status-mark-end = Loppu merkitty kohtaan { $time }.
status-transcribing = Transkriptio – tämä voi kestää jonkin aikaa pidemmillä tiedostoilla...
status-transcription-failed = Litterointi epäonnistui: { $error }

status-transcription-done = { $count ->
    [one] Litterointi valmis: { $count_text } rivi. Tarkista ajoitus ja korjaa tarvittaessa.
   *[other] Litterointi valmis: { $count_text } riviä. Tarkista ajoitus ja korjaa tarvittaessa.
}

status-imported = { $count ->
    [one] { $count_text } rivi tuotu tiedostosta { $file }.
   *[other] { $count_text } riviä tuotu tiedostosta { $file }.
}

status-exported = { $count ->
    [one] { $count_text } rivi viety tiedostoon { $file }.
   *[other] { $count_text } riviä viety tiedostoon { $file }.
}

status-exported-without-words = Sanatason merkkejä ei tallenneta { $format }-muodossa.



error-whisper-not-found = Whisperiä ei löytynyt. Asenna se: pip install openai-whisper (vaatii Pythonin ja ffmpegin).
error-whisper-start = Whisper-prosessia ei voitu käynnistää.
error-whisper-no-output = Whisper päättyi, mutta ei luonut .srt-tiedostoa.
error-open-media = Tiedostoa ei voitu avata: { $error }

toolbar-open-media = Avaa media...
toolbar-open-media-help = Avaa mediatiedosto
toolbar-transcribe = Literoi media
toolbar-transcribe-help = Literoi mediatiedosto
toolbar-import-subtitles = Tuo tekstitykset
toolbar-import-subtitles-help = Tuo tekstitystiedosto
toolbar-export-subtitles = Vie tekstitykset
toolbar-export-subtitles-help = Vie tekstitykset tiedostoon
toolbar-new-line = Uusi rivi (Ctrl+N)
toolbar-new-line-help = Lisää uusi tekstitysrivi
toolbar-delete-line = Poista rivi
toolbar-delete-line-help = Poista valittu tekstitysrivi

list-captions = Tekstitysrivit
column-start = Alku
column-end = Loppu
column-text = Teksti

caption-row-label = { $number } / { $total }: { $start } - { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Tyhjä rivi
list-line-shortened = { $text }…

words-show = Näytä sanat
words-hide = Piilota sanat
words-count = { $count } sanat
words-line = { $text } ({ $start }–{ $end })
words-announce = Rivin sanat { $number }: { $words }
words-hidden = Sanat piilossa
words-none = Tällä rivillä ei ole sanoja.

frame-label = Videokehys
frame-label-state = { $label }: { $state }
frame-previous = Edellinen kehys
frame-next = Seuraava kehys
frame-position = Kehys { $number }, kohdassa { $time }
frame-playing = Videota toistetaan
frame-paused = Video on keskeytetty kohdassa { $time }

timeline-label = Toistopaikka
timeline-position = { $position } tai { $duration }
timeline-position-only = Asento { $position }

frame-describe = Kuvaile kehys
frame-description = Kehys kohdassa { $time }: { $description }
frame-no-vision = Näköpalveluntarjoajaa ei ole määritetty.
status-describing = Kehyksen kuvaus...

detail-selected-line = Valittu rivi
detail-text-label = Teksti:
detail-text-help = Valitun rivin tekstitysteksti
detail-start-label = Alku:
detail-end-label = Loppu:

mark-start = Merkitse alku nykyiseen kohtaan ( [ )
mark-start-help = Merkitse alun aika nykyiseen toistokohtaan
mark-end = Merkitse loppu nykyiseen kohtaan ( ] )
mark-end-help = Merkitse lopun aika nykyiseen toistokohtaan

play-pause = Toista / Tauko (Välilyönti)
play-pause-help = Toista tai keskeytä toisto
playback-position = Toistokohta

dialog-filter-media = Mediatiedostot
dialog-filter-subtitles = Tekstitystiedostot
dialog-filter-all = Kaikki tiedostot
dialog-format = Muoto
dialog-save-as = Tallenna nimellä { $format }

about = Tietoja
about-window-title = Tietoja: Ultra Captions
about-close = Sulje Tietoja-ikkuna
close = Sulje
about-created-by = Tekijä: Demir Ajvazi
about-version = Versio 0.1 (varhainen runko)
about-description = Saavutettava tekstityksen muokkain: automaattinen litterointi Whisperillä ja ajoituksen asettaminen näppäimistöllä. Osa Ultra-saavutettavien ohjelmien perhettä.
about-copyright = © 2026 Demir Ajvazi
about-license = Lisenssi: GPL-3.0

language-announce = Kieli: { $language }
language-switch = Vaihda käyttöliittymä kieleen { $language }
status-label = Tila

support-title = Näin voit tukea tätä hanketta
support-open-kofi = Avaa Ko-fi
support-open-sponsors = Avaa GitHub Sponsors
support-copy-account = Kopioi tilinumero
support-intro = { $app } on ilmainen ja pysyy ilmaisena. Jos siitä on sinulle hyötyä ja haluat tukea kehitystä, tapoja on kolme. Tukesi menee koko Ultra-perheelle, ei vain tälle ohjelmalle.
support-kofi = 1. KORTILLA KO-FISSA (tiliä ei tarvita — helpoin)
    https://ko-fi.com/ultracreativesuite
    Paina Avaa Ko-fi, kirjoita summa, paina Donate ja maksa kortillasi (Visa tai Mastercard, luotto tai debit) tai PayPalilla. Tiliä ei tarvita.
support-sponsors = 2. GITHUB SPONSORS (kuukausittain tai kerran)
    https://github.com/sponsors/demirajvazi10-max
    Niille, joilla on GitHub-tili (tai jotka haluavat tehdä — se on ilmainen). Maksu tavallisella kortilla, ilman PayPalia. Paina Avaa GitHub Sponsors, kirjaudu sisään, valitse kuukausisumma tai kertamaksu, syötä korttitiedot ja vahvista (pankkisi voi pyytää vahvistusta sovelluksessaan tai SMS-koodilla). Kuukausituen voi lopettaa milloin tahansa GitHubin asetuksissa (Settings > Billing and licensing).
support-bank = 3. PANKKISIIRTO SERBIASTA
    Saaja: Demir Ajvazi
    Tili: 265-0000006185877-28
    Pankki: Raiffeisen banka
    Viite: Donation for Ultra apps
    Tarkoitettu kotimaisiin siirtoihin; kansainväliset (SWIFT) siirrot maksavat usein kuluissa enemmän kuin pieni lahjoitus on arvoinen, joten ulkomailta Ko-fi on parempi valinta.
support-thanks = Voit auttaa myös ilmaiseksi: kerro ohjelmasta muille, ilmoita ongelmista tai anna hankkeelle tähti GitHubissa. Kiitos!
status-account-copied = Tilinumero kopioitu: { $account }

settings-title = AI-palveluntarjoajat
settings-base-url = Perus-URL
settings-api-key = API-avain
settings-test-connection = Testaa yhteys
settings-testing = Testataan yhteyttä...
settings-test-done = Valmis
settings-test-failed = Epäonnistui
settings-connection-ok = Yhteys onnistui. Saatavilla olevat mallit: { $count }
settings-connection-error = Virhe: { $reason }
settings-api-key-from-env = Käytetään ympäristömuuttujaa { $name }
settings-api-key-save = Tallenna järjestelmän avainnippuun
settings-api-key-forget = Poista järjestelmän avainnipusta
settings-api-key-stored = Tallennettu järjestelmän avainnippuun
settings-model = Malli
settings-provider-local-whisper = Paikallinen Whisper (avainta ei tarvita)
settings-save = Tallenna asetukset
settings-hint = Jätä osoite tyhjäksi, jos haluat käyttää paikallista Whisperiä.
status-settings-saved = Asetukset tallennettu.
status-line-count = { $count ->
    [one] { $count_text } tekstitysrivi
   *[other] { $count_text } tekstitysriviä
}
error-missing-key = Etäpalveluntarjoaja tarvitsee API-avaimen.
error-settings = Asetuksia ei voitu tallentaa: { $error }
error-no-media = Mediatiedostoa ei ole avattu.

media-info = Median tiedot: { $file }
media-duration = Kesto: { $duration }
media-no-duration = Kesto: tuntematon
media-audio = Ääni: { $channels } kanavaa taajuudella { $rate } Hz
media-no-audio = Ei ääniraitaa
media-has-video = Videraita: on
media-no-video = Videraita: ei ole

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Lisää palveluntarjoaja
settings-section-providers = 2. Määritetyt palveluntarjoajat
settings-section-chains = 3. Palveluntarjoajaketjut
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Osio: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = käytettävissä
settings-add-pending = täytä ensin pakolliset kentät
# El selector de modelos y su estado.
settings-model-selector = Whisper-malli
settings-model-pending = { $name }: odottaa latausta
settings-model-downloading-name = { $name }: ladataan... { $percent } %
settings-model-ready = { $name }: käyttövalmis
settings-model-delete = Poista malli { $name }
settings-model-deleted = Malli { $name } poistettu
settings-model-delete-failed = Mallia ei voitu poistaa: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-mallit






settings-providers = Palveluntarjoajat
settings-provider = Palveluntarjoaja
settings-identifier = Tunniste
settings-name = Nimi
settings-api-flavour = API-murre
settings-credential-kind = Kirjautumistietojen tyyppi
settings-credential-env = Ympäristömuuttuja
settings-credential-keyring = Järjestelmän avainnippu
settings-credential-none = Ei mitään (paikallinen palvelu)
settings-credential-name = Muuttujan tai avainnipun merkinnän nimi
settings-credential-missing = Kirjautumistietojen nimi puuttuu.
settings-capabilities = Ominaisuudet
settings-add-provider = Lisää palveluntarjoaja
settings-edit = Muokkaa
settings-remove = Poista
settings-remove-confirm = Poistetaanko palveluntarjoaja { $name }?
settings-cancel = Peruuta
settings-remove-yes = Kyllä, poista
settings-remove-no = Ei
settings-move-up = Siirrä ylös
settings-move-down = Siirrä alas
settings-add-to-chain = Lisää ketjuun
settings-no-chain = Ei ketjua: kukaan ei vielä palvele sitä
settings-ready = Valmis
settings-unavailable = Ei saatavilla: { $reason }
settings-status = Asetusten tila
settings-saved = Asetukset tallennettu.
settings-provider-saved = Palveluntarjoaja tallennettu.
settings-provider-removed = Palveluntarjoaja poistettu.
settings-done = Valmis.
# ── Componentes locales ────────────────────
settings-local-components = Paikalliset osat
settings-local-intro = Kaikki tällä sivulla ladataan omaan kansioosi. Järjestelmään ei asenneta mitään.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg tarvitaan äänen ja videon käsittelyyn. Ilman sitä sovellus ei voi litteroida videotiedostoja.
settings-ffmpeg-install = Tarkista tai asenna FFmpeg
settings-ffmpeg-installed = Asennettu sijaintiin { $path }
settings-ffmpeg-missing = Ei löytynyt
settings-ffmpeg-downloading = Ladataan...
settings-ffmpeg-progress = Ladataan: { $percent } %
settings-ffmpeg-unpacking = Puretaan...
settings-whisper-engine = Whisper-moottori
settings-whisper-path = Polku suoritettavaan tiedostoon
settings-whisper-browse = Selaa...
settings-whisper-help = Moottori ei sisälly. Asenna whisper.cpp jakelusi paketista tai sen julkaisusivulta ja valitse suoritettava tiedosto täältä.
settings-models = GGML-mallit
settings-model-download = Lataa
settings-model-cached = Välimuistissa
settings-model-downloading = Ladataan...
settings-discovery-started = Mallin ominaisuuksia tutkitaan...
settings-discovery-done = { $models } mallit, { $confirmed } vahvistetuilla ominaisuuksilla.
settings-discovery-failed = Palveluntarjoaja tallennettu, mutta sen ominaisuuksia ei voitu löytää: { $reason }
settings-discovery-no-key = Palveluntarjoaja tallennettu. Ei ole avainta, jolla sen kykyjä voitaisiin selvittää.
settings-chain-title = Malliketju taidon mukaan
settings-chain-capability = Taito
settings-chain-capability-name = Ketjun taito
settings-chain-add = Lisää malli { $capability }-ketjuun
settings-chain-add-empty = Tälle taidolle ei ole löydetty malleja. Määritä palveluntarjoaja painamalla Ctrl+1.
settings-chain-empty = Ei vielä mallia { $capability }-ketjussa.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Siirrä { $model }/{ $provider } ylös, prioriteetti { $position }
settings-chain-down = Siirrä { $model }/{ $provider } alas, prioriteetti { $position }
settings-chain-remove = Irrota { $model } { $provider } ketjusta
settings-chain-capability-changed = Taito: { $capability }
settings-chain-model-added = { $model } lisätty { $capability }-ketjuun
settings-chain-model-removed = { $model } poistettu ketjusta
settings-chain-default-model = o
settings-provider-added-cleared = Palveluntarjoaja { $id } lisätty. Lomake tyhjennetty.
settings-chain-list-name = Mallit { $capability } ketjussa
settings-chain-row-accessible = Malli { $model }, toimittaja { $provider }, prioriteetti { $position }
settings-saved-reloaded = Tallennettu. Palvelu käyttää jo uutta kokoonpanoa (versio { $revision }).
settings-saved-without-service = Tallennettu. Palvelu ei ole käynnissä; se käyttää tätä kokoonpanoa käynnistyessään.
settings-saved-not-applied = Tallennettu, mutta palvelu ei ottanut sitä käyttöön: { $reason }
settings-chain-add-complete = Jokainen löydetty malli, joka pystyy tähän, on jo ketjussa. Poista yksi vaihtaaksesi sen.
transcribe-dialog-title = Literoi media
transcribe-dialog-language = Äänen kieli
transcribe-action = Literoi
cancel = Peruuttaa
settings-api-key-add = Lisää avain
settings-api-key-manage = Hallitse avainta
settings-api-key-create = Luoda
settings-api-key-replace = Korvata
settings-api-key-close = Lähellä
settings-api-key-dialog-title = API-avain
settings-api-key-target-env = Ympäristömuuttuja { $name } luodaan
settings-api-key-target-store = Se tallennetaan järjestelmäkauppaan nimellä { $name }
settings-api-key-present = { $where }:ssä on jo avain
settings-api-key-absent = { $where }:ssä ei ole avainta
settings-api-key-needs-name = Anna tunnukselle ensin nimi
settings-api-key-deleted = Avain poistettu
settings-api-key-restart = Käynnistä palvelu uudelleen, jotta se näkee sen
settings-api-key-not-needed = Tämä palveluntarjoaja ei käytä avainta
