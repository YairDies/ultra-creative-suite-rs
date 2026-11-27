# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Uzbek (uz).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El uzbeko tiene one/other, pero tras un numeral el sustantivo queda en singular, así que las
# dos ramas dicen lo mismo; se conserva la estructura por coherencia entre idiomas.

app-name = Ultra Captions
app-description = Kirish mumkin bo'lgan subtitr muharriri: mahalliy Whisper bilan avtomatik transkripsiyani va klaviaturadan vaqt belgilashni birlashtiradi. Ultra kirish mumkin bo'lgan dasturlar oilasining bir qismi.

status-ready = Tayyor.
status-loaded = Yuklandi: { $file }
status-mark-start = Boshlanish { $time } da belgilandi.
status-mark-end = Oxir { $time } da belgilandi.
status-transcribing = Whisper bilan transkripsiya qilinmoqda — uzun fayllarda vaqt olishi mumkin…
status-transcription-failed = Transkripsiya muvaffaqiyatsiz bo'ldi: { $error }

status-transcription-done = { $count ->
    [one] Transkripsiya tugadi: { $count_text } qator. Vaqtlarni tekshiring va kerak bo'lsa tuzating.
   *[other] Transkripsiya tugadi: { $count_text } qator. Vaqtlarni tekshiring va kerak bo'lsa tuzating.
}

status-imported = { $count ->
    [one] { $file } faylidan { $count_text } qator import qilindi.
   *[other] { $file } faylidan { $count_text } qator import qilindi.
}

status-exported = { $count ->
    [one] { $file } fayliga { $count_text } qator eksport qilindi.
   *[other] { $file } fayliga { $count_text } qator eksport qilindi.
}

error-whisper-not-found = Whisper topilmadi. Uni quyidagicha o'rnating: pip install openai-whisper (Python va ffmpeg kerak).
error-whisper-start = Whisper jarayonini boshlab bo'lmadi.
error-whisper-no-output = Whisper tugadi, lekin .srt fayli yaratilmadi.
error-open-media = Faylni ochib bo'lmadi: { $error }

toolbar-open-media = Media ochish...
toolbar-open-media-help = Media faylini ochish
toolbar-transcribe = Whisper bilan transkripsiya qilish
toolbar-transcribe-help = Medianı Whisper bilan transkripsiya qilish
toolbar-import-srt = .srt import qilish
toolbar-import-srt-help = SRT faylini import qilish
toolbar-export-srt = .srt eksport qilish
toolbar-export-srt-help = SRT faylini eksport qilish
toolbar-new-line = Yangi qator (Ctrl+N)
toolbar-new-line-help = Yangi subtitr qatori qo'shish
toolbar-delete-line = Qatorni o'chirish
toolbar-delete-line-help = Tanlangan subtitr qatorini o'chirish

list-captions = Subtitr qatorlari
column-start = Boshlanish
column-end = Oxir
column-text = Matn

caption-row-label = { $start } dan { $end } gacha: { $text }

detail-selected-line = Tanlangan qator
detail-text-label = Matn:
detail-text-help = Tanlangan qatorning subtitr matni
detail-start-label = Boshlanish:
detail-end-label = Oxir:

mark-start = Joriy joyda boshlanishni belgilash ( [ )
mark-start-help = Joriy ijro joyida boshlanish vaqtini belgilash
mark-end = Joriy joyda oxirni belgilash ( ] )
mark-end-help = Joriy ijro joyida oxir vaqtini belgilash

play-pause = Ijro / Pauza (Bo'sh joy)
play-pause-help = Ijro qilish yoki pauza qilish
playback-position = Ijro joyi

dialog-filter-media = Media fayllari
dialog-filter-srt = SubRip subtitrlar
dialog-filter-all = Barcha fayllar

about = Dastur haqida
about-window-title = Ultra Captions haqida
about-close = «Dastur haqida» oynasini yopish
close = Yopish
about-created-by = Yaratgan: Demir Ajvazi
about-version = Versiya 0.1 (dastlabki karkas)
about-description = Kirish mumkin bo'lgan subtitr muharriri: Whisper bilan avtomatik transkripsiya va klaviaturadan vaqt belgilash. Ultra kirish mumkin bo'lgan dasturlar oilasining bir qismi.
about-copyright = © 2026 Demir Ajvazi
about-license = Litsenziya: GPL-3.0

language-announce = Til: { $language }
language-switch = Interfeysni { $language } tiliga o'zgartirish
status-label = Holat

support-title = Bu loyihani qanday qo'llab-quvvatlash mumkin
support-open-kofi = Ko-fi ochish
support-open-sponsors = GitHub Sponsors ochish
support-copy-account = Bank hisob raqamini nusxalash
support-intro = { $app } bepul va bepul qoladi. Agar u sizga yordam bersa va rivojlanishni qo'llab-quvvatlashni xohlasangiz, uchta yo'l bor. Yordamingiz butun Ultra oilasiga ketadi, faqat shu dasturga emas.
support-kofi = 1. KO-FI DA KARTA BILAN (hisob kerak emas — eng osoni)
    https://ko-fi.com/ultracreativesuite
    Ko-fi ochish tugmasini bosing, summani kiriting, Donate tugmasini bosing va kartangiz bilan (Visa yoki Mastercard, kredit yoki debet) yoki PayPal orqali to'lang. Hisob kerak emas.
support-sponsors = 2. GITHUB SPONSORS (har oy yoki bir marta)
    https://github.com/sponsors/demirajvazi10-max
    GitHub hisobi bo'lganlar uchun (yoki ochmoqchi bo'lganlar uchun — bepul). To'lov oddiy karta bilan, PayPal kerak emas. GitHub Sponsors ochish tugmasini bosing, kiring, oylik summani yoki bir martalik to'lovni tanlang, karta ma'lumotlarini kiriting va tasdiqlang (bankingiz ilovasida yoki SMS kodi bilan tasdiqlashni so'rashi mumkin). Oylik yordamni GitHub sozlamalarida istalgan vaqtda to'xtatish mumkin (Settings > Billing and licensing).
support-bank = 3. SERBIYADAN BANK O'TKAZMASI
    Oluvchi: Demir Ajvazi
    Hisob: 265-0000006185877-28
    Bank: Raiffeisen banka
    Maqsad: Donation for Ultra apps
    Ichki o'tkazmalar uchun; xalqaro (SWIFT) o'tkazmalarda komissiya kichik xayriyadan qimmatroq tushadi, shuning uchun chet eldan Ko-fi yaxshiroq.
support-thanks = Bepul ham yordam bera olasiz: dastur haqida boshqalarga ayting, muammolar haqida xabar bering yoki GitHub da loyihaga yulduzcha bering. Rahmat!
status-account-copied = Hisob raqami nusxalandi: { $account }

settings-title = AI ta'minotchilari
settings-base-url = Asosiy URL
settings-api-key = API kaliti
settings-model = Model
settings-provider-local-whisper = Mahalliy Whisper (kalit kerak emas)
settings-save = Sozlamalarni saqlash
settings-hint = Mahalliy Whisper ishlatish uchun manzilni bo'sh qoldiring.
status-settings-saved = Sozlamalar saqlandi.
status-line-count = { $count ->
    [one] { $count_text } subtitr qatori
   *[other] { $count_text } subtitr qatori
}
error-missing-key = Masofaviy ta'minotchiga API kaliti kerak.
error-settings = Sozlamalarni saqlab bo'lmadi: { $error }
error-no-media = Hech qanday media fayli ochilmagan.

media-info = { $file } media ma'lumoti
media-duration = Davomiylik: { $duration }
media-no-duration = Davomiylik: noma'lum
media-audio = Audio: { $rate } Hz da { $channels } kanal
media-no-audio = Audio yo'lak yo'q
media-has-video = Video yo'lak: bor
media-no-video = Video yo'lak: yo'q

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