# Traducción automática de Google Translate, para German (de).
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los mensajes con variantes (plurales) están sin traducir, en inglés, a propósito.

app-name = Ultra-Untertitel
app-description = Ein zugänglicher Untertitel-/Untertitel-Editor, der lokale Whisper-Autotranskription mit manueller tastaturgesteuerter Zeitsteuerung kombiniert. Teil der Ultra-Suite barrierefreier Software.
status-ready = Bereit.
status-loaded = Geladen: { $file }
status-mark-start = Start markiert bei { $time }.
status-mark-end = Ende markiert bei { $time }.
status-transcribing = Transkribieren mit Whisper – das kann bei längeren Dateien eine Weile dauern ...
status-transcription-failed = Transkription fehlgeschlagen: { $error }
status-transcription-done = { $count ->
    [one] Transcription complete: { $count_text } line. Review and adjust timing as needed.
   *[other] Transcription complete: { $count_text } lines. Review and adjust timing as needed.
  }
status-imported = { $count ->
    [one] Imported { $count_text } line from { $file }.
   *[other] Imported { $count_text } lines from { $file }.
  }
status-exported = { $count ->
    [one] Exported { $count_text } line to { $file }.
   *[other] Exported { $count_text } lines to { $file }.
  }
error-whisper-not-found = Whisper nicht gefunden. Installieren Sie es mit: pip install openai-whisper (erfordert Python + ffmpeg).
error-whisper-start = Whisper-Prozess konnte nicht gestartet werden.
error-whisper-no-output = Whisper ist fertig, hat aber keine .srt-Datei erstellt.
error-open-media = Die Datei { $error } konnte nicht geöffnet werden
toolbar-open-media = Medien öffnen...
toolbar-open-media-help = Mediendatei öffnen
toolbar-transcribe = Transkribieren Sie mit Whisper
toolbar-transcribe-help = Transkribieren Sie Medien mit Whisper
toolbar-import-srt = .srt importieren
toolbar-import-srt-help = SRT-Datei importieren
toolbar-export-srt = .srt exportieren
toolbar-export-srt-help = SRT-Datei exportieren
toolbar-new-line = Neue Zeile (Strg+N)
toolbar-new-line-help = Neue Beschriftungszeile hinzufügen
toolbar-delete-line = Zeile löschen
toolbar-delete-line-help = Ausgewählte Beschriftungszeile löschen
list-captions = Beschriftungszeilen
column-start = Start
column-end = Ende
column-text = Text
caption-row-label = { $start } bis { $end }: { $text }
detail-selected-line = Ausgewählte Zeile
detail-text-label = Text:
detail-text-help = Beschriftungstext für die ausgewählte Zeile
detail-start-label = Start:
detail-end-label = Ende:
mark-start = Start an aktueller Position markieren ( [ )
mark-start-help = Markieren Sie die Startzeit an der aktuellen Wiedergabeposition
mark-end = Ende an aktueller Position markieren ( ] )
mark-end-help = Markieren Sie die Endzeit an der aktuellen Wiedergabeposition
play-pause = Wiedergabe / Pause (Leertaste)
play-pause-help = Starten oder pausieren Sie die Wiedergabe
playback-position = Wiedergabeposition
dialog-filter-media = Mediendateien
dialog-filter-srt = SubRip-Untertitel
dialog-filter-all = Alle Dateien
about = Um
about-window-title = Über Ultra-Untertitel
about-close = Schließen Sie den Dialog
close = Schließen
about-created-by = Erstellt von Demir Ajvazi
about-version = Version 0.1 (frühes Skelett)
about-description = Ein zugänglicher Untertitel- und Untertitel-Editor: automatische Transkription mit Whisper und Timing-Einstellung über die Tastatur. Teil der Ultra-Familie barrierefreier Programme.
about-copyright = © 2026 Demir Ajvazi
about-license = Lizenz: GPL-3.0
language-announce = Sprache: { $language }
language-switch = Stellen Sie die Schnittstelle auf { $language } um
status-label = Status
support-title = So unterstützen Sie dieses Projekt
support-open-kofi = Öffnen Sie Ko-Fi
support-open-sponsors = Öffnen Sie GitHub-Sponsoren
support-copy-account = Bankkontonummer kopieren
support-intro = { $app } ist kostenlos und bleibt kostenlos. Wenn es Ihnen hilft und Sie seine Entwicklung unterstützen möchten, gibt es drei Möglichkeiten. Ihre Unterstützung gilt der gesamten Ultra-App-Familie, nicht nur dieser.
support-kofi = 1. PER KARTE AUF KO-FI (kein Konto erforderlich – am einfachsten)
    https://ko-fi.com/ultracreativesuite
    Klicken Sie auf „Ko-Fi eröffnen“, geben Sie einen Betrag ein, klicken Sie auf „Spenden“ und zahlen Sie mit Ihrer Karte (Visa oder Mastercard, Kredit- oder Debitkarte) oder PayPal. Sie benötigen kein Konto.
support-sponsors = 2. GITHUB-SPONSOREN (monatlich oder einmalig)
    https://github.com/sponsors/demirajvazi10-max
    Für Leute, die ein GitHub-Konto haben (oder eines wollen – es ist kostenlos). Bezahlt mit einer normalen Zahlungskarte, kein PayPal erforderlich. Klicken Sie auf „GitHub-Sponsoren öffnen“, melden Sie sich an, wählen Sie einen monatlichen Betrag oder eine einmalige Zahlung, geben Sie Ihre Kartendaten ein und bestätigen Sie (Ihre Bank fordert Sie möglicherweise in ihrer App oder mit einem SMS-Code zur Bestätigung auf). Der monatliche Support kann jederzeit in Ihren GitHub-Einstellungen gekündigt werden (Einstellungen > Abrechnung und Lizenzierung).
support-bank = 3. BANKÜBERWEISUNG AUS SERBIEN
    Empfänger: Demir Ajvazi
    Konto: 265-0000006185877-28
    Bank: Raiffeisenbanka
    Zweck: Spende für Ultra-Apps
    Gedacht für Inlandsüberweisungen; Internationale Überweisungen (SWIFT) kosten in der Regel mehr Gebühren, als eine kleine Spende wert ist, daher ist Ko-Fi aus dem Ausland die bessere Wahl.
support-thanks = Sie können auch kostenlos helfen: Erzählen Sie anderen von der App, melden Sie Probleme oder geben Sie dem Projekt auf GitHub einen Stern. Danke schön!
status-account-copied = Kontonummer kopiert: { $account }
settings-title = KI-Anbieter
settings-base-url = Basis-URL
settings-api-key = API-Schlüssel
settings-model = Modell
settings-provider-local-whisper = Lokales Flüstern (kein Schlüssel erforderlich)
settings-save = Einstellungen speichern
settings-hint = Lassen Sie die Adresse leer, um lokales Whisper zu verwenden.
status-settings-saved = Einstellungen gespeichert.
status-line-count = { $count ->
    [one] { $count_text } caption line
   *[other] { $count_text } caption lines
}
error-missing-key = Ein Remote-Anbieter benötigt einen API-Schlüssel.
error-settings = Die Einstellungen konnten nicht gespeichert werden: { $error }
error-no-media = Es ist keine Mediendatei geöffnet.
media-info = Medieninformationen für { $file }
media-duration = Dauer: { $duration }
media-no-duration = Dauer: unbekannt
media-audio = Audio: { $channels }-Kanäle bei { $rate } Hz
media-no-audio = Keine Audiospur
media-has-video = Videospur: vorhanden
media-no-video = Videospur: fehlt
