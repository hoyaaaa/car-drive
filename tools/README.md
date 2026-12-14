# tools — 소리 비교·테스트 도구

앱(`index.html`)은 빌드가 없는 단일 파일이다. 이 폴더는 **앱 소리를 실제 차 영상과 수치로 비교**하고 **센서 로직을 합성 데이터로 테스트**하는 개발용 도구다.
Claude는 오디오를 들을 수 없어서, 같은 측정을 영상과 앱 양쪽에 적용해 숫자로 비교한다. 음색(질감)은 사람이 귀로 확인해야 한다.

필요: macOS, Microsoft Edge, `yt-dlp`, Node.js, Python 3. (`tools/.venv`와 `tools/work/`는 자동 생성되며 저장소에 올리지 않는다)

## 소리 비교: `compare.sh`
```
tools/compare.sh <유튜브ID> <풀가속 시작초> <끝초> [synth|sample]
# 예: tools/compare.sh S2000-A 125 150 synth
DUR=11 SCN=startstop tools/compare.sh S2000-A 125 150 synth   # 시동→공회전→정지 시나리오 타임라인
# 가속→정속→감속 사이클: SCN=cycle DUR=26 로 렌더 후 `loadsplit.py work/render_synth.json 0 26` 로 부하별 비교
# 중저회전 정속 비교: 앱을 3초마다 20km/h씩 올려 일정 rpm 구간을 만들고, 비교할 rpm 칸을 지정
BINS=3000-4000,4300-5000 SLEW=150 SCN=steps tools/compare.sh S2000-A 40 100 synth
```
환경변수: `RAMP`(램프 초), `DUR`(렌더 길이 초), `SCN`(`startstop`|`steps`), `BINS`(비교 rpm 칸, 기본 `6500-7600,7600-8800`), `SLEW`(0.8초간 rpm 변화가 이보다 크면 그 프레임 제외, 기본 250). 가속 중에는 소리가 번져 차수가 흐려지므로 **정속 구간 위주로 비교**한다. 영상 쪽 프레임이 적은 칸(수십 개 미만)은 믿지 말 것.
동작 순서:
1. `yt-dlp`로 영상 오디오를 받아 `tools/work/<ID>.wav`(모노 22050Hz)로 저장 (이미 있으면 재사용).
2. `serve.py`가 임시 포트로 프로젝트를 서빙하고, 헤드리스 Edge가 `render.html`을 연다.
3. `render.html`이 **`index.html`의 실제 스크립트**를 `OfflineAudioContext`에서 돌려 가상 주행(시뮬레이터 0→200km/h 램프)을 렌더링하고, 결과(PCM + rpm 로그)를 `POST /result`로 서버에 보낸다. (`--dump-dom`은 렌더가 끝나기 전에 덤프돼서 못 쓴다)
4. `analyze.py`가 영상과 앱 오디오에 같은 분석을 적용해 표로 비교한다:
   - 피치 궤적을 Viterbi로 추적해 rpm 복원 (점화주파수 = rpm/30 Hz, 4기통)
   - 변속 시 rpm 낙폭, 엔진 차수별 세기(dB, 2차 기준), 차수 사이 잡음, 출력 피크/RMS
   - `(검증)` 줄: 앱 소리에서 되찾은 rpm 오차. 크면 이후 수치를 믿지 말 것
5. `SCN=startstop`이면 `timeline.py`가 0.5초 단위 RMS·rpm·엔진 상태 표를 출력한다.

읽는 법: 차수 차이 ±6dB 넘는 곳이 눈에 띄게 다른 곳 → `index.html`의 `ORDER_DB` 조정. 차수 사이 잡음이 앱이 훨씬 낮으면 "너무 깨끗함".
고정 공명(차체·배기) 적용 후 결과는 [`RESEARCH.md`](RESEARCH.md) 3절.
최근 결과(S2000-A 125–150초): 차수 ±6dB 이내(고차 일부 +5~7dB), rpm 추적 오차 ~125rpm, 피크 −0.8dBFS / RMS −5.1dBFS.

## 센서 로직 테스트 (합성 데이터, Node)
`index.html`의 실제 `step()`, GPS 콜백, 가속도 경로를 가짜 DOM으로 돌린다.
```
node tools/sensor_track_test.js index.html   # 주행 속도 추종 오차 (GPS 0.8초 지연·노이즈 가정)
node tools/sensor_hand_test.js index.html    # 정차 중 폰을 집어 흔들 때 속도 오탐
BADGPS=1 node tools/sensor_track_test.js index.html   # 20~40초 GPS 정확도 30m·속도 오차 큼 구간 포함
node tools/gear_test.js index.html           # 변속 헌팅(SHIFT_GAP) + 블루투스 지연 보상 범위 (ENGINE=gt3 SHIFT=sport 로 조합 선택)
```
최근 결과: 추종 오차(보정 후) RMS 0.18 m/s, 손떨림 오탐 최대 2.4 km/h·평균 0.2 km/h. 실제 폰·도로 검증은 아직 안 됨.

## 파일
| 파일 | 역할 |
|---|---|
| `compare.sh` | 전체 비교 파이프라인 진입점 |
| `render.html` | 앱 스크립트를 오프라인 렌더하는 하네스 (`audio/loop`, `audio/start.wav` 경로 치환 포함) |
| `serve.py` | 정적 서버 + 렌더 결과 수신 |
| `analyze.py` / `timeline.py` | 주행 비교 / 시동·정지 타임라인 |
| `resonance.py` | 영상에서 **고정 공명 H(f)** 와 차수 세기 S[k] 를 분리 측정 (`resonance.py REF.wav 시작 끝 [최소rpm]`). rpm 범위가 넓은 구간(3000~8800)만 신뢰 가능 |
| `onoff.py` | 가속 vs 감속 프레임의 전체 레벨·차수 세기를 rpm 칸별로 비교 (`onoff.py REF.wav 시작 끝`) |
| `stop_test.js` | 정차·GPS 끊김·터널·위치 흔들림에서 표시 속도가 0 으로 가는지 합성 시나리오 검사 (`node tools/stop_test.js index.html`) |
| `fit_filters.py` | `resonance.py` 결과(`work/H_<ID>.npy`)를 Web Audio biquad 3개로 근사해 `index.html`의 `RES_FILTERS` 값을 얻는다 |
| `make_icons.py` | PWA 아이콘 생성 |
| `sensor_*_test.js` | 속도 추정 테스트 |
| `gear_test.js` | 변속 간격 제한과 블루투스 지연 보상 테스트 |
| `loadsplit.py` | 기준 영상(또는 앱 렌더 json)을 가속/정속/감속 프레임으로 나눠 rpm 칸별 차수 세기 비교 (`loadsplit.py REF.wav 시작 끝 [3000-4500,...]`) |
| `RESEARCH.md` | **레이싱 게임·합성 연구 조사 + 측정 결과** |
| `REFERENCES.md` | **사용한 유튜브 영상 목록 (새로 쓰면 추가)** |

## 엔진 추가
기통 수가 4가 아니면 분석 도구에 `CYL=6`(점화주파수 = rpm/(120/CYL) Hz)과 필요하면 `ORD0`(0dB 기준 차수 인덱스, 기본 CYL/2−1: 4기통은 2차, 6기통은 3차)를 환경변수로 준다. 렌더할 엔진은 `ENGINE=gt3 tools/compare.sh …`. `index.html` 의 `ENGINES` 표에 항목 하나를 추가한다 (`kmhPerKrpm`, `idle/redline`, `orderRef`, `orderDb`, `res`). 영상 하나로 `resonance.py` → `fit_filters.py` 순서로 `orderDb`·`res` 를 뽑고, 같은 `compare.sh` 로 차수별 차이를 확인한다. 항목이 2개 이상이면 화면에 "엔진" 선택 버튼이 나타난다.

## 한계
- 주 기준은 영상 1개(S2000-A)라 그 영상의 녹음 환경(마이크, 실내 공명)에 종속된다. 보조 영상(S2000-F)은 중회전 차수 구성이 주 영상과 방향이 달라(차·배기·마이크 차이로 추정) 튜닝에 쓰지 않고 참고만 했다.
- 시동음 참고 영상 4개는 실내/외부 시점이 불확실하다.
