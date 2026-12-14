#!/usr/bin/env bash
# Render the app headlessly (BROWSER env = Chrome/Chromium binary) and check it against every cars/*.json fingerprint.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); W=$ROOT/tools/work; mkdir -p "$W"
PY=${PY:-$ROOT/tools/.venv/bin/python}; [ -x "$PY" ] || PY=python3
: "${BROWSER:?set BROWSER to a headless Chromium binary}"
rc=0
for fp in "$ROOT"/cars/*.json; do
  eval "$("$PY" - "$fp" <<'P'
import json,sys; r=json.load(open(sys.argv[1]))['render']
print(f"ENG={r['engine']} SCN='{r.get('scn','')}' DUR={r.get('dur',24)}")
P
)"
  PORT=$("$PY" -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')
  OUT="$W/render_ci.json"; rm -f "$OUT"
  python3 "$ROOT/tools/serve.py" "$PORT" "$ROOT" "$OUT" & SRV=$!
  sleep 1
  "$BROWSER" --headless=new --no-sandbox --disable-gpu --user-data-dir="$W/ci-profile" \
    "http://127.0.0.1:$PORT/tools/render.html?mode=synth&dur=$DUR&vmax=200&ramp=12&scn=$SCN&engine=$ENG&shift=normal&ch=0" >/dev/null 2>&1 &
  BP=$!
  for i in $(seq 1 180); do [ -f "$OUT" ] && break; sleep 1; done
  kill $SRV $BP 2>/dev/null || true
  [ -f "$OUT" ] || { echo "render timeout for $fp" >&2; exit 1; }
  "$PY" "$ROOT/tools/realism.py" check "$fp" "$OUT" || rc=1
done
exit $rc
