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
status-mark-end = Penghujung ditanda pada { $time }.
status-transcribing = Sedang menyalin dengan Whisper — untuk fail panjang ini mungkin mengambil masa…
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

error-whisper-not-found = Whisper tidak ditemui. Pasang dengan: pip install openai-whisper (memerlukan Python + ffmpeg).
error-whisper-start = Tidak dapat memulakan proses Whisper.
error-whisper-no-output = Whisper selesai tetapi tidak menghasilkan fail .srt.
error-open-media = Tidak dapat membuka fail: { $error }

toolbar-open-media = Buka media...
toolbar-open-media-help = Buka fail media
toolbar-transcribe = Salin dengan Whisper
toolbar-transcribe-help = Salin media dengan Whisper
toolbar-import-srt = Import .srt
toolbar-import-srt-help = Import fail SRT
toolbar-export-srt = Eksport .srt
toolbar-export-srt-help = Eksport fail SRT
toolbar-new-line = Baris baharu (Ctrl+N)
toolbar-new-line-help = Tambah baris sari kata baharu
toolbar-delete-line = Padam baris
toolbar-delete-line-help = Padam baris sari kata yang dipilih

list-captions = Baris sari kata
column-start = Mula
column-end = Tamat
column-text = Teks

caption-row-label = { $start } hingga { $end }: { $text }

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
dialog-filter-srt = Sari kata SubRip
dialog-filter-all = Semua fail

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