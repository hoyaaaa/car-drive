# PocketV8

English | [한국어](#한국어)

<img src="icon-192.png" width="96" align="right" alt="PocketV8 icon">

A web app (PWA) that reads speed from the phone's GPS and plays an **in-car engine sound** matched to it. You can choose an engine profile: Honda S2000 inline-4, Porsche 911 GT3 flat-six (more can be added by adding entries to the engine profile table). Use it by connecting through the car's Bluetooth/AUX/CarPlay.

- Usage: open the deployed address on your phone and tap "Start engine". On iPhone use Share → "Add to Home Screen"; on Android Chrome/Edge use the install menu.
- Screen: speed (km/h) · rpm bar · gear · left/right turn indicator · start button · volume. The rest (engine, shift Normal/Sport, stereo, timbre, sound mode, Bluetooth compensation, simulator, check for updates) is in "⚙︎ Settings" at the bottom.
- Shifting: two programs, Normal/Sport (a matter of taste — not synchronized with a real car's shifts). Stereo: the engine bay (front) is placed at center, and the exhaust/floor (rear) low frequencies are pushed left and right with an inter-channel time difference to imitate a front/rear feel (mono when off).
- Synth is sound built from measured per-order strengths; sample is a CC0 loop. There is a volume slider.
- The timbre changes with load (acceleration/steady/deceleration) and rpm, and shifting is automatic-style (smooth at low rpm, at least 1.5 seconds apart). If the sound is late (Bluetooth), turn on "Bluetooth latency compensation".
- Speed: the same method as navigation apps — uses only the OS's GPS Doppler speed (1Hz interpolation, delay-corrected with the last two fixes). Stopping is judged by GPS speed 0, and when only position arrives, movement inside the accuracy error circle is treated as stopped. If GPS is lost (tunnel), the last speed is held for 10 seconds and goes to 0 at 25 seconds. The accelerometer is not used for speed, only for the left/right turn indicator.
- Run locally: `python3 -m http.server` then `http://localhost:8000` (sensors work only over HTTPS or localhost).
- Sound-tuning/test tools and the reference video list: [`tools/README.md`](tools/README.md), [`tools/REFERENCES.md`](tools/REFERENCES.md)
- Audio licenses: `audio/LICENSE.txt` (all CC0)
- Data policy: audio from real-car videos is not stored; **only derived statistics (`cars/*.json`)** are used. This is an open-source, non-commercial project, and the legal status of the derived statistics has not been verified (not legal advice). For details see [`cars/README.md`](cars/README.md), and for the realism research see [`tools/RESEARCH_SOUND.md`](tools/RESEARCH_SOUND.md).

---

## 한국어

[English](#pocketv8) | 한국어

<img src="icon-192.png" width="96" align="right" alt="PocketV8 아이콘">

폰의 GPS 로 속도를 읽어 그에 맞춰 **차 안에서 듣는 엔진음**을 재생하는 웹앱(PWA). 엔진 프로필을 고를 수 있다: 혼다 S2000 직렬4기통, 포르쉐 911 GT3 수평대향6기통(엔진 프로필 표에 항목을 추가하면 더 늘어남). 차량 블루투스/AUX/CarPlay 로 연결해서 쓴다.

- 사용: 배포 주소를 폰에서 열고 "시동 걸기". iPhone은 공유 → "홈 화면에 추가", Android Chrome/Edge는 설치 메뉴.
- 화면: 속도(km/h) · rpm 막대 · 기어 · 좌/우 회전 표시 · 시동 버튼 · 볼륨. 나머지(엔진, 변속 노멀/스포츠, 스테레오, 음색, 소리 방식, 블루투스 보상, 시뮬레이터, 업데이트 확인)는 하단 "⚙︎ 설정".
- 변속: 노멀/스포츠 두 가지 프로그램(취향용 — 실제 차의 변속과는 동기화되지 않음). 스테레오: 엔진룸(앞)은 중앙, 배기·바닥(뒤)은 저역을 좌우 시간차로 쏠리게 해서 앞/뒤 느낌을 흉내냄(끄면 모노).
- 합성은 측정한 차수별 세기로 만든 소리, 샘플은 CC0 루프. 음량 슬라이더 있음.
- 소리는 부하(가속/정속/감속)와 rpm 에 따라 음색이 바뀌고, 변속은 오토 방식(낮은 rpm 에서 부드럽게, 최소 1.5초 간격). 소리가 늦게 들리면(블루투스) "블루투스 지연 보상"을 켠다.
- 속도: 내비 앱과 같은 방식 — OS 의 GPS 도플러 속도만 사용(1Hz 보간, 직전 두 픽스로 지연 보정). 정차는 GPS 속도 0 으로 판정하고, 위치만 오면 정확도 오차 원 안의 이동은 정지로 처리. GPS 가 끊기면(터널) 마지막 속도를 10초 유지 후 25초에 0. 가속도계는 속도에 쓰지 않고 좌우 회전 표시에만 사용.
- 로컬 실행: `python3 -m http.server` 후 `http://localhost:8000` (센서는 HTTPS 또는 localhost에서만 동작).
- 소리 튜닝·테스트 도구와 참고 영상 목록: [`tools/README.md`](tools/README.md), [`tools/REFERENCES.md`](tools/REFERENCES.md)
- 음원 라이선스: `audio/LICENSE.txt` (전부 CC0)
- 데이터 정책: 실차 영상 오디오는 저장하지 않고 **파생 통계(`cars/*.json`)만** 사용합니다. 오픈소스·비상업 프로젝트이며, 파생 통계의 법적 지위는 확인되지 않았습니다(법률 자문 아님). 자세한 내용은 [`cars/README.md`](cars/README.md), 사실감 연구는 [`tools/RESEARCH_SOUND.md`](tools/RESEARCH_SOUND.md).
