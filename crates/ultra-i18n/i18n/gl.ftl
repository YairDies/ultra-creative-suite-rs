# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Galician (gl).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la correcta en gallego (CLDR: one, other).

app-name = Ultra Captions
app-description = Un editor de subtítulos accesible que combina a transcrición automática con Whisper local e o axuste dos tempos co teclado. Forma parte da familia Ultra de software accesible.

status-ready = Listo.
status-loaded = Cargado: { $file }
status-mark-start = Inicio marcado ás { $time }.
status-mark-snapped = O corte moveuse á palabra máis próxima: { $time }
status-mark-snapped-start = Comezo marcado en { $time } (borde da palabra)
status-mark-snapped-end = O final marcado en { $time } (borde da palabra)
status-word-no-fallback = A transcrición por palabras non ten ningunha alternativa externa. Se Groq non está dispoñible, farase a transcrición sen tempos de palabra.
status-mark-end = Final marcado ás { $time }.
status-transcribing = Transcrición: isto pode levar un tempo para os ficheiros máis longos...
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

status-exported-without-words = As marcas de nivel de palabra non se gardan no formato { $format }.



error-whisper-not-found = Non se atopou Whisper. Instálao con: pip install openai-whisper (necesita Python + ffmpeg).
error-whisper-start = Non se puido iniciar o proceso de Whisper.
error-whisper-no-output = Whisper rematou, pero non creou ningún ficheiro .srt.
error-open-media = Non se puido abrir o ficheiro: { $error }

toolbar-open-media = Abrir medios...
toolbar-open-media-help = Abrir un ficheiro multimedia
toolbar-transcribe = Transcribe medios
toolbar-transcribe-help = Transcribe o ficheiro multimedia
toolbar-import-subtitles = Importar subtítulos
toolbar-import-subtitles-help = Importar un ficheiro de subtítulos
toolbar-export-subtitles = Exportar subtítulos
toolbar-export-subtitles-help = Exportar os subtítulos a un ficheiro
toolbar-new-line = Liña nova (Ctrl+N)
toolbar-new-line-help = Engadir unha liña de subtítulo nova
toolbar-delete-line = Eliminar a liña
toolbar-delete-line-help = Eliminar a liña de subtítulo seleccionada

list-captions = Liñas de subtítulo
column-start = Inicio
column-end = Final
column-text = Texto

caption-row-label = { $number } de { $total }: { $start } a { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Liña baleira
list-line-shortened = { $text }…

words-show = Mostrar palabras
words-hide = Ocultar palabras
words-count = { $count } palabras
words-line = { $text } ({ $start }–{ $end })
words-announce = Palabras da liña { $number }: { $words }
words-hidden = Palabras ocultas
words-none = Esta liña non ten palabras.

frame-label = Fotograma de vídeo
frame-label-state = { $label }: { $state }
frame-previous = Fotograma anterior
frame-next = Fotograma seguinte
frame-position = Fotograma { $number }, ás { $time }
frame-playing = O vídeo estase reproducindo
frame-paused = O vídeo está en pausa en { $time }

timeline-label = Posición de reprodución
timeline-position = { $position } de { $duration }
timeline-position-only = Posición { $position }

frame-describe = Describir o fotograma
frame-description = Fotograma en { $time }: { $description }
frame-no-vision = Non hai ningún provedor de visión configurado.
status-describing = Describindo o cadro...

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
dialog-filter-subtitles = Arquivos de subtítulos
dialog-filter-all = Todos os ficheiros
dialog-format = Formato
dialog-save-as = Gardar como { $format }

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
settings-test-connection = Probar a conexión
settings-testing = Estase a probar a conexión...
settings-test-done = Completado
settings-test-failed = Fallou
settings-connection-ok = Conexión correcta. Modelos dispoñibles: { $count }
settings-connection-error = Erro: { $reason }
settings-api-key-from-env = Emprégase a variable de contorno { $name }
settings-api-key-save = Gardar no anel de chaves do sistema
settings-api-key-forget = Eliminar do anel de chaves do sistema
settings-api-key-stored = Gardado no anel de chaves do sistema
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Engadir un provedor
settings-section-providers = 2. Provedores configurados
settings-section-chains = 3. Cadeas de provedores
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Sección: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } de { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = dispoñible
settings-add-pending = completa antes os campos obrigatorios
# El selector de modelos y su estado.
settings-model-selector = Modelo Whisper
settings-model-pending = { $name }: pendente de descarga
settings-model-downloading-name = { $name }: descargando... { $percent } %
settings-model-ready = { $name }: listo para usar
settings-model-delete = Eliminar o modelo { $name }
settings-model-deleted = Modelo { $name } eliminado
settings-model-delete-failed = Non se puido eliminar o modelo: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelos Whisper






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
settings-remove-confirm = Eliminar o provedor { $name }?
settings-cancel = Cancelar
settings-remove-yes = Si, eliminar
settings-remove-no = Non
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
settings-local-components = Compoñentes locais
settings-local-intro = Todo o que hai nesta páxina descárgase no teu propio cartafol. Non se instala nada no sistema.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg é necesario para procesar audio e vídeo. Sen el, a aplicación non pode transcribir ficheiros de vídeo.
settings-ffmpeg-install = Comprobar ou instalar FFmpeg
settings-ffmpeg-installed = Instalado en { $path }
settings-ffmpeg-missing = Non se atopou
settings-ffmpeg-downloading = Descargando...
settings-ffmpeg-progress = Descargando: { $percent } %
settings-ffmpeg-unpacking = Descomprimindo...
settings-whisper-engine = Motor de Whisper
settings-whisper-path = Ruta ao executábel
settings-whisper-browse = Examinar...
settings-whisper-help = O motor non vén incluído. Instala whisper.cpp desde o paquete da túa distribución ou desde a súa páxina de versións, e escolle aquí o executábel.
settings-models = Modelos GGML
settings-model-download = Descargar
settings-model-cached = Na caché
settings-model-downloading = Descargando...
settings-discovery-started = Descubrindo as capacidades do modelo...
settings-discovery-done = Modelos { $models }, { $confirmed } cunha capacidade confirmada.
settings-discovery-failed = Gardouse o provedor, pero non se puideron descubrir as súas capacidades: { $reason }
settings-discovery-no-key = Gardouse o provedor. Non hai chave coa que descubrir as súas capacidades.
settings-chain-title = Cadena de modelos por habilidade
settings-chain-capability = Habilidade
settings-chain-capability-name = Habilidade en cadea
settings-chain-add = Engade un modelo á cadea { $capability }
settings-chain-add-empty = Non se descubriu ningún modelo para esta habilidade. Configure un provedor en Ctrl+1.
settings-chain-empty = Aínda non hai ningún modelo na cadea { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mover { $model } de { $provider } cara arriba, prioridade { $position }
settings-chain-down = Mover { $model } de { $provider } cara abaixo, prioridade { $position }
settings-chain-remove = Elimina { $model } de { $provider } da cadea
settings-chain-capability-changed = Habilidade: { $capability }
settings-chain-model-added = { $model } engadiuse á cadea { $capability }
settings-chain-model-removed = { $model } eliminado da cadea
settings-chain-default-model = m
settings-provider-added-cleared = Engadiuse o fornecedor { $id }. Formulario borrado.
settings-chain-list-name = Modelos da cadea { $capability }
settings-chain-row-accessible = Modelo { $model }, provedor { $provider }, prioridade { $position }
settings-saved-reloaded = Gardado. O servizo xa está a usar a nova configuración (revisión { $revision }).
settings-saved-without-service = Gardado. O servizo non se está a executar; usará esta configuración cando se inicie.
settings-saved-not-applied = Gardado, pero o servizo non o aplicou: { $reason }
settings-chain-add-complete = Todos os modelos descubertos que poden facelo xa están na cadea. Elimina un para cambialo.
transcribe-dialog-title = Transcribe os medios
transcribe-dialog-language = Linguaxe do audio
cancel = Cancelar
transcribe-action = Transcribe
settings-api-key-add = Engadir chave
settings-api-key-manage = Xestionar clave
settings-api-key-create = Crear
settings-api-key-replace = Substitúe
settings-api-key-close = Pechar
settings-api-key-dialog-title = Chave API
settings-api-key-target-env = Crearase a variable de ambiente { $name }
settings-api-key-target-store = Gardarase na tenda do sistema como { $name }
settings-api-key-present = Xa hai unha chave en { $where }
settings-api-key-absent = Non hai chave en { $where }
settings-api-key-needs-name = Dálle primeiro nome á credencial
settings-api-key-deleted = Eliminouse a chave
settings-api-key-restart = Reinicie o servizo para que o vexa
settings-api-key-not-needed = Este provedor non usa ningunha chave
