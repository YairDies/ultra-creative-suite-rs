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
status-mark-end = Đã đánh dấu kết thúc tại { $time }.
status-transcribing = Đang phiên âm bằng Whisper — với tệp dài có thể mất một lúc…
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

error-whisper-not-found = Không tìm thấy Whisper. Cài bằng: pip install openai-whisper (cần Python + ffmpeg).
error-whisper-start = Không khởi động được tiến trình Whisper.
error-whisper-no-output = Whisper đã kết thúc nhưng không tạo tệp .srt nào.
error-open-media = Không mở được tệp: { $error }

toolbar-open-media = Mở phương tiện...
toolbar-open-media-help = Mở tệp phương tiện
toolbar-transcribe = Phiên âm bằng Whisper
toolbar-transcribe-help = Phiên âm phương tiện bằng Whisper
toolbar-import-srt = Nhập .srt
toolbar-import-srt-help = Nhập tệp SRT
toolbar-export-srt = Xuất .srt
toolbar-export-srt-help = Xuất tệp SRT
toolbar-new-line = Dòng mới (Ctrl+N)
toolbar-new-line-help = Thêm dòng phụ đề mới
toolbar-delete-line = Xóa dòng
toolbar-delete-line-help = Xóa dòng phụ đề đã chọn

list-captions = Các dòng phụ đề
column-start = Bắt đầu
column-end = Kết thúc
column-text = Văn bản

caption-row-label = Từ { $start } đến { $end }: { $text }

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
dialog-filter-srt = Phụ đề SubRip
dialog-filter-all = Tất cả tệp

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