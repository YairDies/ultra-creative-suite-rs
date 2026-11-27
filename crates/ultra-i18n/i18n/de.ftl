# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para German (de).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Reescrita a mano: la versión anterior la escribió el guion de traducción por API, y traducía
# el nombre del producto («Lokales Flüstern» en vez de «Lokales Whisper») y duplicaba la
# palabra del título («Untertitel-/Untertitel-Editor»).
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en alemán (CLDR: one, other).

app-name = Ultra Captions
app-description = Ein barrierefreier Untertitel-Editor, der die automatische Transkription mit lokalem Whisper und die Zeitsteuerung über die Tastatur verbindet. Teil der Ultra-Familie barrierefreier Programme.

status-ready = Bereit.
status-loaded = Geladen: { $file }
status-mark-start = Start bei { $time } markiert.
status-mark-end = Ende bei { $time } markiert.
status-transcribing = Whisper transkribiert — bei längeren Dateien kann das dauern…
status-transcription-failed = Transkription fehlgeschlagen: { $error }

status-transcription-done = { $count ->
    [one] Transkription fertig: { $count_text } Zeile. Bitte den Zeitablauf prüfen und bei Bedarf anpassen.
   *[other] Transkription fertig: { $count_text } Zeilen. Bitte den Zeitablauf prüfen und bei Bedarf anpassen.
}

status-imported = { $count ->
    [one] { $count_text } Zeile aus { $file } importiert.
   *[other] { $count_text } Zeilen aus { $file } importiert.
}

status-exported = { $count ->
    [one] { $count_text } Zeile nach { $file } exportiert.
   *[other] { $count_text } Zeilen nach { $file } exportiert.
}

error-whisper-not-found = Whisper wurde nicht gefunden. Installation mit: pip install openai-whisper (erfordert Python + ffmpeg).
error-whisper-start = Der Whisper-Prozess konnte nicht gestartet werden.
error-whisper-no-output = Whisper ist beendet, hat aber keine .srt-Datei erzeugt.
error-open-media = Die Datei konnte nicht geöffnet werden: { $error }

toolbar-open-media = Medium öffnen...
toolbar-open-media-help = Mediendatei öffnen
toolbar-transcribe = Mit Whisper transkribieren
toolbar-transcribe-help = Medium mit Whisper transkribieren
toolbar-import-srt = .srt importieren
toolbar-import-srt-help = SRT-Datei importieren
toolbar-export-srt = .srt exportieren
toolbar-export-srt-help = SRT-Datei exportieren
toolbar-new-line = Neue Zeile (Strg+N)
toolbar-new-line-help = Neue Untertitelzeile hinzufügen
toolbar-delete-line = Zeile löschen
toolbar-delete-line-help = Ausgewählte Untertitelzeile löschen

list-captions = Untertitelzeilen
column-start = Start
column-end = Ende
column-text = Text

caption-row-label = { $start } bis { $end }: { $text }

detail-selected-line = Ausgewählte Zeile
detail-text-label = Text:
detail-text-help = Untertiteltext der ausgewählten Zeile
detail-start-label = Start:
detail-end-label = Ende:

mark-start = Start an der aktuellen Position markieren ( [ )
mark-start-help = Startzeit an der aktuellen Wiedergabeposition markieren
mark-end = Ende an der aktuellen Position markieren ( ] )
mark-end-help = Endzeit an der aktuellen Wiedergabeposition markieren

play-pause = Wiedergabe / Pause (Leertaste)
play-pause-help = Wiedergabe starten oder anhalten
playback-position = Wiedergabeposition

dialog-filter-media = Mediendateien
dialog-filter-srt = SubRip-Untertitel
dialog-filter-all = Alle Dateien

about = Über
about-window-title = Über Ultra Captions
about-close = Fenster „Über“ schließen
close = Schließen
about-created-by = Erstellt von Demir Ajvazi
about-version = Version 0.1 (früher Entwurf)
about-description = Ein barrierefreier Untertitel-Editor: automatische Transkription mit Whisper und Zeitsteuerung über die Tastatur. Teil der Ultra-Familie barrierefreier Programme.
about-copyright = © 2026 Demir Ajvazi
about-license = Lizenz: GPL-3.0

language-announce = Sprache: { $language }
language-switch = Oberfläche auf { $language } umstellen
status-label = Status

support-title = So können Sie dieses Projekt unterstützen
support-open-kofi = Ko-fi öffnen
support-open-sponsors = GitHub Sponsors öffnen
support-copy-account = Bankkontonummer kopieren
support-intro = { $app } ist kostenlos und bleibt es. Wenn es Ihnen hilft und Sie die Entwicklung unterstützen möchten, gibt es drei Wege. Ihre Unterstützung kommt der ganzen Ultra-Familie zugute, nicht nur diesem Programm.
support-kofi = 1. MIT KARTE ÜBER KO-FI (kein Konto nötig — am einfachsten)
    https://ko-fi.com/ultracreativesuite
    „Ko-fi öffnen“ drücken, einen Betrag eingeben, „Donate“ drücken und mit Karte (Visa oder Mastercard, Kredit oder Debit) oder PayPal bezahlen. Ein Konto ist nicht nötig.
support-sponsors = 2. GITHUB SPONSORS (monatlich oder einmalig)
    https://github.com/sponsors/demirajvazi10-max
    Für alle mit GitHub-Konto (oder die eines anlegen möchten — kostenlos). Bezahlt wird mit einer gewöhnlichen Karte, PayPal ist nicht nötig. „GitHub Sponsors öffnen“ drücken, anmelden, einen monatlichen Betrag oder eine einmalige Zahlung wählen, Kartendaten eingeben und bestätigen (die Bank fragt dafür eventuell in ihrer App oder per SMS-Code nach). Die monatliche Unterstützung lässt sich jederzeit in den GitHub-Einstellungen beenden (Settings > Billing and licensing).
support-bank = 3. BANKÜBERWEISUNG AUS SERBIEN
    Empfänger: Demir Ajvazi
    Konto: 265-0000006185877-28
    Bank: Raiffeisen banka
    Verwendungszweck: Donation for Ultra apps
    Für Inlandsüberweisungen gedacht; internationale Überweisungen (SWIFT) kosten in Gebühren meist mehr, als eine kleine Spende wert ist — aus dem Ausland ist Ko-fi daher die bessere Wahl.
support-thanks = Sie können auch kostenlos helfen: erzählen Sie anderen von dem Programm, melden Sie Probleme oder geben Sie dem Projekt auf GitHub einen Stern. Danke!
status-account-copied = Kontonummer kopiert: { $account }

settings-title = KI-Anbieter
settings-base-url = Basis-URL
settings-api-key = API-Schlüssel
settings-model = Modell
settings-provider-local-whisper = Lokales Whisper (kein Schlüssel nötig)
settings-save = Einstellungen speichern
settings-hint = Adresse leer lassen, um lokales Whisper zu verwenden.
status-settings-saved = Einstellungen gespeichert.
status-line-count = { $count ->
    [one] { $count_text } Untertitelzeile
   *[other] { $count_text } Untertitelzeilen
}
error-missing-key = Ein entfernter Anbieter benötigt einen API-Schlüssel.
error-settings = Die Einstellungen konnten nicht gespeichert werden: { $error }
error-no-media = Es ist keine Mediendatei geöffnet.

media-info = Medieninformationen zu { $file }
media-duration = Dauer: { $duration }
media-no-duration = Dauer: unbekannt
media-audio = Audio: { $channels } Kanäle bei { $rate } Hz
media-no-audio = Keine Audiospur
media-has-video = Videospur: vorhanden
media-no-video = Videospur: nicht vorhanden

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