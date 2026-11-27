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
status-mark-end = ทำเครื่องหมายจุดสิ้นสุดที่ { $time }
status-transcribing = กำลังถอดเสียงด้วย Whisper — ไฟล์ยาวอาจใช้เวลาสักครู่…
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

error-whisper-not-found = ไม่พบ Whisper ติดตั้งด้วยคำสั่ง: pip install openai-whisper (ต้องมี Python + ffmpeg)
error-whisper-start = เริ่มกระบวนการ Whisper ไม่ได้
error-whisper-no-output = Whisper ทำงานเสร็จแต่ไม่ได้สร้างไฟล์ .srt
error-open-media = เปิดไฟล์ไม่ได้: { $error }

toolbar-open-media = เปิดสื่อ...
toolbar-open-media-help = เปิดไฟล์สื่อ
toolbar-transcribe = ถอดเสียงด้วย Whisper
toolbar-transcribe-help = ถอดเสียงสื่อด้วย Whisper
toolbar-import-srt = นำเข้า .srt
toolbar-import-srt-help = นำเข้าไฟล์ SRT
toolbar-export-srt = ส่งออก .srt
toolbar-export-srt-help = ส่งออกไฟล์ SRT
toolbar-new-line = บรรทัดใหม่ (Ctrl+N)
toolbar-new-line-help = เพิ่มบรรทัดคำบรรยายใหม่
toolbar-delete-line = ลบบรรทัด
toolbar-delete-line-help = ลบบรรทัดคำบรรยายที่เลือก

list-captions = บรรทัดคำบรรยาย
column-start = เริ่ม
column-end = สิ้นสุด
column-text = ข้อความ

caption-row-label = { $start } ถึง { $end }: { $text }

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
dialog-filter-srt = คำบรรยาย SubRip
dialog-filter-all = ไฟล์ทั้งหมด

about = เกี่ยวกับ
about-window-title = เกี่ยวกับ Ultra Captions
about-close = ปิดหน้าต่างเกี่ยวกับ
close = ปิด
about-created-by = สร้างโดย Demir Ajvazi
about-version = เวอร์ชัน 0.1 (โครงเริ่มต้น)
about-description = โปรแกรมแก้ไขคำบรรยายที่เข้าถึงได้: ถอดเสียงอัตโนมัติด้วย Whisper และกำหนดเวลาด้วยแป้นพิมพ์ เป็นส่วนหนึ่งของตระกูล Ultra ของโปรแกรมที่เข้าถึงได้
about-copyright = © 2026 Demir Ajvazi
about-license = สัญญาอนุญาต: GPL-3.0

language-announce = ภาษา: { $language }
language-switch = เปลี่ยนอินเทอร์เฟซเป็น { $language }
status-label = สถานะ

support-title = วิธีสนับสนุนโครงการนี้
support-open-kofi = เปิด Ko-fi
support-open-sponsors = เปิด GitHub Sponsors
support-copy-account = คัดลอกเลขที่บัญชีธนาคาร
support-intro = { $app } ฟรีและจะฟรีตลอดไป หากมีประโยชน์กับคุณและคุณต้องการสนับสนุนการพัฒนา มีสามวิธี การสนับสนุนของคุณส่งไปยังตระกูล Ultra ทั้งหมด ไม่ใช่แค่โปรแกรมนี้
support-kofi = 1. ด้วยบัตรบน KO-FI (ไม่ต้องมีบัญชี — ง่ายที่สุด)
    https://ko-fi.com/ultracreativesuite
    กด เปิด Ko-fi ใส่จำนวนเงิน กด Donate แล้วชำระด้วยบัตร (Visa หรือ Mastercard เครดิตหรือเดบิต) หรือ PayPal ไม่ต้องมีบัญชี
support-sponsors = 2. GITHUB SPONSORS (รายเดือนหรือครั้งเดียว)
    https://github.com/sponsors/demirajvazi10-max
    สำหรับผู้ที่มีบัญชี GitHub (หรืออยากสร้าง — ฟรี) ชำระด้วยบัตรปกติ ไม่ต้องใช้ PayPal กด เปิด GitHub Sponsors ลงชื่อเข้า เลือกจำนวนรายเดือนหรือชำระครั้งเดียว กรอกข้อมูลบัตรและยืนยัน (ธนาคารอาจขอให้ยืนยันในแอปหรือด้วยรหัส SMS) ยกเลิกการสนับสนุนรายเดือนได้ทุกเมื่อในการตั้งค่า GitHub (Settings > Billing and licensing)
support-bank = 3. โอนผ่านธนาคารจากเซอร์เบีย
    ผู้รับ: Demir Ajvazi
    บัญชี: 265-0000006185877-28
    ธนาคาร: Raiffeisen banka
    วัตถุประสงค์: Donation for Ultra apps
    สำหรับการโอนในประเทศ การโอนระหว่างประเทศ (SWIFT) มักมีค่าธรรมเนียมสูงกว่ามูลค่าของการบริจาคเล็กน้อย ดังนั้นจากต่างประเทศ Ko-fi เป็นทางเลือกที่ดีกว่า
support-thanks = คุณช่วยได้ฟรีเช่นกัน: บอกต่อเกี่ยวกับโปรแกรม แจ้งปัญหา หรือให้ดาวกับโครงการบน GitHub ขอบคุณ!
status-account-copied = คัดลอกเลขที่บัญชีแล้ว: { $account }

settings-title = ผู้ให้บริการ AI
settings-base-url = URL ฐาน
settings-api-key = คีย์ API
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