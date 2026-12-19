# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Chinese (Simplified) (zh-CN).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El chino tiene una sola forma de plural, así que la rama «[one]» nunca se elige; se conserva para que todos los idiomas tengan la misma estructura de mensajes.

app-name = Ultra Captions
app-description = 一款无障碍字幕编辑器，结合本地 Whisper 自动转录与键盘手动打轴，属于无障碍软件 Ultra 系列。

status-ready = 就绪。
status-loaded = 已加载：{ $file }
status-mark-start = 已在 { $time } 标记开始。
status-mark-snapped = 切点已移到最近的单词: { $time }
status-mark-snapped-start = 起始标记于 { $time }（字边缘）
status-mark-snapped-end = 结束标记在 { $time }（字边缘）
status-word-no-fallback = 逐词转写没有外部后备。如果 Groq 不可用,将使用不带单词时间的转写。
status-mark-end = 已在 { $time } 标记结束。
status-transcribing = 转录 - 对于较长的文件，这可能需要一段时间......
status-transcription-failed = 转录失败：{ $error }

status-transcription-done = { $count ->
    [one] 转录完成：共 { $count_text } 行。请检查并按需调整时间。
   *[other] 转录完成：共 { $count_text } 行。请检查并按需调整时间。
}

status-imported = { $count ->
    [one] 已从 { $file } 导入 { $count_text } 行。
   *[other] 已从 { $file } 导入 { $count_text } 行。
}

status-exported = { $count ->
    [one] 已导出 { $count_text } 行到 { $file }。
   *[other] 已导出 { $count_text } 行到 { $file }。
}

status-exported-without-words = 字级标记不以 { $format } 格式保存。



error-whisper-not-found = 未找到 Whisper 引擎。可以从设置窗口的本地组件中下载；这是whisper.cpp，不是Python版本。项目页面：https://github.com/ggml-org/whisper.cpp
error-whisper-start = 无法启动 Whisper 进程。
error-whisper-no-output = Whisper 已结束，但没有生成 .srt 文件。
error-open-media = 无法打开文件：{ $error }

toolbar-open-media = 打开媒体…
toolbar-open-media-help = 打开媒体文件
toolbar-transcribe = 转录媒体
toolbar-transcribe-help = 转录媒体文件
toolbar-import-subtitles = 导入字幕
toolbar-import-subtitles-help = 导入字幕文件
toolbar-export-subtitles = 导出字幕
toolbar-export-subtitles-help = 将字幕导出到文件
toolbar-new-line = 新建行 (Ctrl+N)
toolbar-new-line-help = 添加新的字幕行
toolbar-delete-line = 删除行
toolbar-delete-line-help = 删除选中的字幕行

list-captions = 字幕行
column-start = 开始
column-end = 结束
column-text = 文本

caption-row-label = { $total } 的 { $number }：{ $start } 至 { $end }：{ $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } / { $total }: { $start } – { $end } { $text }
list-empty-line = 空行
list-line-shortened = { $text }…

words-show = 显示单词
words-hide = 隐藏单词
words-count = { $count }字
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number }行字：{ $words }
words-hidden = 隐藏的话
words-none = 这行字没有字。

frame-label = 视频帧
frame-label-state = { $label }: { $state }
frame-previous = 上一帧
frame-next = 下一帧
frame-position = 第 { $number } 帧，{ $time }
frame-playing = 正在播放
frame-paused = 已在 { $time } 暂停

timeline-label = 播放位置
timeline-position = { $duration }的{ $position }
timeline-position-only = 位置 { $position }

frame-describe = 描述帧
frame-description = 第 { $time } 帧：{ $description }
section-media = 媒体
section-frame = 框架
section-edit = 编辑
section-translation = 翻译
translation-language = 目标语言：{ $language }
translation-tone = 铃声：{ $tone }
translation-tone-formal = 正式的
translation-tone-informal = 非正式的
translation-tone-neutral = 中性的
translation-tone-tecnico = 技术的
translation-tone-literario = 文学
translation-glossary = 术语表，每行一个，作为术语：翻译
translation-requirements = 翻译的定制要求
translation-button = 将所有行翻译为 { $language }
translation-progress = 翻译进度
translation-progress-text = 翻译，批次 { $done }，共 { $total }
translation-empty = 还没有要翻译的台词。
status-translating = 翻译...
status-translation-done = 翻译完成：已翻译 { $translated } 行，{ $failed } 行失败。
status-translation-failed = 翻译失败：{ $error }
status-no-translation-route = 没有配置翻译模型。在“设置”第 3 部分中进行设置。
list-row-translation-failed = { $text }（未翻译）
frame-hint = { $frame }。箭头：移动一帧。控制D：描述一下。
frame-no-vision = 未配置视觉提供程序。
status-focus-failed = 焦点没有转移到该部分。
status-describing = 描述框架...

detail-selected-line = 选中的行
detail-text-label = 文本：
detail-text-help = 选中行的字幕文本
detail-start-label = 开始：
detail-end-label = 结束：

mark-start = 在当前位置标记开始 ( [ )
mark-start-help = 在当前播放位置标记开始时间
mark-end = 在当前位置标记结束 ( ] )
mark-end-help = 在当前播放位置标记结束时间

play-pause = 播放 / 暂停 (空格)
play-pause-help = 播放或暂停
playback-position = 播放位置

dialog-filter-media = 媒体文件
dialog-filter-subtitles = 字幕文件
dialog-filter-all = 所有文件
dialog-format = 格式
dialog-save-as = 另存为 { $format }

close = 关闭

language-announce = 语言：{ $language }
language-switch = 将界面切换到 { $language }
menu-settings = 设置
menu-interface-language = 界面语言：{ $language }
menu-bar-name = 设置菜单
status-label = 状态

settings-title = AI 服务商
settings-base-url = 基础 URL
settings-api-key = API 密钥
settings-test-connection = 测试连接
settings-testing = 正在测试连接...
settings-test-done = 已完成
settings-test-failed = 失败
settings-connection-ok = 连接成功。可用模型: { $count }
settings-connection-error = 错误: { $reason }
settings-api-key-from-env = 使用环境变量 { $name }
settings-api-key-save = 保存到系统钥匙串
settings-api-key-forget = 从系统钥匙串中删除
settings-api-key-stored = 已保存到系统钥匙串
settings-model = 模型
settings-provider-local-whisper = 本地 Whisper（无需密钥）
settings-save = 保存设置
settings-hint = 把地址留空即可使用本地 Whisper。
status-settings-saved = 设置已保存。
status-line-count = { $count ->
    [one] { $count_text } 行字幕
   *[other] { $count_text } 行字幕
}
error-missing-key = 远程服务商需要 API 密钥。
error-settings = 无法保存设置：{ $error }
error-no-media = 没有打开任何媒体文件。

media-info = { $file } 的媒体信息
media-duration = 时长：{ $duration }
media-no-duration = 时长：未知
media-audio = 音频：{ $channels } 声道，{ $rate } Hz
media-no-audio = 没有音轨
media-has-video = 视频轨：有
media-no-video = 视频轨：无

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. 添加服务商
settings-section-providers = 2. 已配置的服务商
settings-section-chains = 3. 服务商链
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = 分区: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = 可用
settings-add-pending = 请先填写必填字段
# El selector de modelos y su estado.
settings-model-selector = Whisper 模型
settings-model-pending = { $name }: 等待下载
settings-model-downloading-name = { $name }: 正在下载... { $percent } %
settings-model-ready = { $name }: 可以使用
settings-model-delete = 删除模型 { $name }
settings-model-deleted = 模型 { $name } 已删除
settings-model-delete-failed = 无法删除模型: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper 模型






settings-providers = 服务商
settings-provider = 服务商
settings-identifier = 标识符
settings-name = 名称
settings-api-flavour = API 方言
settings-credential-kind = 凭据类型
settings-credential-env = 环境变量
settings-credential-keyring = 系统钥匙串
settings-credential-none = 无(本地服务)
settings-credential-name = 变量或钥匙串条目的名称
settings-credential-missing = 缺少凭据名称。
settings-capabilities = 能力
settings-add-provider = 添加服务商
settings-edit = 编辑
settings-remove = 移除
settings-remove-confirm = 删除服务商 { $name }?
settings-cancel = 取消
settings-remove-yes = 是,删除
settings-remove-no = 否
settings-move-up = 上移
settings-move-down = 下移
settings-add-to-chain = 添加到链
settings-no-chain = 没有链:还没有人提供
settings-ready = 就绪
settings-unavailable = 不可用:{ $reason }
settings-status = 设置状态
settings-saved = 设置已保存。
settings-provider-saved = 服务商已保存。
settings-provider-removed = 服务商已移除。
settings-done = 完成。
# ── Componentes locales ────────────────────
settings-local-components = 本地组件
settings-local-intro = 此页面上的所有内容都会下载到您自己的文件夹。系统上不会安装任何东西。
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = 处理音频和视频需要 FFmpeg。没有它,应用无法转写视频文件。
settings-ffmpeg-install = 检查或安装 FFmpeg
settings-ffmpeg-installed = 已安装在 { $path }
settings-ffmpeg-missing = 未找到
settings-ffmpeg-downloading = 正在下载...
settings-ffmpeg-progress = 正在下载:{ $percent } %
settings-ffmpeg-unpacking = 正在解压...
settings-whisper-engine = Whisper 引擎
settings-whisper-help = 不包括发动机。使用下面的按钮下载它，或者从 https://github.com/ggml-org/whisper.cpp 手动安装 Whisper.cpp。应用程序自行找到 whisper-cli：在 PATH 上、应用程序旁边或已配置的位置。
settings-whisper-download = 查看或下载whisper.cpp
settings-models = GGML 模型
settings-model-download = 下载
settings-model-cached = 已在缓存中
settings-model-downloading = 正在下载...
settings-tree-announce = 截面树：{ $section }
settings-tree-focus-failed = 无法将焦点移至部分树。
settings-method-title = 如何安装
settings-method-ask = 选择安装方式：
settings-method-download = 直接下载
settings-method-install = 安装
settings-method-none = 没有安装的工具知道如何自行执行此操作。
settings-method-failed = { $method } 无法安装：{ $reason }。它尝试过：{ $command }
settings-path-added = 添加到路径的文件夹：{ $path }（{ $before } -> { $after } 条目）。
settings-path-already = 文件夹 { $path } 已位于 PATH 上（{ $before } 条目）。
settings-path-restart = 注销并重新登录，以便已打开的程序可以看到它。
settings-path-failed = 无法将 { $path } 添加到路径：{ $reason }
settings-model-no-engine = 模型位于 whisper.cpp 引擎的 models 文件夹中，因此引擎优先：使用上面的按钮。
settings-discovery-started = 发现模型功能...
settings-discovery-done = { $models }型号、{ $confirmed }具有已确认的能力。
settings-discovery-failed = 提供程序已保存，但无法发现其功能：{ $reason }
settings-discovery-no-key = 提供商已保存。没有钥匙可以发现它的功能。
settings-chain-title = 按技能划分的模型链
settings-chain-capability = 技能
settings-chain-capability-name = 连锁技能
settings-chain-add = 将模型添加到 { $capability } 链
settings-chain-add-empty = 没有发现该技能的模型。通过 Ctrl+1 配置提供程序。
settings-chain-empty = { $capability } 链中还没有型号。
settings-chain-row = { $model } — { $provider }
settings-chain-up = 将{ $provider }的{ $model }上移，优先{ $position }
settings-chain-down = 将{ $provider }的{ $model }下移，优先{ $position }
settings-chain-remove = 从链中删除 { $provider } 的 { $model }
settings-chain-capability-changed = 技能：{ $capability }
settings-chain-model-added = { $model } 添加到 { $capability } 链中
settings-chain-model-removed = { $model } 从链条中移除
settings-chain-default-model = 默
settings-provider-added-cleared = 添加了提供商 { $id }。表格已清除。
settings-chain-list-name = { $capability } 链中的模型
settings-chain-row-accessible = 型号 { $model }，提供商 { $provider }，优先级 { $position }
settings-saved-reloaded = 已保存。该服务已在使用新配置（修订版 { $revision }）。
settings-saved-without-service = 已保存。服务没有运行；启动时将使用此配置。
settings-saved-not-applied = 已保存，但服务未应用它：{ $reason }
settings-chain-add-complete = 每个发现的能够做到这一点的模型都已经在链中。删除一个即可更改它。
transcribe-dialog-title = 转录媒体
transcribe-dialog-language = 音频语言
transcribe-action = 录制
cancel = 取消
settings-api-key-add = 添加密钥
settings-api-key-manage = 管理密钥
settings-api-key-create = 创造
settings-api-key-replace = 代替
settings-api-key-close = 关闭
settings-api-key-dialog-title = API密钥
settings-api-key-target-env = 将创建环境变量{ $name }
settings-api-key-target-store = 它将在系统存储中保存为 { $name }
settings-api-key-present = { $where } 中已经有一把钥匙
settings-api-key-absent = { $where } 中没有钥匙
settings-api-key-needs-name = 首先给凭证命名
settings-api-key-deleted = 密钥已删除
settings-api-key-restart = 重新启动服务，以便它看到它
settings-api-key-not-needed = 该提供商不使用密钥
