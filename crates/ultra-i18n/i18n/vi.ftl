# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Vietnamese (vi).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El vietnamita no marca el plural en el sustantivo, así que las dos ramas dicen lo mismo; se
# conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = Trình biên tập phụ đề dễ tiếp cận, kết hợp phiên âm tự động bằng Whisper cục bộ với việc đặt thời gian bằng bàn phím. Thuộc bộ Ultra các phần mềm dễ tiếp cận.

status-ready = Sẵn sàng.
status-loaded = Đã tải: { $file }
status-mark-start = Đã đánh dấu bắt đầu tại { $time }.
status-mark-snapped = Điểm cắt đã chuyển đến từ gần nhất: { $time }
status-mark-snapped-start = Bắt đầu đánh dấu tại { $time } (cạnh từ)
status-mark-snapped-end = Đánh dấu kết thúc tại { $time } (cạnh từ)
status-word-no-fallback = Bản chép lời theo từng từ không có phương án dự phòng bên ngoài. Nếu Groq không khả dụng, bản chép lời sẽ không có mốc thời gian từng từ.
status-mark-end = Đã đánh dấu kết thúc tại { $time }.
status-transcribing = Phiên âm — quá trình này có thể mất chút thời gian đối với các tệp dài hơn...
status-transcription-failed = Phiên âm thất bại: { $error }

status-transcription-done = { $count ->
    [one] Phiên âm hoàn tất: { $count_text } dòng. Hãy kiểm tra và chỉnh lại thời gian nếu cần.
   *[other] Phiên âm hoàn tất: { $count_text } dòng. Hãy kiểm tra và chỉnh lại thời gian nếu cần.
}

status-imported = { $count ->
    [one] Đã nhập { $count_text } dòng từ { $file }.
   *[other] Đã nhập { $count_text } dòng từ { $file }.
}

status-exported = { $count ->
    [one] Đã xuất { $count_text } dòng ra { $file }.
   *[other] Đã xuất { $count_text } dòng ra { $file }.
}

status-exported-without-words = Dấu cấp độ từ không được lưu ở định dạng { $format }.



error-whisper-not-found = Không tìm thấy Whisper. Cài bằng: pip install openai-whisper (cần Python + ffmpeg).
error-whisper-start = Không khởi động được tiến trình Whisper.
error-whisper-no-output = Whisper đã kết thúc nhưng không tạo tệp .srt nào.
error-open-media = Không mở được tệp: { $error }

toolbar-open-media = Mở phương tiện...
toolbar-open-media-help = Mở tệp phương tiện
toolbar-transcribe = Phiên âm phương tiện
toolbar-transcribe-help = Phiên âm tập tin phương tiện
toolbar-import-subtitles = Nhập phụ đề
toolbar-import-subtitles-help = Nhập tệp phụ đề
toolbar-export-subtitles = Xuất phụ đề
toolbar-export-subtitles-help = Xuất phụ đề sang tập tin
toolbar-new-line = Dòng mới (Ctrl+N)
toolbar-new-line-help = Thêm dòng phụ đề mới
toolbar-delete-line = Xóa dòng
toolbar-delete-line-help = Xóa dòng phụ đề đã chọn

list-captions = Các dòng phụ đề
column-start = Bắt đầu
column-end = Kết thúc
column-text = Văn bản

caption-row-label = { $number } của { $total }: { $start } đến { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Dòng trống
list-line-shortened = { $text }…

words-show = Hiển thị từ
words-hide = Ẩn từ
words-count = Từ { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Lời của dòng { $number }: { $words }
words-hidden = Từ ẩn
words-none = Dòng này không có từ nào.

frame-label = Khung hình video
frame-label-state = { $label }: { $state }
frame-previous = Khung hình trước
frame-next = Khung hình sau
frame-position = Khung hình { $number }, lúc { $time }
frame-playing = Video đang phát
frame-paused = Video bị tạm dừng tại { $time }

timeline-label = Vị trí phát lại
timeline-position = { $position } của { $duration }
timeline-position-only = Vị trí { $position }

frame-describe = Mô tả khung hình
frame-description = Khung hình tại { $time }: { $description }
frame-no-vision = Chưa cấu hình nhà cung cấp thị giác.
status-describing = Mô tả khung...

detail-selected-line = Dòng đã chọn
detail-text-label = Văn bản:
detail-text-help = Văn bản phụ đề của dòng đã chọn
detail-start-label = Bắt đầu:
detail-end-label = Kết thúc:

mark-start = Đánh dấu bắt đầu tại vị trí hiện tại ( [ )
mark-start-help = Đánh dấu thời gian bắt đầu tại vị trí phát hiện tại
mark-end = Đánh dấu kết thúc tại vị trí hiện tại ( ] )
mark-end-help = Đánh dấu thời gian kết thúc tại vị trí phát hiện tại

play-pause = Phát / Tạm dừng (Dấu cách)
play-pause-help = Phát hoặc tạm dừng
playback-position = Vị trí phát

dialog-filter-media = Tệp phương tiện
dialog-filter-subtitles = Tệp phụ đề
dialog-filter-all = Tất cả tệp
dialog-format = Định dạng
dialog-save-as = Lưu dưới dạng { $format }

about = Giới thiệu
about-window-title = Giới thiệu về Ultra Captions
about-close = Đóng cửa sổ giới thiệu
close = Đóng
about-created-by = Tạo bởi Demir Ajvazi
about-version = Phiên bản 0.1 (bản khung ban đầu)
about-description = Trình biên tập phụ đề dễ tiếp cận: phiên âm tự động bằng Whisper và đặt thời gian bằng bàn phím. Thuộc bộ Ultra các phần mềm dễ tiếp cận.
about-copyright = © 2026 Demir Ajvazi
about-license = Giấy phép: GPL-3.0

language-announce = Ngôn ngữ: { $language }
language-switch = Chuyển giao diện sang { $language }
status-label = Trạng thái

support-title = Cách ủng hộ dự án này
support-open-kofi = Mở Ko-fi
support-open-sponsors = Mở GitHub Sponsors
support-copy-account = Sao chép số tài khoản ngân hàng
support-intro = { $app } miễn phí và sẽ luôn miễn phí. Nếu nó giúp ích cho bạn và bạn muốn ủng hộ việc phát triển, có ba cách. Sự ủng hộ của bạn dành cho cả bộ Ultra, không chỉ riêng chương trình này.
support-kofi = 1. BẰNG THẺ TRÊN KO-FI (không cần tài khoản — dễ nhất)
    https://ko-fi.com/ultracreativesuite
    Nhấn Mở Ko-fi, nhập số tiền, nhấn Donate và thanh toán bằng thẻ (Visa hoặc Mastercard, tín dụng hoặc ghi nợ) hay PayPal. Bạn không cần tài khoản.
support-sponsors = 2. GITHUB SPONSORS (hàng tháng hoặc một lần)
    https://github.com/sponsors/demirajvazi10-max
    Dành cho những ai có tài khoản GitHub (hoặc muốn tạo — miễn phí). Thanh toán bằng thẻ thường, không cần PayPal. Nhấn Mở GitHub Sponsors, đăng nhập, chọn số tiền hàng tháng hoặc thanh toán một lần, nhập thông tin thẻ và xác nhận (ngân hàng có thể yêu cầu xác nhận trong ứng dụng hoặc bằng mã SMS). Có thể dừng ủng hộ hàng tháng bất cứ lúc nào trong cài đặt GitHub (Settings > Billing and licensing).
support-bank = 3. CHUYỂN KHOẢN NGÂN HÀNG TỪ SERBIA
    Người nhận: Demir Ajvazi
    Tài khoản: 265-0000006185877-28
    Ngân hàng: Raiffeisen banka
    Nội dung: Donation for Ultra apps
    Dành cho chuyển khoản trong nước; chuyển khoản quốc tế (SWIFT) thường tốn phí nhiều hơn giá trị một khoản ủng hộ nhỏ, nên từ nước ngoài Ko-fi là lựa chọn tốt hơn.
support-thanks = Bạn cũng có thể giúp miễn phí: giới thiệu chương trình với người khác, báo lỗi hoặc gắn sao cho dự án trên GitHub. Cảm ơn bạn!
status-account-copied = Đã sao chép số tài khoản: { $account }

settings-title = Nhà cung cấp AI
settings-base-url = URL cơ sở
settings-api-key = Khóa API
settings-test-connection = Kiểm tra kết nối
settings-testing = Đang kiểm tra kết nối...
settings-test-done = Hoàn tất
settings-test-failed = Thất bại
settings-connection-ok = Kết nối thành công. Mô hình khả dụng: { $count }
settings-connection-error = Lỗi: { $reason }
settings-api-key-from-env = Đang dùng biến môi trường { $name }
settings-api-key-save = Lưu vào chuỗi khóa hệ thống
settings-api-key-forget = Xóa khỏi chuỗi khóa hệ thống
settings-api-key-stored = Đã lưu vào chuỗi khóa hệ thống
settings-model = Mô hình
settings-provider-local-whisper = Whisper cục bộ (không cần khóa)
settings-save = Lưu cài đặt
settings-hint = Để trống địa chỉ để dùng Whisper cục bộ.
status-settings-saved = Đã lưu cài đặt.
status-line-count = { $count ->
    [one] { $count_text } dòng phụ đề
   *[other] { $count_text } dòng phụ đề
}
error-missing-key = Nhà cung cấp từ xa cần khóa API.
error-settings = Không lưu được cài đặt: { $error }
error-no-media = Không có tệp phương tiện nào đang mở.

media-info = Thông tin phương tiện của { $file }
media-duration = Thời lượng: { $duration }
media-no-duration = Thời lượng: không rõ
media-audio = Âm thanh: { $channels } kênh, { $rate } Hz
media-no-audio = Không có kênh âm thanh
media-has-video = Kênh hình: có
media-no-video = Kênh hình: không

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Thêm nhà cung cấp
settings-section-providers = 2. Nhà cung cấp đã cấu hình
settings-section-chains = 3. Chuỗi nhà cung cấp
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Phần: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } trên { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = khả dụng
settings-add-pending = hãy điền các trường bắt buộc trước
# El selector de modelos y su estado.
settings-model-selector = Mô hình Whisper
settings-model-pending = { $name }: đang chờ tải về
settings-model-downloading-name = { $name }: đang tải... { $percent } %
settings-model-ready = { $name }: sẵn sàng sử dụng
settings-model-delete = Xóa mô hình { $name }
settings-model-deleted = Đã xóa mô hình { $name }
settings-model-delete-failed = Không thể xóa mô hình: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Mô hình Whisper






settings-providers = Nhà cung cấp
settings-provider = Nhà cung cấp
settings-identifier = Mã định danh
settings-name = Tên
settings-api-flavour = Phương ngữ API
settings-credential-kind = Loại thông tin xác thực
settings-credential-env = Biến môi trường
settings-credential-keyring = Chuỗi khóa hệ thống
settings-credential-none = Không có (dịch vụ cục bộ)
settings-credential-name = Tên của biến hoặc mục trong chuỗi khóa
settings-credential-missing = Thiếu tên thông tin xác thực.
settings-capabilities = Khả năng
settings-add-provider = Thêm nhà cung cấp
settings-edit = Sửa
settings-remove = Xóa
settings-remove-confirm = Xóa nhà cung cấp { $name }?
settings-cancel = Hủy
settings-remove-yes = Có, xóa
settings-remove-no = Không
settings-move-up = Di chuyển lên
settings-move-down = Di chuyển xuống
settings-add-to-chain = Thêm vào chuỗi
settings-no-chain = Chưa có chuỗi: chưa ai phục vụ nó
settings-ready = Sẵn sàng
settings-unavailable = Không khả dụng: { $reason }
settings-status = Trạng thái cài đặt
settings-saved = Đã lưu cài đặt.
settings-provider-saved = Đã lưu nhà cung cấp.
settings-provider-removed = Đã xóa nhà cung cấp.
settings-done = Xong.
# ── Componentes locales ────────────────────
settings-local-components = Thành phần cục bộ
settings-local-intro = Mọi thứ trên trang này được tải về thư mục của riêng bạn. Không có gì được cài vào hệ thống.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Cần FFmpeg để xử lý âm thanh và video. Không có nó, ứng dụng không thể ghi lại lời từ tệp video.
settings-ffmpeg-install = Kiểm tra hoặc cài FFmpeg
settings-ffmpeg-installed = Đã cài tại { $path }
settings-ffmpeg-missing = Không tìm thấy
settings-ffmpeg-downloading = Đang tải...
settings-ffmpeg-progress = Đang tải: { $percent } %
settings-ffmpeg-unpacking = Đang giải nén...
settings-whisper-engine = Bộ máy Whisper
settings-whisper-path = Đường dẫn tới tệp thực thi
settings-whisper-browse = Duyệt...
settings-whisper-help = Bộ máy không được kèm theo. Hãy cài whisper.cpp từ gói của bản phân phối bạn dùng hoặc từ trang phát hành của nó, rồi chọn tệp thực thi tại đây.
settings-models = Mô hình GGML
settings-model-download = Tải về
settings-model-cached = Trong bộ nhớ đệm
settings-model-downloading = Đang tải...
settings-discovery-started = Khám phá khả năng của mô hình...
settings-discovery-done = Các mẫu { $models }, { $confirmed } với khả năng đã được xác nhận.
settings-discovery-failed = Đã lưu nhà cung cấp nhưng không thể phát hiện ra khả năng của nó: { $reason }
settings-discovery-no-key = Đã lưu nhà cung cấp. Không có chìa khóa để khám phá khả năng của nó.
settings-chain-title = Chuỗi mô hình theo kỹ năng
settings-chain-capability = Kỹ năng
settings-chain-capability-name = Kỹ năng dây chuyền
settings-chain-add = Thêm mô hình vào chuỗi { $capability }
settings-chain-add-empty = Không có mô hình nào được phát hiện cho kỹ năng này. Định cấu hình nhà cung cấp trong Ctrl+1.
settings-chain-empty = Chưa có mô hình nào trong chuỗi { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Di chuyển { $model } của { $provider } lên, ưu tiên { $position }
settings-chain-down = Di chuyển { $model } của { $provider } xuống, ưu tiên { $position }
settings-chain-remove = Xóa { $model } của { $provider } khỏi chuỗi
settings-chain-capability-changed = Kỹ năng: { $capability }
settings-chain-model-added = { $model } được thêm vào chuỗi { $capability }
settings-chain-model-removed = { $model } bị xóa khỏi chuỗi
settings-chain-default-model = m
settings-provider-added-cleared = Đã thêm nhà cung cấp { $id }. Đã xóa biểu mẫu.
settings-chain-list-name = Các mô hình trong chuỗi { $capability }
settings-chain-row-accessible = Mô hình { $model }, nhà cung cấp { $provider }, mức độ ưu tiên { $position }
settings-saved-reloaded = Đã lưu. Dịch vụ này đã sử dụng cấu hình mới (bản sửa đổi { $revision }).
settings-saved-without-service = Đã lưu. Dịch vụ không chạy; nó sẽ sử dụng cấu hình này khi khởi động.
settings-saved-not-applied = Đã lưu nhưng dịch vụ không áp dụng: { $reason }
settings-chain-add-complete = Mọi mô hình được phát hiện có thể làm được điều này đều đã có trong chuỗi. Loại bỏ một để thay đổi nó.
transcribe-dialog-title = Ghi lại phương tiện truyền thông
transcribe-dialog-language = Ngôn ngữ âm thanh
transcribe-action = Phiên âm
cancel = Hủy bỏ
settings-api-key-add = Add key
settings-api-key-manage = Manage key
settings-api-key-create = Create
settings-api-key-replace = Replace
settings-api-key-close = Close
settings-api-key-dialog-title = API key
settings-api-key-target-env = The environment variable { $name } will be created
settings-api-key-target-store = It will be saved in the system store as { $name }
settings-api-key-present = There is already a key in { $where }
settings-api-key-absent = There is no key in { $where }
settings-api-key-needs-name = Give the credential a name first
settings-api-key-deleted = Key deleted
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = Nhà cung cấp này không sử dụng khóa
