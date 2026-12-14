#!/usr/bin/env bash
# Usage: tools/compare.sh <video-ID> <clean full-throttle start sec> <end sec> [synth|sample]
# Env vars: RAMP, DUR, SCN=startstop|steps (raise to a constant speed every 3 s to compare cruise rpm), BINS=3500-4500,4500-5500 (rpm bins to compare), SLEW (exclusion threshold during acceleration)
# Downloads the reference (cabin) video audio, renders the app in headless Edge, and compares numerically.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); W=$ROOT/tools/work; mkdir -p "$W"
ID=${1:?video ID}; T0=${2:?start sec}; T1=${3:?end sec}; MODE=${4:-synth}
# Alias (e.g. S2000-A) -> real video ID. Mapping lives in tools/work/sources.tsv (local only, not committed to git)
[ -f "$W/sources.tsv" ] && { R=$(awk -F'\t' -v a="$ID" '$1==a{print $2}' "$W/sources.tsv"); [ -n "$R" ] && ID=$R; }
EDGE=${BROWSER:-"/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"} # set the Chrome/Chromium path via the BROWSER env var (CI)
[ -x "$EDGE" ] || { echo "A headless Chromium-family browser is required (set via BROWSER): $EDGE"; exit 1; }
PY="$ROOT/tools/.venv/bin/python"
[ -x "$PY" ] || { python3 -m venv "$ROOT/tools/.venv"; "$PY" -m pip -q install numpy scipy; }
[ -f "$W/$ID.wav" ] || yt-dlp -q --no-warnings -f bestaudio -x --audio-format wav \
  --postprocessor-args "-ac 1 -ar 22050" -o "$W/$ID.%(ext)s" "https://www.youtube.com/watch?v=$ID" # ID may also be an alias (e.g. S2000-A): tools/work/sources.tsv
PORT=$("$PY" -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
OUT="$W/render_$MODE.json"; rm -f "$OUT"
python3 "$ROOT/tools/serve.py" "$PORT" "$ROOT" "$OUT" & SRV=$!
EDGE_PID=""
trap 'kill $SRV $EDGE_PID 2>/dev/null || true' EXIT
sleep 1
# Headless Edge runs the page and the page POSTs the render result to /result (only the Edge launched by this script is killed)
"$EDGE" --headless=new --disable-gpu --user-data-dir="$W/edge-profile" \
  "http://127.0.0.1:$PORT/tools/render.html?mode=$MODE&dur=${DUR:-24}&vmax=200&ramp=${RAMP:-12}&scn=${SCN:-}&engine=${ENGINE:-s2000}&shift=${SHIFT:-normal}&ch=${CH:-0}" >/dev/null 2>&1 & EDGE_PID=$!
for i in $(seq 1 180); do [ -f "$OUT" ] && break; sleep 1; done
[ -f "$OUT" ] || { echo "Render timed out (180 s)" >&2; exit 1; }
if [ "${SCN:-}" = startstop ]; then "$PY" "$ROOT/tools/timeline.py" "$OUT"; exit; fi
"$PY" "$ROOT/tools/analyze.py" "$W/$ID.wav" "$T0" "$T1" "$OUT" "$MODE"
