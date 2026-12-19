# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Thai (th).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El tailandés no marca el plural en el sustantivo, así que las dos ramas dicen lo mismo; se
# conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = โปรแกรมแก้ไขคำบรรยายที่เข้าถึงได้ ผสานการถอดเสียงอัตโนมัติด้วย Whisper ในเครื่องเข้ากับการกำหนดเวลาด้วยแป้นพิมพ์ เป็นส่วนหนึ่งของตระกูล Ultra ซอฟต์แวร์ที่เข้าถึงได้

status-ready = พร้อม
status-loaded = โหลดแล้ว: { $file }
status-mark-start = ทำเครื่องหมายจุดเริ่มต้นที่ { $time }
status-mark-snapped = ย้ายจุดตัดไปยังคำที่ใกล้ที่สุด: { $time }
status-mark-snapped-start = เริ่มทำเครื่องหมายที่ { $time } (ขอบคำ)
status-mark-snapped-end = สิ้นสุดเครื่องหมายที่ { $time } (ขอบคำ)
status-word-no-fallback = การถอดความระดับคำไม่มีการสำรองภายนอก หาก Groq ไม่พร้อมใช้งาน ระบบจะถอดความโดยไม่มีเวลาของคำ
status-mark-end = ทำเครื่องหมายจุดสิ้นสุดที่ { $time }
status-transcribing = กำลังถอดเสียง — การดำเนินการนี้อาจใช้เวลาสักครู่เพื่อให้ไฟล์ยาวขึ้น...
status-transcription-failed = ถอดเสียงไม่สำเร็จ: { $error }

status-transcription-done = { $count ->
    [one] ถอดเสียงเสร็จแล้ว: { $count_text } บรรทัด ตรวจสอบและปรับเวลาได้ตามต้องการ
   *[other] ถอดเสียงเสร็จแล้ว: { $count_text } บรรทัด ตรวจสอบและปรับเวลาได้ตามต้องการ
}

status-imported = { $count ->
    [one] นำเข้า { $count_text } บรรทัดจาก { $file } แล้ว
   *[other] นำเข้า { $count_text } บรรทัดจาก { $file } แล้ว
}

status-exported = { $count ->
    [one] ส่งออก { $count_text } บรรทัดไปยัง { $file } แล้ว
   *[other] ส่งออก { $count_text } บรรทัดไปยัง { $file } แล้ว
}

status-exported-without-words = เครื่องหมายระดับคำจะไม่ถูกบันทึกในรูปแบบ { $format }



error-whisper-not-found = ไม่พบเครื่องยนต์วิสเปอร์ สามารถดาวน์โหลดได้จากหน้าต่างการตั้งค่าในส่วนประกอบภายในเครื่อง นี่คือ whisper.cpp ไม่ใช่เวอร์ชัน Python หน้าโครงการ : https://github.com/ggml-org/whisper.cpp
error-whisper-start = เริ่มกระบวนการ Whisper ไม่ได้
error-whisper-no-output = Whisper ทำงานเสร็จแต่ไม่ได้สร้างไฟล์ .srt
error-open-media = เปิดไฟล์ไม่ได้: { $error }

toolbar-open-media = เปิดสื่อ...
toolbar-open-media-help = เปิดไฟล์สื่อ
toolbar-transcribe = ถอดเสียงสื่อ
toolbar-transcribe-help = ถอดเสียงไฟล์มีเดีย
toolbar-import-subtitles = นำเข้าคำบรรยาย
toolbar-import-subtitles-help = นำเข้าไฟล์คำบรรยาย
toolbar-export-subtitles = ส่งออกคำบรรยาย
toolbar-export-subtitles-help = ส่งออกคำบรรยายเป็นไฟล์
toolbar-new-line = บรรทัดใหม่ (Ctrl+N)
toolbar-new-line-help = เพิ่มบรรทัดคำบรรยายใหม่
toolbar-delete-line = ลบบรรทัด
toolbar-delete-line-help = ลบบรรทัดคำบรรยายที่เลือก

list-captions = บรรทัดคำบรรยาย
column-start = เริ่ม
column-end = สิ้นสุด
column-text = ข้อความ

caption-row-label = { $number } ของ { $total }: { $start } ถึง { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } ของ { $total }: { $start } – { $end } { $text }
list-empty-line = เส้นเปล่า
list-line-shortened = { $text }…

words-show = แสดงคำ
words-hide = ซ่อนคำ
words-count = { $count } คำ
words-line = { $text } ({ $start }–{ $end })
words-announce = คำในบรรทัด { $number }: { $words }
words-hidden = คำที่ซ่อนอยู่
words-none = บรรทัดนี้ไม่มีคำพูด

frame-label = เฟรมวิดีโอ
frame-label-state = { $label }: { $state }
frame-previous = เฟรมก่อนหน้า
frame-next = เฟรมถัดไป
frame-position = เฟรมที่ { $number } เวลา { $time }
frame-playing = กำลังเล่นวิดีโอ
frame-paused = วิดีโอหยุดชั่วคราวที่ { $time }

timeline-label = ตำแหน่งการเล่น
timeline-position = { $position } ของ { $duration }
timeline-position-only = ตำแหน่ง { $position }

frame-describe = อธิบายเฟรม
frame-description = เฟรมที่ { $time }: { $description }
section-media = สื่อ
section-frame = กรอบ
section-edit = การแก้ไข
section-translation = การแปล
translation-language = ภาษาเป้าหมาย: { $language }
translation-tone = โทนเสียง: { $tone }
translation-tone-formal = เป็นทางการ
translation-tone-informal = ไม่เป็นทางการ
translation-tone-neutral = เป็นกลาง
translation-tone-tecnico = เทคนิค
translation-tone-literario = วรรณกรรม
translation-glossary = อภิธานคำศัพท์ หนึ่งรายการต่อบรรทัด เป็นคำศัพท์: การแปล
translation-requirements = ข้อกำหนดที่กำหนดเองสำหรับการแปล
translation-button = แปลบรรทัดทั้งหมดเป็น { $language }
translation-progress = ความคืบหน้าการแปล
translation-progress-text = กำลังแปล ชุดที่ { $done } จาก { $total }
translation-empty = ยังไม่มีบทให้แปลเลย
status-translating = กำลังแปล...
status-translation-done = การแปลเสร็จสิ้น: แปลแล้ว { $translated } บรรทัด, { $failed } ล้มเหลว
status-translation-failed = การแปลล้มเหลว: { $error }
status-no-translation-route = ไม่มีการกำหนดค่าโมเดลการแปล ตั้งค่าในการตั้งค่าส่วนที่ 3
list-row-translation-failed = { $text } (ไม่ได้แปล)
frame-hint = { $frame }. ลูกศร: ย้ายหนึ่งเฟรม การควบคุม D: อธิบายมัน
frame-no-vision = ยังไม่ได้ตั้งค่าผู้ให้บริการการมองเห็น
status-focus-failed = โฟกัสไม่ได้ย้ายไปที่ส่วนนั้น
status-describing = อธิบายกรอบ...

detail-selected-line = บรรทัดที่เลือก
detail-text-label = ข้อความ:
detail-text-help = ข้อความคำบรรยายของบรรทัดที่เลือก
detail-start-label = เริ่ม:
detail-end-label = สิ้นสุด:

mark-start = ทำเครื่องหมายจุดเริ่มต้นที่ตำแหน่งปัจจุบัน ( [ )
mark-start-help = ทำเครื่องหมายเวลาเริ่มต้นที่ตำแหน่งเล่นปัจจุบัน
mark-end = ทำเครื่องหมายจุดสิ้นสุดที่ตำแหน่งปัจจุบัน ( ] )
mark-end-help = ทำเครื่องหมายเวลาสิ้นสุดที่ตำแหน่งเล่นปัจจุบัน

play-pause = เล่น / หยุดชั่วคราว (สเปซ)
play-pause-help = เล่นหรือหยุดการเล่นชั่วคราว
playback-position = ตำแหน่งการเล่น

dialog-filter-media = ไฟล์สื่อ
dialog-filter-subtitles = ไฟล์คำบรรยาย
dialog-filter-all = ไฟล์ทั้งหมด
dialog-format = รูปแบบ
dialog-save-as = บันทึกเป็น { $format }

close = ปิด

language-announce = ภาษา: { $language }
language-switch = เปลี่ยนอินเทอร์เฟซเป็น { $language }
menu-settings = การตั้งค่า
menu-interface-language = ภาษาอินเทอร์เฟซ: { $language }
menu-bar-name = เมนูการตั้งค่า
status-label = สถานะ

settings-title = ผู้ให้บริการ AI
settings-base-url = URL ฐาน
settings-api-key = คีย์ API
settings-test-connection = ทดสอบการเชื่อมต่อ
settings-testing = กำลังทดสอบการเชื่อมต่อ...
settings-test-done = เสร็จสิ้น
settings-test-failed = ล้มเหลว
settings-connection-ok = เชื่อมต่อสำเร็จ โมเดลที่ใช้ได้: { $count }
settings-connection-error = ข้อผิดพลาด: { $reason }
settings-api-key-from-env = กำลังใช้ตัวแปรสภาพแวดล้อม { $name }
settings-api-key-save = บันทึกในวงแหวนกุญแจของระบบ
settings-api-key-forget = ลบออกจากวงแหวนกุญแจของระบบ
settings-api-key-stored = บันทึกในวงแหวนกุญแจของระบบแล้ว
settings-model = โมเดล
settings-provider-local-whisper = Whisper ในเครื่อง (ไม่ต้องใช้คีย์)
settings-save = บันทึกการตั้งค่า
settings-hint = เว้นที่อยู่ว่างไว้เพื่อใช้ Whisper ในเครื่อง
status-settings-saved = บันทึกการตั้งค่าแล้ว
status-line-count = { $count ->
    [one] { $count_text } บรรทัดคำบรรยาย
   *[other] { $count_text } บรรทัดคำบรรยาย
}
error-missing-key = ผู้ให้บริการระยะไกลต้องใช้คีย์ API
error-settings = บันทึกการตั้งค่าไม่ได้: { $error }
error-no-media = ไม่มีไฟล์สื่อที่เปิดอยู่

media-info = ข้อมูลสื่อของ { $file }
media-duration = ความยาว: { $duration }
media-no-duration = ความยาว: ไม่ทราบ
media-audio = เสียง: { $channels } ช่อง ที่ { $rate } Hz
media-no-audio = ไม่มีแทร็กเสียง
media-has-video = แทร็กวิดีโอ: มี
media-no-video = แทร็กวิดีโอ: ไม่มี

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. เพิ่มผู้ให้บริการ
settings-section-providers = 2. ผู้ให้บริการที่ตั้งค่าแล้ว
settings-section-chains = 3. สายโซ่ผู้ให้บริการ
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ส่วน: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } จาก { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = พร้อมใช้งาน
settings-add-pending = กรอกช่องที่จำเป็นก่อน
# El selector de modelos y su estado.
settings-model-selector = โมเดล Whisper
settings-model-pending = { $name }: รอการดาวน์โหลด
settings-model-downloading-name = { $name }: กำลังดาวน์โหลด... { $percent } %
settings-model-ready = { $name }: พร้อมใช้งาน
settings-model-delete = ลบโมเดล { $name }
settings-model-deleted = ลบโมเดล { $name } แล้ว
settings-model-delete-failed = ลบโมเดลไม่สำเร็จ: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. โมเดล Whisper






settings-providers = ผู้ให้บริการ
settings-provider = ผู้ให้บริการ
settings-identifier = ตัวระบุ
settings-name = ชื่อ
settings-api-flavour = ภาษาถิ่นของ API
settings-credential-kind = ชนิดของข้อมูลรับรอง
settings-credential-env = ตัวแปรสภาพแวดล้อม
settings-credential-keyring = วงแหวนกุญแจของระบบ
settings-credential-none = ไม่มี (บริการภายในเครื่อง)
settings-credential-name = ชื่อของตัวแปรหรือรายการในวงแหวนกุญแจ
settings-credential-missing = ไม่มีชื่อของข้อมูลรับรอง
settings-capabilities = ความสามารถ
settings-add-provider = เพิ่มผู้ให้บริการ
settings-edit = แก้ไข
settings-remove = ลบ
settings-remove-confirm = ลบผู้ให้บริการ { $name } หรือไม่
settings-cancel = ยกเลิก
settings-remove-yes = ใช่ ลบเลย
settings-remove-no = ไม่
settings-move-up = เลื่อนขึ้น
settings-move-down = เลื่อนลง
settings-add-to-chain = เพิ่มในห่วงโซ่
settings-no-chain = ไม่มีห่วงโซ่: ยังไม่มีใครให้บริการ
settings-ready = พร้อม
settings-unavailable = ไม่พร้อมใช้งาน: { $reason }
settings-status = สถานะการตั้งค่า
settings-saved = บันทึกการตั้งค่าแล้ว
settings-provider-saved = บันทึกผู้ให้บริการแล้ว
settings-provider-removed = ลบผู้ให้บริการแล้ว
settings-done = เสร็จสิ้น
# ── Componentes locales ────────────────────
settings-local-components = องค์ประกอบภายในเครื่อง
settings-local-intro = ทุกอย่างในหน้านี้จะถูกดาวน์โหลดไปยังโฟลเดอร์ของคุณเอง ไม่มีอะไรถูกติดตั้งลงในระบบ
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = ต้องมี FFmpeg เพื่อประมวลผลเสียงและวิดีโอ หากไม่มี แอปจะถอดข้อความจากไฟล์วิดีโอไม่ได้
settings-ffmpeg-install = ตรวจสอบหรือติดตั้ง FFmpeg
settings-ffmpeg-installed = ติดตั้งที่ { $path }
settings-ffmpeg-missing = ไม่พบ
settings-ffmpeg-downloading = กำลังดาวน์โหลด...
settings-ffmpeg-progress = กำลังดาวน์โหลด: { $percent } %
settings-ffmpeg-unpacking = กำลังแตกไฟล์...
settings-whisper-engine = เอนจิน Whisper
settings-whisper-help = ไม่รวมเครื่องยนต์ ดาวน์โหลดโดยใช้ปุ่มด้านล่าง หรือติดตั้งกระซิบ.cpp ด้วยตนเองจาก https://github.com/ggml-org/whisper.cpp แอปพลิเคชันค้นหา Whisper-cli ด้วยตัวเอง: บน PATH ถัดจากแอปพลิเคชัน หรือตำแหน่งที่กำหนดค่าไว้แล้ว
settings-whisper-download = ตรวจสอบหรือดาวน์โหลด whisper.cpp
settings-models = โมเดล GGML
settings-model-download = ดาวน์โหลด
settings-model-cached = อยู่ในแคช
settings-model-downloading = กำลังดาวน์โหลด...
settings-tree-announce = แผนผังส่วน: { $section }
settings-tree-focus-failed = ไม่สามารถย้ายโฟกัสไปที่แผนผังส่วนได้
settings-method-title = วิธีการติดตั้ง
settings-method-ask = เลือกวิธีการติดตั้ง:
settings-method-download = ดาวน์โหลดโดยตรง
settings-method-install = ติดตั้ง
settings-method-none = ไม่มีเครื่องมือที่ติดตั้งรู้วิธีการทำเช่นนี้ด้วยตัวเอง
settings-method-failed = { $method } ไม่สามารถติดตั้งได้: { $reason } มันลองแล้ว: { $command }
settings-path-added = โฟลเดอร์ที่เพิ่มใน PATH: { $path } (รายการ { $before } -> { $after })
settings-path-already = โฟลเดอร์ { $path } อยู่ใน PATH แล้ว (รายการ { $before })
settings-path-restart = ออกจากระบบและกลับเข้ามาใหม่เพื่อให้โปรแกรมที่เปิดอยู่แล้วมองเห็นได้
settings-path-failed = ไม่สามารถเพิ่ม { $path } ให้กับ PATH: { $reason }
settings-model-no-engine = โมเดลต่างๆ อยู่ในโฟลเดอร์ models ของกลไกกระซิบ cpp ดังนั้นกลไกจึงมาก่อน: ใช้ปุ่มด้านบน
settings-discovery-started = การค้นพบความสามารถของโมเดล...
settings-discovery-done = รุ่น { $models }, { $confirmed } พร้อมความสามารถที่ยืนยันแล้ว
settings-discovery-failed = บันทึกผู้ให้บริการแล้ว แต่ไม่พบความสามารถของผู้ให้บริการ: { $reason }
settings-discovery-no-key = บันทึกผู้ให้บริการแล้ว ไม่มีกุญแจสำคัญในการค้นพบความสามารถด้วย
settings-chain-title = จำลองห่วงโซ่ตามทักษะ
settings-chain-capability = ทักษะ
settings-chain-capability-name = ทักษะลูกโซ่
settings-chain-add = เพิ่มโมเดลให้กับเชน { $capability }
settings-chain-add-empty = ไม่พบโมเดลสำหรับทักษะนี้ กำหนดค่าผู้ให้บริการใน Ctrl+1
settings-chain-empty = ยังไม่มีรุ่นในโซ่ { $capability }
settings-chain-row = { $model } — { $provider }
settings-chain-up = ย้าย { $model } ของ { $provider } ขึ้น ลำดับความสำคัญ { $position }
settings-chain-down = ย้าย { $model } ของ { $provider } ลง ลำดับความสำคัญ { $position }
settings-chain-remove = ถอด { $model } ของ { $provider } ออกจากโซ่
settings-chain-capability-changed = ทักษะ: { $capability }
settings-chain-model-added = เพิ่ม { $model } เข้ากับเชน { $capability }
settings-chain-model-removed = { $model } ถูกถอดออกจากโซ่
settings-chain-default-model = โ
settings-provider-added-cleared = เพิ่มผู้ให้บริการ { $id } แล้ว เคลียร์ฟอร์มแล้ว
settings-chain-list-name = โมเดลในห่วงโซ่ { $capability }
settings-chain-row-accessible = โมเดล { $model } ผู้ให้บริการ { $provider } ลำดับความสำคัญ { $position }
settings-saved-reloaded = บันทึกแล้ว บริการกำลังใช้การกำหนดค่าใหม่อยู่แล้ว (การแก้ไข { $revision })
settings-saved-without-service = บันทึกแล้ว บริการไม่ทำงาน มันจะใช้การกำหนดค่านี้เมื่อเริ่มต้น
settings-saved-not-applied = บันทึกแล้ว แต่บริการไม่ได้ใช้: { $reason }
settings-chain-add-complete = โมเดลทุกรุ่นที่ค้นพบซึ่งสามารถทำเช่นนี้ได้อยู่ในสายโซ่แล้ว ลบอันหนึ่งออกเพื่อเปลี่ยน
transcribe-dialog-title = ถอดเสียงสื่อ
transcribe-dialog-language = ภาษาเสียง
transcribe-action = ถอดเสียง
cancel = ยกเลิก
settings-api-key-add = เพิ่มรหัส
settings-api-key-manage = จัดการคีย์
settings-api-key-create = สร้าง
settings-api-key-replace = แทนที่
settings-api-key-close = ปิด
settings-api-key-dialog-title = คีย์เอพีไอ
settings-api-key-target-env = ตัวแปรสภาพแวดล้อม { $name } จะถูกสร้างขึ้น
settings-api-key-target-store = มันจะถูกบันทึกไว้ในร้านค้าระบบเป็น { $name }
settings-api-key-present = มีคีย์อยู่แล้วใน { $where }
settings-api-key-absent = ไม่มีคีย์ใน { $where }
settings-api-key-needs-name = ตั้งชื่อหนังสือรับรองก่อน
settings-api-key-deleted = ลบคีย์แล้ว
settings-api-key-restart = เริ่มบริการใหม่เพื่อให้มองเห็นได้
settings-api-key-not-needed = ผู้ให้บริการรายนี้ไม่ได้ใช้รหัส
