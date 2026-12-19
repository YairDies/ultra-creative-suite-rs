# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Azerbaijani (az).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El azerbaiyano tiene one/other, pero tras un numeral el sustantivo queda en singular, así que
# las dos ramas dicen lo mismo; se conserva la estructura para que todos los idiomas tengan los
# mismos mensajes.

app-name = Ultra Captions
app-description = Əlçatan altyazı redaktoru: yerli Whisper ilə avtomatik transkripsiyanı klaviaturadan vaxt təyini ilə birləşdirir. Ultra əlçatan proqramlar ailəsinin bir hissəsi.

status-ready = Hazır.
status-loaded = Yükləndi: { $file }
status-mark-start = Başlanğıc { $time } vaxtında işarələndi.
status-mark-snapped = Kəsim ən yaxın sözə köçürüldü: { $time }
status-mark-snapped-start = { $time } ilə işarələnmiş başlanğıc (söz kənarı)
status-mark-snapped-end = Sonluq { $time } ilə işarələnib (sözün kənarı)
status-word-no-fallback = Söz səviyyəsində transkripsiyanın xarici ehtiyatı yoxdur. Groq əlçatan deyilsə, transkripsiya söz vaxtları olmadan aparılacaq.
status-mark-end = Son { $time } vaxtında işarələndi.
status-transcribing = Transkripsiya — bu daha uzun fayllar üçün bir az vaxt ala bilər...
status-transcription-failed = Transkripsiya alınmadı: { $error }

status-transcription-done = { $count ->
    [one] Transkripsiya bitdi: { $count_text } sətir. Vaxtları yoxlayın və lazım gələrsə düzəldin.
   *[other] Transkripsiya bitdi: { $count_text } sətir. Vaxtları yoxlayın və lazım gələrsə düzəldin.
}

status-imported = { $count ->
    [one] { $file } faylından { $count_text } sətir idxal edildi.
   *[other] { $file } faylından { $count_text } sətir idxal edildi.
}

status-exported = { $count ->
    [one] { $file } faylına { $count_text } sətir ixrac edildi.
   *[other] { $file } faylına { $count_text } sətir ixrac edildi.
}

status-exported-without-words = Söz səviyyəli işarələr { $format } formatında saxlanmır.



error-whisper-not-found = Pıçıltı mühərriki tapılmadı. Onu parametrlər pəncərəsindən, Yerli komponentlərdə yükləmək olar; bu Python versiyası deyil, whisper.cpp-dir. Layihə səhifəsi: https://github.com/ggml-org/whisper.cpp
error-whisper-start = Whisper prosesini başlatmaq mümkün olmadı.
error-whisper-no-output = Whisper bitdi, lakin heç bir .srt faylı yaratmadı.
error-open-media = Faylı açmaq mümkün olmadı: { $error }

toolbar-open-media = Media aç...
toolbar-open-media-help = Media faylı aç
toolbar-transcribe = Medianı transkripsiya edin
toolbar-transcribe-help = Media faylını transkripsiya edin
toolbar-import-subtitles = Altyazıları idxal edin
toolbar-import-subtitles-help = Altyazı faylını idxal edin
toolbar-export-subtitles = Altyazıları ixrac edin
toolbar-export-subtitles-help = Altyazıları fayla ixrac edin
toolbar-new-line = Yeni sətir (Ctrl+N)
toolbar-new-line-help = Yeni altyazı sətri əlavə et
toolbar-delete-line = Sətri sil
toolbar-delete-line-help = Seçilmiş altyazı sətrini sil

list-captions = Altyazı sətirləri
column-start = Başlanğıc
column-end = Son
column-text = Mətn

caption-row-label = { $number } / { $total }: { $start } – { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
caption-row-visible-numbered = { $total }-in { $number }: { $start } – { $end } { $text }
list-empty-line = Boş xətt
list-line-shortened = { $text }…

words-show = Sözləri göstərin
words-hide = Sözləri gizlət
words-count = { $count } sözləri
words-line = { $text } ({ $start }–{ $end })
words-announce = { $number } sətir sözləri: { $words }
words-hidden = Sözlər gizlədilib
words-none = Bu sətirdə söz yoxdur.

frame-label = Video çərçivə
frame-label-state = { $label }: { $state }
frame-previous = Əvvəlki çərçivə
frame-next = Növbəti çərçivə
frame-position = Çərçivə { $number }, { $time }
frame-playing = Video oxunur
frame-paused = Video { $time }-də dayandırılıb

timeline-label = Oynatma mövqeyi
timeline-position = { $position } və { $duration }
timeline-position-only = Vəzifə { $position }

frame-describe = Çərçivəni təsvir edin
frame-description = { $time }-də çərçivə: { $description }
section-media = Media
section-frame = Çərçivə
section-edit = Redaktə
section-translation = Tərcümə
translation-language = Hədəf dili: { $language }
translation-tone = Ton: { $tone }
translation-tone-formal = Formal
translation-tone-informal = Qeyri-rəsmi
translation-tone-neutral = Neytral
translation-tone-tecnico = Texniki
translation-tone-literario = Ədəbi
translation-glossary = Terminlər lüğəti, hər sətirdə bir, termin olaraq: tərcümə
translation-requirements = Tərcümə üçün fərdi tələblər
translation-button = Bütün sətirləri { $language }-ə tərcümə edin
translation-progress = Tərcümə tərəqqi
translation-progress-text = Tərcümə edilir, { $done }-dən { $total }-dən toplu
translation-empty = Tərcümə etmək üçün hələ heç bir sətir yoxdur.
status-translating = Tərcümə edilir...
status-translation-done = Tərcümə tamamlandı: { $translated } sətir tərcümə edildi, { $failed } uğursuz oldu.
status-translation-failed = Tərcümə uğursuz oldu: { $error }
status-no-translation-route = Konfiqurasiya edilmiş tərcümə modelləri yoxdur. Onları Parametrlər, bölmə 3-də quraşdırın.
list-row-translation-failed = { $text } (tərcümə olunmamış)
frame-hint = { $frame }. Oklar: bir çərçivəni hərəkət etdirin. Nəzarət D: təsvir edin.
frame-no-vision = Heç bir görmə provayderi konfiqurasiya edilməyib.
status-focus-failed = Fokus həmin hissəyə keçmədi.
status-describing = Çərçivənin təsviri...

detail-selected-line = Seçilmiş sətir
detail-text-label = Mətn:
detail-text-help = Seçilmiş sətrin altyazı mətni
detail-start-label = Başlanğıc:
detail-end-label = Son:

mark-start = Başlanğıcı cari mövqedə işarələ ( [ )
mark-start-help = Başlanğıc vaxtını cari oxutma mövqeyində işarələ
mark-end = Sonu cari mövqedə işarələ ( ] )
mark-end-help = Son vaxtını cari oxutma mövqeyində işarələ

play-pause = Oxut / Fasilə (Boşluq)
play-pause-help = Oxut və ya fasilə ver
playback-position = Oxutma mövqeyi

dialog-filter-media = Media faylları
dialog-filter-subtitles = Altyazı faylları
dialog-filter-all = Bütün fayllar
dialog-format = Format
dialog-save-as = { $format } kimi yadda saxlayın

close = Bağla

language-announce = Dil: { $language }
language-switch = İnterfeysi { $language } dilinə keçir
menu-settings = Parametrlər
menu-interface-language = İnterfeys dili: { $language }
menu-bar-name = Parametrlər menyusu
status-label = Vəziyyət

settings-title = AI təchizatçıları
settings-base-url = Əsas URL
settings-api-key = API açarı
settings-test-connection = Bağlantını yoxla
settings-testing = Bağlantı yoxlanılır...
settings-test-done = Tamamlandı
settings-test-failed = Uğursuz
settings-connection-ok = Bağlantı uğurludur. Mövcud modellər: { $count }
settings-connection-error = Xəta: { $reason }
settings-api-key-from-env = Mühit dəyişəni { $name } istifadə olunur
settings-api-key-save = Sistem açar halqasına yadda saxla
settings-api-key-forget = Sistem açar halqasından sil
settings-api-key-stored = Sistem açar halqasında yadda saxlanıldı
settings-model = Model
settings-provider-local-whisper = Yerli Whisper (açar lazım deyil)
settings-save = Ayarları yadda saxla
settings-hint = Yerli Whisper istifadə etmək üçün ünvanı boş buraxın.
status-settings-saved = Ayarlar yadda saxlanıldı.
status-line-count = { $count ->
    [one] { $count_text } altyazı sətri
   *[other] { $count_text } altyazı sətri
}
error-missing-key = Uzaq təchizatçıya API açarı lazımdır.
error-settings = Ayarları yadda saxlamaq mümkün olmadı: { $error }
error-no-media = Heç bir media faylı açıq deyil.

media-info = { $file } üçün media məlumatı
media-duration = Müddət: { $duration }
media-no-duration = Müddət: bilinmir
media-audio = Səs: { $rate } Hz-də { $channels } kanal
media-no-audio = Səs treki yoxdur
media-has-video = Video trek: var
media-no-video = Video trek: yoxdur

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Provayder əlavə et
settings-section-providers = 2. Konfiqurasiya edilmiş provayderlər
settings-section-chains = 3. Provayder zəncirləri
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Bölmə: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $total } içində { $position })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = mövcuddur
settings-add-pending = əvvəlcə tələb olunan xanaları doldurun
# El selector de modelos y su estado.
settings-model-selector = Whisper modeli
settings-model-pending = { $name }: endirmə gözlənilir
settings-model-downloading-name = { $name }: endirilir... { $percent } %
settings-model-ready = { $name }: istifadəyə hazırdır
settings-model-delete = { $name } modelini sil
settings-model-deleted = { $name } modeli silindi
settings-model-delete-failed = Modeli silmək mümkün olmadı: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modelləri






settings-providers = Provayderlər
settings-provider = Provayder
settings-identifier = Identifikator
settings-name = Ad
settings-api-flavour = API dialekti
settings-credential-kind = Kimlik məlumatı növü
settings-credential-env = Mühit dəyişəni
settings-credential-keyring = Sistem açar halqası
settings-credential-none = Heç biri (yerli xidmət)
settings-credential-name = Dəyişənin və ya açar halqası qeydinin adı
settings-credential-missing = Kimlik məlumatının adı yoxdur.
settings-capabilities = İmkanlar
settings-add-provider = Provayder əlavə et
settings-edit = Redaktə et
settings-remove = Sil
settings-remove-confirm = Provayder { $name } silinsin?
settings-cancel = Ləğv et
settings-remove-yes = Bəli, sil
settings-remove-no = Xeyr
settings-move-up = Yuxarı köçür
settings-move-down = Aşağı köçür
settings-add-to-chain = Zəncirə əlavə et
settings-no-chain = Zəncir yoxdur: hələ heç kim xidmət etmir
settings-ready = Hazır
settings-unavailable = Əlçatan deyil: { $reason }
settings-status = Konfiqurasiya vəziyyəti
settings-saved = Konfiqurasiya yadda saxlanıldı.
settings-provider-saved = Provayder yadda saxlanıldı.
settings-provider-removed = Provayder silindi.
settings-done = Hazırdır.
# ── Componentes locales ────────────────────
settings-local-components = Yerli komponentlər
settings-local-intro = Bu səhifədəki hər şey öz qovluğunuza endirilir. Sistemə heç nə quraşdırılmır.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Səs və videonu emal etmək üçün FFmpeg lazımdır. O olmadan tətbiq video fayllarını transkripsiya edə bilməz.
settings-ffmpeg-install = FFmpeg-i yoxla və ya quraşdır
settings-ffmpeg-installed = { $path } ünvanında quraşdırılıb
settings-ffmpeg-missing = Tapılmadı
settings-ffmpeg-downloading = Endirilir...
settings-ffmpeg-progress = Endirilir: { $percent } %
settings-ffmpeg-unpacking = Arxdan çıxarılır...
settings-whisper-engine = Whisper mühərriki
settings-whisper-help = Motor daxil deyil. Aşağıdakı düymə ilə onu yükləyin və ya https://github.com/ggml-org/whisper.cpp ünvanından whisper.cpp-ni əl ilə quraşdırın. Tətbiq öz-özünə fısıltı-cli tapır: PATH-də, proqramın yanında və ya onun artıq konfiqurasiya edildiyi yerdə.
settings-whisper-download = whisper.cpp-i yoxlayın və ya endirin
settings-models = GGML modelləri
settings-model-download = Endir
settings-model-cached = Keşdə
settings-model-downloading = Endirilir...
settings-tree-announce = Bölmələr ağacı: { $section }
settings-tree-focus-failed = Diqqəti bölmələr ağacına köçürmək mümkün olmadı.
settings-method-title = Onu necə quraşdırmaq olar
settings-method-ask = Quraşdırma üsulunu seçin:
settings-method-download = Birbaşa yükləmə
settings-method-install = Quraşdırın
settings-method-none = Heç bir quraşdırılmış alət bunu öz başına necə edəcəyini bilmir.
settings-method-failed = { $method } onu quraşdıra bilmədi: { $reason }. Çalışdı: { $command }
settings-path-added = PATH-ə əlavə edilən qovluq: { $path } ({ $before } -> { $after } girişləri).
settings-path-already = { $path } qovluğu artıq PATH-də idi ({ $before } girişləri).
settings-path-restart = Çıxın və yenidən daxil olun ki, artıq açıq olan proqramlar onu görsün.
settings-path-failed = { $path } PATH-ə əlavə edilə bilmədi: { $reason }
settings-model-no-engine = Modellər whisper.cpp mühərrikinin modellər qovluğunda yaşayır, ona görə də mühərrik birinci gəlir: yuxarıdakı düyməni istifadə edin.
settings-discovery-started = Model imkanları kəşf edilir...
settings-discovery-done = { $models } modelləri, təsdiq edilmiş qabiliyyəti olan { $confirmed }.
settings-discovery-failed = Provayder saxlanıldı, lakin onun imkanlarını aşkar etmək mümkün olmadı: { $reason }
settings-discovery-no-key = Provayder yadda saxlandı. Onun imkanlarını kəşf etmək üçün heç bir açar yoxdur.
settings-chain-title = Zənciri bacarıqla modelləşdirin
settings-chain-capability = Bacarıq
settings-chain-capability-name = Zəncirləmə bacarığı
settings-chain-add = { $capability } zəncirinə model əlavə edin
settings-chain-add-empty = Bu bacarıq üçün heç bir model tapılmadı. Ctrl+1-də provayderi konfiqurasiya edin.
settings-chain-empty = { $capability } zəncirində hələ heç bir model yoxdur.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $model }-ni { $provider }-dən yuxarıya köçürün, prioritet { $position }
settings-chain-down = { $model }-ni { $provider }-dən aşağıya köçürün, prioritet { $position }
settings-chain-remove = { $provider }-in { $model }-ni zəncirdən çıxarın
settings-chain-capability-changed = Bacarıq: { $capability }
settings-chain-model-added = { $model } { $capability } zəncirinə əlavə edildi
settings-chain-model-removed = { $model } zəncirdən çıxarıldı
settings-chain-default-model = s
settings-provider-added-cleared = Provayder { $id } əlavə edildi. Forma təmizləndi.
settings-chain-list-name = { $capability } zəncirindəki modellər
settings-chain-row-accessible = Model { $model }, provayder { $provider }, prioritet { $position }
settings-saved-reloaded = Saxlandı. Xidmət artıq yeni konfiqurasiyadan istifadə edir (revision { $revision }).
settings-saved-without-service = Saxlandı. Xidmət işləmir; başlayanda bu konfiqurasiyadan istifadə edəcək.
settings-saved-not-applied = Yadda saxlandı, lakin xidmət bunu tətbiq etmədi: { $reason }
settings-chain-add-complete = Bunu edə biləcək hər kəşf edilmiş model artıq zəncirdədir. Dəyişmək üçün birini çıxarın.
transcribe-dialog-title = Medianı transkripsiya edin
transcribe-dialog-language = Audio dili
transcribe-action = Transkripsiya edin
cancel = Ləğv et
settings-api-key-add = Açar əlavə edin
settings-api-key-manage = Açarı idarə et
settings-api-key-create = Yaradın
settings-api-key-replace = Əvəz edin
settings-api-key-close = Bağlayın
settings-api-key-dialog-title = API açarı
settings-api-key-target-env = { $name } mühit dəyişəni yaradılacaq
settings-api-key-target-store = O, sistem mağazasında { $name } kimi yadda saxlanılacaq
settings-api-key-present = { $where }-də artıq bir açar var
settings-api-key-absent = { $where }-də açar yoxdur
settings-api-key-needs-name = Əvvəlcə etimadnaməyə bir ad verin
settings-api-key-deleted = Açar silindi
settings-api-key-restart = Xidməti yenidən başladın ki, görsün
settings-api-key-not-needed = Bu provayder açardan istifadə etmir
