# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Czech (cs).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other. En checo la rama [few] cubre exactamente 2, 3 y 4 —no por el
# último dígito, como en ruso—, y la rama por defecto cubre todo lo demás: «řádky» con 3 y «řádků» con
# 1234, que es lo correcto en checo (21 řádek es singular, así que no cae en few).

app-name = Ultra Captions
app-description = Dostupné editorem titulků, který spojuje automatický přepis s lokálním Whisper a nastavování časování z klávesnice. Součást rodiny Ultra dostupných programů.

status-ready = Připraveno.
status-loaded = Načteno: { $file }
status-mark-start = Začátek označen v { $time }.
status-mark-end = Konec označen v { $time }.
status-transcribing = Probíhá přepis pomocí Whisper — u dlouhých souborů to může chvíli trvat…
status-transcription-failed = Přepis selhal: { $error }

status-transcription-done = { $count ->
    [one] Přepis hotov: { $count_text } řádek. Zkontrolujte časování a v případě potřeby ho upravte.
    [few] Přepis hotov: { $count_text } řádky. Zkontrolujte časování a v případě potřeby ho upravte.
   *[other] Přepis hotov: { $count_text } řádků. Zkontrolujte časování a v případě potřeby ho upravte.
}

status-imported = { $count ->
    [one] Importován { $count_text } řádek ze souboru { $file }.
    [few] Importovány { $count_text } řádky ze souboru { $file }.
   *[other] Importováno { $count_text } řádků ze souboru { $file }.
}

status-exported = { $count ->
    [one] Exportován { $count_text } řádek do souboru { $file }.
    [few] Exportovány { $count_text } řádky do souboru { $file }.
   *[other] Exportováno { $count_text } řádků do souboru { $file }.
}

error-whisper-not-found = Whisper nebyl nalezen. Nainstalujte ho: pip install openai-whisper (vyžaduje Python + ffmpeg).
error-whisper-start = Proces Whisper se nepodařilo spustit.
error-whisper-no-output = Whisper skončil, ale nevytvořil žádný soubor .srt.
error-open-media = Soubor se nepodařilo otevřít: { $error }

toolbar-open-media = Otevřít média...
toolbar-open-media-help = Otevřít mediální soubor
toolbar-transcribe = Přepsat pomocí Whisper
toolbar-transcribe-help = Přepsat média pomocí Whisper
toolbar-import-srt = Importovat .srt
toolbar-import-srt-help = Importovat soubor SRT
toolbar-export-srt = Exportovat .srt
toolbar-export-srt-help = Exportovat soubor SRT
toolbar-new-line = Nový řádek (Ctrl+N)
toolbar-new-line-help = Přidat nový řádek titulků
toolbar-delete-line = Smazat řádek
toolbar-delete-line-help = Smazat vybraný řádek titulků

list-captions = Řádky titulků
column-start = Začátek
column-end = Konec
column-text = Text

caption-row-label = od { $start } do { $end }: { $text }

detail-selected-line = Vybraný řádek
detail-text-label = Text:
detail-text-help = Text titulků vybraného řádku
detail-start-label = Začátek:
detail-end-label = Konec:

mark-start = Označit začátek v aktuální pozici ( [ )
mark-start-help = Označit čas začátku v aktuální pozici přehrávání
mark-end = Označit konec v aktuální pozici ( ] )
mark-end-help = Označit čas konce v aktuální pozici přehrávání

play-pause = Přehrát / Pozastavit (Mezerník)
play-pause-help = Přehrát nebo pozastavit přehrávání
playback-position = Pozice přehrávání

dialog-filter-media = Mediální soubory
dialog-filter-srt = Titulky SubRip
dialog-filter-all = Všechny soubory

about = O aplikaci
about-window-title = O aplikaci Ultra Captions
about-close = Zavřít okno O aplikaci
close = Zavřít
about-created-by = Vytvořil Demir Ajvazi
about-version = Verze 0.1 (raný základ)
about-description = Dostupné editorem titulků: automatický přepis s Whisper a nastavení časování z klávesnice. Součást rodiny Ultra dostupných programů.
about-copyright = © 2026 Demir Ajvazi
about-license = Licence: GPL-3.0

language-announce = Jazyk: { $language }
language-switch = Přepnout rozhraní do jazyka { $language }
status-label = Stav

support-title = Jak tento projekt podpořit
support-open-kofi = Otevřít Ko-fi
support-open-sponsors = Otevřít GitHub Sponsors
support-copy-account = Zkopírovat číslo bankovního účtu
support-intro = { $app } je zdarma a zůstane zdarma. Pokud vám pomáhá a chcete podpořit jeho vývoj, jsou tři cesty. Vaše podpora jde celé rodině Ultra, ne jen tomuto programu.
support-kofi = 1. KARTOU NA KO-FI (účet není potřeba — nejjednodušší)
    https://ko-fi.com/ultracreativesuite
    Stiskněte Otevřít Ko-fi, zadejte částku, stiskněte Donate a zaplaťte kartou (Visa nebo Mastercard, kreditní nebo debetní) nebo přes PayPal. Účet není potřeba.
support-sponsors = 2. GITHUB SPONSORS (měsíčně nebo jednorázově)
    https://github.com/sponsors/demirajvazi10-max
    Pro ty, kdo mají účet GitHub (nebo si ho chtějí založit — je zdarma). Platí se běžnou kartou, PayPal není potřeba. Stiskněte Otevřít GitHub Sponsors, přihlaste se, vyberte měsíční částku nebo jednorázovou platbu, zadejte údaje karty a potvrďte (banka může požádat o potvrzení v aplikaci nebo kódem z SMS). Měsíční podporu lze kdykoli zrušit v nastavení GitHub (Settings > Billing and licensing).
support-bank = 3. BANKOVNÍ PŘEVOD ZE SRBSKA
    Příjemce: Demir Ajvazi
    Účet: 265-0000006185877-28
    Banka: Raiffeisen banka
    Účel: Donation for Ultra apps
    Určeno pro tuzemské převody; mezinárodní převody (SWIFT) stojí na poplatcích často víc, než kolik má malý dar cenu, takže ze zahraničí je lepší Ko-fi.
support-thanks = Pomoci můžete i zdarma: řekněte o programu dalším lidem, nahlaste problémy nebo dejte projektu hvězdičku na GitHubu. Děkujeme!
status-account-copied = Číslo účtu zkopírováno: { $account }

settings-title = Poskytovatelé AI
settings-base-url = Základní URL
settings-api-key = Klíč API
settings-model = Model
settings-provider-local-whisper = Lokální Whisper (klíč není potřeba)
settings-save = Uložit nastavení
settings-hint = Nechte adresu prázdnou, chcete-li použít lokální Whisper.
status-settings-saved = Nastavení uloženo.
status-line-count = { $count ->
    [one] { $count_text } řádek titulků
    [few] { $count_text } řádky titulků
   *[other] { $count_text } řádků titulků
}
error-missing-key = Vzdálený poskytovatel vyžaduje klíč API.
error-settings = Nastavení se nepodařilo uložit: { $error }
error-no-media = Není otevřen žádný mediální soubor.

media-info = Informace o médiu { $file }
media-duration = Délka: { $duration }
media-no-duration = Délka: neznámá
media-audio = Zvuk: { $channels } kanálů při { $rate } Hz
media-no-audio = Žádná zvuková stopa
media-has-video = Obrazová stopa: je
media-no-video = Obrazová stopa: není

# ── Ventana de configuración del servicio de IA ──────────────────────────────
settings-providers = Poskytovatelé
settings-provider = Poskytovatel
settings-identifier = Identifikátor
settings-name = Název
settings-api-flavour = Dialekt API
settings-credential-kind = Typ přihlašovacích údajů
settings-credential-env = Proměnná prostředí
settings-credential-keyring = Systémová klíčenka
settings-credential-none = Žádná (místní služba)
settings-credential-name = Název proměnné nebo položky klíčenky
settings-credential-missing = Chybí název přihlašovacích údajů.
settings-capabilities = Možnosti
settings-add-provider = Přidat poskytovatele
settings-edit = Upravit
settings-remove = Odebrat
settings-move-up = Přesunout nahoru
settings-move-down = Přesunout dolů
settings-add-to-chain = Přidat do řetězce
settings-no-chain = Žádný řetězec: zatím ho nikdo neobsluhuje
settings-ready = Připraveno
settings-unavailable = Nedostupné: { $reason }
settings-status = Stav nastavení
settings-saved = Nastavení bylo uloženo.
settings-provider-saved = Poskytovatel byl uložen.
settings-provider-removed = Poskytovatel byl odebrán.
settings-done = Hotovo.
# ── Componentes locales ────────────────────
settings-local-components = Local components
settings-local-intro = Everything on this page is downloaded to your own folder. Nothing is installed system-wide.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg is needed to process audio and video. Without it, the application cannot transcribe video files.
settings-ffmpeg-install = Check or install FFmpeg
settings-ffmpeg-installed = Installed at { $path }
settings-ffmpeg-missing = Not found
settings-ffmpeg-downloading = Downloading...
settings-ffmpeg-progress = Downloading: { $percent }%
settings-ffmpeg-unpacking = Unpacking...
settings-whisper-engine = Whisper engine
settings-whisper-path = Path to the executable
settings-whisper-browse = Browse...
settings-whisper-help = The engine is not included. Install whisper.cpp from your distribution's package or from its releases page, then choose the executable here.
settings-models = GGML models
settings-model-download = Download
settings-model-cached = In cache
settings-model-downloading = Downloading...

