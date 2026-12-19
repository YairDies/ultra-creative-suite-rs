# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Greek (el).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en griego (CLDR: one, other).

app-name = Ultra Captions
app-description = Ένας προσβάσιμος επεξεργαστής υποτίτλων, που συνδυάζει αυτόματη μεταγραφή με τοπικό Whisper και ρύθμιση χρόνων από το πληκτρολόγιο. Μέρος της οικογένειας Ultra προσβάσιμων προγραμμάτων.

status-ready = Έτοιμο.
status-loaded = Φορτώθηκε: { $file }
status-mark-start = Η αρχή σημειώθηκε στις { $time }.
status-mark-snapped = Η τομή μετακινήθηκε στην πλησιέστερη λέξη: { $time }
status-mark-snapped-start = Έναρξη με επισήμανση { $time } (άκρη λέξης)
status-mark-snapped-end = Το τέλος σημειώνεται σε { $time } (άκρη λέξης)
status-word-no-fallback = Η μεταγραφή σε επίπεδο λέξης δεν έχει εξωτερικό εφεδρικό. Αν το Groq δεν είναι διαθέσιμο, θα χρησιμοποιηθεί μεταγραφή χωρίς χρόνους λέξεων.
status-mark-end = Το τέλος σημειώθηκε στις { $time }.
status-transcribing = Μεταγραφή — αυτό μπορεί να διαρκέσει λίγο για μεγαλύτερα αρχεία...
status-transcription-failed = Η μεταγραφή απέτυχε: { $error }

status-transcription-done = { $count ->
    [one] Η μεταγραφή ολοκληρώθηκε: { $count_text } γραμμή. Έλεγξε και προσάρμοσε τους χρόνους αν χρειάζεται.
   *[other] Η μεταγραφή ολοκληρώθηκε: { $count_text } γραμμές. Έλεγξε και προσάρμοσε τους χρόνους αν χρειάζεται.
}

status-imported = { $count ->
    [one] Εισήχθη { $count_text } γραμμή από { $file }.
   *[other] Εισήχθησαν { $count_text } γραμμές από { $file }.
}

status-exported = { $count ->
    [one] Εξήχθη { $count_text } γραμμή στο { $file }.
   *[other] Εξήχθησαν { $count_text } γραμμές στο { $file }.
}

status-exported-without-words = Τα σημάδια σε επίπεδο λέξης δεν αποθηκεύονται στη μορφή { $format }.



error-whisper-not-found = Ο κινητήρας Whisper δεν βρέθηκε. Μπορεί να γίνει λήψη από το παράθυρο ρυθμίσεων, στο Local components. αυτή είναι η whisper.cpp, όχι η έκδοση Python. Σελίδα έργου: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Δεν ήταν δυνατή η εκκίνηση της διεργασίας Whisper.
error-whisper-no-output = Το Whisper τελείωσε αλλά δεν δημιούργησε αρχείο .srt.
error-open-media = Δεν ήταν δυνατό το άνοιγμα του αρχείου: { $error }

toolbar-open-media = Άνοιγμα πολυμέσων...
toolbar-open-media-help = Άνοιγμα αρχείου πολυμέσων
toolbar-transcribe = Μεταγραφή μέσων
toolbar-transcribe-help = Μεταγράψτε το αρχείο πολυμέσων
toolbar-import-subtitles = Εισαγωγή υπότιτλων
toolbar-import-subtitles-help = Εισαγάγετε ένα αρχείο υπότιτλων
toolbar-export-subtitles = Εξαγωγή υπότιτλων
toolbar-export-subtitles-help = Εξαγωγή των υπότιτλων σε αρχείο
toolbar-new-line = Νέα γραμμή (Ctrl+N)
toolbar-new-line-help = Προσθήκη νέας γραμμής υποτίτλων
toolbar-delete-line = Διαγραφή γραμμής
toolbar-delete-line-help = Διαγραφή της επιλεγμένης γραμμής υποτίτλων

list-captions = Γραμμές υποτίτλων
column-start = Αρχή
column-end = Τέλος
column-text = Κείμενο

caption-row-label = { $number } από { $total }: { $start } έως { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } του { $total }: { $start } – { $end } { $text }
list-empty-line = Κενή γραμμή
list-line-shortened = { $text }…

words-show = Δείξτε λέξεις
words-hide = Απόκρυψη λέξεων
words-count = { $count } λέξεις
words-line = { $text } ({ $start }–{ $end })
words-announce = Λέξεις της γραμμής { $number }: { $words }
words-hidden = Λέξεις κρυμμένες
words-none = Αυτή η γραμμή δεν έχει λόγια.

frame-label = Καρέ βίντεο
frame-label-state = { $label }: { $state }
frame-previous = Προηγούμενο καρέ
frame-next = Επόμενο καρέ
frame-position = Καρέ { $number }, στο { $time }
frame-playing = Το βίντεο παίζει
frame-paused = Το βίντεο έχει τεθεί σε παύση στο { $time }

timeline-label = Θέση αναπαραγωγής
timeline-position = { $position } του { $duration }
timeline-position-only = Θέση { $position }

frame-describe = Περιγραφή καρέ
frame-description = Καρέ στο { $time }: { $description }
section-media = Μέσα ενημέρωσης
section-frame = Πλαίσιο
section-edit = Επεξεργασία
section-translation = Μετάφραση
translation-language = Γλώσσα προορισμού: { $language }
translation-tone = Τόνος: { $tone }
translation-tone-formal = Επίσημος
translation-tone-informal = Ατυπος
translation-tone-neutral = Ουδέτερος
translation-tone-tecnico = Τεχνικός
translation-tone-literario = Λογοτεχνικός
translation-glossary = Γλωσσάρι όρων, ένας ανά γραμμή, ως όρος: μετάφραση
translation-requirements = Προσαρμοσμένες απαιτήσεις για τη μετάφραση
translation-button = Μεταφράστε όλες τις γραμμές σε { $language }
translation-progress = Μεταφραστική πρόοδος
translation-progress-text = Μετάφραση, παρτίδα { $done } από { $total }
translation-empty = Δεν υπάρχουν ακόμα γραμμές για μετάφραση.
status-translating = Μετάφραση...
status-translation-done = Η μετάφραση ολοκληρώθηκε: { $translated } μεταφράστηκαν γραμμές, { $failed } απέτυχαν.
status-translation-failed = Η μετάφραση απέτυχε: { $error }
status-no-translation-route = Δεν υπάρχουν διαμορφωμένα μοντέλα μετάφρασης. Ρυθμίστε τα στις Ρυθμίσεις, ενότητα 3.
list-row-translation-failed = { $text } (αμετάφραστο)
frame-hint = { $frame }. Βέλη: μετακινήστε ένα πλαίσιο. Έλεγχος Δ: περιγράψτε το.
frame-no-vision = Δεν έχει ρυθμιστεί πάροχος όρασης.
status-focus-failed = Η εστίαση δεν μετακινήθηκε σε αυτό το τμήμα.
status-describing = Περιγράφοντας το πλαίσιο...

detail-selected-line = Επιλεγμένη γραμμή
detail-text-label = Κείμενο:
detail-text-help = Κείμενο υποτίτλων της επιλεγμένης γραμμής
detail-start-label = Αρχή:
detail-end-label = Τέλος:

mark-start = Σημείωση αρχής στην τρέχουσα θέση ( [ )
mark-start-help = Σημείωση χρόνου έναρξης στην τρέχουσα θέση αναπαραγωγής
mark-end = Σημείωση τέλους στην τρέχουσα θέση ( ] )
mark-end-help = Σημείωση χρόνου λήξης στην τρέχουσα θέση αναπαραγωγής

play-pause = Αναπαραγωγή / Παύση (Διάστημα)
play-pause-help = Έναρξη ή παύση αναπαραγωγής
playback-position = Θέση αναπαραγωγής

dialog-filter-media = Αρχεία πολυμέσων
dialog-filter-subtitles = Αρχεία υπότιτλων
dialog-filter-all = Όλα τα αρχεία
dialog-format = Σχήμα και διάταξις βιβλίου
dialog-save-as = Αποθήκευση ως { $format }

close = Κλείσιμο

language-announce = Γλώσσα: { $language }
language-switch = Αλλαγή διεπαφής σε { $language }
menu-settings = Ρυθμίσεις
menu-interface-language = Γλώσσα διεπαφής: { $language }
menu-bar-name = Μενού ρυθμίσεων
status-label = Κατάσταση

settings-title = Πάροχοι AI
settings-base-url = Βασικό URL
settings-api-key = Κλειδί API
settings-test-connection = Δοκιμή σύνδεσης
settings-testing = Έλεγχος σύνδεσης...
settings-test-done = Ολοκληρώθηκε
settings-test-failed = Απέτυχε
settings-connection-ok = Η σύνδεση πέτυχε. Διαθέσιμα μοντέλα: { $count }
settings-connection-error = Σφάλμα: { $reason }
settings-api-key-from-env = Χρήση της μεταβλητής περιβάλλοντος { $name }
settings-api-key-save = Αποθήκευση στην κλειδοθήκη συστήματος
settings-api-key-forget = Διαγραφή από την κλειδοθήκη συστήματος
settings-api-key-stored = Αποθηκεύτηκε στην κλειδοθήκη συστήματος
settings-model = Μοντέλο
settings-provider-local-whisper = Τοπικό Whisper (δεν χρειάζεται κλειδί)
settings-save = Αποθήκευση ρυθμίσεων
settings-hint = Άφησε τη διεύθυνση κενή για να χρησιμοποιείς τοπικό Whisper.
status-settings-saved = Οι ρυθμίσεις αποθηκεύτηκαν.
status-line-count = { $count ->
    [one] { $count_text } γραμμή υποτίτλων
   *[other] { $count_text } γραμμές υποτίτλων
}
error-missing-key = Ένας απομακρυσμένος πάροχος χρειάζεται κλειδί API.
error-settings = Δεν ήταν δυνατή η αποθήκευση των ρυθμίσεων: { $error }
error-no-media = Δεν είναι ανοιχτό κανένα αρχείο πολυμέσων.

media-info = Πληροφορίες πολυμέσων για το { $file }
media-duration = Διάρκεια: { $duration }
media-no-duration = Διάρκεια: άγνωστη
media-audio = Ήχος: { $channels } κανάλια στα { $rate } Hz
media-no-audio = Χωρίς κανάλι ήχου
media-has-video = Κανάλι βίντεο: υπάρχει
media-no-video = Κανάλι βίντεο: δεν υπάρχει

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Προσθήκη παρόχου
settings-section-providers = 2. Ρυθμισμένοι πάροχοι
settings-section-chains = 3. Αλυσίδες παρόχων
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Ενότητα: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } από { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = διαθέσιμο
settings-add-pending = συμπληρώστε πρώτα τα υποχρεωτικά πεδία
# El selector de modelos y su estado.
settings-model-selector = Μοντέλο Whisper
settings-model-pending = { $name }: αναμονή λήψης
settings-model-downloading-name = { $name }: λήψη... { $percent } %
settings-model-ready = { $name }: έτοιμο για χρήση
settings-model-delete = Αφαίρεση μοντέλου { $name }
settings-model-deleted = Το μοντέλο { $name } αφαιρέθηκε
settings-model-delete-failed = Δεν ήταν δυνατή η αφαίρεση του μοντέλου: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Μοντέλα Whisper






settings-providers = Πάροχοι
settings-provider = Πάροχος
settings-identifier = Αναγνωριστικό
settings-name = Όνομα
settings-api-flavour = Διάλεκτος API
settings-credential-kind = Τύπος διαπιστευτηρίου
settings-credential-env = Μεταβλητή περιβάλλοντος
settings-credential-keyring = Κλειδοθήκη συστήματος
settings-credential-none = Κανένα (τοπική υπηρεσία)
settings-credential-name = Όνομα μεταβλητής ή καταχώρισης κλειδοθήκης
settings-credential-missing = Λείπει το όνομα του διαπιστευτηρίου.
settings-capabilities = Δυνατότητες
settings-add-provider = Προσθήκη παρόχου
settings-edit = Επεξεργασία
settings-remove = Αφαίρεση
settings-remove-confirm = Αφαίρεση του παρόχου { $name };
settings-cancel = Ακύρωση
settings-remove-yes = Ναι, αφαίρεση
settings-remove-no = Όχι
settings-move-up = Μετακίνηση πάνω
settings-move-down = Μετακίνηση κάτω
settings-add-to-chain = Προσθήκη στην αλυσίδα
settings-no-chain = Καμία αλυσίδα: κανείς δεν την εξυπηρετεί ακόμη
settings-ready = Έτοιμο
settings-unavailable = Μη διαθέσιμο: { $reason }
settings-status = Κατάσταση ρυθμίσεων
settings-saved = Οι ρυθμίσεις αποθηκεύτηκαν.
settings-provider-saved = Ο πάροχος αποθηκεύτηκε.
settings-provider-removed = Ο πάροχος αφαιρέθηκε.
settings-done = Έγινε.
# ── Componentes locales ────────────────────
settings-local-components = Τοπικά στοιχεία
settings-local-intro = Ό,τι υπάρχει σε αυτή τη σελίδα λήγεται στον δικό σας φάκελο. Τίποτα δεν εγκαθίσταται στο σύστημα.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Το FFmpeg χρειάζεται για την επεξεργασία ήχου και βίντεο. Χωρίς αυτό, η εφαρμογή δεν μπορεί να μεταγράψει αρχεία βίντεο.
settings-ffmpeg-install = Έλεγχος ή εγκατάσταση του FFmpeg
settings-ffmpeg-installed = Εγκατεστημένο στο { $path }
settings-ffmpeg-missing = Δεν βρέθηκε
settings-ffmpeg-downloading = Γίνεται λήψη...
settings-ffmpeg-progress = Γίνεται λήψη: { $percent } %
settings-ffmpeg-unpacking = Γίνεται αποσυμπίεση...
settings-whisper-engine = Μηχανή Whisper
settings-whisper-help = Ο κινητήρας δεν περιλαμβάνεται. Κατεβάστε το με το κουμπί παρακάτω ή εγκαταστήστε το whisper.cpp με το χέρι από τη διεύθυνση https://github.com/ggml-org/whisper.cpp. Η εφαρμογή βρίσκει το whisper-cli από μόνη της: στο PATH, δίπλα στην εφαρμογή ή όπου είχε ήδη ρυθμιστεί.
settings-whisper-download = Ελέγξτε ή πραγματοποιήστε λήψη του whisper.cpp
settings-models = Μοντέλα GGML
settings-model-download = Λήψη
settings-model-cached = Στη μνήμη cache
settings-model-downloading = Γίνεται λήψη...
settings-tree-announce = Δέντρο τομών: { $section }
settings-tree-focus-failed = Δεν ήταν δυνατή η μεταφορά της εστίασης στο δέντρο ενοτήτων.
settings-method-title = Πώς να το εγκαταστήσετε
settings-method-ask = Επιλέξτε τη μέθοδο εγκατάστασης:
settings-method-download = Άμεση λήψη
settings-method-install = Εγκαθιστώ
settings-method-none = Κανένα εγκατεστημένο εργαλείο δεν ξέρει πώς να το κάνει αυτό από μόνο του.
settings-method-failed = Το { $method } δεν μπόρεσε να το εγκαταστήσει: { $reason }. Δοκίμασε: { $command }
settings-path-added = Ο φάκελος προστέθηκε στο PATH: { $path } ({ $before } -> { $after } καταχωρίσεις).
settings-path-already = Ο φάκελος { $path } ήταν ήδη στο PATH (εγγραφές { $before }).
settings-path-restart = Αποσυνδεθείτε και επιστρέψτε για να το βλέπουν τα προγράμματα που είναι ήδη ανοιχτά.
settings-path-failed = Δεν ήταν δυνατή η προσθήκη του { $path } στο PATH: { $reason }
settings-model-no-engine = Τα μοντέλα βρίσκονται στο φάκελο μοντέλων του μηχανισμού whisper.cpp, επομένως ο κινητήρας έρχεται πρώτος: χρησιμοποιήστε το κουμπί παραπάνω.
settings-discovery-started = Ανακαλύπτοντας τις δυνατότητες του μοντέλου...
settings-discovery-done = Μοντέλα { $models }, { $confirmed } με επιβεβαιωμένη ικανότητα.
settings-discovery-failed = Ο πάροχος αποθηκεύτηκε, αλλά δεν ήταν δυνατή η ανακάλυψη των δυνατοτήτων του: { $reason }
settings-discovery-no-key = Ο πάροχος αποθηκεύτηκε. Δεν υπάρχει κλειδί για να ανακαλύψετε τις δυνατότητές του.
settings-chain-title = Μοντέλο αλυσίδας με βάση την ικανότητα
settings-chain-capability = Επιδεξιότητα
settings-chain-capability-name = Αλυσιδωτή ικανότητα
settings-chain-add = Προσθέστε ένα μοντέλο στην αλυσίδα { $capability }
settings-chain-add-empty = Δεν ανακαλύφθηκαν μοντέλα για αυτήν την ικανότητα. Διαμορφώστε έναν πάροχο στο Ctrl+1.
settings-chain-empty = Δεν υπάρχει ακόμη μοντέλο στην αλυσίδα { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Μετακίνηση { $model } από { $provider } προς τα πάνω, προτεραιότητα { $position }
settings-chain-down = Μετακίνηση { $model } από { $provider } προς τα κάτω, προτεραιότητα { $position }
settings-chain-remove = Αφαιρέστε το { $model } του { $provider } από την αλυσίδα
settings-chain-capability-changed = Ικανότητα: { $capability }
settings-chain-model-added = Το { $model } προστέθηκε στην αλυσίδα { $capability }
settings-chain-model-removed = Το { $model } αφαιρέθηκε από την αλυσίδα
settings-chain-default-model = π
settings-provider-added-cleared = Προστέθηκε ο πάροχος { $id }. Η φόρμα διαγράφηκε.
settings-chain-list-name = Μοντέλα στην αλυσίδα { $capability }.
settings-chain-row-accessible = Μοντέλο { $model }, πάροχος { $provider }, προτεραιότητα { $position }
settings-saved-reloaded = Αποθηκεύτηκε. Η υπηρεσία χρησιμοποιεί ήδη τη νέα διαμόρφωση (αναθεώρηση { $revision }).
settings-saved-without-service = Αποθηκεύτηκε. Η υπηρεσία δεν εκτελείται. θα χρησιμοποιήσει αυτή τη διαμόρφωση όταν ξεκινήσει.
settings-saved-not-applied = Αποθηκεύτηκε, αλλά η υπηρεσία δεν το εφάρμοσε: { $reason }
settings-chain-add-complete = Κάθε μοντέλο που ανακαλύφθηκε που μπορεί να το κάνει αυτό βρίσκεται ήδη στην αλυσίδα. Αφαιρέστε ένα για να το αλλάξετε.
transcribe-dialog-title = Μεταγραφή των μέσων
transcribe-dialog-language = Γλώσσα ήχου
transcribe-action = Αντιγράφω
cancel = Ματαίωση
settings-api-key-add = Προσθήκη κλειδιού
settings-api-key-manage = Διαχείριση κλειδιού
settings-api-key-create = Δημιουργώ
settings-api-key-replace = Αντικαθιστώ
settings-api-key-close = Κοντά
settings-api-key-dialog-title = Κλειδί API
settings-api-key-target-env = Θα δημιουργηθεί η μεταβλητή περιβάλλοντος { $name }
settings-api-key-target-store = Θα αποθηκευτεί στο χώρο αποθήκευσης συστήματος ως { $name }
settings-api-key-present = Υπάρχει ήδη ένα κλειδί στο { $where }
settings-api-key-absent = Δεν υπάρχει κλειδί στο { $where }
settings-api-key-needs-name = Δώστε πρώτα ένα όνομα στο διαπιστευτήριο
settings-api-key-deleted = Το κλειδί διαγράφηκε
settings-api-key-restart = Επανεκκινήστε την υπηρεσία για να την δει
settings-api-key-not-needed = Αυτός ο πάροχος δεν χρησιμοποιεί κλειδί
