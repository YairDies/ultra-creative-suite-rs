# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Greek (el).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en griego (CLDR: one, other).

app-name = Ultra Captions
app-description = Ένας προσβάσιμος επεξεργαστής υποτίτλων, που συνδυάζει αυτόματη μεταγραφή με τοπικό Whisper και ρύθμιση χρόνων από το πληκτρολόγιο. Μέρος της οικογένειας Ultra προσβάσιμων προγραμμάτων.

status-ready = Έτοιμο.
status-loaded = Φορτώθηκε: { $file }
status-mark-start = Η αρχή σημειώθηκε στις { $time }.
status-mark-end = Το τέλος σημειώθηκε στις { $time }.
status-transcribing = Γίνεται μεταγραφή με το Whisper — στα μεγάλα αρχεία μπορεί να πάρει ώρα…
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

error-whisper-not-found = Το Whisper δεν βρέθηκε. Εγκατάστησέ το με: pip install openai-whisper (απαιτεί Python + ffmpeg).
error-whisper-start = Δεν ήταν δυνατή η εκκίνηση της διεργασίας Whisper.
error-whisper-no-output = Το Whisper τελείωσε αλλά δεν δημιούργησε αρχείο .srt.
error-open-media = Δεν ήταν δυνατό το άνοιγμα του αρχείου: { $error }

toolbar-open-media = Άνοιγμα πολυμέσων...
toolbar-open-media-help = Άνοιγμα αρχείου πολυμέσων
toolbar-transcribe = Μεταγραφή με Whisper
toolbar-transcribe-help = Μεταγραφή πολυμέσων με Whisper
toolbar-import-srt = Εισαγωγή .srt
toolbar-import-srt-help = Εισαγωγή αρχείου SRT
toolbar-export-srt = Εξαγωγή .srt
toolbar-export-srt-help = Εξαγωγή αρχείου SRT
toolbar-new-line = Νέα γραμμή (Ctrl+N)
toolbar-new-line-help = Προσθήκη νέας γραμμής υποτίτλων
toolbar-delete-line = Διαγραφή γραμμής
toolbar-delete-line-help = Διαγραφή της επιλεγμένης γραμμής υποτίτλων

list-captions = Γραμμές υποτίτλων
column-start = Αρχή
column-end = Τέλος
column-text = Κείμενο

caption-row-label = από { $start } έως { $end }: { $text }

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
dialog-filter-srt = Υπότιτλοι SubRip
dialog-filter-all = Όλα τα αρχεία

about = Σχετικά
about-window-title = Σχετικά με το Ultra Captions
about-close = Κλείσιμο παραθύρου Σχετικά
close = Κλείσιμο
about-created-by = Δημιουργήθηκε από τον Demir Ajvazi
about-version = Έκδοση 0.1 (πρώιμος σκελετός)
about-description = Ένας προσβάσιμος επεξεργαστής υποτίτλων: αυτόματη μεταγραφή με Whisper και ρύθμιση χρόνων από το πληκτρολόγιο. Μέρος της οικογένειας Ultra προσβάσιμων προγραμμάτων.
about-copyright = © 2026 Demir Ajvazi
about-license = Άδεια: GPL-3.0

language-announce = Γλώσσα: { $language }
language-switch = Αλλαγή διεπαφής σε { $language }
status-label = Κατάσταση

support-title = Πώς να στηρίξετε αυτό το έργο
support-open-kofi = Άνοιγμα Ko-fi
support-open-sponsors = Άνοιγμα GitHub Sponsors
support-copy-account = Αντιγραφή αριθμού τραπεζικού λογαριασμού
support-intro = Το { $app } είναι δωρεάν και θα παραμείνει. Αν σε βοηθά και θέλεις να στηρίξεις την ανάπτυξη, υπάρχουν τρεις τρόποι. Η στήριξή σου πηγαίνει σε όλη την οικογένεια Ultra, όχι μόνο σε αυτό το πρόγραμμα.
support-kofi = 1. ΜΕ ΚΑΡΤΑ ΣΤΟ KO-FI (δεν χρειάζεται λογαριασμός — το πιο απλό)
    https://ko-fi.com/ultracreativesuite
    Πάτησε Άνοιγμα Ko-fi, γράψε ένα ποσό, πάτησε Donate και πλήρωσε με την κάρτα σου (Visa ή Mastercard, πιστωτική ή χρεωστική) ή με PayPal. Δεν χρειάζεται λογαριασμός.
support-sponsors = 2. GITHUB SPONSORS (μηνιαία ή μία φορά)
    https://github.com/sponsors/demirajvazi10-max
    Για όσους έχουν λογαριασμό GitHub (ή θέλουν να φτιάξουν — είναι δωρεάν). Η πληρωμή γίνεται με συνηθισμένη κάρτα, χωρίς PayPal. Πάτησε Άνοιγμα GitHub Sponsors, συνδέσου, διάλεξε μηνιαίο ποσό ή εφάπαξ πληρωμή, βάλε τα στοιχεία της κάρτας και επιβεβαίωσε (η τράπεζα μπορεί να ζητήσει επιβεβαίωση στην εφαρμογή της ή με κωδικό SMS). Η μηνιαία στήριξη σταματά οποτεδήποτε από τις ρυθμίσεις του GitHub (Settings > Billing and licensing).
support-bank = 3. ΤΡΑΠΕΖΙΚΟ ΕΜΒΑΣΜΑ ΑΠΟ ΤΗ ΣΕΡΒΙΑ
    Δικαιούχος: Demir Ajvazi
    Λογαριασμός: 265-0000006185877-28
    Τράπεζα: Raiffeisen banka
    Αιτιολογία: Donation for Ultra apps
    Για εγχώρια εμβάσματα· τα διεθνή (SWIFT) κοστίζουν συχνά σε προμήθειες περισσότερο απ' όσο αξίζει μια μικρή δωρεά, οπότε από το εξωτερικό το Ko-fi είναι καλύτερη επιλογή.
support-thanks = Μπορείς να βοηθήσεις και δωρεάν: πες για το πρόγραμμα σε άλλους, ανάφερε προβλήματα ή δώσε αστέρι στο έργο στο GitHub. Ευχαριστούμε!
status-account-copied = Ο αριθμός λογαριασμού αντιγράφηκε: { $account }

settings-title = Πάροχοι AI
settings-base-url = Βασικό URL
settings-api-key = Κλειδί API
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