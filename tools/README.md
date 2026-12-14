# tools — sound comparison and test tools

The app (`index.html`) is a single file with no build step. This folder holds development tools that **compare the app's sound against real car videos using numbers** and **test the sensor logic with synthetic data**.
Claude cannot listen to audio, so the same measurements are applied to both the video and the app and the numbers are compared. Timbre (texture) must be checked by a human ear.

Requires: macOS, Microsoft Edge, `yt-dlp`, Node.js, Rust (stable; `rustup`). The analysis tools are one Rust binary, `tools/pv8` (built automatically by the scripts into `tools/pv8/target/`, which is git-ignored, like `tools/work/`). Manual build: `cargo build --release --manifest-path tools/pv8/Cargo.toml`.

## Sound comparison: `compare.sh`
```
tools/compare.sh <YouTube ID> <full-throttle start sec> <end sec> [synth|sample]
# e.g.: tools/compare.sh S2000-A 125 150 synth
DUR=11 SCN=startstop tools/compare.sh S2000-A 125 150 synth   # start -> idle -> stop scenario timeline
# accelerate -> cruise -> decelerate cycle: render with SCN=cycle DUR=26, then compare per load with `pv8 loadsplit work/render_synth.json 0 26`
# mid/low-rpm steady-state comparison: raise the app by 20 km/h every 3 seconds to create constant-rpm segments, and specify the rpm bins to compare
BINS=3000-4000,4300-5000 SLEW=150 SCN=steps tools/compare.sh S2000-A 40 100 synth
```
Environment variables: `RAMP` (ramp seconds), `DUR` (render length in seconds), `SCN` (`startstop`|`steps`), `BINS` (rpm bins to compare, default `6500-7600,7600-8800`), `SLEW` (a frame is excluded if the rpm change over 0.8 seconds exceeds this value, default 250). During acceleration the sound smears and the orders blur, so **compare mainly on steady-state segments**. Do not trust bins where the video side has few frames (under a few dozen).
Order of operation:
1. `yt-dlp` downloads the video's audio and saves it as `tools/work/<ID>.wav` (mono 22050Hz) (reused if it already exists).
2. `pv8 serve` serves the project on a temporary port, and headless Edge opens `render.html`.
3. `render.html` runs the **actual script of `index.html`** in an `OfflineAudioContext` to render a virtual drive (simulator 0→200km/h ramp), and sends the result (PCM + rpm log) to the server via `POST /result`. (`--dump-dom` dumps before the render finishes, so it cannot be used)
4. `pv8 analyze` applies the same analysis to the video and the app audio and compares them in a table:
   - Track the pitch trajectory with Viterbi to recover rpm (firing frequency = rpm/30 Hz, 4 cylinders)
   - rpm drop on gear shifts, strength per engine order (dB, relative to the 2nd order), noise between orders, output peak/RMS
   - The "verification" line (labeled in Korean in the tool output): rpm error recovered from the app's sound. If it is large, do not trust the numbers that follow
5. With `SCN=startstop`, `pv8 timeline` prints a table of RMS, rpm, and engine state in 0.5-second steps.

How to read it: places where the order difference exceeds ±6dB and stands out → adjust `ORDER_DB` in `index.html`. If the noise between orders is much lower in the app, it is "too clean".
Results after applying the fixed resonance (body/exhaust): see section 3 of [`RESEARCH.md`](RESEARCH.md).
Latest result (S2000-A 125–150 s): orders within ±6dB (some high orders +5~7dB), rpm tracking error ~125rpm, peak −0.8dBFS / RMS −5.1dBFS.

## Sensor logic tests (synthetic data, Node)
Runs the actual `step()`, GPS callback, and acceleration path of `index.html` against a fake DOM.
```
node tools/sensor_track_test.js index.html   # driving speed tracking error (assumes GPS 0.8 s delay and noise)
node tools/sensor_hand_test.js index.html    # speed false positives when picking up and shaking the phone while stopped
BADGPS=1 node tools/sensor_track_test.js index.html   # includes a 20~40 s segment with GPS accuracy 30m and large speed error
node tools/gear_test.js index.html           # shift hunting (SHIFT_GAP) + Bluetooth latency compensation range (choose a combination with ENGINE=gt86 SHIFT=sport)
```
Latest result: tracking error (after correction) RMS 0.18 m/s, hand-shake false positives max 2.4 km/h, mean 0.2 km/h. Not yet verified with a real phone or road.

## Files
| File | Role |
|---|---|
| `compare.sh` | Entry point of the full comparison pipeline |
| `pv8/` | Rust crate with all analysis tools (`pv8 <subcommand>`; table below) |
| `render.html` | Harness that renders the app script offline (includes substitution of the `audio/<engine>/loop` and `audio/start.wav` paths; default mode is `sample`, CI passes `mode=synth`) |
| `pv8 serve PORT ROOT RESULT` | Static server + receives render results |
| `pv8 analyze` / `pv8 timeline` | Driving comparison (`REF.wav T0 T1 render.json LABEL`) / start-stop timeline (`render.json`) |
| `pv8 resonance` | Separately measures the **fixed resonance H(f)** and the order strengths S[k] from the video (`pv8 resonance REF.wav start end [min rpm]`, writes `work/H_<ID>.json`). Only segments with a wide rpm range (3000~8800) are reliable |
| `pv8 onoff` | Compares overall level and order strengths of acceleration vs deceleration frames per rpm bin (`pv8 onoff REF.wav start end`) |
| `stop_test.js` | Synthetic-scenario check that the displayed speed goes to 0 on stopping, GPS loss, tunnels, and position jitter (`node tools/stop_test.js index.html`) |
| `pv8 fit` | Approximates the `pv8 resonance` result (`work/H_<ID>.json`) with 3 Web Audio biquads to obtain the `RES_FILTERS` values for `index.html`. The three filters trade off against each other, so the same fit error can come with different parameters |
| `pv8 icons [OUTDIR]` | Generates the PWA icons (run from the repo root: `tools/pv8/target/release/pv8 icons .`) |
| `pv8 diag` | Why does the synth sound like a laser? rpm dynamics, peak smear and per-order level fluctuation, real vs app (`pv8 diag REF.wav T0 T1 render.json [CYL]`) |
| `sensor_*_test.js` | Speed estimation tests |
| `gear_test.js` | Shift-gap limit and Bluetooth latency compensation test |
| `pv8 loadsplit` | Splits the reference video (or an app render json) into acceleration/steady/deceleration frames and compares order strengths per rpm bin (`pv8 loadsplit REF.wav start end [3000-4500,...]`) |
| `RESEARCH.md` | **Racing-game / synthesis research survey + measurement results** |
| `loops.tsv` | Segment spec for the sample loops: `pv8 mkloops tools/loops.tsv` cuts `audio/<car>/loop*.wav` from `tools/work/<id>.wav` and prints each loop's tracked rpm (paste into `ENGINES[...].loops`). Credits: `audio/SOURCES.md` |
| `REFERENCES.md` | **List of YouTube videos used (add new ones when used)** |

## Adding an engine
If the cylinder count is not 4, give the analysis tools `CYL=6` (firing frequency = rpm/(120/CYL) Hz) and, if needed, `ORD0` (the order index used as the 0dB reference, default CYL/2−1: 2nd order for 4 cylinders, 3rd order for 6 cylinders) as environment variables. To render an engine, use `ENGINE=gt86 tools/compare.sh …`. Add one entry to the `ENGINES` table in `index.html` (`kmhPerKrpm`, `idle/redline`, `orderRef`, `orderDb`, `res`). From one video, extract `orderDb` and `res` by running `resonance.py` → `fit_filters.py` in that order, and check the per-order differences with the same `compare.sh`. When there are two or more entries, an "engine" selection button appears on screen.

## Limitations
- The main reference is a single video (S2000-A), so it depends on that video's recording environment (microphone, cabin resonance). The secondary video (S2000-F) has a mid-rpm order composition that differs in direction from the main video (presumably due to differences in car, exhaust, and microphone), so it was used only for reference and not for tuning.
- For the 4 start-up sound reference videos, whether they are interior or exterior perspective is uncertain.

## Realism check (CI)
- `pv8/src/dsp.rs` – shared DSP (pitch tracking, order spectra, 0.5-order level, order-amplitude variation).
- `pv8 realism make|check` – `make` builds a fingerprint `cars/<id>.json` from a reference WAV (derived statistics only, see `cars/README.md`); `check` renders-vs-fingerprint with tolerances (exit 0 = all gates pass). It also prints a continuous similarity score, 100·(1 − mean|Δ|/30 dB) over the 22 fingerprint items; `--min-score 98` turns the 98% target into a gate CI renders 3 fixed seeds per car (`SEEDS`, default `11 12 13`; render.html `?seed=N` seeds Math.random so renders are reproducible) and requires each run to reach `MIN_SCORE` (default 92). The synth was tuned on seeds 1-6; on 10 unseen seeds the similarity averaged about 97% (gt3 min 93.9, s2000 min 96.3), so the 98% target is met only on some seeds. Per-item differences: `PV8_DETAIL=1 pv8 realism check ...`.
- `tools/realism_ci.sh` – headless render of every fingerprint's scenario (`BROWSER=<chrome binary>`) + check. Run by `.github/workflows/ci.yml` together with the version-sync, syntax and logic tests.
- Known gap: the "order variation ratio" (real engines fluctuate more) is WARN-only until the synth closes it.
- Port check: the Rust tools were verified against the former Python scripts on the same inputs. `make` reproduces `cars/*.json`, and `check`, `analyze`, `diag`, `loadsplit`, `resonance`, `onoff`, `timeline` and the icons give identical output. `fit` reaches the same fit error with different parameters.

## Sample loops (v24)

- `pv8 rpmtrack REF.wav T0 T1 [CYL]` prints `time rpm` to find steady segments (min trackable rpm: ~1200 for 4-cyl, ~800 for 6-cyl).
- `pv8 mkloops tools/loops.tsv` builds the loops (see `audio/SOURCES.md` for processing). Add a source video to `REFERENCES.md` and `audio/SOURCES.md` whenever a loop is cut from it.
- The old rule "source audio never goes into `audio/`" no longer applies to these loops; `tools/work/` itself is still never committed.
- `realism_ci.sh` still gates the synth (`mode=synth`); the sample mode scores lower on the fingerprint (v24 seed 11: s2000 92.7%, gt3 82.0% (gt3 removed in v29)) because the loops are real recordings, not tuned to it.

## Loop post-processing pipeline (every engine, in this order)

1. `pv8 mkloops tools/loops.tsv` — cuts `audio/<car>/loop*.wav` (raw RMS is equalised only, which says nothing about perceived loudness).
2. Check each loop's FFT peak: it must sit at rpm/30 Hz (4-cyl) or rpm/20 Hz (6-cyl). Fixed-frequency whistles (not an engine order) are removed with `python3 tools/lowpass_loops.py audio/<car> loopN:cutoffHz loopM:loHz-hiHz ...`; re-check narrow peaks afterwards.
2b. Tick check: high-pass >300 Hz, 2 ms RMS envelope, max/median must stay below ~7 (clean loops 1.4-6.6; the first S2000 loop had 15.6 = 7 audible ticks from the recording and was re-cut). Choose a start with `pv8 rpmtrack` + this metric over 1.3 s windows, not by rpm alone.
3. `python3 tools/loudness_loops.py audio/<car> rpm0 rpm1 ...` — sets A-weighted loudness to a curve rising 1.5 dB per 1000 rpm and never raises a loop. **Mandatory for every engine**: loops with mid-range content (e.g. S2000 3080 rpm, +9 dB) otherwise sound much louder than bass-heavy neighbours although their RMS is equal. Run it after step 2 and after any re-cut (mkloops overwrites the files).
4. `pv8 mkorders ...` last (noiseRms depends on the final levels), then check a ramp render (`g_r`-style, per-second RMS): no step above ~4 dB except at gear changes.
5. Randomisation in `index.html` (`grainVoice`, `updateAudio`) may only lower the level (per-voice 0.9-1.0, per-grain 0.7-1.0); never let randomness exceed full scale.

## Loop validation (`tools/check_loops.py`) — run before every loop commit, also in CI

`python3 tools/check_loops.py [--soft car,car]` checks **every loop of every engine** in `index.html` and exits 1 on FAIL:

| Check | FAIL when |
|---|---|
| counts | wav files, `orders.json` rpm list, `index.html` `loops`, `sw.js` `Array(N)` disagree |
| clip / seam | NaN, peak > 0.99, or `|last-first|` > 0.3 x RMS |
| ticks | 2 ms envelope of >300 Hz, max/median > 8 (v36 S2000 loop0 was 15.6) |
| engine order | dominant 20-1500 Hz peak is not a (half-)integer multiple of the firing frequency (WARN if not 1x) |
| whistles | narrow peak (>25 dB over the louder neighbour side, 2-10.5 kHz) that is not an engine order |
| loudness | A-weighted level more than 3 dB off the 1.5 dB per 1000 rpm curve |
| engine vs engine | curve offsets of the engines differ by more than 3 dB (the loudness curve is anchored per engine, so this catches an engine that is globally louder/quieter) |

Engine-to-engine loudness (v38, measured, not by ear): steady-speed renders at 25-125 km/h give A-weighted levels s2000 -33.2..-34.5, gt86 -33.5..-36.1, supra -33.2..-36.3 dB, i.e. within ~1.5 dB, so no per-engine `level` gain exists. Raw RMS differs by up to 6 dB between engines but is dominated by bass and says nothing about perceived loudness — never compare engines by RMS. Real cars differ in loudness; we deliberately keep the engines about equal rather than invent differences.

Every new problem found by ear or measurement (like the ticks) must become a check here, in the same commit as the fix. `--soft` turns FAILs of listed engines into WARN (not used now: all three engines are normalised since v38; use it only while adding a new engine).


## Re-synthesis tables (v26)

`pv8 mkorders OUT.json rpm1 loop1.wav rpm2 loop2.wav ...` writes per-loop half-order amplitudes (`tone`), residual band RMS (`noiseRms`) and band `edges`. The loop rpm list is the `loopRpm:` line printed by `pv8 mkloops`. `index.html` `buildRes` turns the tables into 3 oscillators per loop (half-orders 1-8 / 9-24 / 25+, independent jitter) plus 14 cascaded band-pass noise bands. Modes: `resyn` (default) / `sample` / `synth`; `tools/render.html?mode=resyn|sample|synth`. Check a render with `bash`-driven `pv8 realism check` as before (the CI gate stays on `mode=synth`).

## Finding new car sources

`tools/screen_sources.py DIR` screens downloaded mono wavs for clean engine pitch lines (tonal %, hiss ratio, sweep). It is only a first filter: a candidate counts only after its loops are cut (`pv8 mkloops`) and measured (`pv8 mkorders` tonal % per loop) and match or beat the current loops. The full procedure and the list of rejected videos live in the project skill `car-source-search` (`.claude/skills/car-source-search/SKILL.md`, not tracked by git).
