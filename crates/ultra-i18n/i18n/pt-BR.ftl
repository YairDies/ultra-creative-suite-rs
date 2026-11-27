# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Portuguese (Brazil) (pt-BR).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# Los plurales mantienen la estructura inglesa (one/other), que es la que le corresponde al portugués (CLDR: one, other).

app-name = Ultra Captions
app-description = Um editor de legendas acessível, que combina a transcrição automática com o Whisper local e a marcação de tempos pelo teclado. Parte da família Ultra de programas acessíveis.

status-ready = Pronto.
status-loaded = Carregado: { $file }
status-mark-start = Início marcado em { $time }.
status-mark-end = Fim marcado em { $time }.
status-transcribing = Transcrevendo com o Whisper — em arquivos longos isso pode demorar…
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

error-whisper-not-found = Whisper não encontrado. Instale com: pip install openai-whisper (precisa de Python + ffmpeg).
error-whisper-start = Não foi possível iniciar o processo do Whisper.
error-whisper-no-output = O Whisper terminou, mas não gerou nenhum arquivo .srt.
error-open-media = Não foi possível abrir o arquivo: { $error }

toolbar-open-media = Abrir mídia...
toolbar-open-media-help = Abrir arquivo de mídia
toolbar-transcribe = Transcrever com Whisper
toolbar-transcribe-help = Transcrever mídia com o Whisper
toolbar-import-srt = Importar .srt
toolbar-import-srt-help = Importar arquivo SRT
toolbar-export-srt = Exportar .srt
toolbar-export-srt-help = Exportar arquivo SRT
toolbar-new-line = Nova linha (Ctrl+N)
toolbar-new-line-help = Adicionar nova linha de legenda
toolbar-delete-line = Excluir linha
toolbar-delete-line-help = Excluir a linha de legenda selecionada

list-captions = Linhas de legenda
column-start = Início
column-end = Fim
column-text = Texto

caption-row-label = { $start } a { $end }: { $text }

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
dialog-filter-srt = Legenda SubRip
dialog-filter-all = Todos os arquivos

about = Sobre
about-window-title = Sobre o Ultra Captions
about-close = Fechar a janela Sobre
close = Fechar
about-created-by = Criado por Demir Ajvazi
about-version = Versão 0.1 (esqueleto inicial)
about-description = Um editor de legendas acessível: transcrição automática com o Whisper e tempos definidos pelo teclado. Parte da família Ultra de programas acessíveis.
about-copyright = © 2026 Demir Ajvazi
about-license = Licença: GPL-3.0

language-announce = Idioma: { $language }
language-switch = Mudar a interface para { $language }
status-label = Status

support-title = Como apoiar este projeto
support-open-kofi = Abrir Ko-fi
support-open-sponsors = Abrir GitHub Sponsors
support-copy-account = Copiar o número da conta bancária
support-intro = O { $app } é gratuito e vai continuar sendo. Se ele ajuda você e você quiser apoiar o desenvolvimento, há três formas. O seu apoio vai para toda a família Ultra, não só para este programa.
support-kofi = 1. COM CARTÃO NO KO-FI (não precisa de conta — o mais fácil)
    https://ko-fi.com/ultracreativesuite
    Toque em Abrir Ko-fi, digite um valor, toque em Donate e pague com o seu cartão (Visa ou Mastercard, crédito ou débito) ou PayPal. Não precisa de conta.
support-sponsors = 2. GITHUB SPONSORS (mensal ou uma vez)
    https://github.com/sponsors/demirajvazi10-max
    Para quem tem conta no GitHub (ou quer criar uma — é grátis). O pagamento é feito com cartão comum, sem precisar de PayPal. Toque em Abrir GitHub Sponsors, entre na conta, escolha um valor mensal ou um pagamento único, informe os dados do cartão e confirme (o seu banco pode pedir confirmação no aplicativo ou por SMS). O apoio mensal pode ser cancelado a qualquer momento nas configurações do GitHub (Settings > Billing and licensing).
support-bank = 3. TRANSFERÊNCIA BANCÁRIA DA SÉRVIA
    Beneficiário: Demir Ajvazi
    Conta: 265-0000006185877-28
    Banco: Raiffeisen banka
    Finalidade: Donation for Ultra apps
    É para transferências domésticas; transferências internacionais (SWIFT) costumam custar mais em taxas do que vale uma doação pequena, então de fora do país o Ko-fi é a melhor opção.
support-thanks = Você também pode ajudar de graça: fale do programa para outras pessoas, relate problemas ou dê uma estrela ao projeto no GitHub. Obrigado!
status-account-copied = Número da conta copiado: { $account }

settings-title = Provedores de IA
settings-base-url = URL base
settings-api-key = Chave de API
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