# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Lao (lo).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El lao no marca el plural, así que las dos ramas dicen lo mismo; se conserva la estructura para
# que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = ໂປແກຼມແກ້ໄຂຄໍາບັນຍາຍທີ່ເຂົ້າເຖິງໄດ້ ທີ່ລວມການຖອດຂໍ້ຄວາມອັດຕະໂນມັດດ້ວຍ Whisper ໃນເຄື່ອງ ແລະ ການກໍານົດເວລາຈາກແປ້ນພິມ. ເປັນສ່ວນຫນຶ່ງຂອງຄອບຄົວ Ultra ຂອງໂປແກຼມທີ່ເຂົ້າເຖິງໄດ້.

status-ready = ພ້ອມ.
status-loaded = ໂຫຼດແລ້ວ: { $file }
status-mark-start = ຫມາຍຈຸດເລີ່ມຕົ້ນແລ້ວທີ່ { $time }.
status-mark-end = ຫມາຍຈຸດສິ້ນສຸດແລ້ວທີ່ { $time }.
status-transcribing = ກໍາລັງຖອດຂໍ້ຄວາມດ້ວຍ Whisper — ໄຟລ໌ຍາວອາດໃຊ້ເວລາ…
status-transcription-failed = ການຖອດຂໍ້ຄວາມລົ້ມເຫຼວ: { $error }

status-transcription-done = { $count ->
    [one] ການຖອດຂໍ້ຄວາມສໍາເລັດ: { $count_text } ແຖວ. ກວດເວລາ ແລະ ແກ້ໄຂຕາມຄວາມເຫມາະສົມ.
   *[other] ການຖອດຂໍ້ຄວາມສໍາເລັດ: { $count_text } ແຖວ. ກວດເວລາ ແລະ ແກ້ໄຂຕາມຄວາມເຫມາະສົມ.
}

status-imported = { $count ->
    [one] ນໍາເຂົ້າ { $count_text } ແຖວຈາກ { $file }.
   *[other] ນໍາເຂົ້າ { $count_text } ແຖວຈາກ { $file }.
}

status-exported = { $count ->
    [one] ສົ່ງອອກ { $count_text } ແຖວໄປຍັງ { $file }.
   *[other] ສົ່ງອອກ { $count_text } ແຖວໄປຍັງ { $file }.
}

error-whisper-not-found = ບໍ່ພົບ Whisper. ຕິດຕັ້ງດ້ວຍ: pip install openai-whisper (ຕ້ອງການ Python ແລະ ffmpeg).
error-whisper-start = ບໍ່ສາມາດເລີ່ມຂະບວນການ Whisper ໄດ້.
error-whisper-no-output = Whisper ຈົບແລ້ວ ແຕ່ບໍ່ໄດ້ສ້າງໄຟລ໌ .srt.
error-open-media = ບໍ່ສາມາດເປີດໄຟລ໌ໄດ້: { $error }

toolbar-open-media = ເປີດສື່...
toolbar-open-media-help = ເປີດໄຟລ໌ສື່
toolbar-transcribe = ຖອດຂໍ້ຄວາມດ້ວຍ Whisper
toolbar-transcribe-help = ຖອດຂໍ້ຄວາມສື່ດ້ວຍ Whisper
toolbar-import-srt = ນໍາເຂົ້າ .srt
toolbar-import-srt-help = ນໍາເຂົ້າໄຟລ໌ SRT
toolbar-export-srt = ສົ່ງອອກ .srt
toolbar-export-srt-help = ສົ່ງອອກໄຟລ໌ SRT
toolbar-new-line = ແຖວໃຫມ່ (Ctrl+N)
toolbar-new-line-help = ເພີ່ມແຖວຄໍາບັນຍາຍໃຫມ່
toolbar-delete-line = ລຶບແຖວ
toolbar-delete-line-help = ລຶບແຖວຄໍາບັນຍາຍທີ່ເລືອກ

list-captions = ແຖວຄໍາບັນຍາຍ
column-start = ເລີ່ມ
column-end = ສິ້ນສຸດ
column-text = ຂໍ້ຄວາມ

caption-row-label = ຈາກ { $start } ຫາ { $end }: { $text }

detail-selected-line = ແຖວທີ່ເລືອກ
detail-text-label = ຂໍ້ຄວາມ:
detail-text-help = ຂໍ້ຄວາມຄໍາບັນຍາຍຂອງແຖວທີ່ເລືອກ
detail-start-label = ເລີ່ມ:
detail-end-label = ສິ້ນສຸດ:

mark-start = ຫມາຍຈຸດເລີ່ມຕົ້ນຢູ່ຕໍາແຫນ່ງປັດຈຸບັນ ( [ )
mark-start-help = ຫມາຍເວລາເລີ່ມຕົ້ນຢູ່ຕໍາແຫນ່ງຫຼິ້ນປັດຈຸບັນ
mark-end = ຫມາຍຈຸດສິ້ນສຸດຢູ່ຕໍາແຫນ່ງປັດຈຸບັນ ( ] )
mark-end-help = ຫມາຍເວລາສິ້ນສຸດຢູ່ຕໍາແຫນ່ງຫຼິ້ນປັດຈຸບັນ

play-pause = ຫຼິ້ນ / ຢຸດຊົ່ວຄາວ (ຊ່ອງວ່າງ)
play-pause-help = ຫຼິ້ນ ຫຼື ຢຸດຊົ່ວຄາວ
playback-position = ຕໍາແຫນ່ງຫຼິ້ນ

dialog-filter-media = ໄຟລ໌ສື່
dialog-filter-srt = ຄໍາບັນຍາຍ SubRip
dialog-filter-all = ໄຟລ໌ທັງຫມົດ

about = ກ່ຽວກັບ
about-window-title = ກ່ຽວກັບ Ultra Captions
about-close = ປິດຫນ້າຕ່າງກ່ຽວກັບ
close = ປິດ
about-created-by = ສ້າງໂດຍ Demir Ajvazi
about-version = ສະບັບ 0.1 (ໂຄງຮ່າງເບື້ອງຕົ້ນ)
about-description = ໂປແກຼມແກ້ໄຂຄໍາບັນຍາຍທີ່ເຂົ້າເຖິງໄດ້: ການຖອດຂໍ້ຄວາມອັດຕະໂນມັດດ້ວຍ Whisper ແລະ ການກໍານົດເວລາຈາກແປ້ນພິມ. ເປັນສ່ວນຫນຶ່ງຂອງຄອບຄົວ Ultra.
about-copyright = © 2026 Demir Ajvazi
about-license = ສັນຍາອະນຸຍາດ: GPL-3.0

language-announce = ພາສາ: { $language }
language-switch = ປ່ຽນອິນເຕີເຟສເປັນ { $language }
status-label = ສະຖານະ

support-title = ວິທີສະຫນັບສະຫນູນໂຄງການນີ້
support-open-kofi = ເປີດ Ko-fi
support-open-sponsors = ເປີດ GitHub Sponsors
support-copy-account = ສໍາເນົາເລກບັນຊີທະນາຄານ
support-intro = { $app } ຟຣີ ແລະ ຈະຟຣີຕໍ່ໄປ. ຖ້າມັນຊ່ວຍທ່ານ ແລະ ທ່ານຢາກສະຫນັບສະຫນູນການພັດທະນາ, ມີສາມວິທີ. ການສະຫນັບສະຫນູນຂອງທ່ານໄປຫາຄອບຄົວ Ultra ທັງຫມົດ ບໍ່ພຽງແຕ່ໂປແກຼມນີ້.
support-kofi = 1. ດ້ວຍບັດໃນ KO-FI (ບໍ່ຕ້ອງມີບັນຊີ — ງ່າຍທີ່ສຸດ)
    https://ko-fi.com/ultracreativesuite
    ກົດເປີດ Ko-fi ໃສ່ຈໍານວນ ກົດ Donate ແລະ ຈ່າຍດ້ວຍບັດຂອງທ່ານ (Visa ຫຼື Mastercard ເຄຣດິດ ຫຼື ເດບິດ) ຫຼື PayPal. ບໍ່ຕ້ອງມີບັນຊີ.
support-sponsors = 2. GITHUB SPONSORS (ລາຍເດືອນ ຫຼື ຄັ້ງດຽວ)
    https://github.com/sponsors/demirajvazi10-max
    ສໍາລັບຜູ້ທີ່ມີບັນຊີ GitHub (ຫຼື ຢາກເປີດ — ຟຣີ). ຈ່າຍດ້ວຍບັດປົກກະຕິ ບໍ່ຕ້ອງໃຊ້ PayPal. ກົດເປີດ GitHub Sponsors ເຂົ້າສູ່ລະບົບ ເລືອກຈໍານວນລາຍເດືອນ ຫຼື ຈ່າຍຄັ້ງດຽວ ໃສ່ຂໍ້ມູນບັດ ແລະ ຢືນຢັນ (ທະນາຄານອາດຂໍໃຫ້ຢືນຢັນໃນແອັບ ຫຼື ດ້ວຍລະຫັດ SMS). ການສະຫນັບສະຫນູນລາຍເດືອນສາມາດຢຸດໄດ້ທຸກເວລາໃນການຕັ້ງຄ່າ GitHub (Settings > Billing and licensing).
support-bank = 3. ໂອນຜ່ານທະນາຄານຈາກເຊີເບຍ
    ຜູ້ຮັບ: Demir Ajvazi
    ບັນຊີ: 265-0000006185877-28
    ທະນາຄານ: Raiffeisen banka
    ຈຸດປະສົງ: Donation for Ultra apps
    ສໍາລັບການໂອນໃນປະເທດ; ການໂອນສາກົນ (SWIFT) ມັກມີຄ່າທໍານຽມສູງກວ່າເງິນບໍລິຈາກນ້ອຍໆ ດັ່ງນັ້ນຈາກຕ່າງປະເທດ Ko-fi ດີກວ່າ.
support-thanks = ທ່ານສາມາດຊ່ວຍຟຣີໄດ້ເຊັ່ນກັນ: ບອກຄົນອື່ນກ່ຽວກັບໂປແກຼມ ລາຍງານບັນຫາ ຫຼື ໃຫ້ດາວແກ່ໂຄງການໃນ GitHub. ຂອບໃຈ!
status-account-copied = ສໍາເນົາເລກບັນຊີແລ້ວ: { $account }

settings-title = ຜູ້ໃຫ້ບໍລິການ AI
settings-base-url = URL ພື້ນຖານ
settings-api-key = ກະແຈ API
settings-model = ຮູບແບບ
settings-provider-local-whisper = Whisper ໃນເຄື່ອງ (ບໍ່ຕ້ອງການກະແຈ)
settings-save = ບັນທຶກການຕັ້ງຄ່າ
settings-hint = ປະທີ່ຢູ່ໃຫ້ຫວ່າງເພື່ອໃຊ້ Whisper ໃນເຄື່ອງ.
status-settings-saved = ບັນທຶກການຕັ້ງຄ່າແລ້ວ.
status-line-count = { $count ->
    [one] { $count_text } ແຖວຄໍາບັນຍາຍ
   *[other] { $count_text } ແຖວຄໍາບັນຍາຍ
}
error-missing-key = ຜູ້ໃຫ້ບໍລິການທາງໄກຕ້ອງການກະແຈ API.
error-settings = ບໍ່ສາມາດບັນທຶກການຕັ້ງຄ່າໄດ້: { $error }
error-no-media = ບໍ່ມີໄຟລ໌ສື່ເປີດຢູ່.

media-info = ຂໍ້ມູນສື່ຂອງ { $file }
media-duration = ໄລຍະເວລາ: { $duration }
media-no-duration = ໄລຍະເວລາ: ບໍ່ຮູ້
media-audio = ສຽງ: { $channels } ຊ່ອງ ທີ່ { $rate } Hz
media-no-audio = ບໍ່ມີແທຣັກສຽງ
media-has-video = ແທຣັກວິດີໂອ: ມີ
media-no-video = ແທຣັກວິດີໂອ: ບໍ່ມີ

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