# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Turkish (tr).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El turco no marca el plural en el sustantivo tras un numeral, así que las dos ramas dicen lo
# mismo; se conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = Erişilebilir bir altyazı düzenleyicisi; yerel Whisper ile otomatik deşifreyi ve klavyeyle zamanlama ayarını bir araya getirir. Erişilebilir yazılımlardan oluşan Ultra ailesinin bir parçası.

status-ready = Hazır.
status-loaded = Yüklendi: { $file }
status-mark-start = Başlangıç { $time } olarak işaretlendi.
status-mark-snapped = Kesim en yakın sözcüğe taşındı: { $time }
status-mark-snapped-start = { $time } (kelime kenarı) noktasından işaretlenmeye başlayın
status-mark-snapped-end = Sonu { $time }'te işaretlendi (kelime kenarı)
status-word-no-fallback = Sözcük düzeyinde yazıya çevirmede harici yedek yok. Groq kullanılamıyorsa sözcük zamanları olmadan yazıya çevrilir.
status-mark-end = Bitiş { $time } olarak işaretlendi.
status-transcribing = Metne dönüştürme — daha uzun dosyalar için bu işlem biraz zaman alabilir...
status-transcription-failed = Deşifre başarısız: { $error }

status-transcription-done = { $count ->
    [one] Deşifre tamamlandı: { $count_text } satır. Zamanlamayı kontrol edin ve gerekirse düzeltin.
   *[other] Deşifre tamamlandı: { $count_text } satır. Zamanlamayı kontrol edin ve gerekirse düzeltin.
}

status-imported = { $count ->
    [one] { $file } dosyasından { $count_text } satır içe aktarıldı.
   *[other] { $file } dosyasından { $count_text } satır içe aktarıldı.
}

status-exported = { $count ->
    [one] { $file } dosyasına { $count_text } satır dışa aktarıldı.
   *[other] { $file } dosyasına { $count_text } satır dışa aktarıldı.
}

status-exported-without-words = Kelime düzeyindeki işaretler { $format } formatında kaydedilmez.



error-whisper-not-found = Whisper bulunamadı. Şununla kurun: pip install openai-whisper (Python + ffmpeg gerekir).
error-whisper-start = Whisper süreci başlatılamadı.
error-whisper-no-output = Whisper bitti ama hiç .srt dosyası oluşturmadı.
error-open-media = Dosya açılamadı: { $error }

toolbar-open-media = Medya aç...
toolbar-open-media-help = Medya dosyası aç
toolbar-transcribe = Medyayı metne dönüştür
toolbar-transcribe-help = Medya dosyasını metne dönüştürün
toolbar-import-subtitles = Altyazıları içe aktar
toolbar-import-subtitles-help = Bir altyazı dosyasını içe aktar
toolbar-export-subtitles = Altyazıları dışa aktar
toolbar-export-subtitles-help = Altyazıları bir dosyaya aktarın
toolbar-new-line = Yeni satır (Ctrl+N)
toolbar-new-line-help = Yeni altyazı satırı ekle
toolbar-delete-line = Satırı sil
toolbar-delete-line-help = Seçili altyazı satırını sil

list-captions = Altyazı satırları
column-start = Başlangıç
column-end = Bitiş
column-text = Metin

caption-row-label = { $total }'in { $number }'i: { $start }'den { $end }'e: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = Boş satır
list-line-shortened = { $text }…

words-show = Kelimeleri göster
words-hide = Kelimeleri gizle
words-count = { $count } kelimeler
words-line = { $text } ({ $start }–{ $end })
words-announce = Satır kelimeleri { $number }: { $words }
words-hidden = Gizli kelimeler
words-none = Bu satırın hiçbir kelimesi yok.

frame-label = Video karesi
frame-label-state = { $label }: { $state }
frame-previous = Önceki kare
frame-next = Sonraki kare
frame-position = Kare { $number }, { $time }
frame-playing = oynatılıyor
frame-paused = { $time }'te duraklatıldı

timeline-label = Oynatma konumu
timeline-position = { $duration }'in { $position }'i
timeline-position-only = Pozisyon { $position }

frame-describe = Kareyi açıkla
frame-description = { $time } anındaki kare: { $description }
frame-no-vision = Görüntü sağlayıcısı yapılandırılmadı.
status-describing = Çerçeveyi açıklıyorum...

detail-selected-line = Seçili satır
detail-text-label = Metin:
detail-text-help = Seçili satırın altyazı metni
detail-start-label = Başlangıç:
detail-end-label = Bitiş:

mark-start = Geçerli konumda başlangıcı işaretle ( [ )
mark-start-help = Başlangıç zamanını geçerli oynatma konumunda işaretle
mark-end = Geçerli konumda bitişi işaretle ( ] )
mark-end-help = Bitiş zamanını geçerli oynatma konumunda işaretle

play-pause = Oynat / Duraklat (Boşluk)
play-pause-help = Oynatmayı başlat veya duraklat
playback-position = Oynatma konumu

dialog-filter-media = Medya dosyaları
dialog-filter-subtitles = Altyazı dosyaları
dialog-filter-all = Tüm dosyalar
dialog-format = Biçim
dialog-save-as = { $format } olarak kaydet

about = Hakkında
about-window-title = Ultra Captions hakkında
about-close = Hakkında penceresini kapat
close = Kapat
about-created-by = Geliştiren: Demir Ajvazi
about-version = Sürüm 0.1 (ilk iskelet)
about-description = Erişilebilir bir altyazı düzenleyicisi: Whisper ile otomatik deşifre ve klavyeyle zamanlama. Erişilebilir programlardan oluşan Ultra ailesinin bir parçası.
about-copyright = © 2026 Demir Ajvazi
about-license = Lisans: GPL-3.0

language-announce = Dil: { $language }
language-switch = Arayüzü { $language } diline geçir
status-label = Durum

support-title = Bu projeyi nasıl destekleyebilirsiniz
support-open-kofi = Ko-fi'yi aç
support-open-sponsors = GitHub Sponsors'ı aç
support-copy-account = Banka hesap numarasını kopyala
support-intro = { $app } ücretsizdir ve ücretsiz kalacak. Size yardımcı oluyorsa ve geliştirilmesini desteklemek isterseniz üç yol var. Desteğiniz yalnızca bu programa değil, tüm Ultra ailesine gider.
support-kofi = 1. KO-FI'DE KARTLA (hesap gerekmez — en kolayı)
    https://ko-fi.com/ultracreativesuite
    Ko-fi'yi aç düğmesine basın, bir tutar yazın, Donate düğmesine basın ve kartınızla (Visa veya Mastercard, kredi veya banka kartı) ya da PayPal ile ödeyin. Hesap açmanız gerekmez.
support-sponsors = 2. GITHUB SPONSORS (aylık veya tek seferlik)
    https://github.com/sponsors/demirajvazi10-max
    GitHub hesabı olanlar (veya açmak isteyenler — ücretsizdir) için. Ödeme normal kartla yapılır, PayPal gerekmez. GitHub Sponsors'ı aç düğmesine basın, oturum açın, aylık bir tutar veya tek seferlik ödeme seçin, kart bilgilerinizi girip onaylayın (bankanız uygulamasından veya SMS koduyla onay isteyebilir). Aylık desteği GitHub ayarlarından istediğiniz zaman durdurabilirsiniz (Settings > Billing and licensing).
support-bank = 3. SIRBİSTAN'DAN BANKA HAVALESİ
    Alıcı: Demir Ajvazi
    Hesap: 265-0000006185877-28
    Banka: Raiffeisen banka
    Açıklama: Donation for Ultra apps
    Yurt içi havaleler için düşünülmüştür; uluslararası (SWIFT) havalelerde masraflar küçük bir bağışın değerinden fazla olur, bu yüzden yurt dışından Ko-fi daha iyi bir seçenek.
support-thanks = Ücretsiz de yardımcı olabilirsiniz: programı başkalarına anlatın, sorunları bildirin veya GitHub'da projeye yıldız verin. Teşekkürler!
status-account-copied = Hesap numarası kopyalandı: { $account }

settings-title = Yapay zekâ sağlayıcıları
settings-base-url = Temel URL
settings-api-key = API anahtarı
settings-test-connection = Bağlantıyı test edin
settings-testing = Bağlantı test ediliyor...
settings-test-done = Tamamlandı
settings-test-failed = Başarısız
settings-connection-ok = Bağlantı başarılı. Kullanılabilir modeller: { $count }
settings-connection-error = Hata: { $reason }
settings-api-key-from-env = { $name } ortam değişkeni kullanılıyor
settings-api-key-save = Sistem anahtar halkasına kaydet
settings-api-key-forget = Sistem anahtar halkasından sil
settings-api-key-stored = Sistem anahtar halkasına kaydedildi
settings-model = Model
settings-provider-local-whisper = Yerel Whisper (anahtar gerekmez)
settings-save = Ayarları kaydet
settings-hint = Yerel Whisper kullanmak için adresi boş bırakın.
status-settings-saved = Ayarlar kaydedildi.
status-line-count = { $count ->
    [one] { $count_text } altyazı satırı
   *[other] { $count_text } altyazı satırı
}
error-missing-key = Uzak bir sağlayıcı için API anahtarı gerekir.
error-settings = Ayarlar kaydedilemedi: { $error }
error-no-media = Açık bir medya dosyası yok.

media-info = { $file } için medya bilgileri
media-duration = Süre: { $duration }
media-no-duration = Süre: bilinmiyor
media-audio = Ses: { $channels } kanal, { $rate } Hz
media-no-audio = Ses kanalı yok
media-has-video = Görüntü kanalı: var
media-no-video = Görüntü kanalı: yok

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. Sağlayıcı ekle
settings-section-providers = 2. Yapılandırılmış sağlayıcılar
settings-section-chains = 3. Sağlayıcı zincirleri
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = Bölüm: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = kullanılabilir
settings-add-pending = önce zorunlu alanları doldurun
# El selector de modelos y su estado.
settings-model-selector = Whisper modeli
settings-model-pending = { $name }: indirme bekliyor
settings-model-downloading-name = { $name }: indiriliyor... { $percent } %
settings-model-ready = { $name }: kullanıma hazır
settings-model-delete = { $name } modelini kaldır
settings-model-deleted = { $name } modeli kaldırıldı
settings-model-delete-failed = Model kaldırılamadı: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper modelleri






settings-providers = Sağlayıcılar
settings-provider = Sağlayıcı
settings-identifier = Tanımlayıcı
settings-name = Ad
settings-api-flavour = API lehçesi
settings-credential-kind = Kimlik bilgisi türü
settings-credential-env = Ortam değişkeni
settings-credential-keyring = Sistem anahtar halkası
settings-credential-none = Yok (yerel hizmet)
settings-credential-name = Değişkenin veya anahtar halkası girdisinin adı
settings-credential-missing = Kimlik bilgisinin adı eksik.
settings-capabilities = Yetenekler
settings-add-provider = Sağlayıcı ekle
settings-edit = Düzenle
settings-remove = Kaldır
settings-remove-confirm = { $name } sağlayıcısı kaldırılsın mı?
settings-cancel = Vazgeç
settings-remove-yes = Evet, kaldır
settings-remove-no = Hayır
settings-move-up = Yukarı taşı
settings-move-down = Aşağı taşı
settings-add-to-chain = Zincire ekle
settings-no-chain = Zincir yok: henüz kimse sunmuyor
settings-ready = Hazır
settings-unavailable = Kullanılamıyor: { $reason }
settings-status = Ayarların durumu
settings-saved = Ayarlar kaydedildi.
settings-provider-saved = Sağlayıcı kaydedildi.
settings-provider-removed = Sağlayıcı kaldırıldı.
settings-done = Tamam.
# ── Componentes locales ────────────────────
settings-local-components = Yerel bileşenler
settings-local-intro = Bu sayfadaki her şey kendi klasörünüze indirilir. Sisteme hiçbir şey kurulmaz.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = Ses ve videoyu işlemek için FFmpeg gerekir. O olmadan uygulama video dosyalarını yazıya çeviremez.
settings-ffmpeg-install = FFmpeg'i denetle veya kur
settings-ffmpeg-installed = { $path } konumuna kuruldu
settings-ffmpeg-missing = Bulunamadı
settings-ffmpeg-downloading = İndiriliyor...
settings-ffmpeg-progress = İndiriliyor: { $percent } %
settings-ffmpeg-unpacking = Arşivden çıkarılıyor...
settings-whisper-engine = Whisper motoru
settings-whisper-path = Yürütülebilir dosyanın yolu
settings-whisper-browse = Gözat...
settings-whisper-help = Motor pakete dahil değil. whisper.cpp'yi dağıtımınızın paketinden veya sürüm sayfasından kurun, sonra yürütülebilir dosyayı burada seçin.
settings-models = GGML modelleri
settings-model-download = İndir
settings-model-cached = Önbellekte
settings-model-downloading = İndiriliyor...
settings-discovery-started = Model yeteneklerini keşfetme...
settings-discovery-done = { $models } modelleri, onaylanmış yeteneklere sahip { $confirmed }.
settings-discovery-failed = Sağlayıcı kaydedildi ancak yetenekleri keşfedilemedi: { $reason }
settings-discovery-no-key = Sağlayıcı kaydedildi. Yeteneklerini keşfedebileceğiniz bir anahtar yok.
settings-chain-title = Yeteneğe göre model zinciri
settings-chain-capability = Yetenek
settings-chain-capability-name = Zincir becerisi
settings-chain-add = { $capability } zincirine bir model ekleme
settings-chain-add-empty = Bu beceri için hiçbir model bulunamadı. Ctrl+1'de bir sağlayıcı yapılandırın.
settings-chain-empty = { $capability } zincirinde henüz model yok.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider }'in { $model }'ini yukarı taşıyın, öncelik { $position }
settings-chain-down = { $provider }'in { $model }'ini aşağı taşıyın, öncelik { $position }
settings-chain-remove = { $provider }'in { $model }'ini zincirden çıkarın
settings-chain-capability-changed = Beceri: { $capability }
settings-chain-model-added = { $model }, { $capability } zincirine eklendi
settings-chain-model-removed = { $model } zincirden çıkarıldı
settings-chain-default-model = v
settings-provider-added-cleared = Sağlayıcı { $id } eklendi. Form temizlendi.
settings-chain-list-name = { $capability } zincirindeki modeller
settings-chain-row-accessible = Model { $model }, sağlayıcı { $provider }, öncelik { $position }
settings-saved-reloaded = Kaydedildi. Hizmet zaten yeni yapılandırmayı kullanıyor (revizyon { $revision }).
settings-saved-without-service = Kaydedildi. Hizmet çalışmıyor; başladığında bu yapılandırmayı kullanacaktır.
settings-saved-not-applied = Kaydedildi ancak hizmet bunu uygulamadı: { $reason }
settings-chain-add-complete = Bunu yapabilen keşfedilen her model zaten zincirde yer alıyor. Değiştirmek için birini kaldırın.
transcribe-dialog-title = Medyayı metne dönüştürün
transcribe-dialog-language = Ses dili
transcribe-action = Uyarlamak
cancel = İptal etmek
settings-api-key-add = Anahtar ekle
settings-api-key-manage = Anahtarı yönet
settings-api-key-create = Yaratmak
settings-api-key-replace = Yer değiştirmek
settings-api-key-close = Kapalı
settings-api-key-dialog-title = API anahtarı
settings-api-key-target-env = { $name } ortam değişkeni oluşturulacak
settings-api-key-target-store = Sistem deposuna { $name } olarak kaydedilecek
settings-api-key-present = { $where }'te zaten bir anahtar var
settings-api-key-absent = { $where }'te anahtar yok
settings-api-key-needs-name = Önce kimlik bilgilerine bir ad verin
settings-api-key-deleted = Anahtar silindi
settings-api-key-restart = Hizmeti görmesi için yeniden başlatın
settings-api-key-not-needed = Bu sağlayıcı anahtar kullanmıyor
