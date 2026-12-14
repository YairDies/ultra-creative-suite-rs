# Traducción automática asistida por el agente (DeepSeek 4.1 Flash), para Korean (ko).
# Fecha: 2026-11-25. Traducida directamente, sin scripts ni servicios externos.
# Las frases mejorables se corrigen con el tiempo: se agradecen las correcciones.
# El coreano no marca el plural en el sustantivo, así que las dos ramas dicen lo mismo; se
# conserva la estructura para que todos los idiomas tengan los mismos mensajes.

app-name = Ultra Captions
app-description = 접근성 있는 자막 편집기입니다. 로컬 Whisper로 자동 전사하고 키보드로 시간을 지정합니다. 접근성 소프트웨어 Ultra 제품군의 일부입니다.

status-ready = 준비됨.
status-loaded = 불러옴: { $file }
status-mark-start = { $time }에 시작을 표시했습니다.
status-mark-snapped = 컷을 가장 가까운 단어로 옮겼습니다: { $time }
status-mark-snapped-start = { $time }(워드 가장자리)에 표시된 시작
status-mark-snapped-end = { $time }(워드 가장자리)에 표시된 끝
status-word-no-fallback = 단어 단위 받아쓰기에는 외부 대체가 없습니다. Groq을 사용할 수 없으면 단어 시각 없이 받아쓰기를 합니다.
status-mark-end = { $time }에 끝을 표시했습니다.
status-transcribing = 스크립트 작성 중 - 긴 파일의 경우 시간이 좀 걸릴 수 있습니다...
status-transcription-failed = 전사 실패: { $error }

status-transcription-done = { $count ->
    [one] 전사 완료: { $count_text }줄. 시간을 확인하고 필요하면 조정하세요.
   *[other] 전사 완료: { $count_text }줄. 시간을 확인하고 필요하면 조정하세요.
}

status-imported = { $count ->
    [one] { $file }에서 { $count_text }줄을 가져왔습니다.
   *[other] { $file }에서 { $count_text }줄을 가져왔습니다.
}

status-exported = { $count ->
    [one] { $file } 파일로 { $count_text }줄을 내보냈습니다.
   *[other] { $file } 파일로 { $count_text }줄을 내보냈습니다.
}

status-exported-without-words = 단어 수준 표시는 { $format } 형식으로 저장되지 않습니다.



error-whisper-not-found = Whisper를 찾을 수 없습니다. 다음 명령으로 설치하세요: pip install openai-whisper (Python과 ffmpeg 필요).
error-whisper-start = Whisper 프로세스를 시작하지 못했습니다.
error-whisper-no-output = Whisper가 끝났지만 .srt 파일을 만들지 않았습니다.
error-open-media = 파일을 열지 못했습니다: { $error }

toolbar-open-media = 미디어 열기...
toolbar-open-media-help = 미디어 파일 열기
toolbar-transcribe = 미디어 기록
toolbar-transcribe-help = 미디어 파일 복사
toolbar-import-subtitles = 자막 가져오기
toolbar-import-subtitles-help = 자막 파일 가져오기
toolbar-export-subtitles = 자막 내보내기
toolbar-export-subtitles-help = 자막을 파일로 내보내기
toolbar-new-line = 새 줄 (Ctrl+N)
toolbar-new-line-help = 새 자막 줄 추가
toolbar-delete-line = 줄 삭제
toolbar-delete-line-help = 선택한 자막 줄 삭제

list-captions = 자막 줄
column-start = 시작
column-end = 끝
column-text = 텍스트

caption-row-label = { $number }의 { $total }: { $start } ~ { $end }: { $text }

caption-row-visible = { $start } – { $end }  { $text }
list-empty-line = 빈 줄
list-line-shortened = { $text }…

words-show = 단어 표시
words-hide = 단어 숨기기
words-count = { $count } 단어
words-line = { $text }({ $start }–{ $end })
words-announce = { $number } 줄의 단어: { $words }
words-hidden = 숨겨진 단어
words-none = 이 줄에는 단어가 없습니다.

frame-label = 비디오 프레임
frame-label-state = { $label }: { $state }
frame-previous = 이전 프레임
frame-next = 다음 프레임
frame-position = 프레임 { $number }, { $time }
frame-playing = 재생 중
frame-paused = { $time }에서 일시 정지

timeline-label = 재생 위치
timeline-position = { $duration }의 { $position }
timeline-position-only = 위치 { $position }

frame-describe = 프레임 설명
frame-description = { $time }의 프레임: { $description }
frame-no-vision = 비전 공급자가 구성되지 않았습니다.
status-describing = 프레임 설명..

detail-selected-line = 선택한 줄
detail-text-label = 텍스트:
detail-text-help = 선택한 줄의 자막 텍스트
detail-start-label = 시작:
detail-end-label = 끝:

mark-start = 현재 위치에서 시작 표시 ( [ )
mark-start-help = 현재 재생 위치에서 시작 시간 표시
mark-end = 현재 위치에서 끝 표시 ( ] )
mark-end-help = 현재 재생 위치에서 끝 시간 표시

play-pause = 재생 / 일시정지 (스페이스)
play-pause-help = 재생하거나 일시정지
playback-position = 재생 위치

dialog-filter-media = 미디어 파일
dialog-filter-subtitles = 자막 파일
dialog-filter-all = 모든 파일
dialog-format = 체재
dialog-save-as = { $format }로 저장

about = 정보
about-window-title = Ultra Captions 정보
about-close = 정보 창 닫기
close = 닫기
about-created-by = 만든 사람: Demir Ajvazi
about-version = 버전 0.1 (초기 골격)
about-description = 접근성 있는 자막 편집기: Whisper로 자동 전사하고 키보드로 시간을 지정합니다. 접근성 프로그램 Ultra 제품군의 일부입니다.
about-copyright = © 2026 Demir Ajvazi
about-license = 라이선스: GPL-3.0

language-announce = 언어: { $language }
language-switch = 인터페이스를 { $language }(으)로 변경
status-label = 상태

support-title = 이 프로젝트를 후원하는 방법
support-open-kofi = Ko-fi 열기
support-open-sponsors = GitHub Sponsors 열기
support-copy-account = 은행 계좌 번호 복사
support-intro = { $app }는 무료이며 계속 무료입니다. 도움이 되었고 개발을 후원하고 싶다면 세 가지 방법이 있습니다. 후원은 이 프로그램뿐 아니라 Ultra 제품군 전체에 쓰입니다.
support-kofi = 1. KO-FI에서 카드로 (계정 필요 없음 — 가장 쉬움)
    https://ko-fi.com/ultracreativesuite
    Ko-fi 열기를 누르고 금액을 입력한 뒤 Donate를 누르고 카드(Visa 또는 Mastercard, 신용 또는 체크)나 PayPal로 결제하세요. 계정은 필요 없습니다.
support-sponsors = 2. GITHUB SPONSORS (월간 또는 일회)
    https://github.com/sponsors/demirajvazi10-max
    GitHub 계정이 있는 분(또는 만들고 싶은 분 — 무료)을 위한 방법입니다. 일반 카드로 결제하며 PayPal은 필요 없습니다. GitHub Sponsors 열기를 누르고 로그인한 뒤 월간 금액이나 일회 결제를 선택하고 카드 정보를 입력해 확인하세요(은행이 앱이나 SMS 코드로 확인을 요청할 수 있습니다). 월간 후원은 GitHub 설정(Settings > Billing and licensing)에서 언제든지 중단할 수 있습니다.
support-bank = 3. 세르비아에서 은행 송금
    받는 사람: Demir Ajvazi
    계좌: 265-0000006185877-28
    은행: Raiffeisen banka
    용도: Donation for Ultra apps
    국내 송금용입니다. 국제(SWIFT) 송금은 소액 후원보다 수수료가 큰 경우가 많아 해외에서는 Ko-fi가 더 낫습니다.
support-thanks = 무료로도 도울 수 있습니다: 이 프로그램을 다른 사람에게 알리거나, 문제를 알리거나, GitHub에서 프로젝트에 별을 주세요. 감사합니다!
status-account-copied = 계좌 번호를 복사했습니다: { $account }

settings-title = AI 제공자
settings-base-url = 기본 URL
settings-api-key = API 키
settings-test-connection = 연결 테스트
settings-testing = 연결을 테스트하는 중...
settings-test-done = 완료
settings-test-failed = 실패
settings-connection-ok = 연결에 성공했습니다. 사용 가능한 모델: { $count }
settings-connection-error = 오류: { $reason }
settings-api-key-from-env = 환경 변수 { $name } 사용 중
settings-api-key-save = 시스템 키 모음에 저장
settings-api-key-forget = 시스템 키 모음에서 삭제
settings-api-key-stored = 시스템 키 모음에 저장했습니다
settings-model = 모델
settings-provider-local-whisper = 로컬 Whisper (키 필요 없음)
settings-save = 설정 저장
settings-hint = 로컬 Whisper를 쓰려면 주소를 비워 두세요.
status-settings-saved = 설정을 저장했습니다.
status-line-count = { $count ->
    [one] 자막 { $count_text }줄
   *[other] 자막 { $count_text }줄
}
error-missing-key = 원격 제공자에는 API 키가 필요합니다.
error-settings = 설정을 저장하지 못했습니다: { $error }
error-no-media = 열린 미디어 파일이 없습니다.

media-info = { $file }의 미디어 정보
media-duration = 길이: { $duration }
media-no-duration = 길이: 알 수 없음
media-audio = 오디오: { $channels }채널, { $rate } Hz
media-no-audio = 오디오 트랙 없음
media-has-video = 비디오 트랙: 있음
media-no-video = 비디오 트랙: 없음

# ── Ventana de configuración del servicio de IA ──────────────────────────────
# Los títulos de las tres secciones, numerados: el número lo anuncia el lector al ciclar con F6.
settings-section-new = 1. 공급자 추가
settings-section-providers = 2. 설정된 공급자
settings-section-chains = 3. 공급자 체인
# Lo que se anuncia al saltar a una sección con Ctrl+1/2/3.
settings-section-announce = 구역: { $section }
# Lo que se anuncia al entrar en una fila. Forma de rótulo con el nombre y su posición.
settings-row-position = { $name } ({ $position } / { $total })
# El estado del botón de alta, que va en su nombre accesible.
settings-add-ready = 사용 가능
settings-add-pending = 필수 항목을 먼저 입력하세요
# El selector de modelos y su estado.
settings-model-selector = Whisper 모델
settings-model-pending = { $name }: 내려받기 대기 중
settings-model-downloading-name = { $name }: 내려받는 중... { $percent } %
settings-model-ready = { $name }: 사용할 수 있음
settings-model-delete = 모델 { $name } 제거
settings-model-deleted = 모델 { $name }을(를) 제거했습니다
settings-model-delete-failed = 모델을 제거할 수 없습니다: { $reason }
# Los títulos numerados de las secciones de componentes locales.
settings-section-ffmpeg = 1. FFmpeg
settings-section-models = 2. Whisper 모델






settings-providers = 공급자
settings-provider = 공급자
settings-identifier = 식별자
settings-name = 이름
settings-api-flavour = API 방언
settings-credential-kind = 자격 증명 유형
settings-credential-env = 환경 변수
settings-credential-keyring = 시스템 키 모음
settings-credential-none = 없음(로컬 서비스)
settings-credential-name = 변수 또는 키 모음 항목 이름
settings-credential-missing = 자격 증명 이름이 없습니다.
settings-capabilities = 기능
settings-add-provider = 공급자 추가
settings-edit = 편집
settings-remove = 제거
settings-remove-confirm = 공급자 { $name }을(를) 제거할까요?
settings-cancel = 취소
settings-remove-yes = 예, 제거합니다
settings-remove-no = 아니요
settings-move-up = 위로 이동
settings-move-down = 아래로 이동
settings-add-to-chain = 체인에 추가
settings-no-chain = 체인 없음: 아직 아무도 제공하지 않습니다
settings-ready = 준비됨
settings-unavailable = 사용할 수 없음: { $reason }
settings-status = 설정 상태
settings-saved = 설정이 저장되었습니다.
settings-provider-saved = 공급자가 저장되었습니다.
settings-provider-removed = 공급자가 제거되었습니다.
settings-done = 완료.
# ── Componentes locales ────────────────────
settings-local-components = 로컬 구성 요소
settings-local-intro = 이 페이지의 모든 것은 사용자의 폴더로 내려받아집니다. 시스템에는 아무것도 설치되지 않습니다.
settings-ffmpeg = FFmpeg
settings-ffmpeg-needed = 오디오와 비디오를 처리하려면 FFmpeg가 필요합니다. 없으면 이 응용 프로그램은 비디오 파일을 받아쓸 수 없습니다.
settings-ffmpeg-install = FFmpeg 확인 또는 설치
settings-ffmpeg-installed = { $path } 에 설치됨
settings-ffmpeg-missing = 찾을 수 없음
settings-ffmpeg-downloading = 내려받는 중...
settings-ffmpeg-progress = 내려받는 중: { $percent } %
settings-ffmpeg-unpacking = 푸는 중...
settings-whisper-engine = Whisper 엔진
settings-whisper-path = 실행 파일 경로
settings-whisper-browse = 찾아보기...
settings-whisper-help = 엔진은 포함되어 있지 않습니다. 배포판 패키지나 whisper.cpp 릴리스 페이지에서 설치한 뒤 여기에서 실행 파일을 고르세요.
settings-models = GGML 모델
settings-model-download = 내려받기
settings-model-cached = 캐시에 있음
settings-model-downloading = 내려받는 중...
settings-discovery-started = 모델 기능을 검색하는 중...
settings-discovery-done = { $models } 모델, { $confirmed } 기능이 확인되었습니다.
settings-discovery-failed = 공급자가 저장되었지만 해당 기능을 찾을 수 없습니다: { $reason }
settings-discovery-no-key = 제공업체가 저장되었습니다. 그 기능을 발견할 수 있는 열쇠는 없습니다.
settings-chain-title = 기술별 모델 체인
settings-chain-capability = 기능
settings-chain-capability-name = 체인 스킬
settings-chain-add = { $capability } 체인에 모델 추가
settings-chain-add-empty = 이 기술에 대한 모델을 찾을 수 없습니다. Ctrl+1을 눌러 공급자를 구성합니다.
settings-chain-empty = { $capability } 체인에는 아직 모델이 없습니다.
settings-chain-row = { $model } — { $provider }
settings-chain-up = { $provider }의 { $model }를 위로 이동, 우선 순위 { $position }
settings-chain-down = { $provider }의 { $model }를 아래로 이동, 우선순위 { $position }
settings-chain-remove = 체인에서 { $provider }의 { $model }를 제거합니다.
settings-chain-capability-changed = 스킬: { $capability }
settings-chain-model-added = { $capability } 체인에 { $model }가 추가되었습니다.
settings-chain-model-removed = { $model }가 체인에서 제거됨
settings-chain-default-model = 기
settings-provider-added-cleared = 공급자 { $id }가 추가되었습니다. 양식이 삭제되었습니다.
settings-chain-list-name = { $capability } 체인의 모델
settings-chain-row-accessible = 모델 { $model }, 공급자 { $provider }, 우선순위 { $position }
settings-saved-reloaded = 저장되었습니다. 서비스는 이미 새로운 구성(개정 { $revision })을 사용하고 있습니다.
settings-saved-without-service = 저장되었습니다. 서비스가 실행되고 있지 않습니다. 시작할 때 이 구성을 사용합니다.
settings-saved-not-applied = 저장했으나 서비스가 적용되지 않았습니다: { $reason }
settings-chain-add-complete = 이를 수행할 수 있는 모든 발견된 모델은 이미 체인에 있습니다. 변경하려면 하나를 제거하세요.
transcribe-dialog-title = 미디어를 전사하세요.
transcribe-dialog-language = 오디오 언어
transcribe-action = 고쳐 쓰다
cancel = 취소
settings-api-key-add = 키 추가
settings-api-key-manage = 키 관리
settings-api-key-create = 만들다
settings-api-key-replace = 바꾸다
settings-api-key-close = 닫다
settings-api-key-dialog-title = API 키
settings-api-key-target-env = 환경 변수 { $name }가 생성됩니다.
settings-api-key-target-store = 시스템 저장소에 { $name }로 저장됩니다.
settings-api-key-present = { $where }에 이미 키가 있습니다
settings-api-key-absent = { $where }에는 열쇠가 없습니다
settings-api-key-needs-name = 먼저 자격 증명의 이름을 지정하세요.
settings-api-key-deleted = 키가 삭제되었습니다.
settings-api-key-restart = Restart the service so it sees it
settings-api-key-not-needed = 이 제공업체는 키를 사용하지 않습니다.
