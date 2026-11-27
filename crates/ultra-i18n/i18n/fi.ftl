# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Finnish (fi).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en finlandés (CLDR: one, other).

app-name = Ultra Captions
app-description = Saavutettava tekstityksen muokkain, joka yhdistää automaattisen litteroinnin paikallisella Whisperillä ja ajoituksen asettamisen näppäimistöllä. Osa Ultra-saavutettavien ohjelmien perhettä.

status-ready = Valmis.
status-loaded = Ladattu: { $file }
status-mark-start = Alku merkitty kohtaan { $time }.
status-mark-end = Loppu merkitty kohtaan { $time }.
status-transcribing = Whisper litteroi — pitkillä tiedostoilla tämä voi kestää hetken…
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

error-whisper-not-found = Whisperiä ei löytynyt. Asenna se: pip install openai-whisper (vaatii Pythonin ja ffmpegin).
error-whisper-start = Whisper-prosessia ei voitu käynnistää.
error-whisper-no-output = Whisper päättyi, mutta ei luonut .srt-tiedostoa.
error-open-media = Tiedostoa ei voitu avata: { $error }

toolbar-open-media = Avaa media...
toolbar-open-media-help = Avaa mediatiedosto
toolbar-transcribe = Litteroi Whisperillä
toolbar-transcribe-help = Litteroi media Whisperillä
toolbar-import-srt = Tuo .srt
toolbar-import-srt-help = Tuo SRT-tiedosto
toolbar-export-srt = Vie .srt
toolbar-export-srt-help = Vie SRT-tiedosto
toolbar-new-line = Uusi rivi (Ctrl+N)
toolbar-new-line-help = Lisää uusi tekstitysrivi
toolbar-delete-line = Poista rivi
toolbar-delete-line-help = Poista valittu tekstitysrivi

list-captions = Tekstitysrivit
column-start = Alku
column-end = Loppu
column-text = Teksti

caption-row-label = kohdasta { $start } kohtaan { $end }: { $text }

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
dialog-filter-srt = SubRip-tekstitykset
dialog-filter-all = Kaikki tiedostot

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