# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Malay (ms).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El malayo no marca el plural, así que las dos ramas dicen lo mismo; se conserva la estructura
# para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = Penyunting sari kata yang boleh diakses, menggabungkan transkripsi automatik dengan Whisper setempat dan penetapan masa melalui papan kekunci. Sebahagian daripada keluarga Ultra perisian boleh diakses.

status-ready = Sedia.
status-loaded = Dimuatkan: { $file }
status-mark-start = Permulaan ditanda pada { $time }.
status-mark-snapped = Potongan dipindahkan ke perkataan terdekat: { $time }
status-mark-snapped-start = Mula ditanda pada { $time } (tepi perkataan)
status-mark-snapped-end = Tamat ditanda pada { $time } (tepi perkataan)
status-word-no-fallback = Transkripsi peringkat perkataan tiada sandaran luaran. Jika Groq tidak tersedia, transkripsi tanpa masa perkataan akan digunakan.
status-mark-end = Penghujung ditanda pada { $time }.
status-transcribing = Mentranskripsi — ini boleh mengambil sedikit masa untuk fail yang lebih panjang...
status-transcription-failed = Transkripsi gagal: { $error }

status-transcription-done = { $count ->
    [one] Transkripsi selesai: { $count_text } baris. Semak masa dan laraskan jika perlu.
   *[other] Transkripsi selesai: { $count_text } baris. Semak masa dan laraskan jika perlu.
}

status-imported = { $count ->
    [one] { $count_text } baris diimport daripada { $file }.
   *[other] { $count_text } baris diimport daripada { $file }.
}

status-exported = { $count ->
    [one] { $count_text } baris dieksport ke { $file }.
   *[other] { $count_text } baris dieksport ke { $file }.
}

status-exported-without-words = Tanda peringkat perkataan tidak disimpan dalam format { $format }.



error-whisper-not-found = Whisper tidak ditemui. Pasang dengan: pip install openai-whisper (memerlukan Python + ffmpeg).
error-whisper-start = Tidak dapat memulakan proses Whisper.
error-whisper-no-output = Whisper selesai tetapi tidak menghasilkan fail .srt.
error-open-media = Tidak dapat membuka fail: { $error }

toolbar-open-media = Buka media...
toolbar-open-media-help = Buka fail media
toolbar-transcribe = Transkripsikan media
toolbar-transcribe-help = Transkripsikan fail media
toolbar-import-subtitles = Import sari kata
toolbar-import-subtitles-help = Import fail sari kata
toolbar-export-subtitles = Eksport sari kata
toolbar-export-subtitles-help = Eksport sari kata ke fail
toolbar-new-line = Baris baharu (Ctrl+N)
toolbar-new-line-help = Tambah baris sari kata baharu
toolbar-delete-line = Padam baris
toolbar-delete-line-help = Padam baris sari kata yang dipilih

list-captions = Baris sari kata
column-start = Mula
column-end = Tamat
column-text = Teks

caption-row-label = { $number } daripada { $total }: { $start } hingga { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Talian kosong
list-line-shortened = { $text }…

words-show = Tunjukkan perkataan
words-hide = Sembunyikan perkataan
words-count = { $count } perkataan
words-line = { $text } ({ $start }–{ $end })
words-announce = Perkataan baris { $number }: { $words }
words-hidden = Perkataan tersembunyi
words-none = Baris ini tidak mempunyai perkataan.

frame-label = Bingkai video
frame-label-state = { $label }: { $state }
frame-previous = Bingkai sebelumnya
frame-next = Bingkai seterusnya
frame-position = Bingkai { $number }, pada { $time }
frame-playing = Video sedang dimainkan
frame-paused = Video dijeda pada { $time }

timeline-label = Kedudukan main semula
timeline-position = { $position } daripada { $duration }
timeline-position-only = Kedudukan { $position }

frame-describe = Terangkan bingkai
frame-description = Bingkai pada { $time }: { $description }
frame-no-vision = Tiada pembekal penglihatan dikonfigurasikan.
status-describing = Menggambarkan bingkai...

detail-selected-line = Baris dipilih
detail-text-label = Teks:
detail-text-help = Teks sari kata bagi baris dipilih
detail-start-label = Mula:
detail-end-label = Tamat:

mark-start = Tanda permulaan pada kedudukan semasa ( [ )
mark-start-help = Tanda masa mula pada kedudukan main semasa
mark-end = Tanda penghujung pada kedudukan semasa ( ] )
mark-end-help = Tanda masa tamat pada kedudukan main semasa

play-pause = Main / Jeda (Ruang)
play-pause-help = Main atau jeda
playback-position = Kedudukan main

dialog-filter-media = Fail media
dialog-filter-subtitles = Fail sari kata
dialog-filter-all = Semua fail
dialog-format = Format
dialog-save-as = Simpan sebagai { $format }

about = Perihal
about-window-title = Perihal Ultra Captions
about-close = Tutup tetingkap Perihal
close = Tutup
about-created-by = Dicipta oleh Demir Ajvazi
about-version = Versi 0.1 (rangka awal)
about-description = Penyunting sari kata yang boleh diakses: transkripsi automatik dengan Whisper dan penetapan masa melalui papan kekunci. Sebahagian daripada keluarga Ultra program boleh diakses.
about-copyright = © 2026 Demir Ajvazi
about-license = Lesen: GPL-3.0

language-announce = Bahasa: { $language }
language-switch = Tukar antara muka kepada { $language }
status-label = Status

support-title = Cara menyokong projek ini
support-open-kofi = Buka Ko-fi
support-open-sponsors = Buka GitHub Sponsors
support-copy-account = Salin nombor akaun bank
support-intro = { $app } percuma dan akan kekal percuma. Jika ia membantu anda dan anda ingin menyokong pembangunannya, ada tiga cara. Sokongan anda pergi kepada seluruh keluarga Ultra, bukan hanya program ini.
support-kofi = 1. DENGAN KAD DI KO-FI (tiada akaun diperlukan — paling mudah)
    https://ko-fi.com/ultracreativesuite
    Tekan Buka Ko-fi, masukkan jumlah, tekan Donate dan bayar dengan kad anda (Visa atau Mastercard, kredit atau debit) atau melalui PayPal. Anda tidak perlu akaun.
support-sponsors = 2. GITHUB SPONSORS (bulanan atau sekali)
    https://github.com/sponsors/demirajvazi10-max
    Untuk mereka yang mempunyai akaun GitHub (atau ingin membuka — ia percuma). Bayaran dibuat dengan kad biasa, tanpa PayPal. Tekan Buka GitHub Sponsors, log masuk, pilih jumlah bulanan atau bayaran sekali, masukkan maklumat kad dan sahkan (bank anda mungkin meminta pengesahan dalam aplikasinya atau dengan kod SMS). Sokongan bulanan boleh dihentikan bila-bila masa dalam tetapan GitHub (Settings > Billing and licensing).
support-bank = 3. PINDAHAN BANK DARI SERBIA
    Penerima: Demir Ajvazi
    Akaun: 265-0000006185877-28
    Bank: Raiffeisen banka
    Tujuan: Donation for Ultra apps
    Untuk pindahan domestik; pindahan antarabangsa (SWIFT) selalunya lebih mahal dari segi caj daripada nilai sumbangan kecil, jadi dari luar negara Ko-fi lebih baik.
support-thanks = Anda juga boleh membantu secara percuma: beritahu orang lain tentang program ini, laporkan masalah atau beri bintang kepada projek di GitHub. Terima kasih!
status-account-copied = Nombor akaun disalin: { $account }

settings-title = Penyedia AI
settings-base-url = URL asas
settings-api-key = Kunci API
settings-test-connection = Uji sambungan
settings-testing = Menguji sambungan...
settings-test-done = Selesai
settings-test-failed = Gagal
settings-connection-ok = Sambungan berjaya. Model tersedia: { $count }
settings-connection-error = Ralat: { $reason }
settings-api-key-from-env = Menggunakan pemboleh ubah persekitaran { $name }
settings-api-key-save = Simpan dalam gelang kunci sistem
settings-api-key-forget = Buang dari gelang kunci sistem
settings-api-key-stored = Disimpan dalam gelang kunci sistem
settings-model = Model
settings-provider-local-whisper = Whisper setempat (tiada kunci diperlukan)
settings-save = Simpan tetapan
settings-hint = Biarkan alamat kosong untuk menggunakan Whisper setempat.
status-settings-saved = Tetapan disimpan.
status-line-count = { $count ->
    [one] { $count_text } baris sari kata
   *[other] { $count_text } baris sari kata
}
error-missing-key = Penyedia jauh memerlukan kunci API.
error-settings = Tidak dapat menyimpan tetapan: { $error }
error-no-media = Tiada fail media dibuka.

media-info = Maklumat media untuk { $file }
media-duration = Tempoh: { $duration }
media-no-duration = Tempoh: tidak diketahui
media-audio = Audio: { $channels } saluran pada { $rate } Hz
media-no-audio = Tiada trek audio
media-has-video = Trek video: ada
media-no-video = Trek video: tiada

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Tambah penyedia
settings-section-providers = 2. Penyedia yang dikonfigurasikan
settings-section-chains = 3. Rantaian penyedia
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Bahagian: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } daripada { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = tersedia
settings-add-pending = isi medan wajib dahulu
# El selector de modelos y su estado.
settings-model-selector = Model Whisper
settings-model-pending = { $name }: menunggu muat turun
settings-model-downloading-name = { $name }: memuat turun... { $percent } %
settings-model-ready = { $name }: sedia untuk digunakan
settings-model-delete = Buang model { $name }
settings-model-deleted = Model { $name } dibuang
settings-model-delete-failed = Model tidak dapat dibuang: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Model Whisper






settings-providers = Penyedia
settings-provider = Penyedia
settings-identifier = Pengecam
settings-name = Nama
settings-api-flavour = Dialek API
settings-credential-kind = Jenis kelayakan
settings-credential-env = Pemboleh ubah persekitaran
settings-credential-keyring = Gelang kunci sistem
settings-credential-none = Tiada (perkhidmatan setempat)
settings-credential-name = Nama pemboleh ubah atau entri gelang kunci
settings-credential-missing = Nama kelayakan tiada.
settings-capabilities = Keupayaan
settings-add-provider = Tambah penyedia
settings-edit = Sunting
settings-remove = Buang
settings-remove-confirm = Buang penyedia { $name }?
settings-cancel = Batal
settings-remove-yes = Ya, buang
settings-remove-no = Tidak
settings-move-up = Alih ke atas
settings-move-down = Alih ke bawah
settings-add-to-chain = Tambah pada rantaian
settings-no-chain = Tiada rantaian: belum ada yang melayaninya
settings-ready = Sedia
settings-unavailable = Tidak tersedia: { $reason }
settings-status = Status tetapan
settings-saved = Tetapan disimpan.
settings-provider-saved = Penyedia disimpan.
settings-provider-removed = Penyedia dibuang.
settings-done = Selesai.
# ── Componentes locales ────────────────────
settings-local-components = Komponen tempatan
settings-local-intro = Semua di halaman ini dimuat turun ke folder anda sendiri. Tiada apa-apa dipasang dalam sistem.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg diperlukan untuk memproses audio dan video. Tanpanya, aplikasi tidak boleh mentranskripsi fail video.
settings-ffmpeg-install = Periksa atau pasang FFmpeg
settings-ffmpeg-installed = Dipasang di { $path }
settings-ffmpeg-missing = Tidak ditemui
settings-ffmpeg-downloading = Memuat turun...
settings-ffmpeg-progress = Memuat turun: { $percent } %
settings-ffmpeg-unpacking = Membuka bungkusan...
settings-whisper-engine = Enjin Whisper
settings-whisper-path = Laluan ke fail boleh laksana
settings-whisper-browse = Layari...
settings-whisper-help = Enjin tidak disertakan. Pasang whisper.cpp daripada pakej edaran anda atau daripada halaman keluaranannya, kemudian pilih fail boleh laksana di sini.
settings-models = Model GGML
settings-model-download = Muat turun
settings-model-cached = Dalam cache
settings-model-downloading = Memuat turun...
settings-discovery-started = Menemui keupayaan model...
settings-discovery-done = Model { $models }, { $confirmed } dengan keupayaan yang disahkan.
settings-discovery-failed = Pembekal disimpan, tetapi keupayaannya tidak dapat ditemui: { $reason }
settings-discovery-no-key = Pembekal disimpan. Tiada kunci untuk mengetahui keupayaannya.
settings-chain-title = Model rantaian mengikut kemahiran
settings-chain-capability = Kemahiran
settings-chain-capability-name = Kemahiran rantai
settings-chain-add = Tambahkan model pada rantai { $capability }
settings-chain-add-empty = Tiada model ditemui untuk kemahiran ini. Konfigurasikan pembekal dalam Ctrl+1.
settings-chain-empty = Belum ada model dalam rantaian { $capability }.
settings-chain-row = { $model } — { $provider }
settings-chain-up = Alihkan { $model } daripada { $provider } ke atas, keutamaan { $position }
settings-chain-down = Alihkan { $model } daripada { $provider } ke bawah, keutamaan { $position }
settings-chain-remove = Keluarkan { $model } daripada { $provider } daripada rantai
settings-chain-capability-changed = Kemahiran: { $capability }
settings-chain-model-added = { $model } ditambahkan pada rantai { $capability }
settings-chain-model-removed = { $model } dikeluarkan daripada rantai
settings-chain-default-model = m
settings-provider-added-cleared = Penyedia { $id } ditambah. Borang dikosongkan.
settings-chain-list-name = Model dalam rantaian { $capability }.
settings-chain-row-accessible = Model { $model }, pembekal { $provider }, keutamaan { $position }
settings-saved-reloaded = Disimpan. Perkhidmatan ini sudah menggunakan konfigurasi baharu (semakan { $revision }).
settings-saved-without-service = Disimpan. Perkhidmatan tidak berjalan; ia akan menggunakan konfigurasi ini apabila ia bermula.
settings-saved-not-applied = Disimpan, tetapi perkhidmatan tidak menggunakannya: { $reason }
settings-chain-add-complete = Setiap model yang ditemui yang boleh melakukan ini sudah ada dalam rantaian. Keluarkan satu untuk menukarnya.
transcribe-dialog-title = Transkripsikan media
transcribe-dialog-language = Bahasa audio
transcribe-action = Transkripsikan
cancel = Batal
settings-api-key-add = Tambah kunci
settings-api-key-manage = Urus kunci
settings-api-key-create = Buat
settings-api-key-replace = Gantikan
settings-api-key-close = tutup
settings-api-key-dialog-title = kunci API
settings-api-key-target-env = Pembolehubah persekitaran { $name } akan dibuat
settings-api-key-target-store = Ia akan disimpan dalam stor sistem sebagai { $name }
settings-api-key-present = Sudah ada kunci dalam { $where }
settings-api-key-absent = Tiada kunci dalam { $where }
settings-api-key-needs-name = Beri kelayakan nama dahulu
settings-api-key-deleted = Kunci dipadamkan
settings-api-key-restart = Mulakan semula perkhidmatan supaya ia melihatnya
settings-api-key-not-needed = Pembekal ini tidak menggunakan kunci
