# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Georgian (ka).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El georgiano tiene one/other, pero tras un numeral el sustantivo queda en singular, así que las
# dos ramas dicen lo mismo; se conserva la estructura por coherencia entre idiomas.

app-name = Ultra Captions
app-description = ხელმისაწვდომი სუბტიტრების რედაქტორი, რომელიც აერთიანებს ავტომატურ ტრანსკრიფციას ლოკალური Whisper-ით და დროის დაყენებას კლავიატურიდან. Ultra ხელმისაწვდომი პროგრამების ოჯახის ნაწილი.

status-ready = მზადაა.
status-loaded = ჩატვირთულია: { $file }
status-mark-start = დასაწყისი მონიშნულია { $time }-ზე.
status-mark-end = დასასრული მონიშნულია { $time }-ზე.
status-transcribing = მიმდინარეობს ტრანსკრიფცია Whisper-ით — გრძელ ფაილებზე შეიძლება დრო დასჭირდეს…
status-transcription-failed = ტრანსკრიფცია ვერ მოხერხდა: { $error }

status-transcription-done = { $count ->
    [one] ტრანსკრიფცია დასრულდა: { $count_text } სტრიქონი. შეამოწმეთ დროები და საჭიროების შემთხვევაში გაასწორეთ.
   *[other] ტრანსკრიფცია დასრულდა: { $count_text } სტრიქონი. შეამოწმეთ დროები და საჭიროების შემთხვევაში გაასწორეთ.
}

status-imported = { $count ->
    [one] { $count_text } სტრიქონი იმპორტირდა { $file }-დან.
   *[other] { $count_text } სტრიქონი იმპორტირდა { $file }-დან.
}

status-exported = { $count ->
    [one] { $count_text } სტრიქონი ექსპორტირდა { $file }-ში.
   *[other] { $count_text } სტრიქონი ექსპორტირდა { $file }-ში.
}

error-whisper-not-found = Whisper ვერ მოიძებნა. დააინსტალირეთ ასე: pip install openai-whisper (საჭიროა Python და ffmpeg).
error-whisper-start = Whisper-ის პროცესი ვერ დაიწყო.
error-whisper-no-output = Whisper დასრულდა, მაგრამ .srt ფაილი არ შექმნილა.
error-open-media = ფაილის გახსნა ვერ მოხერხდა: { $error }

toolbar-open-media = მედიის გახსნა...
toolbar-open-media-help = მედია ფაილის გახსნა
toolbar-transcribe = ტრანსკრიბირება Whisper-ით
toolbar-transcribe-help = მედიის ტრანსკრიბირება Whisper-ით
toolbar-import-srt = .srt-ის იმპორტი
toolbar-import-srt-help = SRT ფაილის იმპორტი
toolbar-export-srt = .srt-ის ექსპორტი
toolbar-export-srt-help = SRT ფაილის ექსპორტი
toolbar-new-line = ახალი სტრიქონი (Ctrl+N)
toolbar-new-line-help = ახალი სუბტიტრის სტრიქონის დამატება
toolbar-delete-line = სტრიქონის წაშლა
toolbar-delete-line-help = მონიშნული სუბტიტრის სტრიქონის წაშლა

list-captions = სუბტიტრის სტრიქონები
column-start = დასაწყისი
column-end = დასასრული
column-text = ტექსტი

caption-row-label = { $start }-დან { $end }-მდე: { $text }

detail-selected-line = მონიშნული სტრიქონი
detail-text-label = ტექსტი:
detail-text-help = მონიშნული სტრიქონის სუბტიტრის ტექსტი
detail-start-label = დასაწყისი:
detail-end-label = დასასრული:

mark-start = მიმდინარე პოზიციაზე დასაწყისის მონიშვნა ( [ )
mark-start-help = დაკვრის მიმდინარე პოზიციაზე დასაწყისის დროის მონიშვნა
mark-end = მიმდინარე პოზიციაზე დასასრულის მონიშვნა ( ] )
mark-end-help = დაკვრის მიმდინარე პოზიციაზე დასასრულის დროის მონიშვნა

play-pause = დაკვრა / პაუზა (ინტერვალი)
play-pause-help = დაკვრა ან პაუზა
playback-position = დაკვრის პოზიცია

dialog-filter-media = მედია ფაილები
dialog-filter-srt = SubRip სუბტიტრები
dialog-filter-all = ყველა ფაილი

about = პროგრამის შესახებ
about-window-title = Ultra Captions-ის შესახებ
about-close = „პროგრამის შესახებ“ ფანჯრის დახურვა
close = დახურვა
about-created-by = შემქმნელი: Demir Ajvazi
about-version = ვერსია 0.1 (ადრეული ჩარჩო)
about-description = ხელმისაწვდომი სუბტიტრების რედაქტორი: ავტომატური ტრანსკრიფცია Whisper-ით და დროის დაყენება კლავიატურიდან. Ultra ხელმისაწვდომი პროგრამების ოჯახის ნაწილი.
about-copyright = © 2026 Demir Ajvazi
about-license = ლიცენზია: GPL-3.0

language-announce = ენა: { $language }
language-switch = ინტერფეისის გადართვა { $language }-ზე
status-label = მდგომარეობა

support-title = როგორ დავუჭიროთ მხარი ამ პროექტს
support-open-kofi = Ko-fi-ის გახსნა
support-open-sponsors = GitHub Sponsors-ის გახსნა
support-copy-account = საბანკო ანგარიშის ნომრის კოპირება
support-intro = { $app } უფასოა და უფასოდ დარჩება. თუ ის დაგეხმარათ და გსურთ განვითარების მხარდაჭერა, სამი გზა არსებობს. თქვენი მხარდაჭერა მთელ Ultra ოჯახს მიდის და არა მხოლოდ ამ პროგრამას.
support-kofi = 1. ბარათით KO-FI-ზე (ანგარიში არ არის საჭირო — ყველაზე მარტივი)
    https://ko-fi.com/ultracreativesuite
    დააჭირეთ „Ko-fi-ის გახსნა“, შეიყვანეთ თანხა, დააჭირეთ Donate და გადაიხადეთ თქვენი ბარათით (Visa ან Mastercard, საკრედიტო ან სადებეტო) ან PayPal-ით. ანგარიში არ არის საჭირო.
support-sponsors = 2. GITHUB SPONSORS (ყოველთვიურად ან ერთხელ)
    https://github.com/sponsors/demirajvazi10-max
    მათთვის, ვისაც GitHub ანგარიში აქვს (ან უნდა გახსნას — უფასოა). გადახდა ჩვეულებრივი ბარათით ხდება, PayPal არ არის საჭირო. დააჭირეთ „GitHub Sponsors-ის გახსნა“, შედით, აირჩიეთ ყოველთვიური თანხა ან ერთჯერადი გადახდა, შეიყვანეთ ბარათის მონაცემები და დაადასტურეთ (ბანკმა შეიძლება მოითხოვოს დადასტურება მის აპში ან SMS კოდით). ყოველთვიური მხარდაჭერა შეიძლება შეწყდეს ნებისმიერ დროს GitHub-ის პარამეტრებში (Settings > Billing and licensing).
support-bank = 3. საბანკო გადარიცხვა სერბეთიდან
    მიმღები: Demir Ajvazi
    ანგარიში: 265-0000006185877-28
    ბანკი: Raiffeisen banka
    დანიშნულება: Donation for Ultra apps
    შიდა გადარიცხვებისთვის; საერთაშორისო (SWIFT) გადარიცხვები ხშირად მეტი ღირს საკომისიოებში, ვიდრე მცირე შემოწირულობა, ამიტომ საზღვარგარეთიდან Ko-fi უკეთესი არჩევანია.
support-thanks = უფასოდაც შეგიძლიათ დახმარება: უამბეთ სხვებს პროგრამის შესახებ, შეატყობინეთ პრობლემებზე ან მიანიჭეთ ვარსკვლავი პროექტს GitHub-ზე. მადლობა!
status-account-copied = ანგარიშის ნომერი დაკოპირდა: { $account }

settings-title = AI პროვაიდერები
settings-base-url = საბაზისო URL
settings-api-key = API გასაღები
settings-model = მოდელი
settings-provider-local-whisper = ლოკალური Whisper (გასაღები არ არის საჭირო)
settings-save = პარამეტრების შენახვა
settings-hint = დატოვეთ მისამართი ცარიელი ლოკალური Whisper-ის გამოსაყენებლად.
status-settings-saved = პარამეტრები შენახულია.
status-line-count = { $count ->
    [one] { $count_text } სუბტიტრის სტრიქონი
   *[other] { $count_text } სუბტიტრის სტრიქონი
}
error-missing-key = დისტანციურ პროვაიდერს API გასაღები სჭირდება.
error-settings = პარამეტრები ვერ შეინახა: { $error }
error-no-media = არცერთი მედია ფაილი არ არის გახსნილი.

media-info = მედიის ინფორმაცია { $file }
media-duration = ხანგრძლივობა: { $duration }
media-no-duration = ხანგრძლივობა: უცნობია
media-audio = აუდიო: { $channels } არხი { $rate } Hz-ზე
media-no-audio = აუდიო ტრეკი არ არის
media-has-video = ვიდეო ტრეკი: არის
media-no-video = ვიდეო ტრეკი: არ არის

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