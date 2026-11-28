# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Galician (gl).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en gallego (CLDR: one, other).

app-name = Ultra Captions
app-description = Un editor de subtítulos accesible que combina a transcrición automática con Whisper local e o axuste dos tempos co teclado. Forma parte da familia Ultra de software accesible.

status-ready = Listo.
status-loaded = Cargado: { $file }
status-mark-start = Inicio marcado ás { $time }.
status-mark-end = Final marcado ás { $time }.
status-transcribing = Estase a transcribir con Whisper — nos ficheiros longos pode tardar…
status-transcription-failed = A transcrición fallou: { $error }

status-transcription-done = { $count ->
    [one] Transcrición rematada: { $count_text } liña. Revisa e axusta os tempos se é necesario.
   *[other] Transcrición rematada: { $count_text } liñas. Revisa e axusta os tempos se é necesario.
}

status-imported = { $count ->
    [one] { $count_text } liña importada de { $file }.
   *[other] { $count_text } liñas importadas de { $file }.
}

status-exported = { $count ->
    [one] { $count_text } liña exportada a { $file }.
   *[other] { $count_text } liñas exportadas a { $file }.
}

error-whisper-not-found = Non se atopou Whisper. Instálao con: pip install openai-whisper (necesita Python + ffmpeg).
error-whisper-start = Non se puido iniciar o proceso de Whisper.
error-whisper-no-output = Whisper rematou, pero non creou ningún ficheiro .srt.
error-open-media = Non se puido abrir o ficheiro: { $error }

toolbar-open-media = Abrir medios...
toolbar-open-media-help = Abrir un ficheiro multimedia
toolbar-transcribe = Transcribir con Whisper
toolbar-transcribe-help = Transcribir os medios con Whisper
toolbar-import-srt = Importar .srt
toolbar-import-srt-help = Importar un ficheiro SRT
toolbar-export-srt = Exportar .srt
toolbar-export-srt-help = Exportar un ficheiro SRT
toolbar-new-line = Liña nova (Ctrl+N)
toolbar-new-line-help = Engadir unha liña de subtítulo nova
toolbar-delete-line = Eliminar a liña
toolbar-delete-line-help = Eliminar a liña de subtítulo seleccionada

list-captions = Liñas de subtítulo
column-start = Inicio
column-end = Final
column-text = Texto

caption-row-label = de { $start } a { $end }: { $text }

detail-selected-line = Liña seleccionada
detail-text-label = Texto:
detail-text-help = Texto do subtítulo da liña seleccionada
detail-start-label = Inicio:
detail-end-label = Final:

mark-start = Marcar o inicio na posición actual ( [ )
mark-start-help = Marcar o tempo de inicio na posición de reprodución actual
mark-end = Marcar o final na posición actual ( ] )
mark-end-help = Marcar o tempo final na posición de reprodución actual

play-pause = Reproducir / Pausa (Espazo)
play-pause-help = Reproducir ou poñer en pausa
playback-position = Posición de reprodución

dialog-filter-media = Ficheiros multimedia
dialog-filter-srt = Subtítulos SubRip
dialog-filter-all = Todos os ficheiros

about = Acerca de
about-window-title = Acerca de Ultra Captions
about-close = Pechar a xanela Acerca de
close = Pechar
about-created-by = Creado por Demir Ajvazi
about-version = Versión 0.1 (esbozo inicial)
about-description = Un editor de subtítulos accesible: transcrición automática con Whisper e axuste dos tempos co teclado. Forma parte da familia Ultra de software accesible.
about-copyright = © 2026 Demir Ajvazi
about-license = Licenza: GPL-3.0

language-announce = Lingua: { $language }
language-switch = Cambiar a interface a { $language }
status-label = Estado

support-title = Como apoiar este proxecto
support-open-kofi = Abrir Ko-fi
support-open-sponsors = Abrir GitHub Sponsors
support-copy-account = Copiar o número de conta bancaria
support-intro = { $app } é gratuíto e seguirá sendo. Se che axuda e queres apoiar o desenvolvemento, hai tres maneiras. O teu apoio vai para toda a familia Ultra, non só para este programa.
support-kofi = 1. CON TARXETA EN KO-FI (non fai falta conta — o máis doado)
    https://ko-fi.com/ultracreativesuite
    Preme Abrir Ko-fi, escribe un importe, preme Donate e paga coa túa tarxeta (Visa ou Mastercard, crédito ou débito) ou con PayPal. Non fai falta conta.
support-sponsors = 2. GITHUB SPONSORS (mensual ou unha soa vez)
    https://github.com/sponsors/demirajvazi10-max
    Para quen ten conta de GitHub (ou quere facer unha — é gratuíto). O pagamento faise cunha tarxeta normal, sen PayPal. Preme Abrir GitHub Sponsors, inicia sesión, escolle un importe mensual ou un pagamento único, introduce os datos da tarxeta e confirma (o banco pode pedir confirmación na súa aplicación ou cun código SMS). O apoio mensual pódese deter en calquera momento na configuración de GitHub (Settings > Billing and licensing).
support-bank = 3. TRANSFERENCIA BANCARIA DESDE SERBIA
    Beneficiario: Demir Ajvazi
    Conta: 265-0000006185877-28
    Banco: Raiffeisen banka
    Concepto: Donation for Ultra apps
    Para transferencias nacionais; as internacionais (SWIFT) adoitan custar en comisións máis do que vale unha doazón pequena, así que desde o estranxeiro Ko-fi é mellor opción.
support-thanks = Tamén podes axudar gratis: fálalle a outras persoas do programa, informa de problemas ou dálle unha estrela ao proxecto en GitHub. Grazas!
status-account-copied = Número de conta copiado: { $account }

settings-title = Provedores de IA
settings-base-url = URL base
settings-api-key = Clave de API
settings-model = Modelo
settings-provider-local-whisper = Whisper local (non fai falta clave)
settings-save = Gardar a configuración
settings-hint = Deixa o enderezo baleiro para usar o Whisper local.
status-settings-saved = Configuración gardada.
status-line-count = { $count ->
    [one] { $count_text } liña de subtítulo
   *[other] { $count_text } liñas de subtítulo
}
error-missing-key = Un provedor remoto necesita unha clave de API.
error-settings = Non se puido gardar a configuración: { $error }
error-no-media = Non hai ningún ficheiro multimedia aberto.

media-info = Información do medio { $file }
media-duration = Duración: { $duration }
media-no-duration = Duración: descoñecida
media-audio = Audio: { $channels } canles a { $rate } Hz
media-no-audio = Sen pista de audio
media-has-video = Pista de vídeo: presente
media-no-video = Pista de vídeo: ausente

# ── Ventana de configuración del servicio de IA ──────────────────────────────
settings-providers = Provedores
settings-provider = Provedor
settings-identifier = Identificador
settings-name = Nome
settings-api-flavour = Dialecto da API
settings-credential-kind = Tipo de credencial
settings-credential-env = Variable de contorno
settings-credential-keyring = Anel de chaves do sistema
settings-credential-none = Ningún (servizo local)
settings-credential-name = Nome da variable ou da entrada do anel de chaves
settings-credential-missing = Falta o nome da credencial.
settings-capabilities = Capacidades
settings-add-provider = Engadir provedor
settings-edit = Editar
settings-remove = Eliminar
settings-move-up = Mover arriba
settings-move-down = Mover abaixo
settings-add-to-chain = Engadir á cadea
settings-no-chain = Sen cadea: aínda non a serve ninguén
settings-ready = Listo
settings-unavailable = Non dispoñible: { $reason }
settings-status = Estado da configuración
settings-saved = Configuración gardada.
settings-provider-saved = Provedor gardado.
settings-provider-removed = Provedor eliminado.
settings-done = Feito.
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

