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
status-mark-snapped = Schnitt zum nächsten Wort verschoben: { $time }
status-mark-snapped-start = Beginn markiert bei { $time } (Wortkante)
status-mark-snapped-end = Ende markiert bei { $time } (Wortkante)
status-word-no-fallback = Die Transkription auf Wortebene hat keinen externen Ersatz. Ist Groq nicht verfügbar, wird ohne Wortzeitangaben transkribiert.
status-mark-end = Ende bei { $time } markiert.
status-transcribing = Transkribieren – bei längeren Dateien kann dies eine Weile dauern ...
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

status-exported-without-words = Marken auf Wortebene werden nicht im { $format }-Format gespeichert.



error-whisper-not-found = Whisper-Engine nicht gefunden. Es kann im Einstellungsfenster unter „Lokale Komponenten“ heruntergeladen werden. Dies ist whisper.cpp, nicht die Python-Version. Projektseite: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Der Whisper-Prozess konnte nicht gestartet werden.
error-whisper-no-output = Whisper ist beendet, hat aber keine .srt-Datei erzeugt.
error-open-media = Die Datei konnte nicht geöffnet werden: { $error }

toolbar-open-media = Medium öffnen...
toolbar-open-media-help = Mediendatei öffnen
toolbar-transcribe = Medien transkribieren
toolbar-transcribe-help = Transkribieren Sie die Mediendatei
toolbar-import-subtitles = Untertitel importieren
toolbar-import-subtitles-help = Importieren Sie eine Untertiteldatei
toolbar-export-subtitles = Untertitel exportieren
toolbar-export-subtitles-help = Exportieren Sie die Untertitel in eine Datei
toolbar-new-line = Neue Zeile (Strg+N)
toolbar-new-line-help = Neue Untertitelzeile hinzufügen
toolbar-delete-line = Zeile löschen
toolbar-delete-line-help = Ausgewählte Untertitelzeile löschen

list-captions = Untertitelzeilen
column-start = Start
column-end = Ende
column-text = Text

caption-row-label = { $number } von { $total }: { $start } bis { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } von { $total }: { $start } – { $end } { $text }
list-empty-line = Leere Zeile
list-line-shortened = { $text }…

words-show = Wörter anzeigen
words-hide = Wörter verstecken
words-count = { $count } Wörter
words-line = { $text } ({ $start }–{ $end })
words-announce = Wörter der Zeile { $number }: { $words }
words-hidden = Worte versteckt
words-none = Diese Zeile enthält keine Worte.

frame-label = Einzelbild
frame-label-state = { $label }: { $state }
frame-previous = Vorheriges Einzelbild
frame-next = Nächstes Einzelbild
frame-position = Einzelbild { $number }, bei { $time }
frame-playing = wird abgespielt
frame-paused = angehalten bei { $time }

timeline-label = Wiedergabeposition
timeline-position = { $position } von { $duration }
timeline-position-only = Position { $position }

frame-describe = Einzelbild beschreiben
frame-description = Einzelbild bei { $time }: { $description }
section-media = Medien
section-frame = Rahmen
section-edit = Bearbeitung
section-translation = Übersetzung
translation-language = Zielsprache: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formell
translation-tone-informal = Informell
translation-tone-neutral = Neutral
translation-tone-tecnico = Technisch
translation-tone-literario = Literarisch
translation-glossary = Glossar mit Begriffen, einer pro Zeile, als Begriff: Übersetzung
translation-requirements = Individuelle Anforderungen an die Übersetzung
translation-button = Übersetzen Sie alle Zeilen in { $language }
translation-progress = Übersetzungsfortschritt
translation-progress-text = Übersetzen, Charge { $done } von { $total }
translation-empty = Es sind noch keine Zeilen zum Übersetzen vorhanden.
status-translating = Übersetzen...
status-translation-done = Übersetzung abgeschlossen: { $translated } Zeilen übersetzt, { $failed } fehlgeschlagen.
status-translation-failed = Die Übersetzung ist fehlgeschlagen: { $error }
status-no-translation-route = Es sind keine Übersetzungsmodelle konfiguriert. Richten Sie sie in den Einstellungen, Abschnitt 3 ein.
list-row-translation-failed = { $text } (unübersetzt)
frame-hint = { $frame }. Pfeile: einen Frame verschieben. Kontrolle D: Beschreiben Sie es.
frame-no-vision = Es ist kein Bildanbieter eingerichtet.
status-focus-failed = Der Fokus wurde nicht auf diesen Abschnitt verschoben.
status-describing = Beschreibung des Rahmens...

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
dialog-filter-subtitles = Untertiteldateien
dialog-filter-all = Alle Dateien
dialog-format = Format
dialog-save-as = Speichern als { $format }

close = Schließen

language-announce = Sprache: { $language }
language-switch = Oberfläche auf { $language } umstellen
menu-settings = Einstellungen
menu-interface-language = Schnittstellensprache: { $language }
menu-bar-name = Einstellungsmenü
status-label = Status

settings-title = KI-Anbieter
settings-base-url = Basis-URL
settings-api-key = API-Schlüssel
settings-test-connection = Verbindung testen
settings-testing = Verbindung wird getestet...
settings-test-done = Fertig
settings-test-failed = Fehlgeschlagen
settings-connection-ok = Verbindung erfolgreich. Verfügbare Modelle: { $count }
settings-connection-error = Fehler: { $reason }
settings-api-key-from-env = Umgebungsvariable { $name } wird verwendet
settings-api-key-save = Im Systemschlüsselbund speichern
settings-api-key-forget = Aus dem Systemschlüsselbund löschen
settings-api-key-stored = Im Systemschlüsselbund gespeichert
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Anbieter hinzufügen
settings-section-providers = 2. Eingerichtete Anbieter
settings-section-chains = 3. Anbieter-Ketten
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Abschnitt: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } von { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = verfügbar
settings-add-pending = zuerst die Pflichtfelder ausfüllen
# El selector de modelos y su estado.
settings-model-selector = Whisper-Modell
settings-model-pending = { $name }: Download ausstehend
settings-model-downloading-name = { $name }: wird geladen... { $percent } %
settings-model-ready = { $name }: einsatzbereit
settings-model-delete = Modell { $name } löschen
settings-model-deleted = Modell { $name } gelöscht
settings-model-delete-failed = Das Modell konnte nicht gelöscht werden: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-Modelle






settings-providers = Anbieter
settings-provider = Anbieter
settings-identifier = Kennung
settings-name = Name
settings-api-flavour = API-Dialekt
settings-credential-kind = Typ der Anmeldedaten
settings-credential-env = Umgebungsvariable
settings-credential-keyring = Systemschlüsselbund
settings-credential-none = Keine (lokaler Dienst)
settings-credential-name = Name der Variable oder des Schlüsselbund-Eintrags
settings-credential-missing = Der Name der Anmeldedaten fehlt.
settings-capabilities = Fähigkeiten
settings-add-provider = Anbieter hinzufügen
settings-edit = Bearbeiten
settings-remove = Entfernen
settings-remove-confirm = Anbieter { $name } entfernen?
settings-cancel = Abbrechen
settings-remove-yes = Ja, entfernen
settings-remove-no = Nein
settings-move-up = Nach oben verschieben
settings-move-down = Nach unten verschieben
settings-add-to-chain = Zur Kette hinzufügen
settings-no-chain = Keine Kette: noch bedient sie niemand
settings-ready = Bereit
settings-unavailable = Nicht verfügbar: { $reason }
settings-status = Status der Einstellungen
settings-saved = Einstellungen gespeichert.
settings-provider-saved = Anbieter gespeichert.
settings-provider-removed = Anbieter entfernt.
settings-done = Fertig.
# ── Componentes locales ────────────────────
settings-local-components = Lokale Komponenten
settings-local-intro = Alles auf dieser Seite wird in Ihren eigenen Ordner geladen. Im System wird nichts installiert.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg wird gebraucht, um Audio und Video zu verarbeiten. Ohne FFmpeg kann die Anwendung keine Videodateien transkribieren.
settings-ffmpeg-install = FFmpeg prüfen oder installieren
settings-ffmpeg-installed = Installiert in { $path }
settings-ffmpeg-missing = Nicht gefunden
settings-ffmpeg-downloading = Wird geladen...
settings-ffmpeg-progress = Wird geladen: { $percent } %
settings-ffmpeg-unpacking = Wird entpackt...
settings-whisper-engine = Whisper-Engine
settings-whisper-help = Der Motor ist nicht im Lieferumfang enthalten. Laden Sie es mit der Schaltfläche unten herunter oder installieren Sie whisper.cpp manuell von https://github.com/ggml-org/whisper.cpp. Die Anwendung findet whisper-cli von selbst: im PATH, neben der Anwendung oder dort, wo es bereits konfiguriert wurde.
settings-whisper-download = Überprüfen Sie whisper.cpp oder laden Sie es herunter
settings-models = GGML-Modelle
settings-model-download = Herunterladen
settings-model-cached = Im Cache
settings-model-downloading = Wird geladen...
settings-tree-announce = Abschnittsbaum: { $section }
settings-tree-focus-failed = Der Fokus konnte nicht auf die Abschnittsstruktur verschoben werden.
settings-method-title = So installieren Sie es
settings-method-ask = Wählen Sie die Installationsmethode:
settings-method-download = Direkter Download
settings-method-install = Installieren
settings-method-none = Kein installiertes Tool kann das alleine bewerkstelligen.
settings-method-failed = { $method } konnte es nicht installieren: { $reason }. Es wurde versucht: { $command }
settings-path-added = Dem PATH hinzugefügter Ordner: { $path } ({ $before } -> { $after }-Einträge).
settings-path-already = Der Ordner { $path } befand sich bereits im PATH ({ $before }-Einträge).
settings-path-restart = Melden Sie sich ab und wieder an, damit die bereits geöffneten Programme es sehen.
settings-path-failed = { $path } konnte nicht zum PATH hinzugefügt werden: { $reason }
settings-model-no-engine = Die Modelle befinden sich im Modellordner der whisper.cpp-Engine, sodass die Engine an erster Stelle steht: Verwenden Sie die Schaltfläche oben.
settings-discovery-started = Modellfähigkeiten entdecken...
settings-discovery-done = { $models }-Modelle, { $confirmed } mit bestätigter Fähigkeit.
settings-discovery-failed = Anbieter gespeichert, aber seine Funktionen konnten nicht entdeckt werden: { $reason }
settings-discovery-no-key = Anbieter gespeichert. Es gibt keinen Schlüssel, mit dem man seine Fähigkeiten entdecken kann.
settings-chain-title = Modellkette nach Fähigkeiten
settings-chain-capability = Fähigkeit
settings-chain-capability-name = Kettenfähigkeit
settings-chain-add = Fügen Sie der { $capability }-Kette ein Modell hinzu
settings-chain-add-empty = Für diese Fertigkeit wurden keine Modelle gefunden. Konfigurieren Sie einen Anbieter mit Strg+1.
settings-chain-empty = Noch kein Modell in der { $capability }-Kette.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Verschiebt { $model } von { $provider } nach oben, Priorität { $position }
settings-chain-down = Verschiebt { $model } von { $provider } nach unten, Priorität { $position }
settings-chain-remove = Entfernen Sie { $model } von { $provider } aus der Kette
settings-chain-capability-changed = Fähigkeit: { $capability }
settings-chain-model-added = { $model } zur { $capability }-Kette hinzugefügt
settings-chain-model-removed = { $model } aus der Kette entfernt
settings-chain-default-model = S
settings-provider-added-cleared = Anbieter { $id } hinzugefügt. Formular gelöscht.
settings-chain-list-name = Modelle in der { $capability }-Kette
settings-chain-row-accessible = Modell { $model }, Anbieter { $provider }, Priorität { $position }
settings-saved-reloaded = Gespeichert. Der Dienst verwendet bereits die neue Konfiguration (Revision { $revision }).
settings-saved-without-service = Gespeichert. Der Dienst wird nicht ausgeführt. Beim Start wird diese Konfiguration verwendet.
settings-saved-not-applied = Gespeichert, aber vom Dienst nicht angewendet: { $reason }
settings-chain-add-complete = Jedes entdeckte Modell, das dies kann, ist bereits in der Kette. Entfernen Sie eines, um es zu ändern.
transcribe-dialog-title = Transkribieren Sie die Medien
transcribe-dialog-language = Audiosprache
transcribe-action = Transkribieren
cancel = Stornieren
settings-api-key-add = Schlüssel hinzufügen
settings-api-key-manage = Schlüssel verwalten
settings-api-key-create = Erstellen
settings-api-key-replace = Ersetzen
settings-api-key-close = Schließen
settings-api-key-dialog-title = API-Schlüssel
settings-api-key-target-env = Die Umgebungsvariable { $name } wird erstellt
settings-api-key-target-store = Es wird im Systemspeicher als { $name } gespeichert
settings-api-key-present = In { $where } ist bereits ein Schlüssel vorhanden
settings-api-key-absent = In { $where } gibt es keinen Schlüssel
settings-api-key-needs-name = Geben Sie dem Ausweis zunächst einen Namen
settings-api-key-deleted = Schlüssel gelöscht
settings-api-key-restart = Starten Sie den Dienst neu, damit er ihn sieht
settings-api-key-not-needed = Dieser Anbieter verwendet keinen Schlüssel
