# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Japanese (ja).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El japonés no distingue formas de plural (una sola), así que las dos ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = アクセシブルな字幕エディター。ローカルの Whisper による自動文字起こしと、キーボードでのタイミング調整を組み合わせています。アクセシブルソフトウェア Ultra シリーズのひとつです。

status-ready = 準備完了。
status-loaded = 読み込みました：{ $file }
status-mark-start = { $time } に開始をマークしました。
status-mark-snapped = カットを最も近い単語に移動しました: { $time }
status-mark-snapped-start = { $time } (ワードエッジ) でマークされた開始
status-mark-snapped-end = { $time } (ワードエッジ) で終了マークが付けられています
status-word-no-fallback = 単語単位の文字起こしには外部の代替がありません。Groq が利用できない場合は、単語の時刻なしで文字起こしが行われます。
status-mark-end = { $time } に終了をマークしました。
status-transcribing = 文字起こし - ファイルが長い場合は時間がかかることがあります...
status-transcription-failed = 文字起こしに失敗しました：{ $error }

status-transcription-done = { $count ->
    [one] 文字起こしが完了しました：{ $count_text } 行です。タイミングを確認し、必要に応じて調整してください。
   *[other] 文字起こしが完了しました：{ $count_text } 行です。タイミングを確認し、必要に応じて調整してください。
}

status-imported = { $count ->
    [one] { $file } から { $count_text } 行を読み込みました。
   *[other] { $file } から { $count_text } 行を読み込みました。
}

status-exported = { $count ->
    [one] { $file } に { $count_text } 行を書き出しました。
   *[other] { $file } に { $count_text } 行を書き出しました。
}

status-exported-without-words = 単語レベルのマークは { $format } 形式では保存されません。



error-whisper-not-found = Whisper が見つかりません。次のコマンドでインストールしてください：pip install openai-whisper（Python と ffmpeg が必要です）。
error-whisper-start = Whisper のプロセスを起動できませんでした。
error-whisper-no-output = Whisper は終了しましたが、.srt ファイルは作成されませんでした。
error-open-media = ファイルを開けませんでした：{ $error }

toolbar-open-media = メディアを開く...
toolbar-open-media-help = メディアファイルを開く
toolbar-transcribe = メディアの転写
toolbar-transcribe-help = メディアファイルを文字に起こす
toolbar-import-subtitles = 字幕をインポートする
toolbar-import-subtitles-help = 字幕ファイルをインポートする
toolbar-export-subtitles = 字幕のエクスポート
toolbar-export-subtitles-help = 字幕をファイルにエクスポートする
toolbar-new-line = 新しい行 (Ctrl+N)
toolbar-new-line-help = 字幕行を追加
toolbar-delete-line = 行を削除
toolbar-delete-line-help = 選択した字幕行を削除

list-captions = 字幕行
column-start = 開始
column-end = 終了
column-text = テキスト

caption-row-label = { $number } の { $total }: { $start } から { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = 空行
list-line-shortened = { $text }…

words-show = 単語を表示する
words-hide = 単語を隠す
words-count = { $count }の言葉
words-line = { $text } ({ $start } – { $end })
words-announce = セリフ { $number }: { $words }
words-hidden = 隠された言葉
words-none = この行には言葉がありません。

frame-label = ビデオのフレーム
frame-label-state = { $label }: { $state }
frame-previous = 前のフレーム
frame-next = 次のフレーム
frame-position = フレーム { $number }、{ $time }
frame-playing = 再生中
frame-paused = { $time } で一時停止

timeline-label = 再生位置
timeline-position = { $position }/{ $duration }
timeline-position-only = 位置 { $position }

frame-describe = フレームを説明する
frame-description = { $time } のフレーム: { $description }
frame-no-vision = 視覚プロバイダーが設定されていません。
status-describing = フレームの説明をすると・・・

detail-selected-line = 選択中の行
detail-text-label = テキスト：
detail-text-help = 選択した行の字幕テキスト
detail-start-label = 開始：
detail-end-label = 終了：

mark-start = 現在位置で開始をマーク ( [ )
mark-start-help = 現在の再生位置で開始時刻をマーク
mark-end = 現在位置で終了をマーク ( ] )
mark-end-help = 現在の再生位置で終了時刻をマーク

play-pause = 再生 / 一時停止 (スペース)
play-pause-help = 再生または一時停止
playback-position = 再生位置

dialog-filter-media = メディアファイル
dialog-filter-subtitles = 字幕ファイル
dialog-filter-all = すべてのファイル
dialog-format = 形式
dialog-save-as = { $format } として保存

about = このアプリについて
about-window-title = Ultra Captions について
about-close = 「このアプリについて」を閉じる
close = 閉じる
about-created-by = 制作：Demir Ajvazi
about-version = バージョン 0.1（初期段階）
about-description = アクセシブルな字幕エディター：Whisper による自動文字起こしと、キーボードでのタイミング設定。アクセシブルプログラム Ultra シリーズのひとつです。
about-copyright = © 2026 Demir Ajvazi
about-license = ライセンス：GPL-3.0

language-announce = 言語：{ $language }
language-switch = インターフェースを { $language } に切り替える
status-label = 状態

support-title = このプロジェクトを支援する方法
support-open-kofi = Ko-fi を開く
support-open-sponsors = GitHub Sponsors を開く
support-copy-account = 銀行口座番号をコピー
support-intro = { $app } は無料で、これからも無料です。お役に立ち、開発を支援したいと思われたら、三つの方法があります。ご支援はこのアプリだけでなく、Ultra シリーズ全体に使われます。
support-kofi = 1. KO-FI でカード払い（アカウント不要 — いちばん簡単）
    https://ko-fi.com/ultracreativesuite
    「Ko-fi を開く」を押し、金額を入力し、「Donate」を押して、カード（Visa または Mastercard、クレジットまたはデビット）か PayPal で支払います。アカウントは必要ありません。
support-sponsors = 2. GITHUB SPONSORS（毎月または一度だけ）
    https://github.com/sponsors/demirajvazi10-max
    GitHub アカウントをお持ちの方（または作りたい方 — 無料です）向けです。通常のカードで支払え、PayPal は不要です。「GitHub Sponsors を開く」を押してサインインし、毎月の金額か一度だけの支払いを選び、カード情報を入力して確定します（銀行がアプリや SMS コードでの確認を求めることがあります）。毎月の支援は GitHub の設定（Settings > Billing and licensing）でいつでも停止できます。
support-bank = 3. セルビアからの銀行振込
    受取人：Demir Ajvazi
    口座：265-0000006185877-28
    銀行：Raiffeisen banka
    目的：Donation for Ultra apps
    国内振込用です。国際送金（SWIFT）は手数料が少額の寄付より高くつくことが多いので、国外からは Ko-fi のほうが適しています。
support-thanks = 無料でできる応援もあります：このアプリを他の人に紹介する、問題を報告する、GitHub でプロジェクトにスターを付ける。ありがとうございます！
status-account-copied = 口座番号をコピーしました：{ $account }

settings-title = AI プロバイダー
settings-base-url = ベース URL
settings-api-key = API キー
settings-test-connection = 接続をテスト
settings-testing = 接続をテストしています...
settings-test-done = 完了。
settings-test-failed = 失敗
settings-connection-ok = 接続に成功しました。利用可能なモデル: { $count }
settings-connection-error = エラー: { $reason }
settings-api-key-from-env = 環境変数 { $name } を使用しています
settings-api-key-save = システムのキーリングに保存
settings-api-key-forget = システムのキーリングから削除
settings-api-key-stored = システムのキーリングに保存しました
settings-model = モデル
settings-provider-local-whisper = ローカル Whisper（キー不要）
settings-save = 設定を保存
settings-hint = アドレスを空にするとローカル Whisper を使います。
status-settings-saved = 設定を保存しました。
status-line-count = { $count ->
    [one] { $count_text } 行の字幕
   *[other] { $count_text } 行の字幕
}
error-missing-key = リモートプロバイダーには API キーが必要です。
error-settings = 設定を保存できませんでした：{ $error }
error-no-media = メディアファイルが開かれていません。

media-info = { $file } のメディア情報
media-duration = 長さ：{ $duration }
media-no-duration = 長さ：不明
media-audio = 音声：{ $channels } チャンネル、{ $rate } Hz
media-no-audio = 音声トラックなし
media-has-video = 映像トラック：あり
media-no-video = 映像トラック：なし

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. プロバイダーを追加
settings-section-providers = 2. 設定済みのプロバイダー
settings-section-chains = 3. プロバイダーのチェーン
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = セクション: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = 利用可能
settings-add-pending = 必須項目を先に入力してください
# El selector de modelos y su estado.
settings-model-selector = Whisper モデル
settings-model-pending = { $name }: ダウンロード待ち
settings-model-downloading-name = { $name }: ダウンロード中... { $percent } %
settings-model-ready = { $name }: 使用可能
settings-model-delete = モデル { $name } を削除
settings-model-deleted = モデル { $name } を削除しました
settings-model-delete-failed = モデルを削除できませんでした: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper モデル






settings-providers = プロバイダー
settings-provider = プロバイダー
settings-identifier = 識別子
settings-name = 名前
settings-api-flavour = API の方言
settings-credential-kind = 認証情報の種類
settings-credential-env = 環境変数
settings-credential-keyring = システムのキーリング
settings-credential-none = なし(ローカルサービス)
settings-credential-name = 変数またはキーリングのエントリ名
settings-credential-missing = 認証情報の名前がありません。
settings-capabilities = 機能
settings-add-provider = プロバイダーを追加
settings-edit = 編集
settings-remove = 削除
settings-remove-confirm = プロバイダー { $name } を削除しますか
settings-cancel = キャンセル
settings-remove-yes = はい、削除します
settings-remove-no = いいえ
settings-move-up = 上へ移動
settings-move-down = 下へ移動
settings-add-to-chain = チェーンに追加
settings-no-chain = チェーンなし:まだ誰も提供していません
settings-ready = 準備完了
settings-unavailable = 利用不可:{ $reason }
settings-status = 設定の状態
settings-saved = 設定を保存しました。
settings-provider-saved = プロバイダーを保存しました。
settings-provider-removed = プロバイダーを削除しました。
settings-done = 完了。
# ── Componentes locales ────────────────────
settings-local-components = ローカルコンポーネント
settings-local-intro = このページの内容はすべてご自身のフォルダーにダウンロードされます。システムには何もインストールされません。
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = 音声と動画の処理には FFmpeg が必要です。これがないと、アプリは動画ファイルを文字起こしできません。
settings-ffmpeg-install = FFmpeg を確認またはインストール
settings-ffmpeg-installed = { $path } にインストール済み
settings-ffmpeg-missing = 見つかりません
settings-ffmpeg-downloading = ダウンロード中...
settings-ffmpeg-progress = ダウンロード中:{ $percent } %
settings-ffmpeg-unpacking = 展開中...
settings-whisper-engine = Whisper エンジン
settings-whisper-path = 実行ファイルのパス
settings-whisper-browse = 参照...
settings-whisper-help = エンジンは同梱されていません。お使いのディストリビューションのパッケージか whisper.cpp のリリースページからインストールし、ここで実行ファイルを選んでください。
settings-models = GGML モデル
settings-model-download = ダウンロード
settings-model-cached = キャッシュ済み
settings-model-downloading = ダウンロード中...
settings-discovery-started = モデルの機能を検出中...
settings-discovery-done = { $models }モデル、{ $confirmed }で動作確認済み。
settings-discovery-failed = プロバイダーは保存されましたが、その機能を検出できませんでした: { $reason }
settings-discovery-no-key = プロバイダーが保存されました。その機能を発見するための鍵はありません。
settings-chain-title = スキル別モデルチェーン
settings-chain-capability = スキル
settings-chain-capability-name = チェーンスキル
settings-chain-add = { $capability } チェーンにモデルを追加します
settings-chain-add-empty = このスキルのモデルは見つかりませんでした。 Ctrl+1 でプロバイダーを設定します。
settings-chain-empty = { $capability } チェーンにはまだモデルがありません。
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider } の { $model } を上に移動、{ $position } を優先
settings-chain-down = { $provider } の { $model } を下に移動、{ $position } を優先
settings-chain-remove = { $provider } の { $model } をチェーンから削除します
settings-chain-capability-changed = スキル：{ $capability }
settings-chain-model-added = { $model } が { $capability } チェーンに追加されました
settings-chain-model-removed = { $model } がチェーンから削除されました
settings-chain-default-model = デ
settings-provider-added-cleared = プロバイダー { $id } が追加されました。フォームがクリアされました。
settings-chain-list-name = { $capability } チェーン内のモデル
settings-chain-row-accessible = モデル { $model }、プロバイダー { $provider }、優先度 { $position }
settings-saved-reloaded = 保存されました。サービスはすでに新しい構成 (リビジョン { $revision }) を使用しています。
settings-saved-without-service = 保存されました。サービスは実行されていません。起動時にこの構成が使用されます。
settings-saved-not-applied = 保存されましたが、サービスはそれを適用しませんでした: { $reason }
settings-chain-add-complete = これを実行できる発見されたすべてのモデルはすでにチェーン内にあります。変更するには、1 つを削除します。
transcribe-dialog-title = メディアを文字に起こす
transcribe-dialog-language = 音声言語
transcribe-action = 転写する
cancel = キャンセル
settings-api-key-add = キーを追加
settings-api-key-manage = キーの管理
settings-api-key-create = 作成する
settings-api-key-replace = 交換する
settings-api-key-close = 近い
settings-api-key-dialog-title = APIキー
settings-api-key-target-env = 環境変数 { $name } が作成されます
settings-api-key-target-store = システム ストアに { $name } として保存されます。
settings-api-key-present = { $where } にはすでにキーがあります
settings-api-key-absent = { $where } にはキーがありません
settings-api-key-needs-name = 最初に資格情報に名前を付けます
settings-api-key-deleted = キーが削除されました
settings-api-key-restart = サービスが認識されるようにサービスを再起動します
settings-api-key-not-needed = このプロバイダーはキーを使用しません
