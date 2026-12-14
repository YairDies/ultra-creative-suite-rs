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
status-mark-snapped = Kesim eng yaqin so'zga ko'chirildi: { $time }
status-mark-snapped-start = { $time } (so'z qirrasi) da boshlanadi
status-mark-snapped-end = Oxiri { $time } da belgilangan (so‘z cheti)
status-word-no-fallback = So'z darajasidagi transkripsiyaning tashqi zaxirasi yo'q. Agar Groq mavjud bo'lmasa, transkripsiya so'z vaqtlarisiz bajariladi.
status-mark-end = Oxir { $time } da belgilandi.
status-transcribing = Transkripsiya - bu uzoqroq fayllar uchun biroz vaqt olishi mumkin...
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

status-exported-without-words = So'z darajasidagi belgilar { $format } formatida saqlanmaydi.



error-whisper-not-found = Whisper topilmadi. Uni quyidagicha o'rnating: pip install openai-whisper (Python va ffmpeg kerak).
error-whisper-start = Whisper jarayonini boshlab bo'lmadi.
error-whisper-no-output = Whisper tugadi, lekin .srt fayli yaratilmadi.
error-open-media = Faylni ochib bo'lmadi: { $error }

toolbar-open-media = Media ochish...
toolbar-open-media-help = Media faylini ochish
toolbar-transcribe = Media transkripsiyasi
toolbar-transcribe-help = Media faylni transkripsiya qiling
toolbar-import-subtitles = Subtitrlarni import qilish
toolbar-import-subtitles-help = Subtitr faylini import qiling
toolbar-export-subtitles = Subtitrlarni eksport qilish
toolbar-export-subtitles-help = Subtitrlarni faylga eksport qiling
toolbar-new-line = Yangi qator (Ctrl+N)
toolbar-new-line-help = Yangi subtitr qatori qo'shish
toolbar-delete-line = Qatorni o'chirish
toolbar-delete-line-help = Tanlangan subtitr qatorini o'chirish

list-captions = Subtitr qatorlari
column-start = Boshlanish
column-end = Oxir
column-text = Matn

caption-row-label = { $number } ning { $total }: { $start } dan { $end }gacha: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Bo'sh qator
list-line-shortened = { $text }…

words-show = So'zlarni ko'rsatish
words-hide = So'zlarni yashirish
words-count = { $count } so'zlar
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } qator so'zlari: { $words }
words-hidden = Yashirin so'zlar
words-none = Bu qatorda so'zlar yo'q.

frame-label = Video ramka
frame-label-state = { $label }: { $state }
frame-previous = Oldingi ramka
frame-next = Keyingi ramka
frame-position = ramkasi { $number }, { $time }
frame-playing = Video ijro etilmoqda
frame-paused = Video { $time } da pauza qilingan

timeline-label = Ijro holati
timeline-position = { $position } ning { $duration }
timeline-position-only = { $position } pozitsiyasi

frame-describe = Ramkani tasvirlab bering
frame-description = { $time } da ramka: { $description }
frame-no-vision = Hech qanday ko'rish provayderi sozlanmagan.
status-describing = Ramkani tasvirlash...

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
dialog-filter-subtitles = Subtitr fayllari
dialog-filter-all = Barcha fayllar
dialog-format = Format
dialog-save-as = { $format } sifatida saqlang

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
settings-test-connection = Ulanishni sinash
settings-testing = Ulanish sinanmoqda...
settings-test-done = Tugatildi
settings-test-failed = Muvaffaqiyatsiz
settings-connection-ok = Ulanish muvaffaqiyatli. Mavjud modellar: { $count }
settings-connection-error = Xato: { $reason }
settings-api-key-from-env = { $name } muhit o'zgaruvchisi ishlatilmoqda
settings-api-key-save = Tizim kalit halqasiga saqlash
settings-api-key-forget = Tizim kalit halqasidan o'chirish
settings-api-key-stored = Tizim kalit halqasiga saqlandi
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Ta'minotchi qo'shish
settings-section-providers = 2. Sozlangan ta'minotchilar
settings-section-chains = 3. Ta'minotchilar zanjirlari
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Bo'lim: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } tadan { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = mavjud
settings-add-pending = avval majburiy maydonlarni to'ldiring
# El selector de modelos y su estado.
settings-model-selector = Whisper modeli
settings-model-pending = { $name }: yuklab olish kutilmoqda
settings-model-downloading-name = { $name }: yuklanmoqda... { $percent } %
settings-model-ready = { $name }: foydalanishga tayyor
settings-model-delete = { $name } modelini o'chirish
settings-model-deleted = { $name } modeli o'chirildi
settings-model-delete-failed = Modelni o'chirib bo'lmadi: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modellari






settings-providers = Ta'minotchilar
settings-provider = Ta'minotchi
settings-identifier = Identifikator
settings-name = Nom
settings-api-flavour = API shevasi
settings-credential-kind = Hisob ma'lumotlari turi
settings-credential-env = Muhit o'zgaruvchisi
settings-credential-keyring = Tizim kalit halqasi
settings-credential-none = Yo'q (mahalliy xizmat)
settings-credential-name = O'zgaruvchi yoki kalit halqasi yozuvining nomi
settings-credential-missing = Hisob ma'lumotlarining nomi yo'q.
settings-capabilities = Imkoniyatlar
settings-add-provider = Ta'minotchi qo'shish
settings-edit = Tahrirlash
settings-remove = O'chirish
settings-remove-confirm = { $name } ta'minotchisi o'chirilsinmi?
settings-cancel = Bekor qilish
settings-remove-yes = Ha, o'chirish
settings-remove-no = Yo'q
settings-move-up = Yuqoriga ko'chirish
settings-move-down = Pastga ko'chirish
settings-add-to-chain = Zanjirga qo'shish
settings-no-chain = Zanjir yo'q: hali hech kim xizmat ko'rsatmaydi
settings-ready = Tayyor
settings-unavailable = Mavjud emas: { $reason }
settings-status = Sozlamalar holati
settings-saved = Sozlamalar saqlandi.
settings-provider-saved = Ta'minotchi saqlandi.
settings-provider-removed = Ta'minotchi o'chirildi.
settings-done = Tayyor.
# ── Componentes locales ────────────────────
settings-local-components = Mahalliy komponentlar
settings-local-intro = Bu sahifadagi hamma narsa sizning shaxsiy jildingizga yuklanadi. Tizimga hech narsa o'rnatilmaydi.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Ovoz va videoni qayta ishlash uchun FFmpeg kerak. Usiz ilova video fayllarni matnga o'gira olmaydi.
settings-ffmpeg-install = FFmpeg'ni tekshirish yoki o'rnatish
settings-ffmpeg-installed = { $path } ichiga o'rnatildi
settings-ffmpeg-missing = Topilmadi
settings-ffmpeg-downloading = Yuklanmoqda...
settings-ffmpeg-progress = Yuklanmoqda: { $percent } %
settings-ffmpeg-unpacking = Ochilmoqda...
settings-whisper-engine = Whisper dvigateli
settings-whisper-path = Bajariladigan faylga yo'l
settings-whisper-browse = Ko'rib chiqish...
settings-whisper-help = Dvigatel qo'shilmagan. whisper.cpp'ni tarqatishingiz paketidan yoki uning chiqarilishlar sahifasidan o'rnatib, keyin bajariladigan faylni shu yerda tanlang.
settings-models = GGML modellari
settings-model-download = Yuklab olish
settings-model-cached = Keshda
settings-model-downloading = Yuklanmoqda...
settings-discovery-started = Model imkoniyatlari kashf qilinmoqda...
settings-discovery-done = { $models } modellari, tasdiqlangan qobiliyatga ega { $confirmed }.
settings-discovery-failed = Provayder saqlandi, lekin uning imkoniyatlarini aniqlab bo'lmadi: { $reason }
settings-discovery-no-key = Provayder saqlandi. Uning imkoniyatlarini kashf qilish uchun kalit yo'q.
settings-chain-title = Zanjirni mahorat bo'yicha modellash
settings-chain-capability = Malaka
settings-chain-capability-name = Zanjirli mahorat
settings-chain-add = { $capability } zanjiriga model qo'shing
settings-chain-add-empty = Bu mahorat uchun hech qanday model topilmadi. Ctrl+1 da provayderni sozlang.
settings-chain-empty = { $capability } zanjirida hali hech qanday model yo'q.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $model } ni { $provider } yuqoriga, ustunlik { $position }
settings-chain-down = { $model }-ni { $provider } pastga siljiting, { $position } ustuvorligi
settings-chain-remove = { $provider } ning { $model } ni zanjirdan olib tashlang
settings-chain-capability-changed = Malaka: { $capability }
settings-chain-model-added = { $model } { $capability } zanjiriga qo‘shildi
settings-chain-model-removed = { $model } zanjirdan olib tashlandi
settings-chain-default-model = s
settings-provider-added-cleared = Provayder { $id } qo'shildi. Shakl tozalandi.
settings-chain-list-name = { $capability } zanjiridagi modellar
settings-chain-row-accessible = Model { $model }, provayder { $provider }, ustuvorlik { $position }
settings-saved-reloaded = Saqlangan. Xizmat allaqachon yangi konfiguratsiyadan foydalanmoqda ({ $revision } tahriri).
settings-saved-without-service = Saqlangan. Xizmat ishlamayapti; u ishga tushganda ushbu konfiguratsiyadan foydalanadi.
settings-saved-not-applied = Saqlandi, lekin xizmat uni qo'llamadi: { $reason }
settings-chain-add-complete = Buni qila oladigan har bir topilgan model allaqachon zanjirda. O'zgartirish uchun birini olib tashlang.
transcribe-dialog-title = Ommaviy axborot vositalarini transkripsiya qilish
transcribe-dialog-language = Audio tili
transcribe-action = Transkripsiya
cancel = Bekor qilish
settings-api-key-add = Kalit qo'shing
settings-api-key-manage = Kalitni boshqarish
settings-api-key-create = Yaratish
settings-api-key-replace = O'zgartiring
settings-api-key-close = Yopish
settings-api-key-dialog-title = API kaliti
settings-api-key-target-env = { $name } muhit o'zgaruvchisi yaratiladi
settings-api-key-target-store = U tizim do'konida { $name } sifatida saqlanadi
settings-api-key-present = { $where } da kalit allaqachon mavjud
settings-api-key-absent = { $where } da kalit yo'q
settings-api-key-needs-name = Avval hisob ma'lumotlariga nom bering
settings-api-key-deleted = Kalit oʻchirildi
settings-api-key-restart = Xizmatni ko'rishi uchun uni qayta ishga tushiring
settings-api-key-not-needed = Bu provayder kalitdan foydalanmaydi
