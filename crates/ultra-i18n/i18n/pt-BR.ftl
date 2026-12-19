# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Portuguese (Brazil) (pt-BR).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la que le corresponde al portugués (CLDR: one, other).

app-name = Ultra Captions
app-description = Um editor de legendas acessível, que combina a transcrição automática com o Whisper local e a marcação de tempos pelo teclado. Parte da família Ultra de programas acessíveis.

status-ready = Pronto.
status-loaded = Carregado: { $file }
status-mark-start = Início marcado em { $time }.
status-mark-snapped = Corte movido para a palavra mais próxima: { $time }
status-mark-snapped-start = Início marcado em { $time } (borda da palavra)
status-mark-snapped-end = Fim marcado em { $time } (borda da palavra)
status-word-no-fallback = A transcrição em nível de palavra não tem alternativa externa. Se o Groq não estiver disponível, será usada a transcrição sem os tempos das palavras.
status-mark-end = Fim marcado em { $time }.
status-transcribing = Transcrevendo — isso pode demorar um pouco para arquivos mais longos...
status-transcription-failed = Falha na transcrição: { $error }

status-transcription-done = { $count ->
    [one] Transcrição concluída: { $count_text } linha. Revise e ajuste o tempo conforme necessário.
   *[other] Transcrição concluída: { $count_text } linhas. Revise e ajuste o tempo conforme necessário.
}

status-imported = { $count ->
    [one] { $count_text } linha importada de { $file }.
   *[other] { $count_text } linhas importadas de { $file }.
}

status-exported = { $count ->
    [one] { $count_text } linha exportada para { $file }.
   *[other] { $count_text } linhas exportadas para { $file }.
}

status-exported-without-words = As marcas em nível de palavra não são salvas no formato { $format }.



error-whisper-not-found = Motor de sussurro não encontrado. Ele pode ser baixado na janela de configurações, em Componentes locais; este é whisper.cpp, não a versão Python. Página do projeto: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Não foi possível iniciar o processo do Whisper.
error-whisper-no-output = O Whisper terminou, mas não gerou nenhum arquivo .srt.
error-open-media = Não foi possível abrir o arquivo: { $error }

toolbar-open-media = Abrir mídia...
toolbar-open-media-help = Abrir arquivo de mídia
toolbar-transcribe = Transcrever mídia
toolbar-transcribe-help = Transcreva o arquivo de mídia
toolbar-import-subtitles = Importar legendas
toolbar-import-subtitles-help = Importe um arquivo de legenda
toolbar-export-subtitles = Exportar legendas
toolbar-export-subtitles-help = Exporte as legendas para um arquivo
toolbar-new-line = Nova linha (Ctrl+N)
toolbar-new-line-help = Adicionar nova linha de legenda
toolbar-delete-line = Excluir linha
toolbar-delete-line-help = Excluir a linha de legenda selecionada

list-captions = Linhas de legenda
column-start = Início
column-end = Fim
column-text = Texto

caption-row-label = { $number } de { $total }: { $start } a { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } de { $total }: { $start } – { $end } { $text }
list-empty-line = Linha vazia
list-line-shortened = { $text }…

words-show = Mostrar palavras
words-hide = Ocultar palavras
words-count = Palavras { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Palavras da linha { $number }: { $words }
words-hidden = Palavras escondidas
words-none = Esta linha não tem palavras.

frame-label = Quadro de vídeo
frame-label-state = { $label }: { $state }
frame-previous = Quadro anterior
frame-next = Próximo quadro
frame-position = Quadro { $number }, em { $time }
frame-playing = reproduzindo
frame-paused = pausado em { $time }

timeline-label = Posição de reprodução
timeline-position = { $position } de { $duration }
timeline-position-only = Posição { $position }

frame-describe = Descrever o quadro
frame-description = Quadro em { $time }: { $description }
section-media = Mídia
section-frame = Quadro
section-edit = Edição
section-translation = Tradução
translation-language = Idioma alvo: { $language }
translation-tone = Tom: { $tone }
translation-tone-formal = Formal
translation-tone-informal = Informal
translation-tone-neutral = Neutro
translation-tone-tecnico = Técnico
translation-tone-literario = Literário
translation-glossary = Glossário de termos, um por linha, como termo: tradução
translation-requirements = Requisitos personalizados para a tradução
translation-button = Traduzir todas as linhas para { $language }
translation-progress = Progresso da tradução
translation-progress-text = Traduzindo, lote { $done } de { $total }
translation-empty = Ainda não há linhas para traduzir.
status-translating = Traduzindo...
status-translation-done = Tradução concluída: { $translated } linhas traduzidas, { $failed } falharam.
status-translation-failed = A tradução falhou: { $error }
status-no-translation-route = Não há modelos de tradução configurados. Configure-os em Configurações, seção 3.
list-row-translation-failed = { $text } (não traduzido)
frame-hint = { $frame }. Setas: mova um quadro. Controle D: descreva-o.
frame-no-vision = Nenhum provedor de visão configurado.
status-focus-failed = O foco não mudou para essa seção.
status-describing = Descrevendo o quadro...

detail-selected-line = Linha selecionada
detail-text-label = Texto:
detail-text-help = Texto da legenda da linha selecionada
detail-start-label = Início:
detail-end-label = Fim:

mark-start = Marcar início na posição atual ( [ )
mark-start-help = Marcar o início na posição atual da reprodução
mark-end = Marcar fim na posição atual ( ] )
mark-end-help = Marcar o fim na posição atual da reprodução

play-pause = Reproduzir / Pausar (Espaço)
play-pause-help = Reproduzir ou pausar
playback-position = Posição da reprodução

dialog-filter-media = Arquivos de mídia
dialog-filter-subtitles = Arquivos de legenda
dialog-filter-all = Todos os arquivos
dialog-format = Formatar
dialog-save-as = Salvar como { $format }

close = Fechar

language-announce = Idioma: { $language }
language-switch = Mudar a interface para { $language }
menu-settings = Configurações
menu-interface-language = Idioma da interface: { $language }
menu-bar-name = Menu de configurações
status-label = Status

settings-title = Provedores de IA
settings-base-url = URL base
settings-api-key = Chave de API
settings-test-connection = Testar conexão
settings-testing = Testando a conexão...
settings-test-done = Concluído
settings-test-failed = Falhou
settings-connection-ok = Conexão bem-sucedida. Modelos disponíveis: { $count }
settings-connection-error = Erro: { $reason }
settings-api-key-from-env = Usando a variável de ambiente { $name }
settings-api-key-save = Salvar no chaveiro
settings-api-key-forget = Excluir do chaveiro
settings-api-key-stored = Salva no chaveiro
settings-model = Modelo
settings-provider-local-whisper = Whisper local (não precisa de chave)
settings-save = Salvar configurações
settings-hint = Deixe o endereço vazio para usar o Whisper local.
status-settings-saved = Configurações salvas.
status-line-count = { $count ->
    [one] { $count_text } linha de legenda
   *[other] { $count_text } linhas de legenda
}
error-missing-key = Um provedor remoto precisa de uma chave de API.
error-settings = Não foi possível salvar as configurações: { $error }
error-no-media = Nenhum arquivo de mídia está aberto.

media-info = Informações de mídia de { $file }
media-duration = Duração: { $duration }
media-no-duration = Duração: desconhecida
media-audio = Áudio: { $channels } canais a { $rate } Hz
media-no-audio = Sem faixa de áudio
media-has-video = Faixa de vídeo: presente
media-no-video = Faixa de vídeo: ausente

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Adicionar provedor
settings-section-providers = 2. Provedores configurados
settings-section-chains = 3. Cadeias de provedores
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Seção: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } de { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = disponível
settings-add-pending = preencha antes os campos obrigatórios
# El selector de modelos y su estado.
settings-model-selector = Modelo Whisper
settings-model-pending = { $name }: download pendente
settings-model-downloading-name = { $name }: baixando... { $percent } %
settings-model-ready = { $name }: pronto para usar
settings-model-delete = Excluir o modelo { $name }
settings-model-deleted = Modelo { $name } excluído
settings-model-delete-failed = Não foi possível excluir o modelo: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Modelos Whisper






settings-providers = Provedores
settings-provider = Provedor
settings-identifier = Identificador
settings-name = Nome
settings-api-flavour = Dialeto da API
settings-credential-kind = Tipo de credencial
settings-credential-env = Variável de ambiente
settings-credential-keyring = Chaveiro do sistema
settings-credential-none = Nenhum (serviço local)
settings-credential-name = Nome da variável ou da entrada do chaveiro
settings-credential-missing = Falta o nome da credencial.
settings-capabilities = Capacidades
settings-add-provider = Adicionar provedor
settings-edit = Editar
settings-remove = Remover
settings-remove-confirm = Remover o provedor { $name }?
settings-cancel = Cancelar
settings-remove-yes = Sim, remover
settings-remove-no = Não
settings-move-up = Mover para cima
settings-move-down = Mover para baixo
settings-add-to-chain = Adicionar à cadeia
settings-no-chain = Nenhuma cadeia: ninguém a atende ainda
settings-ready = Pronto
settings-unavailable = Indisponível: { $reason }
settings-status = Status das configurações
settings-saved = Configurações salvas.
settings-provider-saved = Provedor salvo.
settings-provider-removed = Provedor removido.
settings-done = Concluído.
# ── Componentes locales ────────────────────
settings-local-components = Componentes locais
settings-local-intro = Tudo nesta página é baixado para a sua própria pasta. Nada é instalado no sistema.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = O FFmpeg é necessário para processar áudio e vídeo. Sem ele, o aplicativo não consegue transcrever arquivos de vídeo.
settings-ffmpeg-install = Verificar ou instalar o FFmpeg
settings-ffmpeg-installed = Instalado em { $path }
settings-ffmpeg-missing = Não encontrado
settings-ffmpeg-downloading = Baixando...
settings-ffmpeg-progress = Baixando: { $percent } %
settings-ffmpeg-unpacking = Descompactando...
settings-whisper-engine = Motor do Whisper
settings-whisper-help = O motor não está incluído. Baixe-o com o botão abaixo ou instale o Whisper.cpp manualmente em https://github.com/ggml-org/whisper.cpp. O aplicativo encontra o Whisper-cli sozinho: no PATH, próximo ao aplicativo ou onde já foi configurado.
settings-whisper-download = Verifique ou baixe whisper.cpp
settings-models = Modelos GGML
settings-model-download = Baixar
settings-model-cached = No cache
settings-model-downloading = Baixando...
settings-tree-announce = Árvore de seções: { $section }
settings-tree-focus-failed = Não foi possível mover o foco para a árvore de seções.
settings-method-title = Como instalar
settings-method-ask = Escolha o método de instalação:
settings-method-download = Download direto
settings-method-install = Instalar
settings-method-none = Nenhuma ferramenta instalada sabe fazer isso sozinha.
settings-method-failed = { $method } não pôde instalá-lo: { $reason }. Tentou: { $command }
settings-path-added = Pasta adicionada ao PATH: { $path } (entradas { $before } -> { $after }).
settings-path-already = A pasta { $path } já estava no PATH (entradas { $before }).
settings-path-restart = Saia e entre novamente para que os programas que já estão abertos vejam.
settings-path-failed = Não foi possível adicionar { $path } ao PATH: { $reason }
settings-model-no-engine = Os modelos ficam na pasta de modelos do motor Whisper.cpp, então o motor vem primeiro: use o botão acima.
settings-discovery-started = Descobrindo capacidades do modelo...
settings-discovery-done = Modelos { $models }, { $confirmed } com capacidade confirmada.
settings-discovery-failed = Provedor salvo, mas não foi possível descobrir seus recursos: { $reason }
settings-discovery-no-key = Provedor salvo. Não há chave para descobrir suas capacidades.
settings-chain-title = Cadeia de modelos por habilidade
settings-chain-capability = Habilidade
settings-chain-capability-name = Habilidade de cadeia
settings-chain-add = Adicione um modelo à cadeia { $capability }
settings-chain-add-empty = Nenhum modelo descoberto para esta habilidade. Configure um provedor em Ctrl+1.
settings-chain-empty = Nenhum modelo na cadeia { $capability } ainda.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Mova { $model } de { $provider } para cima, prioridade { $position }
settings-chain-down = Mova { $model } de { $provider } para baixo, prioridade { $position }
settings-chain-remove = Remova { $model } de { $provider } da cadeia
settings-chain-capability-changed = Habilidade: { $capability }
settings-chain-model-added = { $model } adicionado à cadeia { $capability }
settings-chain-model-removed = { $model } removido da cadeia
settings-chain-default-model = m
settings-provider-added-cleared = Provedor { $id } adicionado. Formulário limpo.
settings-chain-list-name = Modelos na cadeia { $capability }
settings-chain-row-accessible = Modelo { $model }, provedor { $provider }, prioridade { $position }
settings-saved-reloaded = Salvo. O serviço já está utilizando a nova configuração (revisão { $revision }).
settings-saved-without-service = Salvo. O serviço não está em execução; ele usará essa configuração quando for iniciado.
settings-saved-not-applied = Salvo, mas o serviço não aplicou: { $reason }
settings-chain-add-complete = Todo modelo descoberto que pode fazer isso já está na cadeia. Remova um para alterá-lo.
transcribe-dialog-title = Transcreva a mídia
transcribe-dialog-language = Idioma de áudio
transcribe-action = Transcrever
cancel = Cancelar
settings-api-key-add = Adicionar chave
settings-api-key-manage = Gerenciar chave
settings-api-key-create = Criar
settings-api-key-replace = Substituir
settings-api-key-close = Fechar
settings-api-key-dialog-title = Chave de API
settings-api-key-target-env = A variável de ambiente { $name } será criada
settings-api-key-target-store = Ele será salvo no armazenamento do sistema como { $name }
settings-api-key-present = Já existe uma chave em { $where }
settings-api-key-absent = Não há chave em { $where }
settings-api-key-needs-name = Dê um nome à credencial primeiro
settings-api-key-deleted = Chave excluída
settings-api-key-restart = Reinicie o serviço para que ele veja
settings-api-key-not-needed = Este provedor não usa uma chave
