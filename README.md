# Pocket V8

폰의 GPS + 가속도 센서로 속도를 추정하고, 그에 맞춰 엔진음(지금은 혼다 S2000 직렬4기통, 엔진 프로필 표에 항목을 추가하면 여러 엔진 지원)을 재생하는 웹앱(PWA). 차량 블루투스/AUX로 연결해 실내에서 듣는 용도.

- 사용: 배포 주소를 폰에서 열고 "시동 걸기". iPhone은 공유 → "홈 화면에 추가", Android Chrome/Edge는 설치 메뉴.
- 합성(S2000 직렬4기통)은 측정한 차수별 세기로 만든 소리, 샘플은 CC0 루프. 음량 슬라이더 있음.
- 소리는 부하(가속/정속/감속)와 rpm 에 따라 음색이 바뀌고, 변속은 오토 방식(낮은 rpm 에서 부드럽게, 최소 1.5초 간격). 소리가 늦게 들리면(블루투스) "블루투스 지연 보상"을 켠다.
- 속도: 가속도계 적분 + GPS 보정(지연 보상), 정차 중 손떨림 무시.
- 로컬 실행: `python3 -m http.server` 후 `http://localhost:8000` (센서는 HTTPS 또는 localhost에서만 동작).
- 소리 튜닝·테스트 도구와 참고 영상 목록: [`tools/README.md`](tools/README.md), [`tools/REFERENCES.md`](tools/REFERENCES.md)
- 음원 라이선스: `audio/LICENSE.txt` (전부 CC0)
