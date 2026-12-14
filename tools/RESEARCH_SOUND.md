# Research on the realism of interior engine sound (2026-12)

Goals: ① remove the "laser gun / synth-like" sound ② when a car is chosen, reproduce that car's **interior sound at 90% or better** ③ have CI enforce this with numbers.
The survey was done by web search (3 subagent tracks). **[verified]** = the document body was read directly, **[general]** = industry convention / researcher knowledge (source unconfirmed), **[unverified]** = hypothesis. Most numbers are "starting values to tune by ear".

## 1. Diagnosis: why does a "laser" sound occur

The current synthesis (`initSynth`) is **1 oscillator + fixed-phase harmonics (PeriodicWave) + resonance filters + constant white noise**. Missing cues:

| Missing cue | Explanation / remedy (source) |
|---|---|
| Perfect periodicity | Every cycle is identical. Without per-cylinder gain/timing deviation only the multiples of N/2 orders remain, which sounds like a laser [general]. Remedy: firing interval ±1~3 %, per-firing amplitude ±5~15 % random ([US6859539](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6859539)) |
| Half orders (0.5, 1.5, 2.5… order) | In a 4-stroke engine two crank revolutions make one cycle → there are half-order components at rpm/120 Hz. Roughly linear in combustion variation ([US10316772](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10316772), single patent source). **Measured: the app's 1.5 and 2.5 orders are 10~13 dB lower than the S2000 video (measurement in this repository)** |
| Combustion noise | 5~20 ms noise bursts (300~3 kHz) synchronized to firing, and noise proportional to throttle ([verified] PTR paper arXiv 2603.09391 uses throttle^0.7, DFCO separate) |
| Pulse shape | An asymmetric pressure pulse (attack 1~3 ms, decay 10~40 ms), not a sum of sines [general]. Harmonics decay more gently than 1/n |
| Fixed resonance | Intake, exhaust, and body resonances have **fixed frequencies even as rpm changes**. Separate the source (pulse) and the filter (resonance) — already reflected with 3 `res` biquads |
| Drivetrain, road, wind | Speed-proportional low-frequency noise (road 30~300 Hz), wind (1~4 kHz, speed^2~3). Very faint [general] |
| Slight rpm fluctuation | Slow ±0.5~1 % fluctuation around the target rpm (already `wob`) |
| Instant pitch following | rpm rise slew ≈2000~4000 rpm/s, falling more slowly. A pitch bend that is too fast is the "pew" [general/unverified] |
| Soft saturation | tanh with 4~6 dB drive for odd harmonics / roughness [general] |

## 2. How industry and open source build it

- **Wwise/FMOD loop approach** [verified]: RPM (horizontal) × Load (vertical) blend container, separate on/off-load loops, crossfade between adjacent loops. Example configuration: 4 RPM loops + 1 idle ([Audiokinetic 1](https://audiokinetic.com/loop-based-car-engine-design-with-wwise-part-1), [2](https://www.audiokinetic.com/en/loop-based-car-engine-design-with-wwise-part-2)). Granular needs little setup and often sounds good, but is said to lack liveliness on its own ([Wwise sampling→granular](https://www.audiokinetic.com/engine-sound-modeling-from-sampling-to-granular-synthesis-in-wwise)). FMOD AudioMotors analyzes cycles offline and plays them back granularly ([MCV](https://www.mcvuk.com/development/how-to-make-racing-car-engines-roar-using-audiomotors-fmod)).
- **Games (Forza/GT/AC, etc.)** [unverified, convention]: 5~8 loops per rpm band × on/off-load, sample pitch shift within ±15~25 %, equal-power crossfade, interior uses the same source with a different microphone/EQ.
- **engine-sim (AngeTheGreat)** ([GitHub, MIT](https://github.com/ange-yaghi/engine-sim)): cylinder combustion physics (~80 kHz) → exhaust → impulse-response convolution [structure is an unverified estimate]. Porting it wholesale to the web is unrealistic; **borrow only the idea (pulse + exhaust resonance + IR)**.
- **Web port** [SpudzzDev/en](https://github.com/SpudzzDev/en) (based on Baldan 2015, AudioWorklet+WASM, 3 layers of intake/block/exhaust outlet + waveguide). License unverified → **do not take the code; use only the structure as reference**.
- **PTR paper** ([arXiv 2603.09391](https://arxiv.org/html/2603.09391), CC BY-NC-SA — note the non-commercial condition) [verified]: per-cylinder pulse trains → bank sum → 2 Karplus-Strong resonators + a shared exhaust resonator, band noise, firing offset within ±40°.
- **Siemens Sound Designer** [verified]: the industry standard is also a combination of "order synthesis + granular + fixed filters".
- Existing smartphone apps (Motion Beats, RevDashX, Wroom, Accel Synth) are select-from-a-few-profiles, and their internal synthesis method is unconfirmed.

## 3. Objective evaluation (CI) metrics

Compare **statistics**, not waveforms (this cannot replace a human ear, but "regression prevention" and "laser detection" are possible).

| Metric | What it looks at | Implementation |
|---|---|---|
| Order spectrum (0.5~12 orders, per rpm bin) | Overall timbre | `tools/analyze.py`, `realism.py` |
| Half-order / noise between orders | "Too clean" | Same as above |
| Frame-to-frame variation of order amplitude (dB standard deviation) | Jitter, AM, roughness | `realism.py` |
| spectral flatness | Degree of pure-tone character | Proposed [not implemented] |
| Modulation spectrum 20~100 Hz | roughness | Proposed [not implemented] |
| Psychoacoustics (MoSQITo: loudness/sharpness/roughness) | Perceptual correspondence | Needs SPL calibration, proposed [not implemented] |
| FAD/KAD | Distribution distance | Unsuitable for a small number of clips — auxiliary use [verified: sample-size bias] |

Decision rule (proposed): if two or more of half-order, noise, and variation are out of bounds, fail as "sounds synthetic". **The literature gives no thresholds** → they must be calibrated with 3 or more real recordings (currently 1 each for S2000 and GT3).

## 4. Structure for "90% when a car is chosen"

- **Determined automatically** from specs: firing frequency (rpm/60×cylinders/2), dominant order, uneven firing (cross-plane V8, 90° V6, boxer exhaust length), idle/redline, gear ratios, final drive, tires → speed→rpm.
- **Not determined** by specs: cabin resonance, per-order levels, noise floor → fill with a similar-car **cluster template**, and calibrate only popular cars with video fingerprints (`cars/*.json`).
- Spec sources [unverified quality]: [FuelEconomy.gov](https://fueleconomy.gov/feg/ws) (US market, cylinders, displacement, transmission; no gear ratios), Wikipedia engine infoboxes, manufacturer catalogs (most accurate for gear ratios). The "engine code → sound profile" table is the key asset.
- **Fingerprint extraction**: a fixed pipeline (Viterbi rpm tracking → order levels → fixed-resonance separation (ALS) → noise/variation statistics). Open-source candidates: librosa `pyin`, MoSQITo. Octave errors are common, so cross-check against speed/gear.
- **Legal / data policy (owner's decision 2026-12)**: The project is open source and non-commercial. YouTube audio is downloaded for analysis only and **only derived statistics (fingerprints) are stored and used** (no audio stored; video links are not uploaded to git and are recorded only locally in tools/work/ — owner's instruction). **We could not confirm a legal basis for derived statistics falling outside copyright, and no legal review was obtained** — the owner decided knowing this. Legal review is required before commercialization. Detailed rules: [`cars/README.md`](../cars/README.md). The safest alternatives are recording it yourself (with OBD2 in parallel) or recordings with permission. Freesound has per-upload licenses (CC0 interior engine recordings not confirmed).

## 5. Limitations (honestly)

- "100 % reproduction" is impossible. These metrics measure spectral-statistics agreement, **not perceptual agreement**. The final judgment is the human ear (the user) — CI is a safety net against regressions and obvious signs of synthetic sound.
- The current reference videos are 1 S2000 and 1 GT3 (YouTube-compressed audio, only relative levels are meaningful). Insufficient for threshold calibration.
- Not read during the survey: the body of the Baldan paper, the engine-sim source, internals of games, the SpudzzDev license.
