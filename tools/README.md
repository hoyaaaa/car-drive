# tools — sound comparison and test tools

The app (`index.html`) is a single file with no build step. This folder holds development tools that **compare the app's sound against real car videos using numbers** and **test the sensor logic with synthetic data**.
Claude cannot listen to audio, so the same measurements are applied to both the video and the app and the numbers are compared. Timbre (texture) must be checked by a human ear.

Requires: macOS, Microsoft Edge, `yt-dlp`, Node.js, Python 3. (`tools/.venv` and `tools/work/` are created automatically and are not uploaded to the repository)

## Sound comparison: `compare.sh`
```
tools/compare.sh <YouTube ID> <full-throttle start sec> <end sec> [synth|sample]
# e.g.: tools/compare.sh S2000-A 125 150 synth
DUR=11 SCN=startstop tools/compare.sh S2000-A 125 150 synth   # start -> idle -> stop scenario timeline
# accelerate -> cruise -> decelerate cycle: render with SCN=cycle DUR=26, then compare per load with `loadsplit.py work/render_synth.json 0 26`
# mid/low-rpm steady-state comparison: raise the app by 20 km/h every 3 seconds to create constant-rpm segments, and specify the rpm bins to compare
BINS=3000-4000,4300-5000 SLEW=150 SCN=steps tools/compare.sh S2000-A 40 100 synth
```
Environment variables: `RAMP` (ramp seconds), `DUR` (render length in seconds), `SCN` (`startstop`|`steps`), `BINS` (rpm bins to compare, default `6500-7600,7600-8800`), `SLEW` (a frame is excluded if the rpm change over 0.8 seconds exceeds this value, default 250). During acceleration the sound smears and the orders blur, so **compare mainly on steady-state segments**. Do not trust bins where the video side has few frames (under a few dozen).
Order of operation:
1. `yt-dlp` downloads the video's audio and saves it as `tools/work/<ID>.wav` (mono 22050Hz) (reused if it already exists).
2. `serve.py` serves the project on a temporary port, and headless Edge opens `render.html`.
3. `render.html` runs the **actual script of `index.html`** in an `OfflineAudioContext` to render a virtual drive (simulator 0→200km/h ramp), and sends the result (PCM + rpm log) to the server via `POST /result`. (`--dump-dom` dumps before the render finishes, so it cannot be used)
4. `analyze.py` applies the same analysis to the video and the app audio and compares them in a table:
   - Track the pitch trajectory with Viterbi to recover rpm (firing frequency = rpm/30 Hz, 4 cylinders)
   - rpm drop on gear shifts, strength per engine order (dB, relative to the 2nd order), noise between orders, output peak/RMS
   - The "verification" line (labeled in Korean in the tool output): rpm error recovered from the app's sound. If it is large, do not trust the numbers that follow
5. With `SCN=startstop`, `timeline.py` prints a table of RMS, rpm, and engine state in 0.5-second steps.

How to read it: places where the order difference exceeds ±6dB and stands out → adjust `ORDER_DB` in `index.html`. If the noise between orders is much lower in the app, it is "too clean".
Results after applying the fixed resonance (body/exhaust): see section 3 of [`RESEARCH.md`](RESEARCH.md).
Latest result (S2000-A 125–150 s): orders within ±6dB (some high orders +5~7dB), rpm tracking error ~125rpm, peak −0.8dBFS / RMS −5.1dBFS.

## Sensor logic tests (synthetic data, Node)
Runs the actual `step()`, GPS callback, and acceleration path of `index.html` against a fake DOM.
```
node tools/sensor_track_test.js index.html   # driving speed tracking error (assumes GPS 0.8 s delay and noise)
node tools/sensor_hand_test.js index.html    # speed false positives when picking up and shaking the phone while stopped
BADGPS=1 node tools/sensor_track_test.js index.html   # includes a 20~40 s segment with GPS accuracy 30m and large speed error
node tools/gear_test.js index.html           # shift hunting (SHIFT_GAP) + Bluetooth latency compensation range (choose a combination with ENGINE=gt3 SHIFT=sport)
```
Latest result: tracking error (after correction) RMS 0.18 m/s, hand-shake false positives max 2.4 km/h, mean 0.2 km/h. Not yet verified with a real phone or road.

## Files
| File | Role |
|---|---|
| `compare.sh` | Entry point of the full comparison pipeline |
| `render.html` | Harness that renders the app script offline (includes substitution of the `audio/loop` and `audio/start.wav` paths) |
| `serve.py` | Static server + receives render results |
| `analyze.py` / `timeline.py` | Driving comparison / start-stop timeline |
| `resonance.py` | Separately measures the **fixed resonance H(f)** and the order strengths S[k] from the video (`resonance.py REF.wav start end [min rpm]`). Only segments with a wide rpm range (3000~8800) are reliable |
| `onoff.py` | Compares overall level and order strengths of acceleration vs deceleration frames per rpm bin (`onoff.py REF.wav start end`) |
| `stop_test.js` | Synthetic-scenario check that the displayed speed goes to 0 on stopping, GPS loss, tunnels, and position jitter (`node tools/stop_test.js index.html`) |
| `fit_filters.py` | Approximates the `resonance.py` result (`work/H_<ID>.npy`) with 3 Web Audio biquads to obtain the `RES_FILTERS` values for `index.html` |
| `make_icons.py` | Generates PWA icons |
| `sensor_*_test.js` | Speed estimation tests |
| `gear_test.js` | Shift-gap limit and Bluetooth latency compensation test |
| `loadsplit.py` | Splits the reference video (or an app render json) into acceleration/steady/deceleration frames and compares order strengths per rpm bin (`loadsplit.py REF.wav start end [3000-4500,...]`) |
| `RESEARCH.md` | **Racing-game / synthesis research survey + measurement results** |
| `REFERENCES.md` | **List of YouTube videos used (add new ones when used)** |

## Adding an engine
If the cylinder count is not 4, give the analysis tools `CYL=6` (firing frequency = rpm/(120/CYL) Hz) and, if needed, `ORD0` (the order index used as the 0dB reference, default CYL/2−1: 2nd order for 4 cylinders, 3rd order for 6 cylinders) as environment variables. To render an engine, use `ENGINE=gt3 tools/compare.sh …`. Add one entry to the `ENGINES` table in `index.html` (`kmhPerKrpm`, `idle/redline`, `orderRef`, `orderDb`, `res`). From one video, extract `orderDb` and `res` by running `resonance.py` → `fit_filters.py` in that order, and check the per-order differences with the same `compare.sh`. When there are two or more entries, an "engine" selection button appears on screen.

## Limitations
- The main reference is a single video (S2000-A), so it depends on that video's recording environment (microphone, cabin resonance). The secondary video (S2000-F) has a mid-rpm order composition that differs in direction from the main video (presumably due to differences in car, exhaust, and microphone), so it was used only for reference and not for tuning.
- For the 4 start-up sound reference videos, whether they are interior or exterior perspective is uncertain.

## Realism check (CI)
- `tools/dsp.py` – shared DSP (pitch tracking, order spectra, 0.5-order level, order-amplitude variation).
- `tools/realism.py make|check` – `make` builds a fingerprint `cars/<id>.json` from a reference WAV (derived statistics only, see `cars/README.md`); `check` renders-vs-fingerprint with tolerances.
- `tools/realism_ci.sh` – headless render of every fingerprint's scenario (`BROWSER=<chrome binary>`) + check. Run by `.github/workflows/ci.yml` together with the version-sync, syntax and logic tests.
- Known gap: the "order variation ratio" (real engines fluctuate more) is WARN-only until the synth closes it.
