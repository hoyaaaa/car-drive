#!/usr/bin/env bash
# 사용: tools/compare.sh <유튜브ID> <깨끗한 풀가속 시작초> <끝초> [synth|sample]
# 환경변수: RAMP, DUR, SCN=startstop|steps(3초마다 일정속도로 올려 정속 rpm 비교), BINS=3500-4500,4500-5500(비교 rpm 칸), SLEW(가속 중 제외 기준)
# 기준 영상(실내) 오디오를 받아, 앱을 Edge 헤드리스로 렌더링하고 수치로 비교한다.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); W=$ROOT/tools/work; mkdir -p "$W"
ID=${1:?유튜브 ID}; T0=${2:?시작 초}; T1=${3:?끝 초}; MODE=${4:-synth}
EDGE="/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"
[ -x "$EDGE" ] || { echo "Edge가 필요합니다: $EDGE"; exit 1; }
PY="$ROOT/tools/.venv/bin/python"
[ -x "$PY" ] || { python3 -m venv "$ROOT/tools/.venv"; "$PY" -m pip -q install numpy scipy; }
[ -f "$W/$ID.wav" ] || yt-dlp -q --no-warnings -f bestaudio -x --audio-format wav \
  --postprocessor-args "-ac 1 -ar 22050" -o "$W/$ID.%(ext)s" "(링크 비공개)
PORT=$("$PY" -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
OUT="$W/render_$MODE.json"; rm -f "$OUT"
python3 "$ROOT/tools/serve.py" "$PORT" "$ROOT" "$OUT" & SRV=$!
EDGE_PID=""
trap 'kill $SRV $EDGE_PID 2>/dev/null || true' EXIT
sleep 1
# 헤드리스 Edge가 페이지를 실행하고, 페이지가 렌더 결과를 POST /result 로 보낸다 (이 스크립트가 띄운 Edge만 종료)
"$EDGE" --headless=new --disable-gpu --user-data-dir="$W/edge-profile" \
  "http://127.0.0.1:$PORT/tools/render.html?mode=$MODE&dur=${DUR:-24}&vmax=200&ramp=${RAMP:-12}&scn=${SCN:-}&engine=${ENGINE:-s2000}&shift=${SHIFT:-normal}&ch=${CH:-0}" >/dev/null 2>&1 & EDGE_PID=$!
for i in $(seq 1 180); do [ -f "$OUT" ] && break; sleep 1; done
[ -f "$OUT" ] || { echo "렌더링 시간 초과(180초)" >&2; exit 1; }
if [ "${SCN:-}" = startstop ]; then "$PY" "$ROOT/tools/timeline.py" "$OUT"; exit; fi
"$PY" "$ROOT/tools/analyze.py" "$W/$ID.wav" "$T0" "$T1" "$OUT" "$MODE"
