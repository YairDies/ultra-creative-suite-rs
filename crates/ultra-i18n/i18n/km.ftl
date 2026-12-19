# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Khmer (km).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El jemer no marca el plural, así que las dos ramas dicen lo mismo; se conserva la estructura
# para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = កម្មវិធីកែសម្រួលចំណងជើងរងដែលអាចចូលប្រើបាន ដែលរួមបញ្ចូលការចម្លងសំឡេងស្វ័យប្រវត្តិជាមួយ Whisper ក្នុងម៉ាស៊ីន និងការកំណត់ពេលវេលាពីក្តារចុច។ ជាផ្នែកនៃគ្រួសារ Ultra នៃកម្មវិធីដែលអាចចូលប្រើបាន។

status-ready = រួចរាល់។
status-loaded = បានផ្ទុក: { $file }
status-mark-start = ចំណុចចាប់ផ្តើមត្រូវបានសម្គាល់នៅ { $time }។
status-mark-snapped = បានផ្លាស់ចំណុចកាត់ទៅពាក្យជិតបំផុត: { $time }
status-mark-snapped-start = ចាប់ផ្តើមសម្គាល់នៅ { $time } (គែមពាក្យ)
status-mark-snapped-end = ចុងបញ្ចប់ត្រូវបានសម្គាល់នៅ { $time } (គែមពាក្យ)
status-word-no-fallback = ការសរសេរអក្សរតាមសំឡេងនៅកម្រិតពាក្យមិនមានការបម្រុងខាងក្រៅទេ។ ប្រសិនបើ Groq មិនអាចប្រើបាន ប្រព័ន្ធនឹងសរសេរអក្សរតាមសំឡេងដោយគ្មានពេលវេលារបស់ពាក្យ។
status-mark-end = ចំណុចបញ្ចប់ត្រូវបានសម្គាល់នៅ { $time }។
status-transcribing = ការ​ចម្លង — វា​អាច​ចំណាយ​ពេល​មួយ​រយៈ​សម្រាប់​ឯកសារ​យូរ​ជាង​នេះ...
status-transcription-failed = ការចម្លងសំឡេងបរាជ័យ: { $error }

status-transcription-done = { $count ->
    [one] ការចម្លងសំឡេងបានបញ្ចប់: { $count_text } បន្ទាត់។ ពិនិត្យពេលវេលា ហើយកែតម្រូវបើចាំបាច់។
   *[other] ការចម្លងសំឡេងបានបញ្ចប់: { $count_text } បន្ទាត់។ ពិនិត្យពេលវេលា ហើយកែតម្រូវបើចាំបាច់។
}

status-imported = { $count ->
    [one] បាននាំចូល { $count_text } បន្ទាត់ពី { $file }។
   *[other] បាននាំចូល { $count_text } បន្ទាត់ពី { $file }។
}

status-exported = { $count ->
    [one] បាននាំចេញ { $count_text } បន្ទាត់ទៅ { $file }។
   *[other] បាននាំចេញ { $count_text } បន្ទាត់ទៅ { $file }។
}

status-exported-without-words = សញ្ញាកម្រិតពាក្យមិនត្រូវបានរក្សាទុកក្នុងទម្រង់ { $format } ទេ។



error-whisper-not-found = ម៉ាស៊ីនខ្សឹបមិនត្រូវបានរកឃើញទេ។ វាអាចត្រូវបានទាញយកពីបង្អួចការកំណត់ នៅក្នុងផ្នែកមូលដ្ឋាន។ នេះគឺជា whisper.cpp មិនមែនជាកំណែ Python ទេ។ ទំព័រគម្រោង៖ https://github.com/ggml-org/whisper.cpp
error-whisper-start = មិនអាចចាប់ផ្តើមដំណើរការ Whisper បានទេ។
error-whisper-no-output = Whisper បានបញ្ចប់ ប៉ុន្តែមិនបានបង្កើតឯកសារ .srt ទេ។
error-open-media = មិនអាចបើកឯកសារបានទេ: { $error }

toolbar-open-media = បើកមេឌៀ...
toolbar-open-media-help = បើកឯកសារមេឌៀ
toolbar-transcribe = ចម្លងប្រព័ន្ធផ្សព្វផ្សាយ
toolbar-transcribe-help = ចម្លងឯកសារមេឌៀ
toolbar-import-subtitles = នាំចូលចំណងជើងរង
toolbar-import-subtitles-help = នាំចូលឯកសារចំណងជើងរង
toolbar-export-subtitles = នាំចេញចំណងជើងរង
toolbar-export-subtitles-help = នាំចេញចំណងជើងរងទៅជាឯកសារ
toolbar-new-line = បន្ទាត់ថ្មី (Ctrl+N)
toolbar-new-line-help = បន្ថែមបន្ទាត់ចំណងជើងរងថ្មី
toolbar-delete-line = លុបបន្ទាត់
toolbar-delete-line-help = លុបបន្ទាត់ចំណងជើងរងដែលបានជ្រើស

list-captions = បន្ទាត់ចំណងជើងរង
column-start = ចាប់ផ្តើម
column-end = បញ្ចប់
column-text = អត្ថបទ

caption-row-label = { $number } នៃ { $total }: { $start } ទៅ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $number } នៃ { $total }: { $start } – { $end } { $text }
list-empty-line = បន្ទាត់ទទេ
list-line-shortened = { $text }…

words-show = បង្ហាញពាក្យ
words-hide = លាក់ពាក្យ
words-count = ពាក្យ { $count }
words-line = { $text } ({ $start }–{ $end })
words-announce = ពាក្យនៃបន្ទាត់ { $number }: { $words }
words-hidden = ពាក្យលាក់
words-none = បន្ទាត់នេះមិនមានពាក្យទេ។

frame-label = ស៊ុមវីដេអូ
frame-label-state = { $label }: { $state }
frame-previous = ស៊ុមពីមុន
frame-next = ស៊ុមបន្ទាប់
frame-position = ស៊ុម { $number }, { $time }
frame-playing = វីដេអូកំពុងលេង
frame-paused = វីដេអូត្រូវបានផ្អាកនៅ { $time }

timeline-label = ទីតាំងចាក់សារថ្មី។
timeline-position = { $position } នៃ { $duration }
timeline-position-only = ទីតាំង { $position }

frame-describe = ពិពណ៌នាអំពីស៊ុម
frame-description = ស៊ុមនៅ { $time }: { $description }
section-media = ប្រព័ន្ធផ្សព្វផ្សាយ
section-frame = ស៊ុម
section-edit = ការកែសម្រួល
section-translation = ការបកប្រែ
translation-language = ភាសាគោលដៅ៖ { $language }
translation-tone = សំឡេង៖ { $tone }
translation-tone-formal = ផ្លូវការ
translation-tone-informal = ក្រៅផ្លូវការ
translation-tone-neutral = អព្យាក្រឹត
translation-tone-tecnico = បច្ចេកទេស
translation-tone-literario = អក្សរសាស្ត្រ
translation-glossary = សទ្ទានុក្រម​ពាក្យ, មួយ​បន្ទាត់, ជា​ពាក្យ : ការ​បក​ប្រែ
translation-requirements = តម្រូវការផ្ទាល់ខ្លួនសម្រាប់ការបកប្រែ
translation-button = បកប្រែបន្ទាត់ទាំងអស់ទៅជា { $language }
translation-progress = វឌ្ឍនភាពការបកប្រែ
translation-progress-text = ការបកប្រែបាច់ { $done } នៃ { $total }
translation-empty = មិនទាន់មានបន្ទាត់សម្រាប់បកប្រែនៅឡើយទេ។
status-translating = កំពុងបកប្រែ...
status-translation-done = ការបកប្រែបានបញ្ចប់៖ { $translated } បន្ទាត់បកប្រែ { $failed } បរាជ័យ។
status-translation-failed = ការបកប្រែបរាជ័យ៖ { $error }
status-no-translation-route = មិនមានគំរូបកប្រែដែលបានកំណត់រចនាសម្ព័ន្ធទេ។ ដំឡើងពួកវានៅក្នុងការកំណត់ ផ្នែកទី 3 ។
list-row-translation-failed = { $text } (មិនបានបកប្រែ)
frame-hint = { $frame } ។ ព្រួញ៖ ផ្លាស់ទីស៊ុមមួយ។ ការគ្រប់គ្រង D: ពិពណ៌នាអំពីវា។
frame-no-vision = គ្មានអ្នកផ្តល់ការមើលឃើញត្រូវបានកំណត់រចនាសម្ព័ន្ធទេ។
status-focus-failed = ការផ្តោតអារម្មណ៍មិនបានផ្លាស់ទីទៅផ្នែកនោះទេ។
status-describing = ការពិពណ៌នាអំពីស៊ុម...

detail-selected-line = បន្ទាត់ដែលបានជ្រើស
detail-text-label = អត្ថបទ:
detail-text-help = អត្ថបទចំណងជើងរងរបស់បន្ទាត់ដែលបានជ្រើស
detail-start-label = ចាប់ផ្តើម:
detail-end-label = បញ្ចប់:

mark-start = សម្គាល់ចំណុចចាប់ផ្តើមនៅទីតាំងបច្ចុប្បន្ន ( [ )
mark-start-help = សម្គាល់ពេលចាប់ផ្តើមនៅទីតាំងលេងបច្ចុប្បន្ន
mark-end = សម្គាល់ចំណុចបញ្ចប់នៅទីតាំងបច្ចុប្បន្ន ( ] )
mark-end-help = សម្គាល់ពេលបញ្ចប់នៅទីតាំងលេងបច្ចុប្បន្ន

play-pause = លេង / ផ្អាក (ដកឃ្លា)
play-pause-help = លេង ឬផ្អាក
playback-position = ទីតាំងលេង

dialog-filter-media = ឯកសារមេឌៀ
dialog-filter-subtitles = ឯកសារចំណងជើងរង
dialog-filter-all = ឯកសារទាំងអស់
dialog-format = ទម្រង់
dialog-save-as = រក្សាទុកជា { $format }

close = បិទ

language-announce = ភាសា: { $language }
language-switch = ប្តូរចំណុចប្រទាក់ទៅ { $language }
menu-settings = ការកំណត់
menu-interface-language = ភាសាចំណុចប្រទាក់៖ { $language }
menu-bar-name = ម៉ឺនុយការកំណត់
status-label = ស្ថានភាព

settings-title = អ្នកផ្តល់សេវា AI
settings-base-url = URL មូលដ្ឋាន
settings-api-key = សោ API
settings-test-connection = សាកល្បងការតភ្ជាប់
settings-testing = កំពុងសាកល្បងការតភ្ជាប់...
settings-test-done = រួចរាល់
settings-test-failed = បរាជ័យ
settings-connection-ok = ការតភ្ជាប់ជោគជ័យ។ ម៉ូដែលដែលអាចប្រើបាន: { $count }
settings-connection-error = កំហុស: { $reason }
settings-api-key-from-env = កំពុងប្រើអថេរបរិស្ថាន { $name }
settings-api-key-save = រក្សាទុកក្នុងកូនសោរង្វង់ប្រព័ន្ធ
settings-api-key-forget = លុបចេញពីកូនសោរង្វង់ប្រព័ន្ធ
settings-api-key-stored = បានរក្សាទុកក្នុងកូនសោរង្វង់ប្រព័ន្ធ
settings-model = ម៉ូដែល
settings-provider-local-whisper = Whisper ក្នុងម៉ាស៊ីន (មិនត្រូវការសោ)
settings-save = រក្សាទុកការកំណត់
settings-hint = ទុកអាសយដ្ឋានទទេ ដើម្បីប្រើ Whisper ក្នុងម៉ាស៊ីន។
status-settings-saved = បានរក្សាទុកការកំណត់។
status-line-count = { $count ->
    [one] { $count_text } បន្ទាត់ចំណងជើងរង
   *[other] { $count_text } បន្ទាត់ចំណងជើងរង
}
error-missing-key = អ្នកផ្តល់សេវាពីចម្ងាយត្រូវការសោ API។
error-settings = មិនអាចរក្សាទុកការកំណត់បានទេ: { $error }
error-no-media = គ្មានឯកសារមេឌៀដែលបើកទេ។

media-info = ព័ត៌មានមេឌៀសម្រាប់ { $file }
media-duration = រយៈពេល: { $duration }
media-no-duration = រយៈពេល: មិនដឹង
media-audio = សំឡេង: { $channels } ឆានែល នៅ { $rate } Hz
media-no-audio = គ្មានផ្លូវសំឡេង
media-has-video = ផ្លូវវីដេអូ: មាន
media-no-video = ផ្លូវវីដេអូ: គ្មាន

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. បន្ថែមអ្នកផ្តល់សេវា
settings-section-providers = 2. អ្នកផ្តល់សេវាដែលបានកំណត់
settings-section-chains = 3. ខ្សែសង្វាក់អ្នកផ្តល់សេវា
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = ផ្នែក៖ { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } ក្នុងចំណោម { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = អាចប្រើបាន
settings-add-pending = បំពេញវាលចាំបាច់ជាមុនសិន
# El selector de modelos y su estado.
settings-model-selector = ម៉ូដែល Whisper
settings-model-pending = { $name }៖ រង់ចាំទាញយក
settings-model-downloading-name = { $name }៖ កំពុងទាញយក... { $percent } %
settings-model-ready = { $name }៖ រួចរាល់សម្រាប់ប្រើ
settings-model-delete = លុបម៉ូដែល { $name }
settings-model-deleted = បានលុបម៉ូដែល { $name }
settings-model-delete-failed = មិនអាចលុបម៉ូដែលបានទេ៖ { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. ម៉ូដែល Whisper






settings-providers = អ្នកផ្តល់សេវា
settings-provider = អ្នកផ្តល់សេវា
settings-identifier = លេខសម្គាល់
settings-name = ឈ្មោះ
settings-api-flavour = គ្រាមភាសា API
settings-credential-kind = ប្រភេទព័ត៌មានសម្គាល់
settings-credential-env = អថេរបរិស្ថាន
settings-credential-keyring = កូនសោរង្វង់ប្រព័ន្ធ
settings-credential-none = គ្មាន (សេវាមូលដ្ឋាន)
settings-credential-name = ឈ្មោះអថេរ ឬធាតុកូនសោរង្វង់
settings-credential-missing = ឈ្មោះព័ត៌មានសម្គាល់ខ្វះ។
settings-capabilities = សមត្ថភាព
settings-add-provider = បន្ថែមអ្នកផ្តល់សេវា
settings-edit = កែសម្រួល
settings-remove = លុបចេញ
settings-remove-confirm = លុបអ្នកផ្តល់សេវា { $name }?
settings-cancel = បោះបង់
settings-remove-yes = យល់ព្រម, លុប
settings-remove-no = ទេ
settings-move-up = ផ្លាស់ឡើងលើ
settings-move-down = ផ្លាស់ចុះក្រោម
settings-add-to-chain = បន្ថែមទៅខ្សែសង្វាក់
settings-no-chain = គ្មានខ្សែសង្វាក់៖ មិនទាន់មានអ្នកផ្តល់សេវានៅឡើយ
settings-ready = រួចរាល់
settings-unavailable = មិនអាចប្រើបាន៖ { $reason }
settings-status = ស្ថានភាពការកំណត់
settings-saved = បានរក្សាទុកការកំណត់។
settings-provider-saved = បានរក្សាទុកអ្នកផ្តល់សេវា។
settings-provider-removed = បានលុបអ្នកផ្តល់សេវា។
settings-done = រួចរាល់។
# ── Componentes locales ────────────────────
settings-local-components = សមាសភាគមូលដ្ឋាន
settings-local-intro = អ្វីៗទាំងអស់នៅក្នុងទំព័រនេះត្រូវបានទាញយកទៅថតផ្ទាល់ខ្លួនរបស់អ្នក។ គ្មានអ្វីត្រូវបានដំឡើងក្នុងប្រព័ន្ធទេ។
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = FFmpeg ត្រូវការសម្រាប់ដំណើរការសំឡេង និងវីដេអូ។ បើគ្មានវាទេ កម្មវិធីមិនអាចបំប្លែងឯកសារវីដេអូជាអក្សរបានទេ។
settings-ffmpeg-install = ពិនិត្យ ឬដំឡើង FFmpeg
settings-ffmpeg-installed = បានដំឡើងនៅ { $path }
settings-ffmpeg-missing = រកមិនឃើញ
settings-ffmpeg-downloading = កំពុងទាញយក...
settings-ffmpeg-progress = កំពុងទាញយក៖ { $percent } %
settings-ffmpeg-unpacking = កំពុងបើក...
settings-whisper-engine = ម៉ាស៊ីន Whisper
settings-whisper-help = ម៉ាស៊ីនមិនរាប់បញ្ចូលទេ។ ទាញយកវាដោយប្រើប៊ូតុងខាងក្រោម ឬដំឡើង whisper.cpp ដោយដៃពី https://github.com/ggml-org/whisper.cpp ។ កម្មវិធីរកឃើញ whisper-cli ដោយខ្លួនវាផ្ទាល់៖ នៅលើផ្លូវ ក្បែរកម្មវិធី ឬកន្លែងដែលវាត្រូវបានកំណត់រចនាសម្ព័ន្ធរួចហើយ។
settings-whisper-download = ពិនិត្យ ឬទាញយក whisper.cpp
settings-models = គំរូ GGML
settings-model-download = ទាញយក
settings-model-cached = ក្នុងឃ្លាំងសម្ងាត់
settings-model-downloading = កំពុងទាញយក...
settings-tree-announce = មែកធាងផ្នែក៖ { $section }
settings-tree-focus-failed = មិន​អាច​ផ្លាស់ទី​ការ​ផ្ដោត​ទៅ​មែកធាង​ផ្នែក។
settings-method-title = របៀបដំឡើងវា។
settings-method-ask = ជ្រើសរើសវិធីសាស្ត្រដំឡើង៖
settings-method-download = ទាញយកដោយផ្ទាល់
settings-method-install = ដំឡើង
settings-method-none = គ្មានឧបករណ៍ដែលបានដំឡើងដឹងពីរបៀបធ្វើវាដោយខ្លួនឯងទេ។
settings-method-failed = { $method } មិនអាចដំឡើងវាបានទេ៖ { $reason } ។ វាបានព្យាយាម: { $command }
settings-path-added = ថតដែលបានបន្ថែមទៅផ្លូវ៖ { $path } (ធាតុ { $before } -> { $after }) ។
settings-path-already = ថត { $path } រួចហើយនៅលើផ្លូវ (ធាតុ { $before }) ។
settings-path-restart = ចេញ ហើយចូលវិញ ដូច្នេះកម្មវិធីដែលបើករួចហើយឃើញវា។
settings-path-failed = មិនអាចបន្ថែម { $path } ទៅ PATH៖ { $reason }
settings-model-no-engine = ម៉ូដែលរស់នៅក្នុងថតម៉ូដែលនៃម៉ាស៊ីន whisper.cpp ដូច្នេះម៉ាស៊ីនមកមុនគេ៖ ប្រើប៊ូតុងខាងលើ។
settings-discovery-started = ស្វែងយល់ពីសមត្ថភាពគំរូ...
settings-discovery-done = ម៉ូដែល { $models }, { $confirmed } ជាមួយនឹងសមត្ថភាពដែលបានបញ្ជាក់។
settings-discovery-failed = អ្នកផ្តល់សេវាត្រូវបានរក្សាទុក ប៉ុន្តែសមត្ថភាពរបស់វាមិនអាចត្រូវបានរកឃើញ៖ { $reason }
settings-discovery-no-key = អ្នកផ្តល់សេវាត្រូវបានរក្សាទុក។ មិនមានគន្លឹះដើម្បីស្វែងរកសមត្ថភាពរបស់វាជាមួយ។
settings-chain-title = ខ្សែសង្វាក់គំរូតាមជំនាញ
settings-chain-capability = ជំនាញ
settings-chain-capability-name = ជំនាញខ្សែសង្វាក់
settings-chain-add = បន្ថែមគំរូទៅខ្សែសង្វាក់ { $capability }
settings-chain-add-empty = រកមិនឃើញគំរូសម្រាប់ជំនាញនេះទេ។ កំណត់រចនាសម្ព័ន្ធអ្នកផ្តល់សេវាក្នុង Ctrl+1។
settings-chain-empty = មិនទាន់មានម៉ូដែលនៅក្នុងខ្សែសង្វាក់ { $capability } នៅឡើយទេ។
settings-chain-row = { $model } — { $provider }
settings-chain-up = ផ្លាស់ទី { $model } នៃ { $provider } ឡើងលើ អាទិភាព { $position }
settings-chain-down = ផ្លាស់ទី { $model } នៃ { $provider } ចុះក្រោម អាទិភាព { $position }
settings-chain-remove = ដក { $model } នៃ { $provider } ចេញពីខ្សែសង្វាក់
settings-chain-capability-changed = ជំនាញ៖ { $capability }
settings-chain-model-added = { $model } បានបន្ថែមទៅខ្សែសង្វាក់ { $capability }
settings-chain-model-removed = { $model } បានដកចេញពីខ្សែសង្វាក់
settings-chain-default-model = គ
settings-provider-added-cleared = អ្នកផ្តល់ { $id } បានបន្ថែម។ ទម្រង់បែបបទត្រូវបានជម្រះ។
settings-chain-list-name = ម៉ូដែលនៅក្នុងខ្សែសង្វាក់ { $capability }
settings-chain-row-accessible = គំរូ { $model }, អ្នកផ្តល់សេវា { $provider }, អាទិភាព { $position }
settings-saved-reloaded = បានរក្សាទុក។ សេវាកម្មកំពុងប្រើប្រាស់ការកំណត់រចនាសម្ព័ន្ធថ្មីរួចហើយ (ការកែប្រែ { $revision })។
settings-saved-without-service = បានរក្សាទុក។ សេវាកម្មមិនដំណើរការ; វានឹងប្រើការកំណត់នេះនៅពេលវាចាប់ផ្តើម។
settings-saved-not-applied = បានរក្សាទុក ប៉ុន្តែសេវាកម្មមិនអនុវត្តវាទេ៖ { $reason }
settings-chain-add-complete = រាល់​គំរូ​ដែល​បាន​រក​ឃើញ​ដែល​អាច​ធ្វើ​បាន​គឺ​ស្ថិត​ក្នុង​ខ្សែ​សង្វាក់​រួច​ហើយ។ យកមួយចេញដើម្បីផ្លាស់ប្តូរវា។
transcribe-dialog-title = ចម្លងប្រព័ន្ធផ្សព្វផ្សាយ
transcribe-dialog-language = ភាសាអូឌីយ៉ូ
transcribe-action = ប្រតិចារឹក
cancel = បោះបង់
settings-api-key-add = បន្ថែមសោ
settings-api-key-manage = គ្រប់គ្រងសោ
settings-api-key-create = បង្កើត
settings-api-key-replace = ជំនួស
settings-api-key-close = បិទ
settings-api-key-dialog-title = សោ API
settings-api-key-target-env = អថេរបរិស្ថាន { $name } នឹងត្រូវបានបង្កើត
settings-api-key-target-store = វានឹងត្រូវបានរក្សាទុកនៅក្នុងឃ្លាំងប្រព័ន្ធជា { $name }
settings-api-key-present = មានកូនសោនៅក្នុង { $where } រួចហើយ
settings-api-key-absent = មិនមានសោនៅក្នុង { $where } ទេ។
settings-api-key-needs-name = ដាក់ឈ្មោះឱ្យអត្តសញ្ញាណជាមុនសិន
settings-api-key-deleted = បានលុបសោ
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = អ្នកផ្តល់សេវានេះមិនប្រើសោទេ។
