# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Indonesian (id).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El indonesio no marca el plural en el sustantivo, así que las dos ramas dicen lo mismo; se
# conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = Editor subtitle yang aksesibel, yang menggabungkan transkripsi otomatis dengan Whisper lokal dan pengaturan waktu lewat keyboard. Bagian dari keluarga Ultra, perangkat lunak yang aksesibel.

status-ready = Siap.
status-loaded = Dimuat: { $file }
status-mark-start = Awal ditandai pada { $time }.
status-mark-snapped = Potongan dipindahkan ke kata terdekat: { $time }
status-mark-snapped-start = Mulai ditandai di { $time } (tepi kata)
status-mark-snapped-end = Akhir ditandai di { $time } (tepi kata)
status-word-no-fallback = Transkripsi tingkat kata tidak punya cadangan eksternal. Jika Groq tidak tersedia, transkripsi dilakukan tanpa waktu kata.
status-mark-end = Akhir ditandai pada { $time }.
status-transcribing = Mentranskripsikan — ini mungkin memakan waktu cukup lama untuk file yang lebih panjang...
status-transcription-failed = Transkripsi gagal: { $error }

status-transcription-done = { $count ->
    [one] Transkripsi selesai: { $count_text } baris. Periksa dan sesuaikan waktunya bila perlu.
   *[other] Transkripsi selesai: { $count_text } baris. Periksa dan sesuaikan waktunya bila perlu.
}

status-imported = { $count ->
    [one] { $count_text } baris diimpor dari { $file }.
   *[other] { $count_text } baris diimpor dari { $file }.
}

status-exported = { $count ->
    [one] { $count_text } baris diekspor ke { $file }.
   *[other] { $count_text } baris diekspor ke { $file }.
}

status-exported-without-words = Nilai tingkat kata tidak disimpan dalam format { $format }.



error-whisper-not-found = Whisper tidak ditemukan. Pasang dengan: pip install openai-whisper (perlu Python + ffmpeg).
error-whisper-start = Tidak dapat memulai proses Whisper.
error-whisper-no-output = Whisper selesai tetapi tidak menghasilkan berkas .srt.
error-open-media = Tidak dapat membuka berkas: { $error }

toolbar-open-media = Buka media...
toolbar-open-media-help = Buka berkas media
toolbar-transcribe = Transkrip media
toolbar-transcribe-help = Transkripsikan file media
toolbar-import-subtitles = Impor subtitle
toolbar-import-subtitles-help = Impor file subtitle
toolbar-export-subtitles = Ekspor subtitle
toolbar-export-subtitles-help = Ekspor subtitle ke file
toolbar-new-line = Baris baru (Ctrl+N)
toolbar-new-line-help = Tambahkan baris subtitle baru
toolbar-delete-line = Hapus baris
toolbar-delete-line-help = Hapus baris subtitle yang dipilih

list-captions = Baris subtitle
column-start = Awal
column-end = Akhir
column-text = Teks

caption-row-label = { $number } dari { $total }: { $start } hingga { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Garis kosong
list-line-shortened = { $text }…

words-show = Tunjukkan kata-kata
words-hide = Sembunyikan kata-kata
words-count = kata-kata { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = Kata-kata baris { $number }: { $words }
words-hidden = Kata-kata disembunyikan
words-none = Baris ini tidak memiliki kata-kata.

frame-label = Bingkai video
frame-label-state = { $label }: { $state }
frame-previous = Bingkai sebelumnya
frame-next = Bingkai berikutnya
frame-position = Bingkai { $number }, pada { $time }
frame-playing = Video sedang diputar
frame-paused = Video dijeda di { $time }

timeline-label = Posisi pemutaran
timeline-position = { $position } dari { $duration }
timeline-position-only = Posisi { $position }

frame-describe = Jelaskan bingkai
frame-description = Bingkai pada { $time }: { $description }
frame-no-vision = Tidak ada penyedia visi yang dikonfigurasi.
status-describing = Menjelaskan bingkai...

detail-selected-line = Baris terpilih
detail-text-label = Teks:
detail-text-help = Teks subtitle untuk baris terpilih
detail-start-label = Awal:
detail-end-label = Akhir:

mark-start = Tandai awal di posisi saat ini ( [ )
mark-start-help = Tandai waktu awal pada posisi pemutaran saat ini
mark-end = Tandai akhir di posisi saat ini ( ] )
mark-end-help = Tandai waktu akhir pada posisi pemutaran saat ini

play-pause = Putar / Jeda (Spasi)
play-pause-help = Putar atau jeda pemutaran
playback-position = Posisi pemutaran

dialog-filter-media = Berkas media
dialog-filter-subtitles = File subjudul
dialog-filter-all = Semua berkas
dialog-format = Format
dialog-save-as = Simpan sebagai { $format }

about = Tentang
about-window-title = Tentang Ultra Captions
about-close = Tutup jendela tentang
close = Tutup
about-created-by = Dibuat oleh Demir Ajvazi
about-version = Versi 0.1 (kerangka awal)
about-description = Editor subtitle yang aksesibel: transkripsi otomatis dengan Whisper dan pengaturan waktu lewat keyboard. Bagian dari keluarga Ultra, program yang aksesibel.
about-copyright = © 2026 Demir Ajvazi
about-license = Lisensi: GPL-3.0

language-announce = Bahasa: { $language }
language-switch = Ubah antarmuka ke { $language }
status-label = Status

support-title = Cara mendukung proyek ini
support-open-kofi = Buka Ko-fi
support-open-sponsors = Buka GitHub Sponsors
support-copy-account = Salin nomor rekening bank
support-intro = { $app } gratis dan akan tetap gratis. Jika ini membantu Anda dan Anda ingin mendukung pengembangannya, ada tiga cara. Dukungan Anda untuk seluruh keluarga Ultra, bukan hanya program ini.
support-kofi = 1. DENGAN KARTU DI KO-FI (tanpa akun — paling mudah)
    https://ko-fi.com/ultracreativesuite
    Tekan Buka Ko-fi, masukkan jumlah, tekan Donate, lalu bayar dengan kartu (Visa atau Mastercard, kredit atau debit) atau PayPal. Anda tidak perlu akun.
support-sponsors = 2. GITHUB SPONSORS (bulanan atau sekali)
    https://github.com/sponsors/demirajvazi10-max
    Untuk yang punya akun GitHub (atau ingin membuatnya — gratis). Pembayaran dengan kartu biasa, tanpa PayPal. Tekan Buka GitHub Sponsors, masuk, pilih jumlah bulanan atau pembayaran sekali, masukkan data kartu lalu konfirmasi (bank mungkin meminta konfirmasi di aplikasinya atau lewat kode SMS). Dukungan bulanan bisa dihentikan kapan saja di pengaturan GitHub (Settings > Billing and licensing).
support-bank = 3. TRANSFER BANK DARI SERBIA
    Penerima: Demir Ajvazi
    Rekening: 265-0000006185877-28
    Bank: Raiffeisen banka
    Keperluan: Donation for Ultra apps
    Untuk transfer dalam negeri; transfer internasional (SWIFT) biasanya lebih besar biayanya daripada nilainya donasi kecil, jadi dari luar negeri Ko-fi lebih baik.
support-thanks = Anda juga bisa membantu gratis: ceritakan program ini kepada orang lain, laporkan masalah, atau beri bintang pada proyek di GitHub. Terima kasih!
status-account-copied = Nomor rekening disalin: { $account }

settings-title = Penyedia AI
settings-base-url = URL dasar
settings-api-key = Kunci API
settings-test-connection = Uji koneksi
settings-testing = Menguji koneksi...
settings-test-done = Selesai
settings-test-failed = Gagal
settings-connection-ok = Koneksi berhasil. Model tersedia: { $count }
settings-connection-error = Galat: { $reason }
settings-api-key-from-env = Memakai variabel lingkungan { $name }
settings-api-key-save = Simpan di ring kunci sistem
settings-api-key-forget = Hapus dari ring kunci sistem
settings-api-key-stored = Tersimpan di ring kunci sistem
settings-model = Model
settings-provider-local-whisper = Whisper lokal (tanpa kunci)
settings-save = Simpan pengaturan
settings-hint = Kosongkan alamat untuk memakai Whisper lokal.
status-settings-saved = Pengaturan disimpan.
status-line-count = { $count ->
    [one] { $count_text } baris subtitle
   *[other] { $count_text } baris subtitle
}
error-missing-key = Penyedia jarak jauh memerlukan kunci API.
error-settings = Tidak dapat menyimpan pengaturan: { $error }
error-no-media = Tidak ada berkas media yang terbuka.

media-info = Informasi media untuk { $file }
media-duration = Durasi: { $duration }
media-no-duration = Durasi: tidak diketahui
media-audio = Audio: { $channels } kanal pada { $rate } Hz
media-no-audio = Tidak ada trek audio
media-has-video = Trek video: ada
media-no-video = Trek video: tidak ada

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Tambah penyedia
settings-section-providers = 2. Penyedia terkonfigurasi
settings-section-chains = 3. Rantai penyedia
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Bagian: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } dari { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = tersedia
settings-add-pending = isi dulu kolom wajib
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: menunggu unduhan
settings-model-downloading-name = { $name }: mengunduh... { $percent } %
settings-model-ready = { $name }: siap digunakan
settings-model-delete = Hapus model { $name }
settings-model-deleted = Model { $name } dihapus
settings-model-delete-failed = Model tidak dapat dihapus: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Model Whisper






settings-providers = Penyedia
settings-provider = Penyedia
settings-identifier = Pengenal
settings-name = Nama
settings-api-flavour = Dialek API
settings-credential-kind = Jenis kredensial
settings-credential-env = Variabel lingkungan
settings-credential-keyring = Ring kunci sistem
settings-credential-none = Tidak ada (layanan lokal)
settings-credential-name = Nama variabel atau entri ring kunci
settings-credential-missing = Nama kredensial belum diisi.
settings-capabilities = Kemampuan
settings-add-provider = Tambah penyedia
settings-edit = Ubah
settings-remove = Hapus
settings-remove-confirm = Hapus penyedia { $name }?
settings-cancel = Batal
settings-remove-yes = Ya, hapus
settings-remove-no = Tidak
settings-move-up = Pindah ke atas
settings-move-down = Pindah ke bawah
settings-add-to-chain = Tambahkan ke rantai
settings-no-chain = Tidak ada rantai: belum ada yang melayaninya
settings-ready = Siap
settings-unavailable = Tidak tersedia: { $reason }
settings-status = Status pengaturan
settings-saved = Pengaturan disimpan.
settings-provider-saved = Penyedia disimpan.
settings-provider-removed = Penyedia dihapus.
settings-done = Selesai.
# ── Componentes locales ────────────────────
settings-local-components = Komponen lokal
settings-local-intro = Semua yang ada di halaman ini diunduh ke folder Anda sendiri. Tidak ada yang dipasang di sistem.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg diperlukan untuk memproses audio dan video. Tanpanya, aplikasi tidak dapat mentranskripsikan berkas video.
settings-ffmpeg-install = Periksa atau pasang FFmpeg
settings-ffmpeg-installed = Terpasang di { $path }
settings-ffmpeg-missing = Tidak ditemukan
settings-ffmpeg-downloading = Mengunduh...
settings-ffmpeg-progress = Mengunduh: { $percent } %
settings-ffmpeg-unpacking = Mengekstrak...
settings-whisper-engine = Mesin Whisper
settings-whisper-path = Jalur ke berkas yang dapat dijalankan
settings-whisper-browse = Telusuri...
settings-whisper-help = Mesinnya tidak disertakan. Pasang whisper.cpp dari paket distribusi Anda atau dari halaman rilisnya, lalu pilih berkas yang dapat dijalankan di sini.
settings-models = Model GGML
settings-model-download = Unduh
settings-model-cached = Di cache
settings-model-downloading = Mengunduh...
settings-discovery-started = Menemukan kemampuan model...
settings-discovery-done = Model { $models }, { $confirmed } dengan kemampuan yang dikonfirmasi.
settings-discovery-failed = Penyedia disimpan, tetapi kemampuannya tidak dapat ditemukan: { $reason }
settings-discovery-no-key = Penyedia disimpan. Tidak ada kunci untuk mengetahui kemampuannya.
settings-chain-title = Modelkan rantai berdasarkan keterampilan
settings-chain-capability = Keahlian
settings-chain-capability-name = Keterampilan rantai
settings-chain-add = Tambahkan model ke rantai { $capability }
settings-chain-add-empty = Tidak ada model yang ditemukan untuk keterampilan ini. Konfigurasikan penyedia di Ctrl+1.
settings-chain-empty = Belum ada model di rantai { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Pindahkan { $model } dari { $provider } ke atas, prioritas { $position }
settings-chain-down = Pindahkan { $model } dari { $provider } ke bawah, prioritas { $position }
settings-chain-remove = Hapus { $model } dari { $provider } dari rantai
settings-chain-capability-changed = Keahlian: { $capability }
settings-chain-model-added = { $model } ditambahkan ke rantai { $capability }
settings-chain-model-removed = { $model } dilepas dari rantai
settings-chain-default-model = m
settings-provider-added-cleared = Penyedia { $id } ditambahkan. Formulir dibersihkan.
settings-chain-list-name = Model dalam rantai { $capability }.
settings-chain-row-accessible = Model { $model }, penyedia { $provider }, prioritas { $position }
settings-saved-reloaded = Disimpan. Layanan sudah menggunakan konfigurasi baru (revisi { $revision }).
settings-saved-without-service = Disimpan. Layanan tidak berjalan; itu akan menggunakan konfigurasi ini ketika dimulai.
settings-saved-not-applied = Disimpan, tetapi layanan tidak menerapkannya: { $reason }
settings-chain-add-complete = Setiap model yang ditemukan dan dapat melakukan hal ini sudah ada dalam rantai. Hapus satu untuk mengubahnya.
transcribe-dialog-title = Transkripsikan media
transcribe-dialog-language = bahasa audio
transcribe-action = Menuliskan
cancel = Membatalkan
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
settings-api-key-restart = Mulai ulang layanan sehingga ia dapat melihatnya
settings-api-key-not-needed = Penyedia ini tidak menggunakan kunci
