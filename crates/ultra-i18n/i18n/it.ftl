# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Italian (it).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Reescrita a mano: la versión anterior la escribió el guion de traducción por API, con los
# plurales sin traducir.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en italiano (CLDR: one, other).

app-name = Ultra Captions
app-description = Un editor di sottotitoli accessibile, che unisce la trascrizione automatica con Whisper locale e la regolazione dei tempi da tastiera. Fa parte della famiglia Ultra di programmi accessibili.

status-ready = Pronto.
status-loaded = Caricato: { $file }
status-mark-start = Inizio contrassegnato a { $time }.
status-mark-snapped = Taglio spostato sulla parola più vicina: { $time }
status-mark-snapped-start = Inizio contrassegnato da { $time } (bordo della parola)
status-mark-snapped-end = Fine contrassegnata in { $time } (bordo della parola)
status-word-no-fallback = La trascrizione a livello di parola non ha un ripiego esterno. Se Groq non è disponibile, verrà usata la trascrizione senza tempi delle parole.
status-mark-end = Fine contrassegnata a { $time }.
status-transcribing = Trascrizione: l'operazione può richiedere del tempo per i file più lunghi...
status-transcription-failed = Trascrizione non riuscita: { $error }

status-transcription-done = { $count ->
    [one] Trascrizione completata: { $count_text } riga. Controlla e regola i tempi se necessario.
   *[other] Trascrizione completata: { $count_text } righe. Controlla e regola i tempi se necessario.
}

status-imported = { $count ->
    [one] { $count_text } riga importata da { $file }.
   *[other] { $count_text } righe importate da { $file }.
}

status-exported = { $count ->
    [one] { $count_text } riga esportata in { $file }.
   *[other] { $count_text } righe esportate in { $file }.
}

status-exported-without-words = I contrassegni a livello di parola non vengono salvati nel formato { $format }.



error-whisper-not-found = Motore Whisper non trovato. Può essere scaricato dalla finestra delle impostazioni, in Componenti locali; questo è whisper.cpp, non la versione Python. Pagina del progetto: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Impossibile avviare il processo Whisper.
error-whisper-no-output = Whisper è terminato ma non ha prodotto alcun file .srt.
error-open-media = Impossibile aprire il file: { $error }

toolbar-open-media = Apri contenuto multimediale...
toolbar-open-media-help = Apri un file multimediale
toolbar-transcribe = Trascrivere i media
toolbar-transcribe-help = Trascrivere il file multimediale
toolbar-import-subtitles = Importa i sottotitoli
toolbar-import-subtitles-help = Importa un file di sottotitoli
toolbar-export-subtitles = Esporta i sottotitoli
toolbar-export-subtitles-help = Esporta i sottotitoli in un file
toolbar-new-line = Nuova riga (Ctrl+N)
toolbar-new-line-help = Aggiungi una nuova riga di sottotitoli
toolbar-delete-line = Elimina riga
toolbar-delete-line-help = Elimina la riga di sottotitoli selezionata

list-captions = Righe di sottotitoli
column-start = Inizio
column-end = Fine
column-text = Testo

caption-row-label = { $number } di { $total }: da { $start } a { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } di { $total }: { $start } – { $end } { $text }
list-empty-line = Riga vuota
list-line-shortened = { $text }…

words-show = Mostra parole
words-hide = Nascondi le parole
words-count = { $count } parole
words-line = { $text } ({ $start }–{ $end })
words-announce = Parole della riga { $number }: { $words }
words-hidden = Parole nascoste
words-none = Questa riga non ha parole.

frame-label = Fotogramma
frame-label-state = { $label }: { $state }
frame-previous = Fotogramma precedente
frame-next = Fotogramma successivo
frame-position = Fotogramma { $number }, a { $time }
frame-playing = in riproduzione
frame-paused = in pausa a { $time }

timeline-label = Posizione di riproduzione
timeline-position = { $position } di { $duration }
timeline-position-only = Posizione { $position }

frame-describe = Descrivi il fotogramma
frame-description = Fotogramma a { $time }: { $description }
section-media = Media
section-frame = Telaio
section-edit = Modifica
section-translation = Traduzione
translation-language = Lingua di destinazione: { $language }
translation-tone = Tono: { $tone }
translation-tone-formal = Formale
translation-tone-informal = Informale
translation-tone-neutral = Neutro
translation-tone-tecnico = Tecnico
translation-tone-literario = Letterario
translation-glossary = Glossario dei termini, uno per riga, come termine: traduzione
translation-requirements = Requisiti personalizzati per la traduzione
translation-button = Traduci tutte le righe in { $language }
translation-progress = Progresso della traduzione
translation-progress-text = Traduzione in corso, lotto { $done } di { $total }
translation-empty = Non ci sono ancora righe da tradurre.
status-translating = Traduzione...
status-translation-done = Traduzione terminata: { $translated } righe tradotte, { $failed } fallite.
status-translation-failed = La traduzione non è riuscita: { $error }
status-no-translation-route = Non sono configurati modelli di traduzione. Configurateli in Impostazioni, sezione 3.
list-row-translation-failed = { $text } (non tradotto)
frame-hint = { $frame }. Frecce: spostati di un fotogramma. Controllo D: descrivilo.
frame-no-vision = Nessun fornitore di visione configurato.
status-focus-failed = L'attenzione non si è spostata su quella sezione.
status-describing = Descrivendo il telaio...

detail-selected-line = Riga selezionata
detail-text-label = Testo:
detail-text-help = Testo dei sottotitoli della riga selezionata
detail-start-label = Inizio:
detail-end-label = Fine:

mark-start = Contrassegna l’inizio nella posizione attuale ( [ )
mark-start-help = Contrassegna l’inizio nella posizione di riproduzione attuale
mark-end = Contrassegna la fine nella posizione attuale ( ] )
mark-end-help = Contrassegna la fine nella posizione di riproduzione attuale

play-pause = Riproduci / Pausa (Spazio)
play-pause-help = Avvia o metti in pausa la riproduzione
playback-position = Posizione di riproduzione

dialog-filter-media = File multimediali
dialog-filter-subtitles = File di sottotitoli
dialog-filter-all = Tutti i file
dialog-format = Formato
dialog-save-as = Salva come { $format }

close = Chiudi

language-announce = Lingua: { $language }
language-switch = Passa l’interfaccia a { $language }
menu-settings = Impostazioni
menu-interface-language = Lingua dell'interfaccia: { $language }
menu-bar-name = Menù Impostazioni
status-label = Stato

settings-title = Provider di IA
settings-base-url = URL di base
settings-api-key = Chiave API
settings-test-connection = Prova connessione
settings-testing = Prova della connessione in corso...
settings-test-done = Completato
settings-test-failed = Non riuscito
settings-connection-ok = Connessione riuscita. Modelli disponibili: { $count }
settings-connection-error = Errore: { $reason }
settings-api-key-from-env = Variabile d'ambiente { $name } in uso
settings-api-key-save = Salva nel portachiavi
settings-api-key-forget = Rimuovi dal portachiavi
settings-api-key-stored = Salvata nel portachiavi
settings-model = Modello
settings-provider-local-whisper = Whisper locale (nessuna chiave necessaria)
settings-save = Salva impostazioni
settings-hint = Lascia vuoto l’indirizzo per usare Whisper locale.
status-settings-saved = Impostazioni salvate.
status-line-count = { $count ->
    [one] { $count_text } riga di sottotitoli
   *[other] { $count_text } righe di sottotitoli
}
error-missing-key = Un provider remoto richiede una chiave API.
error-settings = Impossibile salvare le impostazioni: { $error }
error-no-media = Nessun file multimediale è aperto.

media-info = Informazioni sul file multimediale { $file }
media-duration = Durata: { $duration }
media-no-duration = Durata: sconosciuta
media-audio = Audio: { $channels } canali a { $rate } Hz
media-no-audio = Nessuna traccia audio
media-has-video = Traccia video: presente
media-no-video = Traccia video: assente

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Aggiungi provider
settings-section-providers = 2. Provider configurati
settings-section-chains = 3. Catene di provider
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sezione: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } di { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponibile
settings-add-pending = compila prima i campi obbligatori
# El selector de modelos y su estado.
settings-model-selector = Modello Whisper
settings-model-pending = { $name }: download in attesa
settings-model-downloading-name = { $name }: download in corso... { $percent } %
settings-model-ready = { $name }: pronto all'uso
settings-model-delete = Elimina il modello { $name }
settings-model-deleted = Modello { $name } eliminato
settings-model-delete-failed = Impossibile eliminare il modello: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelli Whisper






settings-providers = Provider
settings-provider = Provider
settings-identifier = Identificatore
settings-name = Nome
settings-api-flavour = Dialetto dell'API
settings-credential-kind = Tipo di credenziale
settings-credential-env = Variabile d'ambiente
settings-credential-keyring = Portachiavi di sistema
settings-credential-none = Nessuno (servizio locale)
settings-credential-name = Nome della variabile o della voce del portachiavi
settings-credential-missing = Manca il nome della credenziale.
settings-capabilities = Capacità
settings-add-provider = Aggiungi provider
settings-edit = Modifica
settings-remove = Rimuovi
settings-remove-confirm = Rimuovere il provider { $name }?
settings-cancel = Annulla
settings-remove-yes = Sì, rimuovi
settings-remove-no = No
settings-move-up = Sposta su
settings-move-down = Sposta giù
settings-add-to-chain = Aggiungi alla catena
settings-no-chain = Nessuna catena: nessuno la serve ancora
settings-ready = Pronto
settings-unavailable = Non disponibile: { $reason }
settings-status = Stato delle impostazioni
settings-saved = Impostazioni salvate.
settings-provider-saved = Provider salvato.
settings-provider-removed = Provider rimosso.
settings-done = Fatto.
# ── Componentes locales ────────────────────
settings-local-components = Componenti locali
settings-local-intro = Tutto ciò che è su questa pagina viene scaricato nella tua cartella. Nel sistema non viene installato nulla.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg serve per elaborare audio e video. Senza di esso l'applicazione non può trascrivere i file video.
settings-ffmpeg-install = Verifica o installa FFmpeg
settings-ffmpeg-installed = Installato in { $path }
settings-ffmpeg-missing = Non trovato
settings-ffmpeg-downloading = Download in corso...
settings-ffmpeg-progress = Download in corso: { $percent } %
settings-ffmpeg-unpacking = Estrazione in corso...
settings-whisper-engine = Motore Whisper
settings-whisper-help = Il motore non è incluso. Scaricalo con il pulsante in basso o installa Whisper.cpp manualmente da https://github.com/ggml-org/whisper.cpp. L'applicazione trova Whisper-Cli da sola: sul PERCORSO, accanto all'applicazione o dove era già configurato.
settings-whisper-download = Controlla o scarica whisper.cpp
settings-models = Modelli GGML
settings-model-download = Scarica
settings-model-cached = Nella cache
settings-model-downloading = Download in corso...
settings-tree-announce = Albero delle sezioni: { $section }
settings-tree-focus-failed = Impossibile spostare lo stato attivo sull'albero delle sezioni.
settings-method-title = Come installarlo
settings-method-ask = Scegli il metodo di installazione:
settings-method-download = Scaricamento diretto
settings-method-install = Installare
settings-method-none = Nessuno strumento installato sa come farlo da solo.
settings-method-failed = { $method } non è riuscito a installarlo: { $reason }. Ha provato: { $command }
settings-path-added = Cartella aggiunta al PERCORSO: { $path } (voci { $before } -> { $after }).
settings-path-already = La cartella { $path } era già sul PERCORSO (voci { $before }).
settings-path-restart = Esci e rientra in modo che i programmi già aperti lo vedano.
settings-path-failed = Impossibile aggiungere { $path } al PERCORSO: { $reason }
settings-model-no-engine = I modelli risiedono nella cartella models del motore Whisper.cpp, quindi il motore viene prima: usa il pulsante qui sopra.
settings-discovery-started = Scoperta delle capacità del modello...
settings-discovery-done = Modelli { $models }, { $confirmed } con capacità confermata.
settings-discovery-failed = Provider salvato, ma non è stato possibile scoprirne le funzionalità: { $reason }
settings-discovery-no-key = Fornitore salvato. Non esiste una chiave con cui scoprirne le capacità.
settings-chain-title = Catena modello per abilità
settings-chain-capability = Abilità
settings-chain-capability-name = Abilità a catena
settings-chain-add = Aggiungi un modello alla catena { $capability }
settings-chain-add-empty = Nessun modello scoperto per questa abilità. Configura un provider in Ctrl+1.
settings-chain-empty = Nessun modello ancora nella catena { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Sposta { $model } di { $provider } in alto, priorità { $position }
settings-chain-down = Sposta { $model } di { $provider } in basso, priorità { $position }
settings-chain-remove = Rimuovere { $model } di { $provider } dalla catena
settings-chain-capability-changed = Abilità: { $capability }
settings-chain-model-added = { $model } aggiunto alla catena { $capability }
settings-chain-model-removed = { $model } rimosso dalla catena
settings-chain-default-model = m
settings-provider-added-cleared = Aggiunto il fornitore { $id }. Modulo cancellato.
settings-chain-list-name = Modelli nella catena { $capability }.
settings-chain-row-accessible = Modello { $model }, fornitore { $provider }, priorità { $position }
settings-saved-reloaded = Salvato. Il servizio utilizza già la nuova configurazione (revisione { $revision }).
settings-saved-without-service = Salvato. Il servizio non è attivo; utilizzerà questa configurazione all'avvio.
settings-saved-not-applied = Salvato, ma il servizio non lo ha applicato: { $reason }
settings-chain-add-complete = Ogni modello scoperto in grado di farlo è già nella catena. Rimuovine uno per cambiarlo.
transcribe-dialog-title = Trascrivere i media
transcribe-dialog-language = Lingua dell'audio
transcribe-action = Trascrivere
cancel = Cancellare
settings-api-key-add = Aggiungi chiave
settings-api-key-manage = Gestisci chiave
settings-api-key-create = Creare
settings-api-key-replace = Sostituire
settings-api-key-close = Vicino
settings-api-key-dialog-title = Chiave API
settings-api-key-target-env = Verrà creata la variabile di ambiente { $name }
settings-api-key-target-store = Verrà salvato nell'archivio di sistema come { $name }
settings-api-key-present = C'è già una chiave in { $where }
settings-api-key-absent = Non è presente alcuna chiave in { $where }
settings-api-key-needs-name = Assegnare prima un nome alla credenziale
settings-api-key-deleted = Chiave eliminata
settings-api-key-restart = Riavvia il servizio in modo che lo veda
settings-api-key-not-needed = Questo provider non utilizza una chiave
