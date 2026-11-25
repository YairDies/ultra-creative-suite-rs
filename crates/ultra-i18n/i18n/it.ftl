# Traducción automática de Google Translate, para Italian (it).
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los mensajes con variantes (plurales) están sin traducir, en inglés, a propósito.

app-name = Sottotitoli ultra
app-description = Un editor di sottotitoli/didascalie accessibile, che combina la trascrizione automatica Whisper locale con il timing manuale gestito dalla tastiera. Parte della suite Ultra di software accessibile.
status-ready = Pronto.
status-loaded = Caricato: { $file }
status-mark-start = Inizio segnato a { $time }.
status-mark-end = Fine segnata a { $time }.
status-transcribing = Trascrizione con Whisper: l'operazione può richiedere del tempo per i file più lunghi...
status-transcription-failed = Trascrizione non riuscita: { $error }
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
error-whisper-not-found = Sussurro non trovato. Installalo con: pip install openai-whisper (richiede Python + ffmpeg).
error-whisper-start = Impossibile avviare il processo Whisper.
error-whisper-no-output = Whisper ha terminato ma non ha prodotto alcun file .srt.
error-open-media = Impossibile aprire il file: { $error }
toolbar-open-media = Apri supporto...
toolbar-open-media-help = Apri il file multimediale
toolbar-transcribe = Trascrivi con Whisper
toolbar-transcribe-help = Trascrivi i media con Whisper
toolbar-import-srt = Importa .srt
toolbar-import-srt-help = Importa file SRT
toolbar-export-srt = Esporta .srt
toolbar-export-srt-help = Esporta file SRT
toolbar-new-line = Nuova riga (Ctrl+N)
toolbar-new-line-help = Aggiungi una nuova riga di didascalia
toolbar-delete-line = Elimina riga
toolbar-delete-line-help = Elimina la riga di didascalia selezionata
list-captions = Righe di didascalia
column-start = Inizio
column-end = FINE
column-text = Testo
caption-row-label = Da { $start } a { $end }: { $text }
detail-selected-line = Linea selezionata
detail-text-label = Testo:
detail-text-help = Testo della didascalia per la riga selezionata
detail-start-label = Inizio:
detail-end-label = FINE:
mark-start = Segna Inizia nella posizione corrente ( [ )
mark-start-help = Contrassegna l'ora di inizio nella posizione di riproduzione corrente
mark-end = Segna Fine nella posizione corrente (])
mark-end-help = Contrassegna l'ora di fine nella posizione di riproduzione corrente
play-pause = Riproduci/Pausa (Spazio)
play-pause-help = Riproduci o metti in pausa la riproduzione
playback-position = Posizione di riproduzione
dialog-filter-media = File multimediali
dialog-filter-srt = Sottotitolo SubRip
dialog-filter-all = Tutti i file
about = Di
about-window-title = Informazioni sui sottotitoli Ultra
about-close = Chiudi la finestra di dialogo
close = Vicino
about-created-by = Creato da Demir Ajvazi
about-version = Versione 0.1 (primo scheletro)
about-description = Un editor di sottotitoli e didascalie accessibile: trascrizione automatica con Whisper e timing impostabili da tastiera. Parte della famiglia Ultra di programmi accessibili.
about-copyright = © 2026 Demir Ajvazi
about-license = Licenza: GPL-3.0
language-announce = Lingua: { $language }
language-switch = Cambia l'interfaccia su { $language }
status-label = Stato
support-title = Come sostenere questo progetto
support-open-kofi = Apri Ko-fi
support-open-sponsors = Apri gli sponsor GitHub
support-copy-account = Copia il numero del conto bancario
support-intro = { $app } è gratuito e rimarrà gratuito. Se ti è d’aiuto e vuoi sostenerne lo sviluppo, ecco tre modi. Il tuo supporto va all'intera famiglia di app Ultra, non solo a questa.
support-kofi = 1. CON CARTA SU KO-FI (non è necessario alcun account – il più semplice)
    https://ko-fi.com/ultracreativesuite
    Premi "Apri Ko-fi", digita un importo, premi "Dona" e paga con la tua carta (Visa o Mastercard, credito o debito) o PayPal. Non hai bisogno di un account.
support-sponsors = 2. SPONSOR GITHUB (mensile o una tantum)
    https://github.com/sponsors/demirajvazi10-max
    Per le persone che hanno un account GitHub (o ne vogliono uno: è gratuito). Pagato con una normale carta di pagamento, non è necessario PayPal. Premi "Apri GitHub Sponsors", accedi, scegli un importo mensile o un pagamento una tantum, inserisci i dati della tua carta e conferma (la tua banca potrebbe chiederti di confermare nella sua app o con un codice SMS). Il supporto mensile può essere annullato in qualsiasi momento nelle impostazioni di GitHub (Impostazioni > Fatturazione e licenze).
support-bank = 3. BONIFICO BANCARIO DALLA SERBIA
    Destinatario: Demir Ajvazi
    Conto: 265-0000006185877-28
    Banca: Banca Raiffeisen
    Scopo: Donazione per le app Ultra
    Destinato ai trasferimenti nazionali; I trasferimenti internazionali (SWIFT) di solito costano di più in termini di commissioni rispetto al valore di una piccola donazione, quindi dall'estero Ko-fi è la scelta migliore.
support-thanks = Puoi anche aiutare gratuitamente: parla ad altri dell'app, segnala problemi o assegna una stella al progetto su GitHub. Grazie!
status-account-copied = Numero di conto copiato: { $account }
settings-title = Fornitori di intelligenza artificiale
settings-base-url = URL di base
settings-api-key = Chiave API
settings-model = Modello
settings-provider-local-whisper = Local Whisper (non è necessaria alcuna chiave)
settings-save = Salva impostazioni
settings-hint = Lascia l'indirizzo vuoto per utilizzare Whisper locale.
status-settings-saved = Impostazioni salvate.
status-line-count = { $count ->
    [one] { $count_text } caption line
   *[other] { $count_text } caption lines
}
error-missing-key = Un provider remoto necessita di una chiave API.
error-settings = Impossibile salvare le impostazioni: { $error }
error-no-media = Nessun file multimediale è aperto.
media-info = Informazioni multimediali per { $file }
media-duration = Durata: { $duration }
media-no-duration = Durata: sconosciuta
media-audio = Audio: canali { $channels } a { $rate } Hz
media-no-audio = Nessuna traccia audio
media-has-video = Traccia video: presente
media-no-video = Traccia video: assente
