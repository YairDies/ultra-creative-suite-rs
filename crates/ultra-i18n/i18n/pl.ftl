# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Polish (pl).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Plurales completos: one/few/other, con la forma de «many» (de 5 en adelante) en la rama por
# defecto, que es donde Fluent la busca. La rama [few] cubre los recuentos cuyo último dígito es
# 2, 3 o 4 —salvo 12, 13 y 14—, que es la regla polaca para el genitivo singular:  «1 wiersz», «3 wiersze», «5 wierszy».

app-name = Ultra Captions
app-description = Dostępny edytor napisów, który łączy automatyczną transkrypcję lokalnym Whisperem z ustawianiem czasu z klawiatury. Część rodziny Ultra programów dostępnych.

status-ready = Gotowe.
status-loaded = Wczytano: { $file }
status-mark-start = Początek oznaczony o { $time }.
status-mark-snapped = Cięcie przeniesiono do najbliższego słowa: { $time }
status-mark-snapped-start = Początek oznaczony w { $time } (krawędź słowa)
status-mark-snapped-end = Koniec oznaczony na { $time } (krawędź słowa)
status-word-no-fallback = Transkrypcja na poziomie słów nie ma zewnętrznego zastępstwa. Jeśli Groq jest niedostępny, transkrypcja odbędzie się bez znaczników czasu słów.
status-mark-end = Koniec oznaczony o { $time }.
status-transcribing = Transkrypcja — w przypadku dłuższych plików może to zająć trochę czasu...
status-transcription-failed = Transkrypcja nie powiodła się: { $error }

status-transcription-done = { $count ->
    [one] Transkrypcja gotowa: { $count_text } wiersz. Sprawdź i w razie potrzeby popraw czasy.
    [few] Transkrypcja gotowa: { $count_text } wiersze. Sprawdź i w razie potrzeby popraw czasy.
   *[other] Transkrypcja gotowa: { $count_text } wierszy. Sprawdź i w razie potrzeby popraw czasy.
}

status-imported = { $count ->
    [one] Zaimportowano { $count_text } wiersz z { $file }.
    [few] Zaimportowano { $count_text } wiersze z { $file }.
   *[other] Zaimportowano { $count_text } wierszy z { $file }.
}

status-exported = { $count ->
    [one] Wyeksportowano { $count_text } wiersz do { $file }.
    [few] Wyeksportowano { $count_text } wiersze do { $file }.
   *[other] Wyeksportowano { $count_text } wierszy do { $file }.
}

status-exported-without-words = Znaki na poziomie słowa nie są zapisywane w formacie { $format }.



error-whisper-not-found = Nie znaleziono silnika szeptów. Można go pobrać z okna ustawień, w Komponentach lokalnych; to jest whisper.cpp, a nie wersja Pythona. Strona projektu: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Nie udało się uruchomić procesu Whispera.
error-whisper-no-output = Whisper zakończył pracę, ale nie utworzył pliku .srt.
error-open-media = Nie udało się otworzyć pliku: { $error }

toolbar-open-media = Otwórz multimedia...
toolbar-open-media-help = Otwórz plik multimedialny
toolbar-transcribe = Transkrypcja multimediów
toolbar-transcribe-help = Transkrypcja pliku multimedialnego
toolbar-import-subtitles = Importuj napisy
toolbar-import-subtitles-help = Zaimportuj plik napisów
toolbar-export-subtitles = Eksportuj napisy
toolbar-export-subtitles-help = Eksportuj napisy do pliku
toolbar-new-line = Nowy wiersz (Ctrl+N)
toolbar-new-line-help = Dodaj nowy wiersz napisów
toolbar-delete-line = Usuń wiersz
toolbar-delete-line-help = Usuń zaznaczony wiersz napisów

list-captions = Wiersze napisów
column-start = Początek
column-end = Koniec
column-text = Tekst

caption-row-label = { $number } z { $total }: { $start } do { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } z { $total }: { $start } – { $end } { $text }
list-empty-line = Pusta linia
list-line-shortened = { $text }…

words-show = Pokaż słowa
words-hide = Ukryj słowa
words-count = Słowa { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Słowa linii { $number }: { $words }
words-hidden = Słowa ukryte
words-none = Ten wiersz nie ma słów.

frame-label = Klatka wideo
frame-label-state = { $label }: { $state }
frame-previous = Poprzednia klatka
frame-next = Następna klatka
frame-position = Klatka { $number }, na { $time }
frame-playing = odtwarzanie
frame-paused = wstrzymane na { $time }

timeline-label = Pozycja odtwarzania
timeline-position = { $position } lub { $duration }
timeline-position-only = Pozycja { $position }

frame-describe = Opisz klatkę
frame-description = Klatka na { $time }: { $description }
section-media = Głoska bezdźwięczna
section-frame = Rama
section-edit = Redagowanie
section-translation = Tłumaczenie
translation-language = Język docelowy: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formalny
translation-tone-informal = Nieformalny
translation-tone-neutral = Neutralny
translation-tone-tecnico = Techniczny
translation-tone-literario = Literacki
translation-glossary = Słowniczek terminów, po jednym w wierszu, jako termin: tłumaczenie
translation-requirements = Niestandardowe wymagania dotyczące tłumaczenia
translation-button = Przetłumacz wszystkie linie na { $language }
translation-progress = Postęp w tłumaczeniu
translation-progress-text = Tłumaczenie, partia { $done } z { $total }
translation-empty = Nie ma jeszcze żadnych wierszy do przetłumaczenia.
status-translating = Tłumaczenie...
status-translation-done = Tłumaczenie zakończone: przetłumaczono { $translated } wierszy, { $failed } nie powiodło się.
status-translation-failed = Tłumaczenie nie powiodło się: { $error }
status-no-translation-route = Nie skonfigurowano żadnych modeli translacji. Skonfiguruj je w Ustawieniach, sekcja 3.
list-row-translation-failed = { $text } (nieprzetłumaczone)
frame-hint = { $frame }. Strzałki: przesuń się o jedną klatkę. Kontrola D: opisz to.
frame-no-vision = Nie skonfigurowano dostawcy widzenia.
status-focus-failed = Fokus nie został przeniesiony na tę sekcję.
status-describing = Opisując ramę...

detail-selected-line = Zaznaczony wiersz
detail-text-label = Tekst:
detail-text-help = Tekst napisów zaznaczonego wiersza
detail-start-label = Początek:
detail-end-label = Koniec:

mark-start = Oznacz początek w bieżącej pozycji ( [ )
mark-start-help = Oznacz czas początku w bieżącej pozycji odtwarzania
mark-end = Oznacz koniec w bieżącej pozycji ( ] )
mark-end-help = Oznacz czas końca w bieżącej pozycji odtwarzania

play-pause = Odtwórz / Pauza (Spacja)
play-pause-help = Odtwórz lub wstrzymaj odtwarzanie
playback-position = Pozycja odtwarzania

dialog-filter-media = Pliki multimedialne
dialog-filter-subtitles = Pliki napisów
dialog-filter-all = Wszystkie pliki
dialog-format = Format
dialog-save-as = Zapisz jako { $format }

close = Zamknij

language-announce = Język: { $language }
language-switch = Przełącz interfejs na { $language }
menu-settings = Ustawienia
menu-interface-language = Język interfejsu: { $language }
menu-bar-name = Ustawienia
status-label = Stan

settings-title = Dostawcy AI
settings-base-url = Bazowy URL
settings-api-key = Klucz API
settings-test-connection = Przetestuj połączenie
settings-testing = Testowanie połączenia...
settings-test-done = Zakończono
settings-test-failed = Niepowodzenie
settings-connection-ok = Połączenie udane. Dostępne modele: { $count }
settings-connection-error = Błąd: { $reason }
settings-api-key-from-env = Używana jest zmienna środowiskowa { $name }
settings-api-key-save = Zapisz w systemowym pęku kluczy
settings-api-key-forget = Usuń z systemowego pęku kluczy
settings-api-key-stored = Zapisano w systemowym pęku kluczy
settings-model = Model
settings-provider-local-whisper = Lokalny Whisper (klucz niepotrzebny)
settings-save = Zapisz ustawienia
settings-hint = Zostaw adres pusty, aby używać lokalnego Whispera.
status-settings-saved = Ustawienia zapisane.
status-line-count = { $count ->
    [one] { $count_text } wiersz napisów
    [few] { $count_text } wiersze napisów
   *[other] { $count_text } wierszy napisów
}
error-missing-key = Zdalny dostawca wymaga klucza API.
error-settings = Nie udało się zapisać ustawień: { $error }
error-no-media = Żaden plik multimedialny nie jest otwarty.

media-info = Informacje o pliku { $file }
media-duration = Czas trwania: { $duration }
media-no-duration = Czas trwania: nieznany
media-audio = Dźwięk: { $channels } kanałów przy { $rate } Hz
media-no-audio = Brak ścieżki dźwiękowej
media-has-video = Ścieżka wideo: jest
media-no-video = Ścieżka wideo: brak

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Dodaj dostawcę
settings-section-providers = 2. Skonfigurowani dostawcy
settings-section-chains = 3. Łańcuchy dostawców
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sekcja: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } z { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dostępne
settings-add-pending = najpierw wypełnij pola obowiązkowe
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: oczekuje na pobranie
settings-model-downloading-name = { $name }: pobieranie... { $percent } %
settings-model-ready = { $name }: gotowy do użycia
settings-model-delete = Usuń model { $name }
settings-model-deleted = Model { $name } usunięty
settings-model-delete-failed = Nie udało się usunąć modelu: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modele Whisper






settings-providers = Dostawcy
settings-provider = Dostawca
settings-identifier = Identyfikator
settings-name = Nazwa
settings-api-flavour = Dialekt API
settings-credential-kind = Typ danych logowania
settings-credential-env = Zmienna środowiskowa
settings-credential-keyring = Systemowy pęk kluczy
settings-credential-none = Brak (usługa lokalna)
settings-credential-name = Nazwa zmiennej lub wpisu pęku kluczy
settings-credential-missing = Brak nazwy danych logowania.
settings-capabilities = Możliwości
settings-add-provider = Dodaj dostawcę
settings-edit = Edytuj
settings-remove = Usuń
settings-remove-confirm = Usunąć dostawcę { $name }?
settings-cancel = Anuluj
settings-remove-yes = Tak, usuń
settings-remove-no = Nie
settings-move-up = Przenieś w górę
settings-move-down = Przenieś w dół
settings-add-to-chain = Dodaj do łańcucha
settings-no-chain = Brak łańcucha: nikt go jeszcze nie obsługuje
settings-ready = Gotowe
settings-unavailable = Niedostępne: { $reason }
settings-status = Stan ustawień
settings-saved = Ustawienia zapisane.
settings-provider-saved = Dostawca zapisany.
settings-provider-removed = Dostawca usunięty.
settings-done = Gotowe.
# ── Componentes locales ────────────────────
settings-local-components = Komponenty lokalne
settings-local-intro = Wszystko na tej stronie jest pobierane do Twojego własnego folderu. W systemie nie instaluje się nic.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg jest potrzebny do przetwarzania dźwięku i obrazu. Bez niego aplikacja nie może przepisać plików wideo.
settings-ffmpeg-install = Sprawdź lub zainstaluj FFmpeg
settings-ffmpeg-installed = Zainstalowano w { $path }
settings-ffmpeg-missing = Nie znaleziono
settings-ffmpeg-downloading = Pobieranie...
settings-ffmpeg-progress = Pobieranie: { $percent } %
settings-ffmpeg-unpacking = Rozpakowywanie...
settings-whisper-engine = Silnik Whisper
settings-whisper-help = Silnik nie jest częścią zestawu. Pobierz go za pomocą przycisku poniżej lub zainstaluj plik whistle.cpp ręcznie ze strony https://github.com/ggml-org/whisper.cpp. Aplikacja sama wyszukuje whistle-cli: w ŚCIEŻCE, obok aplikacji lub tam, gdzie była już skonfigurowana.
settings-whisper-download = Sprawdź lub pobierz whisper.cpp
settings-models = Modele GGML
settings-model-download = Pobierz
settings-model-cached = W pamięci podręcznej
settings-model-downloading = Pobieranie...
settings-tree-announce = Drzewo przekrojów: { $section }
settings-tree-focus-failed = Nie można przenieść fokusu na drzewo sekcji.
settings-method-title = Jak to zainstalować
settings-method-ask = Wybierz metodę instalacji:
settings-method-download = Bezpośrednie pobieranie
settings-method-install = Zainstalować
settings-method-none = Żadne zainstalowane narzędzie nie wie, jak to zrobić samodzielnie.
settings-method-failed = { $method } nie mógł go zainstalować: { $reason }. Próbował: { $command }
settings-path-added = Folder dodany do PATH: { $path } (wpisy { $before } -> { $after }).
settings-path-already = Folder { $path } był już na ścieżce (wpisy { $before }).
settings-path-restart = Wyloguj się i zaloguj ponownie, aby już otwarte programy mogły to zobaczyć.
settings-path-failed = Nie można dodać { $path } do PATH: { $reason }
settings-model-no-engine = Modele znajdują się w folderze modeli silnika whistle.cpp, więc silnik jest na pierwszym miejscu: użyj przycisku powyżej.
settings-discovery-started = Odkrywanie możliwości modelu...
settings-discovery-done = Modele { $models }, { $confirmed } z potwierdzonymi możliwościami.
settings-discovery-failed = Dostawca został zapisany, ale nie udało się odkryć jego możliwości: { $reason }
settings-discovery-no-key = Dostawca zapisany. Nie ma klucza, którym można by odkryć jego możliwości.
settings-chain-title = Modeluj łańcuch według umiejętności
settings-chain-capability = Umiejętność
settings-chain-capability-name = Umiejętność łańcucha
settings-chain-add = Dodaj model do łańcucha { $capability }
settings-chain-add-empty = Nie odkryto żadnych modeli tej umiejętności. Skonfiguruj dostawcę za pomocą Ctrl+1.
settings-chain-empty = Nie ma jeszcze modelu w łańcuchu { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Przesuń { $model } z { $provider } w górę, priorytet { $position }
settings-chain-down = Przesuń { $model } z { $provider } w dół, priorytet { $position }
settings-chain-remove = Usuń { $model } z { $provider } z łańcucha
settings-chain-capability-changed = Umiejętność: { $capability }
settings-chain-model-added = { $model } dodano do łańcucha { $capability }
settings-chain-model-removed = { $model } zdjęty z łańcucha
settings-chain-default-model = d
settings-provider-added-cleared = Dodano dostawcę { $id }. Formularz wyczyszczony.
settings-chain-list-name = Modele w łańcuchu { $capability }.
settings-chain-row-accessible = Model { $model }, dostawca { $provider }, priorytet { $position }
settings-saved-reloaded = Zapisano. Usługa korzysta już z nowej konfiguracji (wersja { $revision }).
settings-saved-without-service = Zapisano. Usługa nie działa; będzie używać tej konfiguracji podczas uruchamiania.
settings-saved-not-applied = Zapisano, ale serwis tego nie zastosował: { $reason }
settings-chain-add-complete = Każdy odkryty model, który potrafi to zrobić, jest już w łańcuchu. Usuń jeden, aby go zmienić.
transcribe-dialog-title = Transkrypcja multimediów
transcribe-dialog-language = Język dźwięku
transcribe-action = Rozpisać
cancel = Anulować
settings-api-key-add = Dodaj klucz
settings-api-key-manage = Zarządzaj kluczem
settings-api-key-create = Tworzyć
settings-api-key-replace = Zastępować
settings-api-key-close = Zamknąć
settings-api-key-dialog-title = Klucz API
settings-api-key-target-env = Zostanie utworzona zmienna środowiskowa { $name }
settings-api-key-target-store = Zostanie zapisany w magazynie systemowym jako { $name }
settings-api-key-present = W { $where } jest już klucz
settings-api-key-absent = W { $where } nie ma klucza
settings-api-key-needs-name = Najpierw nadaj referencji nazwę
settings-api-key-deleted = Klucz usunięty
settings-api-key-restart = Uruchom ponownie usługę, aby ją zobaczyła
settings-api-key-not-needed = Ten dostawca nie używa klucza
