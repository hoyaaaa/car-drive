# Engine sound research notes (racing games and synthesis research)

A record of how racing games and engine-synthesis research work, investigated to reduce the "artificial" feel of the sound.
We separate **what we found / what applies to our app / what we actually measured**.
(Survey date 2026-12-14. Claims from sources are "the source says so", not facts we verified. What we verified appears only in the "Measurements" section below.)

## 1. Methods used by racing games

| Method | Description | Source |
|---|---|---|
| **Loop bank per rpm range** | Record a real car on a dyno at fixed rpm (roughly every 500~1000rpm) → on playback, crossfade the two nearest loops (equal power or log-rpm weighting) and pitch-correct each loop by the ratio `current rpm / recorded rpm` | Boom Library, Designing Sound |
| **Separate recordings for acceleration (on-load) / deceleration (off-load)** | Record with the throttle open and closed (engine braking) and mix them by the throttle value | Boom Library |
| **When no off recording exists** | Instead of simply lowering the volume, create a "lighter sound" with DSP that cuts the high frequencies | Boom Library |
| **Loop spacing limit** | Pitch-shifting one loop by more than a few hundred rpm becomes noticeable. Mixing loops with different engine-cycle phases can partially cancel | Boom Library |
| **Multi-layer model tied to physics variables** | Forza adjusts layers with hundreds of parameters such as per-part rpm, throttle, and load (a 2014 article; the method of later generations is unconfirmed) | Designing Sound |
| **Granular** | Takes the throttle directly as input to switch/mix on/off ramp files. The older approach generates the tone with pulse grains | Designing Sound, GitHub projects |
| **Synthesis (research line)** | Build a pulse train in firing order and pass the exhaust and intake through **resonance filters or impulse-response convolution** | Research literature |

Not confirmed: internal structure of Assetto Corsa, Gran Turismo, and FMOD/Wwise; details of AngeTheGreat's engine simulator (no concrete material found in searches). We found no basis to assert that "famous games do exactly this".

## 2. Mapping onto our app

| Element from games/research | Our app | Status |
|---|---|---|
| Loop bank + crossfade + pitch correction | Sample mode (6 CC0 loops) | Implemented. But it is not an S2000 and its high-order components are +10~15dB stronger, so it is unsuitable for the S2000 → **a source problem, not a method problem** |
| Firing pulses + resonance filters | Synth mode (per-order dB table + noise between orders) | Corresponds to the Fourier representation of the pulse train. **No fixed resonance filter** (order strengths move along with rpm) |
| On/off throttle separation | Throttle only adjusts master gain and low-pass | Partial (no dedicated deceleration timbre) |
| Multi-layer physics variables | Only rpm and throttle used | None |
| Rotational irregularity (per-cylinder deviation) | Only ±0.6% rpm micro-wobble | Minimal |

**Source constraint**: there is no CC0 recording of an S2000 that can be legally distributed publicly, and YouTube audio cannot be uploaded to a public repository.
So the route of building the loop bank from an S2000 is limited to "a private build used only on my own phone" (user decision, undecided).
The synth side uses **only numbers** extracted from the reference videos, so it can be published.

## 3. Measurements (what we actually ran and confirmed)

Tool: `tools/resonance.py` — when rpm changes, the sound of order k sweeps over the absolute frequency `f = k·rpm/60`.
We solve by alternating least squares, splitting it as `L[frame,k] (dB) = S[k] (order-specific strength) + H(f) (frequency-fixed resonance)`.
H(f) is the body/exhaust resonance that always boosts the sound at the same frequencies regardless of rpm.

### 3.1 Limitation (important)
- If the rpm range is narrow, the slope of S[k] and the slope of H(f) **cannot be separated** (both vary in proportion to f).
  `S2000-G` 20~29 s (rpm 3000~6400) made H swing unrealistically between -21 and +18dB, so it is **excluded from the resonance estimate**.
- `S2000-A` 62~85 s (rpm 3100~8800) has a wide range and is reasonably trustworthy, but even so the gentle overall slope may be mixed into S. **Trust only the peaks (the non-linear part).**

### 3.2 S2000-A (S2000 interior) H(f)
- Around 700~1100Hz it rises gently by about +5dB (relative to 200~400Hz), declines slowly above 2kHz, and is -5~-10dB above 3kHz.
- Order strengths S[k] (2nd order = 0dB): 1st -14, 3rd -17, 4th -21, 5th/6th -23, 8th -30, 12th -32, 24th -36.
  → A trend similar to the app's current `ORDER_DB` (measured directly at 7000~8800rpm).
- Interpretation: in the cabin there is **no narrow resonance peak** that stands out; it is one gentle hill.

### 3.3 Problem found: at mid rpm the app was too "clean"
The app's old order table (`ORDER_DB`) was fitted only at 7000~8800rpm, so **it is wrong when rpm drops**.
State before the fix, confirmed with the steady-state comparison (`SCN=steps`) (app − video, dB; beyond ±6 is visibly different):

| Video | rpm bin | Orders 7~12 | Orders 13~24 mean | Noise between orders |
|---|---|---|---|---|
| S2000-A | 3000~4000 | −2~−13 | video −34 / app −45 | video −20 / app −33 |
| S2000-A | 4300~5000 | 0~−6 | video −36 / app −46 | video −25 / app −31 |
| S2000-F | 4500~5500 | −6~−11 | video −28 / app −46 | video −25 / app −30 |

Cause: because of the fixed resonance (the characteristic that falls off above 2kHz), **the lower the rpm, the more the same order falls into a stronger frequency band and becomes relatively louder**, but the app held order strengths fixed regardless of rpm. This was the gap where the "resonance filter" structure from games/research was missing.

### 3.4 What was applied (`index.html`)
1. **Fixed resonance filter** `RES_FILTERS` — lowshelf 106Hz (−1.7dB) + peaking 776Hz (Q 2.0, +5.2dB) + highshelf 1801Hz (−7.2dB). H(f) approximation error RMS 1.0dB.
   - To keep the existing `ORDER_DB` fitted at 7000~8800rpm, the response each order receives from the filter at the reference 8000rpm is **subtracted in advance** (computed with `getFrequencyResponse`), so the sound does not change at that rpm.
2. **Tying noise between orders to rpm** — noise gain × `min(1.8, (8000/max(rpm,3500))^0.8)`. In the video the noise was 6~11dB higher relative to the 2nd order at low rpm.

### 3.5 Results after applying (re-measured with the same method)
| Video | rpm bin | Orders 7~12 | Orders 13~24 mean | Noise between orders |
|---|---|---|---|---|
| S2000-A | 4300~5000 | **+1~−4 (all within ±5)** | video −36 / app −43 | video −25 / app −27 |
| S2000-A | 3000~4000 (only 3 app frames, for reference) | 0~−9 | video −34 / app −40 | video −20 / app −26 |
| S2000-A | 6500~7600 (regression check) | within ±4, same as before the fix | video −46 / app −44 | video −26 / app −30 |
| S2000-A | 7600~8800 (5 app frames) | +2~+9 → +2~+7 before the fix too, a **pre-existing difference** | −47 / −48 | −29 / −27 |
| S2000-F | 4500~5500 | −5~−9 (still weak) | video −28 / app −43 | video −25 / app −26 |

Output level: peak −0.8dBFS, RMS −5.3dBFS (−5.1 before the fix) — no change in clipping headroom.

### 3.6 What remains / what must not be trusted
- **S2000-F still does not match.** The high orders above 4500rpm are +15dB stronger, and the low orders (1~6) around 3500rpm are actually weaker. Because the direction is opposite to the main video (S2000-A), we attributed it to differences in car, exhaust, and microphone and did not fit to it. That is, the statement "this app sounds like an S2000" is backed by numbers **for 1 video only**.
- Only 4 video frames exist at 5000~6000rpm, so comparison is impossible. The VTEC changeover (~6000rpm) region has not been measured yet.
- Bins with only 3~5 app frames have large error (the app stays at that rpm only briefly). If needed, re-measure with a smaller speed step in `steps`.
- **We could not confirm by ear whether it improved.** Only the numbers (spectrum) improved. The user must listen and judge.

### 3.7 Acceleration vs deceleration (throttle lift) — came out **opposite** to the game sources
`tools/onoff.py`: frames where rpm rises faster than 400rpm/s are acceleration, frames where it falls are deceleration, and the same rpm bins are compared (S2000-A 40~163 s).

| rpm bin | Overall level accel / decel | High orders (13~24, relative to 2nd) accel / decel |
|---|---|---|
| 2~3k | −3.9 / −3.3 dB | −25 / −26 |
| 5~6k | −3.6 / −4.1 | −44 / −38 |
| 7~8k | −2.9 / −3.1 | −47 / −42 |
| 8~9k | −2.6 / −2.6 | −50 / −46 |

- Even during deceleration **the overall level is almost the same (±1dB), and the high orders are actually +4~6dB stronger.** "Off cuts the highs" (game sources) did not hold in this video.
- Limitation: the deceleration frames **include shift (clutch disengaged) segments**, so it may not be pure engine-brake deceleration. Steady cruising does not fall into this classification.
- Before the fix, the app at throttle 0 had master −9dB + a cut above 1.2kHz, which differed greatly from the video (the sound also surged on sensor noise). → Relaxed to master `0.5+0.2·throttle` (−2.9dB at throttle 0) and low-pass `3000+6000·throttle Hz` (v5).
- Effect (app re-render, same method): at 4300~5000rpm orders 7~24 are all within ±4dB, high-order mean video −36 / app −37, noise between orders −25 / −24. At 6500~7600rpm within ±4dB. 3000~4000rpm is unreliable because there is only 1 app frame.
- **Timbre: soft toggle**: cuts above 2.5kHz. A response to the feedback "listening continuously gives me a headache"; it is a by-ear option with no numerical basis. The setting is saved on the phone.

### 3.8 VTEC (~6000rpm) — step not applied
- The video's high orders (13~24) are −44 at 5~6k and −37 at 6~7k, so they appear to rise near 6000, but the app's current curve already matches the video within ±4dB at 5~6k and 6.5~7.6k. With only 4 steady-state frames at 5000~6000rpm the shape of the step cannot be determined → **not applied for lack of evidence.** Retry if a video with a steady segment at 5000~6500rpm is available.

### 3.9 "Harsh" sound on CarPlay — output saturation (v10)
- Symptom: when listening through CarPlay (car speakers), the sound is badly harsh.
- Measurement (app synth render, slider 100%): peak −0.8dBFS, **RMS −5.2dBFS, crest factor 4.4dB**, 26% of samples have |x|>0.7. Typical music RMS is around −14dBFS, and the square-wave limit is −3dBFS. That is, the final `tanh` clipper was constantly engaged, producing harmonic distortion.
- Cause (estimated, not confirmed by ear): the auto makeup gain of the `DynamicsCompressor` limiter and `VOL_BASE=1.4` overlap, so the output is always pinned to the ceiling. Car amplifiers and speakers amplify and expose louder sound and distortion than phone speakers.
- Action: `VOL_BASE` 1.4 → 0.5. Measurement: 0.5 = peak −3.4, RMS −11.9, crest factor 8.5dB, |x|>0.7 0%. (0.3 was excluded because RMS −16 is too quiet.) Timbre regression stays at −4~+1dB per order at 6500~7600rpm (high orders −50 vs video −46). Phone/car volume must be raised to make up for the quieter app. Even at slider 150% the ceiling is guaranteed by `tanh`.
- Limitation: that saturation is the main cause of the harshness is a numerical estimate. If it persists, it may be a CarPlay codec/bandwidth issue, so try to tell them apart with "Timbre: soft" (cut above 2.5kHz).

## 4. Load, shift, and latency compensation (what was applied on measured evidence and what was not)
Every item was **measured first on the same reference video (S2000-A), and only those where a difference was confirmed** were added. Load classification uses `loadsplit.py` (acceleration > +300rpm/s, steady |slope| < 120, deceleration < −300).

### 4.1 What was applied
| Item | Measured evidence | Implementation (`index.html`) | After applying |
|---|---|---|---|
| Per-load timbre (accel↔steady) | At the same rpm, steady has orders 6~12 at −5.4dB at 4500~6000rpm and −6.2dB at 6000~7500rpm relative to acceleration | High shelf `shLoad`: gain moved by throttle and rpm (`LOAD_DB`) | Steady comparison at 4300~5000rpm, all orders within ±4dB |
| Low-rpm correction | At 3000~4000rpm, orders 6 and above are short by about 5~11dB and orders 13 and above by about 7dB | Raise `shLoad` (`LOW_DB`) and `shHigh` (`HIGH_DB`) the lower the rpm. The noise-between-orders curve is also raised more at low rpm | At 3000~4000rpm orders −7~+6dB, orders 13~24 mean video −34 / app −33dB, noise between orders video −20 / app −23dB (previously −26dB) |
| Deceleration (overrun) timbre | Deceleration frames have orders 3~12 at +1.4 (3000~4500) / +6.1 (4500~6000) / +3.1dB (6000~7500) over acceleration. Overall level about −2dB on average | Compute `overrun` from acceleration → raise shelf `shOver` + master −20% (`OVER_DB`) | In an accelerate→steady→decelerate render, `overrun`=1 and a rise in orders 3~12 confirmed in the deceleration segment |
| Rotation micro-wobble | Relative RMS of rpm micro-wobble in the video's steady segment is 4.11% (upper bound due to measurement-tool limits), the app 0.76% | `JITTER` 0.006→0.012, wobbles more at lighter loads | App 2.03% (moved toward the video) |
| Shift interval limit | The video's shift interval is about 2 seconds | `SHIFT_GAP` 1.5 seconds | With ±4km/h speed noise, worst-speed shift count per 20 seconds 368 → 14 (`gear_test.js`). Shifts during acceleration keep about a 2-second interval |
| Fixed auto shifting | The app only estimates the gear from speed, so it cannot be in sync with the shifts of a real car (including manual) | `AUTO` pattern: shifts at about 2500rpm when light, about 5500rpm at full throttle. No ignition cut or pops, only a shallow torque dip with gain 0.85 | In the acceleration render, shifts occur at 4700~5150rpm |
| Bluetooth latency compensation (option) | Bluetooth output is 0.1~0.3 seconds late | Checkbox `bt`: advance the playback rpm to `rpm + rpmDot × 0.18 s` (limited to IDLE~REDLINE) | +73rpm during acceleration, −955rpm ahead while falling after a shift, 0 out-of-range (`gear_test.js`). Actual latency differs per device, so it **must be tuned by ear** |

### 4.2 Measured but not added (no gain measured)
- **Volume drop at the moment of a shift**: in 3 measurements in the video the drop averaged about −1dB, max −2.7dB. There is no basis for applying a large reduction.
- **Amplitude modulation of firing-synchronous noise**: the video's modulation depth is 0.05, nearly nonexistent.
- **Loop seam correction**: value discontinuity ≤ 0.04σ, derivative discontinuity 0.13~2.49σ, at an inaudible level.
- **GPS accuracy weighting**: even with a segment of accuracy 30m and speed error ±3m/s, the accelerometer fusion already filtered it and the error was the same (RMS 0.27m/s, identical with and without weighting). No code was added.
- **Convolution impulse response**: the 3 biquads are within RMS 1.0dB of the measured H(f), so the expected gain is ≤ 1dB.
- **Waveguide/AudioWorklet exhaust model**: the fixed resonance already plays the same role.
- **Asymmetric waveshaper**: per-load timbre is already explained by the shelves and needs no separate measurement.
- **Rev-limiter cut**: the gear logic upshifts at about 8500rpm, so it hardly reaches the limiter.
- **Pops/backfire on deceleration**: not applicable to the naturally aspirated S2000.
- **Shape of the rpm drop during a shift**: already matches, app 8534→7794 / video 8645→7745.
- **Kickdown boost, gear whine**: put on hold because supporting measurements are hard or absent.
- **Granular synthesis, adding start-up sound samples**: need not confirmed by the measurements above.

### 4.3 Limitations of this section
- Load classification is estimated from the rpm slope, so it is not the actual throttle position. It is based on one video.
- Because the jitter measurement tool itself gives larger values on the video (upper bound), the target was set at 1.5~2.5%.
- All numbers are spectrum comparisons. By-ear evaluation and real road/Bluetooth latency were not confirmed.

## 4.4 Displayed 20~30km/h while stopped — removing accelerometer speed integration (v11)
- Symptom (phone): 20~30 is displayed even when stopped.
- Reproduction (`tools/stop_test.js`, synthetic data so not a real-car confirmation): ① when GPS is lost the sensor fusion decays only at 3%/s, so speed remains after stopping (about 15 seconds); ② when `speed` is null and speed is computed from position differences, a position jitter of ±8m gives up to 24km/h while stopped (anything over 1.5m/s was accepted as speed).
- Decision (user): the same method as navigation apps. **Speed uses only the OS's GPS Doppler speed (`coords.speed`)**, and the accelerometer is used only for direction (left/right turn). Throttle is also computed only from GPS speed change.
- Changes: removed accelerometer integration and ZUPT / the position-difference calculation uses the last 8 seconds of position history, and if the 8-second movement is inside the accuracy error circle (`max(6m, 1.2×accuracy)`) it is treated as stopped (initially it was based on the "last accepted position", but an independent review reproduced that speed becomes a sawtooth when starting from a creep, so it was changed to an 8-second window); gaps longer than 3 seconds after a GPS loss are not used for latency correction or direction learning / GPS-loss detection 5→3 seconds, when lost the last speed is held for 10 seconds and then goes to 0 over 15 seconds / GPS latency (≈0.8 seconds) is advanced using the speed change between the last two fixes.
- Measurement (synthetic): the displayed speed after stopping reaches 0 within 30 seconds in every scenario (in the position-jitter scenario 0.4 at 26 seconds). Speed tracking error is **slightly worse**, fusion RMS 0.87 → 1.19m/s (4.3km/h) (the price of GPS 1Hz delay). In the bad-GPS segment 0.21 → 1.09m/s.
- Limitations: ① tunnels have no map or vehicle speed, so it is "hold then fade", and a tunnel longer than 25 seconds goes to 0. ② On a phone where GPS updates stop when stationary, the previous speed can remain for up to about 13 seconds after stopping (whether iOS keeps providing updates while stopped needs to be confirmed on a real device). ③ All are synthetic-scenario results and were not confirmed with a real car or a real phone.

## 4.5 Adding the Porsche 911 GT3 profile (v12)
- Engine: flat-six 4.0 naturally aspirated, 9000rpm. Firing = rpm/20 Hz → **the 3rd order is the reference (0dB)**, and the 6th, 9th, and 12th orders form the backbone. The analysis tools were generalized with `CYL=6` (`analyze.py`, `resonance.py`).
- Reference video: GT3-A (estimated interior) 108~130 s. Order strengths S[k] separated with `resonance.py`: 1st −7, 2nd −14, 3rd 0, 4th −21, 6th −20, 9th −28, 12th and beyond about −30dB. The fixed resonance H(f) is +20dB near 650Hz and drops sharply above 2kHz (−16dB@3kHz). 3-biquad approximation error 1.5dB, fit residual RMS 6.7dB (more fluctuation than the S2000 video).
- App comparison (`SCN=steps`, 3-second step speeds): at 5500~8800rpm most orders are within ±7dB. At 6500~7600rpm the app is +8~9dB higher on orders 9~11; 3000~4500rpm has only 2 video frames so **cannot be judged**; 4500~5500rpm has no video frames.
- Estimates and assumptions (not verified): ① the gear ratios rely on memory of the PDK 7-speed ratios and were fitted to the video's top-speed segment (~8300rpm≈319km/h), matching only the video's shift drop (5th→6th ≈1.23x). They could not be checked against a real car's speedometer. ② The per-load and per-rpm shelves (shLoad/shHigh/shOver) and the strength of noise between orders share the values measured on the S2000 as-is (the GT3 was not measured split into acceleration/steady). ③ Orders 25 and above are extrapolated because they are outside the analysis range (3.5kHz). ④ Not confirmed by ear.

## 4.6 Shift pattern Normal/Sport (v13)
- Normal is the existing auto pattern (shifts at ~2500rpm when light, ~5500rpm at full throttle). Sport: upshift `3500+4500×throttle` (full throttle ~8000rpm), downshift 2500rpm, holds 3000rpm or above even when steady, kickdown at 4500rpm or below, landing below 7000rpm. Because the app only estimates the gear from speed and is not in sync with real-car shifts, this is a **sound-preference option**.
- Reason: in Normal, the GT3's full-throttle shift ended at 6444rpm and hardly entered 7600~8800rpm, where the real engine sound occurs. Sport shifts at 7000~8000rpm and uses that region (render check: shifts 6931→6116 … 7989→7220).
- Verification (synthetic): all 4 combinations (S2000/GT3 × Normal/Sport), e.g. `SHIFT=sport ENGINE=gt3 node tools/gear_test.js index.html`, show shift-interval limit of 14 and PASS. Sport has a larger rpm drop, so the Bluetooth compensation range widens to −868~−926rpm (0 out-of-range). Not confirmed by ear.

## 5. Next candidates (not started)
- Measure the timbre change at the VTEC changeover (~6000rpm): change in high-order components around 6000rpm in the reference video (more video with a steady segment at 5000~6000rpm is needed).
- Firing irregularity / pulse-train synthesis: the paper's (Pulse-Train-Resonator) method.
- (User decision) S2000 loop bank in a private build.
