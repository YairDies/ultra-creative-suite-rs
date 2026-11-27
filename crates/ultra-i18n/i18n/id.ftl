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
status-mark-end = Akhir ditandai pada { $time }.
status-transcribing = Mentranskripsi dengan Whisper — untuk berkas panjang ini bisa memakan waktu…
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

error-whisper-not-found = Whisper tidak ditemukan. Pasang dengan: pip install openai-whisper (perlu Python + ffmpeg).
error-whisper-start = Tidak dapat memulai proses Whisper.
error-whisper-no-output = Whisper selesai tetapi tidak menghasilkan berkas .srt.
error-open-media = Tidak dapat membuka berkas: { $error }

toolbar-open-media = Buka media...
toolbar-open-media-help = Buka berkas media
toolbar-transcribe = Transkripsi dengan Whisper
toolbar-transcribe-help = Transkripsi media dengan Whisper
toolbar-import-srt = Impor .srt
toolbar-import-srt-help = Impor berkas SRT
toolbar-export-srt = Ekspor .srt
toolbar-export-srt-help = Ekspor berkas SRT
toolbar-new-line = Baris baru (Ctrl+N)
toolbar-new-line-help = Tambahkan baris subtitle baru
toolbar-delete-line = Hapus baris
toolbar-delete-line-help = Hapus baris subtitle yang dipilih

list-captions = Baris subtitle
column-start = Awal
column-end = Akhir
column-text = Teks

caption-row-label = { $start } sampai { $end }: { $text }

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
dialog-filter-srt = Subtitle SubRip
dialog-filter-all = Semua berkas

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