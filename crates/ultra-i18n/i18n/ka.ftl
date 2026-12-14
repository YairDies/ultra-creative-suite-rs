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
status-mark-snapped = ჭრა გადატანილია უახლოეს სიტყვაზე: { $time }
status-mark-snapped-start = დასაწყისი მონიშნულია { $time } (სიტყვის ზღვარი)
status-mark-snapped-end = ბოლო მონიშნულია { $time }-ზე (სიტყვის კიდე)
status-word-no-fallback = სიტყვების დონეზე ტრანსკრიფციას გარე რეზერვი არ აქვს. თუ Groq მიუწვდომელია, ტრანსკრიფცია შესრულდება სიტყვების დროების გარეშე.
status-mark-end = დასასრული მონიშნულია { $time }-ზე.
status-transcribing = ტრანსკრიფცია — ამას შეიძლება გარკვეული დრო დასჭირდეს უფრო ხანგრძლივი ფაილებისთვის...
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

status-exported-without-words = სიტყვების დონის ნიშნები არ არის შენახული { $format } ფორმატში.



error-whisper-not-found = Whisper ვერ მოიძებნა. დააინსტალირეთ ასე: pip install openai-whisper (საჭიროა Python და ffmpeg).
error-whisper-start = Whisper-ის პროცესი ვერ დაიწყო.
error-whisper-no-output = Whisper დასრულდა, მაგრამ .srt ფაილი არ შექმნილა.
error-open-media = ფაილის გახსნა ვერ მოხერხდა: { $error }

toolbar-open-media = მედიის გახსნა...
toolbar-open-media-help = მედია ფაილის გახსნა
toolbar-transcribe = მედიის ტრანსკრიფცია
toolbar-transcribe-help = მედია ფაილის ტრანსკრიფცია
toolbar-import-subtitles = სუბტიტრების იმპორტი
toolbar-import-subtitles-help = სუბტიტრების ფაილის იმპორტი
toolbar-export-subtitles = სუბტიტრების ექსპორტი
toolbar-export-subtitles-help = სუბტიტრების ექსპორტი ფაილში
toolbar-new-line = ახალი სტრიქონი (Ctrl+N)
toolbar-new-line-help = ახალი სუბტიტრის სტრიქონის დამატება
toolbar-delete-line = სტრიქონის წაშლა
toolbar-delete-line-help = მონიშნული სუბტიტრის სტრიქონის წაშლა

list-captions = სუბტიტრის სტრიქონები
column-start = დასაწყისი
column-end = დასასრული
column-text = ტექსტი

caption-row-label = { $number } { $total }-დან: { $start }-დან { $end }-მდე: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = ცარიელი ხაზი
list-line-shortened = { $text }…

words-show = სიტყვების ჩვენება
words-hide = სიტყვების დამალვა
words-count = { $count } სიტყვები
words-line = { $text } ({ $start }–{ $end })
words-announce = ხაზის სიტყვები { $number }: { $words }
words-hidden = სიტყვები დამალულია
words-none = ამ ხაზს სიტყვები არ აქვს.

frame-label = ვიდეო ჩარჩო
frame-label-state = { $label }: { $state }
frame-previous = წინა ჩარჩო
frame-next = შემდეგი ჩარჩო
frame-position = ჩარჩო { $number }, { $time }
frame-playing = ვიდეო უკრავს
frame-paused = ვიდეო შეჩერებულია { $time }-ზე

timeline-label = დაკვრის პოზიცია
timeline-position = { $position } { $duration }-დან
timeline-position-only = პოზიცია { $position }

frame-describe = აღწერეთ ჩარჩო
frame-description = ჩარჩო { $time }-ზე: { $description }
frame-no-vision = ხედვის პროვაიდერი არ არის კონფიგურირებული.
status-describing = ჩარჩოს აღწერა...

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
dialog-filter-subtitles = სუბტიტრების ფაილები
dialog-filter-all = ყველა ფაილი
dialog-format = ფორმატი
dialog-save-as = შეინახეთ როგორც { $format }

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
settings-test-connection = კავშირის შემოწმება
settings-testing = მიმდინარეობს კავშირის შემოწმება...
settings-test-done = დასრულდა
settings-test-failed = ვერ მოხერხდა
settings-connection-ok = კავშირი წარმატებულია. ხელმისაწვდომი მოდელები: { $count }
settings-connection-error = შეცდომა: { $reason }
settings-api-key-from-env = გამოიყენება გარემოს ცვლადი { $name }
settings-api-key-save = სისტემის გასაღებების რგოლში შენახვა
settings-api-key-forget = სისტემის გასაღებების რგოლიდან წაშლა
settings-api-key-stored = შენახულია სისტემის გასაღებების რგოლში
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
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. პროვაიდერის დამატება
settings-section-providers = 2. მოწყობილი პროვაიდერები
settings-section-chains = 3. პროვაიდერების ჯაჭვები
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = სექცია: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = ხელმისაწვდომია
settings-add-pending = ჯერ შეავსეთ სავალდებულო ველები
# El selector de modelos y su estado.
settings-model-selector = Whisper-ის მოდელი
settings-model-pending = { $name }: ელოდება ჩამოტვირთვას
settings-model-downloading-name = { $name }: იტვირთება... { $percent } %
settings-model-ready = { $name }: მზადაა გამოსაყენებლად
settings-model-delete = მოდელის { $name } წაშლა
settings-model-deleted = მოდელი { $name } წაშლილია
settings-model-delete-failed = მოდელის წაშლა ვერ მოხერხდა: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper-ის მოდელები






settings-providers = პროვაიდერები
settings-provider = პროვაიდერი
settings-identifier = იდენტიფიკატორი
settings-name = სახელი
settings-api-flavour = API დიალექტი
settings-credential-kind = ავტორიზაციის მონაცემის ტიპი
settings-credential-env = გარემოს ცვლადი
settings-credential-keyring = სისტემის გასაღებების რგოლი
settings-credential-none = არცერთი (ლოკალური სერვისი)
settings-credential-name = ცვლადის ან გასაღებების რგოლის ჩანაწერის სახელი
settings-credential-missing = ავტორიზაციის მონაცემის სახელი აკლია.
settings-capabilities = შესაძლებლობები
settings-add-provider = პროვაიდერის დამატება
settings-edit = რედაქტირება
settings-remove = წაშლა
settings-remove-confirm = წავშალოთ პროვაიდერი { $name }?
settings-cancel = გაუქმება
settings-remove-yes = დიახ, წაშლა
settings-remove-no = არა
settings-move-up = ზემოთ გადატანა
settings-move-down = ქვემოთ გადატანა
settings-add-to-chain = ჯაჭვში დამატება
settings-no-chain = ჯაჭვი არ არის: ჯერ არავინ ემსახურება
settings-ready = მზადაა
settings-unavailable = მიუწვდომელია: { $reason }
settings-status = პარამეტრების მდგომარეობა
settings-saved = პარამეტრები შენახულია.
settings-provider-saved = პროვაიდერი შენახულია.
settings-provider-removed = პროვაიდერი წაშლილია.
settings-done = დასრულდა.
# ── Componentes locales ────────────────────
settings-local-components = ლოკალური კომპონენტები
settings-local-intro = ამ გვერდზე არსებული ყველაფერი თქვენს საკუთარ საქაღალდეში ჩამოიტვირთება. სისტემაში არაფერი დამონტაჟდება.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg საჭიროა აუდიოსა და ვიდეოს დასამუშავებლად. მის გარეშე აპლიკაცია ვერ გადაიყვანს ვიდეო ფაილებს ტექსტად.
settings-ffmpeg-install = FFmpeg-ის შემოწმება ან დაყენება
settings-ffmpeg-installed = დაყენებულია { $path } -ში
settings-ffmpeg-missing = ვერ მოიძებნა
settings-ffmpeg-downloading = მიმდინარეობს ჩამოტვირთვა...
settings-ffmpeg-progress = მიმდინარეობს ჩამოტვირთვა: { $percent } %
settings-ffmpeg-unpacking = მიმდინარეობს ამოღება...
settings-whisper-engine = Whisper-ის ძრავა
settings-whisper-path = გზა შესრულებად ფაილამდე
settings-whisper-browse = დათვალიერება...
settings-whisper-help = ძრავა არ შედის. დააყენეთ whisper.cpp თქვენი დისტრიბუტივის პაკეტიდან ან მისი გამოშვებების გვერდიდან, შემდეგ აირჩიეთ შესრულებადი ფაილი აქ.
settings-models = GGML მოდელები
settings-model-download = ჩამოტვირთვა
settings-model-cached = ქეშშია
settings-model-downloading = მიმდინარეობს ჩამოტვირთვა...
settings-discovery-started = მოდელის შესაძლებლობების აღმოჩენა...
settings-discovery-done = { $models } მოდელები, { $confirmed } დადასტურებული შესაძლებლობებით.
settings-discovery-failed = პროვაიდერი შენახულია, მაგრამ მისი შესაძლებლობები ვერ იქნა აღმოჩენილი: { $reason }
settings-discovery-no-key = პროვაიდერი შენახულია. არ არსებობს გასაღები მისი შესაძლებლობების აღმოსაჩენად.
settings-chain-title = მოდელის ჯაჭვი უნარებით
settings-chain-capability = უნარი
settings-chain-capability-name = ჯაჭვის უნარი
settings-chain-add = დაამატეთ მოდელი { $capability } ჯაჭვს
settings-chain-add-empty = ამ უნარისთვის მოდელები არ არის აღმოჩენილი. პროვაიდერის კონფიგურაცია Ctrl+1-ში.
settings-chain-empty = { $capability } ჯაჭვში ჯერ მოდელი არ არის.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $model } { $provider }-დან ზემოთ გადატანა, პრიორიტეტი { $position }
settings-chain-down = გადაიტანეთ { $model } { $provider }-დან ქვემოთ, პრიორიტეტული { $position }
settings-chain-remove = ამოიღეთ { $model } of { $provider } ჯაჭვიდან
settings-chain-capability-changed = უნარი: { $capability }
settings-chain-model-added = { $model } დაემატა { $capability } ჯაჭვს
settings-chain-model-removed = { $model } ამოღებულია ჯაჭვიდან
settings-chain-default-model = ნ
settings-provider-added-cleared = დამატებულია პროვაიდერი { $id }. ფორმა გასუფთავებულია.
settings-chain-list-name = მოდელები { $capability } ჯაჭვში
settings-chain-row-accessible = მოდელი { $model }, პროვაიდერი { $provider }, პრიორიტეტი { $position }
settings-saved-reloaded = შენახულია. სერვისი უკვე იყენებს ახალ კონფიგურაციას (რევიზია { $revision }).
settings-saved-without-service = შენახულია. სერვისი არ მუშაობს; ის გამოიყენებს ამ კონფიგურაციას, როდესაც ის დაიწყება.
settings-saved-not-applied = შენახულია, მაგრამ სერვისმა არ გამოიყენა: { $reason }
settings-chain-add-complete = ყველა აღმოჩენილი მოდელი, რომელსაც ამის გაკეთება შეუძლია, უკვე ჯაჭვშია. ამოიღეთ ერთი შესაცვლელად.
transcribe-dialog-title = მედიის ტრანსკრიფცია
transcribe-dialog-language = აუდიო ენა
transcribe-action = ტრანსკრიფცია
cancel = გაუქმება
settings-api-key-add = გასაღების დამატება
settings-api-key-manage = გასაღების მართვა
settings-api-key-create = შექმნა
settings-api-key-replace = ჩანაცვლება
settings-api-key-close = დახურვა
settings-api-key-dialog-title = API გასაღები
settings-api-key-target-env = შეიქმნება გარემოს ცვლადი { $name }
settings-api-key-target-store = ის შეინახება სისტემის მაღაზიაში, როგორც { $name }
settings-api-key-present = { $where }-ში უკვე არის გასაღები
settings-api-key-absent = { $where }-ში გასაღები არ არის
settings-api-key-needs-name = ჯერ დაასახელეთ რწმუნებათა სიგელები
settings-api-key-deleted = გასაღები წაიშალა
settings-api-key-restart = გადატვირთეთ სერვისი, რათა ის ნახოს
settings-api-key-not-needed = ეს პროვაიდერი არ იყენებს გასაღებს
