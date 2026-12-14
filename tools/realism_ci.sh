#!/usr/bin/env bash
# Render the app headlessly (BROWSER env = Chrome/Chromium binary) and check it against every cars/*.json fingerprint.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd); W=$ROOT/tools/work; mkdir -p "$W"
PV8=$ROOT/tools/pv8/target/release/pv8
[ -x "$PV8" ] || cargo build --release --quiet --manifest-path "$ROOT/tools/pv8/Cargo.toml"
: "${BROWSER:?set BROWSER to a headless Chromium binary}"
# Seeds differ from the ones used to tune the synth (1-6), so the score is not a fit to one render. Each run must also reach MIN_SCORE (similarity, %).
SEEDS=${SEEDS:-"11 12 13"}; MIN_SCORE=${MIN_SCORE:-92}
rc=0
for fp in "$ROOT"/cars/*.json; do
for SEED in $SEEDS; do
  eval "$("$PV8" realism info "$fp")"
  PORT=$((20000 + RANDOM % 20000))
  OUT="$W/render_ci.json"; rm -f "$OUT"
  "$PV8" serve "$PORT" "$ROOT" "$OUT" & SRV=$!
  sleep 1; kill -0 $SRV 2>/dev/null || { echo "serve failed (port $PORT in use?)" >&2; exit 1; }
  "$BROWSER" --headless=new --no-sandbox --disable-gpu --user-data-dir="$W/ci-profile" \
    "http://127.0.0.1:$PORT/tools/render.html?mode=synth&dur=$DUR&vmax=200&ramp=12&scn=$SCN&seed=$SEED&engine=$ENG&shift=normal&ch=0" >/dev/null 2>&1 &
  BP=$!
  for i in $(seq 1 180); do [ -f "$OUT" ] && break; sleep 1; done
  kill $SRV $BP 2>/dev/null || true
  [ -f "$OUT" ] || { echo "render timeout for $fp" >&2; exit 1; }
  cp "$OUT" "$W/render_ci_$ENG.json"
  echo "-- seed $SEED"; "$PV8" realism check "$fp" "$OUT" --min-score "$MIN_SCORE" || rc=1
done
done
exit $rc
