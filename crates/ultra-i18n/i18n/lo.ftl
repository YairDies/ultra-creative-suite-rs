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
status-mark-snapped = ຍ້າຍຈຸດຕັດໄປຫາຄຳທີ່ໃກ້ທີ່ສຸດ: { $time }
status-mark-snapped-start = ເລີ່ມໝາຍທີ່ { $time } (ຂອບຄຳ)
status-mark-snapped-end = ໝາຍຈຸດສິ້ນສຸດທີ່ { $time } (ຂອບຄຳ)
status-word-no-fallback = ການຖອດຂໍ້ຄວາມລະດັບຄຳບໍ່ມີການສຳຮອງພາຍນອກ. ຫາກ Groq ບໍ່ພ້ອມໃຊ້ງານ ລະບົບຈະຖອດຂໍ້ຄວາມໂດຍບໍ່ມີເວລາຂອງຄຳ.
status-mark-end = ຫມາຍຈຸດສິ້ນສຸດແລ້ວທີ່ { $time }.
status-transcribing = ການຖອດຂໍ້ຄວາມ — ອັນນີ້ອາດໃຊ້ເວລາໄລຍະໜຶ່ງສຳລັບໄຟລ໌ທີ່ຍາວກວ່າ...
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

status-exported-without-words = ເຄື່ອງຫມາຍລະດັບຄໍາບໍ່ໄດ້ຖືກບັນທຶກໄວ້ໃນຮູບແບບ { $format }.



error-whisper-not-found = ບໍ່ພົບເຄື່ອງຈັກ Whisper. ມັນສາມາດໄດ້ຮັບການດາວໂຫຼດຈາກປ່ອງຢ້ຽມການຕັ້ງຄ່າ, ໃນອົງປະກອບທ້ອງຖິ່ນ; ນີ້ແມ່ນ whisper.cpp, ບໍ່ແມ່ນລຸ້ນ Python. ຫນ້າໂຄງການ: https://github.com/ggml-org/whisper.cpp
error-whisper-start = ບໍ່ສາມາດເລີ່ມຂະບວນການ Whisper ໄດ້.
error-whisper-no-output = Whisper ຈົບແລ້ວ ແຕ່ບໍ່ໄດ້ສ້າງໄຟລ໌ .srt.
error-open-media = ບໍ່ສາມາດເປີດໄຟລ໌ໄດ້: { $error }

toolbar-open-media = ເປີດສື່...
toolbar-open-media-help = ເປີດໄຟລ໌ສື່
toolbar-transcribe = ສື່ການຖອດຂໍ້ຄວາມ
toolbar-transcribe-help = ຖອດຂໍ້ຄວາມຈາກໄຟລ໌ສື່
toolbar-import-subtitles = ນໍາເຂົ້າຄໍາບັນຍາຍ
toolbar-import-subtitles-help = ນໍາເຂົ້າໄຟລ໌ຄໍາບັນຍາຍ
toolbar-export-subtitles = ສົ່ງອອກຄໍາບັນຍາຍ
toolbar-export-subtitles-help = ສົ່ງອອກຄໍາບັນຍາຍໄປຍັງໄຟລ໌
toolbar-new-line = ແຖວໃຫມ່ (Ctrl+N)
toolbar-new-line-help = ເພີ່ມແຖວຄໍາບັນຍາຍໃຫມ່
toolbar-delete-line = ລຶບແຖວ
toolbar-delete-line-help = ລຶບແຖວຄໍາບັນຍາຍທີ່ເລືອກ

list-captions = ແຖວຄໍາບັນຍາຍ
column-start = ເລີ່ມ
column-end = ສິ້ນສຸດ
column-text = ຂໍ້ຄວາມ

caption-row-label = { $number } ຂອງ { $total }: { $start } ຫາ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } ຂອງ { $total }: { $start } – { $end } { $text }
list-empty-line = ເສັ້ນເປົ່າ
list-line-shortened = { $text }…

words-show = ສະແດງຄຳສັບ
words-hide = ເຊື່ອງຄຳສັບ
words-count = { $count } ຄໍາ
words-line = { $text } ({ $start }–{ $end })
words-announce = ຄໍາສັບຂອງເສັ້ນ { $number }: { $words }
words-hidden = ຄຳສັບທີ່ເຊື່ອງໄວ້
words-none = ເສັ້ນນີ້ບໍ່ມີຄໍາສັບ.

frame-label = ກອບວິດີໂອ
frame-label-state = { $label }: { $state }
frame-previous = ກອບທີ່ຜ່ານມາ
frame-next = ກອບຕໍ່ໄປ
frame-position = ກອບ { $number }, { $time }
frame-playing = ວິດີໂອກຳລັງຫຼິ້ນຢູ່
frame-paused = ວິດີໂອຖືກຢຸດຊົ່ວຄາວຢູ່ທີ່ { $time }

timeline-label = ຕຳແໜ່ງການຫຼິ້ນ
timeline-position = { $position } ຂອງ { $duration }
timeline-position-only = ຕໍາແໜ່ງ { $position }

frame-describe = ອະທິບາຍກອບ
frame-description = ກອບທີ່ { $time }: { $description }
section-media = ສື່ມວນຊົນ
section-frame = ກອບ
section-edit = ການແກ້ໄຂ
section-translation = ການແປ
translation-language = ພາສາເປົ້າໝາຍ: { $language }
translation-tone = ໂທ: { $tone }
translation-tone-formal = ຢ່າງເປັນທາງການ
translation-tone-informal = ບໍ່ເປັນທາງການ
translation-tone-neutral = ເປັນກາງ
translation-tone-tecnico = ດ້ານວິຊາການ
translation-tone-literario = ວັນນະຄະດີ
translation-glossary = ຄໍາສັບຄໍາສັບ, ຫນຶ່ງຕໍ່ແຖວ, ເປັນຄໍາສັບ: ການແປພາສາ
translation-requirements = ຂໍ້ກໍານົດທີ່ກໍາຫນົດເອງສໍາລັບການແປພາສາ
translation-button = ແປທຸກສາຍເປັນ { $language }
translation-progress = ຄວາມຄືບໜ້າການແປ
translation-progress-text = ການແປພາສາ, ຊຸດ { $done } ຂອງ { $total }
translation-empty = ຍັງບໍ່ມີສາຍທີ່ຈະແປເທື່ອ.
status-translating = ກຳລັງແປ...
status-translation-done = ການແປສໍາເລັດຮູບ: { $translated } ແປ, { $failed } ລົ້ມເຫລວ.
status-translation-failed = ການແປລົ້ມເຫລວ: { $error }
status-no-translation-route = ບໍ່ມີຮູບແບບການແປທີ່ກຳນົດຄ່າ. ຕັ້ງຄ່າພວກມັນຢູ່ໃນການຕັ້ງຄ່າ, ພາກທີ 3.
list-row-translation-failed = { $text } (ບໍ່ໄດ້ແປ)
frame-hint = { $frame }. ລູກສອນ: ຍ້າຍຫນຶ່ງກອບ. ການຄວບຄຸມ D: ອະທິບາຍມັນ.
frame-no-vision = ບໍ່ມີຜູ້ໃຫ້ບໍລິການວິໄສທັດຖືກຕັ້ງຄ່າ.
status-focus-failed = ຈຸດສຸມບໍ່ໄດ້ຍ້າຍໄປທີ່ພາກສ່ວນນັ້ນ.
status-describing = ກຳລັງອະທິບາຍກອບ...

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
dialog-filter-subtitles = ໄຟລ໌ຄໍາບັນຍາຍ
dialog-filter-all = ໄຟລ໌ທັງຫມົດ
dialog-format = ຮູບແບບ
dialog-save-as = ບັນທຶກເປັນ { $format }

close = ປິດ

language-announce = ພາສາ: { $language }
language-switch = ປ່ຽນອິນເຕີເຟສເປັນ { $language }
menu-settings = ການຕັ້ງຄ່າ
menu-interface-language = ພາສາໃນການໂຕ້ຕອບ: { $language }
menu-bar-name = ເມນູການຕັ້ງຄ່າ
status-label = ສະຖານະ

settings-title = ຜູ້ໃຫ້ບໍລິການ AI
settings-base-url = URL ພື້ນຖານ
settings-api-key = ກະແຈ API
settings-test-connection = ທົດສອບການເຊື່ອມຕໍ່
settings-testing = ກຳລັງທົດສອບການເຊື່ອມຕໍ່...
settings-test-done = ສຳເລັດ
settings-test-failed = ລົ້ມເຫຼວ
settings-connection-ok = ເຊື່ອມຕໍ່ສຳເລັດ. ຮູບແບບທີ່ໃຊ້ໄດ້: { $count }
settings-connection-error = ຂໍ້ຜິດພາດ: { $reason }
settings-api-key-from-env = ກຳລັງໃຊ້ຕົວແປສະພາບແວດລ້ອມ { $name }
settings-api-key-save = ບັນທຶກໃນວົງກະແຈລະບົບ
settings-api-key-forget = ລຶບອອກຈາກວົງກະແຈລະບົບ
settings-api-key-stored = ບັນທຶກໃນວົງກະແຈລະບົບແລ້ວ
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. ເພີ່ມຜູ້ໃຫ້ບໍລິການ
settings-section-providers = 2. ຜູ້ໃຫ້ບໍລິການທີ່ຕັ້ງຄ່າແລ້ວ
settings-section-chains = 3. ໂສ້ຜູ້ໃຫ້ບໍລິການ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ພາກ: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } ຈາກ { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ໃຊ້ໄດ້
settings-add-pending = ຕື່ມຊ່ອງທີ່ຈຳເປັນກ່ອນ
# El selector de modelos y su estado.
settings-model-selector = ຕົວແບບ Whisper
settings-model-pending = { $name }: ລໍຖ້າດາວໂຫຼດ
settings-model-downloading-name = { $name }: ກຳລັງດາວໂຫຼດ... { $percent } %
settings-model-ready = { $name }: ພ້ອມໃຊ້
settings-model-delete = ລຶບຕົວແບບ { $name }
settings-model-deleted = ລຶບຕົວແບບ { $name } ແລ້ວ
settings-model-delete-failed = ລຶບຕົວແບບບໍ່ໄດ້: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. ຕົວແບບ Whisper






settings-providers = ຜູ້ໃຫ້ບໍລິການ
settings-provider = ຜູ້ໃຫ້ບໍລິການ
settings-identifier = ຕົວລະບຸ
settings-name = ຊື່
settings-api-flavour = ພາສາຖິ່ນ API
settings-credential-kind = ປະເພດຂໍ້ມູນຢືນຢັນ
settings-credential-env = ຕົວແປສະພາບແວດລ້ອມ
settings-credential-keyring = ວົງກະແຈລະບົບ
settings-credential-none = ບໍ່ມີ (ບໍລິການທ້ອງຖິ່ນ)
settings-credential-name = ຊື່ຂອງຕົວແປ ຫຼື ລາຍການໃນວົງກະແຈ
settings-credential-missing = ຊື່ຂໍ້ມູນຢືນຢັນຂາດຫາຍ.
settings-capabilities = ຄວາມສາມາດ
settings-add-provider = ເພີ່ມຜູ້ໃຫ້ບໍລິການ
settings-edit = ແກ້ໄຂ
settings-remove = ລຶບອອກ
settings-remove-confirm = ລຶບຜູ້ໃຫ້ບໍລິການ { $name } ຫຼືບໍ່
settings-cancel = ຍົກເລີກ
settings-remove-yes = ແມ່ນ, ລຶບ
settings-remove-no = ບໍ່
settings-move-up = ຍ້າຍຂຶ້ນ
settings-move-down = ຍ້າຍລົງ
settings-add-to-chain = ເພີ່ມໃສ່ໂສ້
settings-no-chain = ບໍ່ມີໂສ້: ຍັງບໍ່ມີໃຜໃຫ້ບໍລິການ
settings-ready = ພ້ອມ
settings-unavailable = ບໍ່ສາມາດໃຊ້ໄດ້: { $reason }
settings-status = ສະຖານະການຕັ້ງຄ່າ
settings-saved = ບັນທຶກການຕັ້ງຄ່າແລ້ວ.
settings-provider-saved = ບັນທຶກຜູ້ໃຫ້ບໍລິການແລ້ວ.
settings-provider-removed = ລຶບຜູ້ໃຫ້ບໍລິການແລ້ວ.
settings-done = ສໍາເລັດ.
# ── Componentes locales ────────────────────
settings-local-components = ອົງປະກອບທ້ອງຖິ່ນ
settings-local-intro = ທຸກຢ່າງໃນໜ້ານີ້ຈະຖືກດາວໂຫຼດໃສ່ໂຟນເດີຂອງທ່ານເອງ. ບໍ່ມີຫຍັງຕິດຕັ້ງໃນລະບົບ.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg ຈຳເປັນສຳລັບປະມວນຜົນສຽງ ແລະ ວິດີໂອ. ຖ້າບໍ່ມີມັນ ແອັບຈະບໍ່ສາມາດຖອດຂໍ້ຄວາມຈາກໄຟລ໌ວິດີໂອໄດ້.
settings-ffmpeg-install = ກວດສອບ ຫຼື ຕິດຕັ້ງ FFmpeg
settings-ffmpeg-installed = ຕິດຕັ້ງຢູ່ { $path }
settings-ffmpeg-missing = ບໍ່ພົບ
settings-ffmpeg-downloading = ກຳລັງດາວໂຫຼດ...
settings-ffmpeg-progress = ກຳລັງດາວໂຫຼດ: { $percent } %
settings-ffmpeg-unpacking = ກຳລັງແຍກອອກ...
settings-whisper-engine = ເຄື່ອງຈັກ Whisper
settings-whisper-help = ເຄື່ອງຈັກບໍ່ໄດ້ລວມ. ດາວໂຫລດມັນດ້ວຍປຸ່ມຂ້າງລຸ່ມນີ້, ຫຼືຕິດຕັ້ງ whisper.cpp ດ້ວຍມືຈາກ https://github.com/ggml-org/whisper.cpp. ແອັບພລິເຄຊັນຊອກຫາ whisper-cli ດ້ວຍຕົວມັນເອງ: ໃນ PATH, ຖັດຈາກແອັບພລິເຄຊັນ, ຫຼືບ່ອນທີ່ມັນຖືກຕັ້ງຄ່າແລ້ວ.
settings-whisper-download = ກວດເບິ່ງຫຼືດາວໂຫລດ whisper.cpp
settings-models = ຕົວແບບ GGML
settings-model-download = ດາວໂຫຼດ
settings-model-cached = ຢູ່ໃນແຄັຊ
settings-model-downloading = ກຳລັງດາວໂຫຼດ...
settings-tree-announce = ຕົ້ນໄມ້ພາກສ່ວນ: { $section }
settings-tree-focus-failed = ບໍ່ສາມາດຍ້າຍໂຟກັສໄປຫາຕົ້ນໄມ້ພາກສ່ວນໄດ້.
settings-method-title = ວິທີການຕິດຕັ້ງມັນ
settings-method-ask = ເລືອກ​ວິ​ທີ​ການ​ຕິດ​ຕັ້ງ​:
settings-method-download = ດາວ​ໂຫຼດ​ໂດຍ​ກົງ​
settings-method-install = ຕິດຕັ້ງ
settings-method-none = ບໍ່​ມີ​ເຄື່ອງ​ມື​ທີ່​ຕິດ​ຕັ້ງ​ຮູ້​ວິ​ທີ​ການ​ເຮັດ​ສິ່ງ​ນີ້​ດ້ວຍ​ຕົນ​ເອງ​.
settings-method-failed = { $method } ບໍ່ສາມາດຕິດຕັ້ງມັນໄດ້: { $reason }. ມັນພະຍາຍາມ: { $command }
settings-path-added = ເພີ່ມໂຟນເດີໃສ່ PATH: { $path } ({ $before } -> { $after } entries).
settings-path-already = ໂຟນເດີ { $path } ຢູ່ໃນເສັ້ນທາງແລ້ວ (ລາຍການ { $before }).
settings-path-restart = ອອກ​ຈາກ​ລະ​ບົບ​ແລະ​ກັບ​ຄືນ​ໄປ​ບ່ອນ​ດັ່ງ​ນັ້ນ​ໂຄງ​ການ​ທີ່​ເປີດ​ຢູ່​ແລ້ວ​ເບິ່ງ​ມັນ​.
settings-path-failed = ບໍ່ສາມາດເພີ່ມ { $path } ໃສ່ PATH: { $reason }
settings-model-no-engine = ຕົວແບບຢູ່ໃນໂຟນເດີຕົວແບບຂອງເຄື່ອງຈັກ whisper.cpp, ດັ່ງນັ້ນເຄື່ອງຈັກມາທໍາອິດ: ໃຊ້ປຸ່ມຂ້າງເທິງ.
settings-discovery-started = ກຳລັງຄົ້ນພົບຄວາມສາມາດຂອງຕົວແບບ...
settings-discovery-done = ແບບ { $models }, { $confirmed } ທີ່ມີຄວາມສາມາດໃນການຢືນຢັນ.
settings-discovery-failed = ຜູ້ໃຫ້ບໍລິການຖືກບັນທຶກໄວ້, ແຕ່ຄວາມສາມາດຂອງມັນບໍ່ສາມາດຄົ້ນພົບໄດ້: { $reason }
settings-discovery-no-key = ບັນທຶກຜູ້ໃຫ້ບໍລິການແລ້ວ. ບໍ່ມີກຸນແຈເພື່ອຄົ້ນພົບຄວາມສາມາດຂອງມັນກັບ.
settings-chain-title = ລະບົບຕ່ອງໂສ້ຕົວແບບໂດຍທັກສະ
settings-chain-capability = ທັກສະ
settings-chain-capability-name = ທັກສະລະບົບຕ່ອງໂສ້
settings-chain-add = ເພີ່ມຮູບແບບໃສ່ຕ່ອງໂສ້ { $capability }
settings-chain-add-empty = ບໍ່ມີຕົວແບບທີ່ຄົ້ນພົບສໍາລັບທັກສະນີ້. ຕັ້ງຄ່າຜູ້ໃຫ້ບໍລິການໃນ Ctrl+1.
settings-chain-empty = ບໍ່ມີຮູບແບບໃນລະບົບຕ່ອງໂສ້ { $capability } ເທື່ອ.
settings-chain-row = { $model } — { $provider }
settings-chain-up = ຍ້າຍ { $model } ຂອງ { $provider } ຂຶ້ນ, ບູລິມະສິດ { $position }
settings-chain-down = ຍ້າຍ { $model } ຂອງ { $provider } ລົງ, ບູລິມະສິດ { $position }
settings-chain-remove = ເອົາ { $model } ຂອງ { $provider } ອອກຈາກຕ່ອງໂສ້
settings-chain-capability-changed = ທັກສະ: { $capability }
settings-chain-model-added = { $model } ເພີ່ມໃສ່ຕ່ອງໂສ້ { $capability }
settings-chain-model-removed = { $model } ເອົາອອກຈາກລະບົບຕ່ອງໂສ້
settings-chain-default-model = ຮ
settings-provider-added-cleared = ຜູ້ໃຫ້ບໍລິການ { $id } ເພີ່ມ. ລຶບລ້າງແບບຟອມແລ້ວ.
settings-chain-list-name = ຕົວແບບໃນຕ່ອງໂສ້ { $capability }.
settings-chain-row-accessible = ຮູບແບບ { $model }, ຜູ້ໃຫ້ບໍລິການ { $provider }, ບູລິມະສິດ { $position }
settings-saved-reloaded = ບັນທຶກແລ້ວ. ການບໍລິການກໍາລັງໃຊ້ການຕັ້ງຄ່າໃຫມ່ແລ້ວ (ການແກ້ໄຂ { $revision }).
settings-saved-without-service = ບັນທຶກແລ້ວ. ບໍລິການບໍ່ແລ່ນ; ມັນຈະໃຊ້ການຕັ້ງຄ່ານີ້ເມື່ອມັນເລີ່ມຕົ້ນ.
settings-saved-not-applied = ບັນທຶກແລ້ວ, ແຕ່ການບໍລິການບໍ່ໄດ້ໃຊ້ມັນ: { $reason }
settings-chain-add-complete = ທຸກໆຕົວແບບທີ່ຄົ້ນພົບທີ່ສາມາດເຮັດໄດ້ນີ້ແມ່ນຢູ່ໃນລະບົບຕ່ອງໂສ້. ເອົາອັນນຶ່ງອອກເພື່ອປ່ຽນມັນ.
transcribe-dialog-title = ຖອດຂໍ້ຄວາມຈາກສື່
transcribe-dialog-language = ພາສາສຽງ
transcribe-action = ການຖອດຂໍ້ຄວາມ
cancel = ຍົກເລີກ
settings-api-key-add = ເພີ່ມກະແຈ
settings-api-key-manage = ຈັດການກະແຈ
settings-api-key-create = ສ້າງ
settings-api-key-replace = ແທນທີ່
settings-api-key-close = ປິດ
settings-api-key-dialog-title = ລະຫັດ API
settings-api-key-target-env = ຕົວປ່ຽນແປງສະພາບແວດລ້ອມ { $name } ຈະຖືກສ້າງຂື້ນ
settings-api-key-target-store = ມັນຈະຖືກບັນທຶກໄວ້ໃນຮ້ານລະບົບເປັນ { $name }
settings-api-key-present = ມີກະແຈຢູ່ໃນ { $where } ແລ້ວ
settings-api-key-absent = ບໍ່ມີກະແຈໃນ { $where }
settings-api-key-needs-name = ຕັ້ງຊື່ໃຫ້ຂໍ້ມູນປະຈຳຕົວກ່ອນ
settings-api-key-deleted = ລຶບກະແຈແລ້ວ
settings-api-key-restart = ຣີສະຕາດການບໍລິການເພື່ອໃຫ້ມັນເຫັນມັນ
settings-api-key-not-needed = ຜູ້ໃຫ້ບໍລິການນີ້ບໍ່ໄດ້ໃຊ້ກະແຈ
