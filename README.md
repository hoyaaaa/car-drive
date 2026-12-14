<div align="center">

<img src="icon-192.png" width="112" alt="PocketV8 icon">

# PocketV8

**Your phone's GPS speed → an in-car engine sound.**

English · [한국어](README.ko.md)

</div>

PocketV8 is a PWA that reads speed from the phone's GPS and plays an engine sound as heard **from inside the cabin**. Connect it to the car over Bluetooth, AUX or CarPlay.

| Engine | Layout |
|---|---|
| Honda S2000 | inline-4 |
| Toyota GT86 | flat-four (boxer) |
| Toyota Supra (A80, 2JZ) | inline-6 (turbo) |

More engines can be added as entries in the engine profile table.

## Quick start

1. Open the deployed page on your phone and tap **Start engine**.
2. Install it: iPhone → Share → *Add to Home Screen*; Android Chrome/Edge → install menu.
3. Run locally: `python3 -m http.server`, then open `http://localhost:8000` (sensors need HTTPS or localhost).

## Screen

- **Main:** speed (km/h) · rpm bar · gear · left/right turn indicator · start button · volume.
- **⚙︎ Settings (bottom):** engine, shift program, stereo, timbre, sound mode, Bluetooth compensation, simulator, update check.

## How it behaves

| Topic | Details |
|---|---|
| **Sound** | *Sample* (default) plays rpm-matched loops cut from real YouTube recordings of each car; *synth* is built from measured per-order strengths. Timbre changes with load (accelerating / steady / decelerating) and rpm. |
| **Shifting** | Normal or Sport program, automatic style (smooth at low rpm, at least 1.5 s apart). A matter of taste — not synchronized with a real car. |
| **Stereo** | Engine bay (front) at center; exhaust/floor (rear) low frequencies pushed left/right with an inter-channel delay for a front/rear feel. Mono when off. |
| **Late sound** | On Bluetooth, turn on *Bluetooth latency compensation*. |
| **Speed** | Same method as navigation apps: only the OS's GPS Doppler speed (1 Hz interpolation, delay-corrected with the last two fixes). Stopped = GPS speed 0; position-only updates inside the accuracy circle count as stopped. On GPS loss (tunnel) the last speed is held 10 s, then goes to 0 at 25 s. |
| **Accelerometer** | Used only for the left/right turn indicator, never for speed. |

## Development

| Doc | Content |
|---|---|
| [`tools/README.md`](tools/README.md) | Sound-comparison pipeline and the Rust tool `pv8` (needs a Rust toolchain; built by the scripts) |
| [`tools/REFERENCES.md`](tools/REFERENCES.md) | Reference video list (aliases only) |
| [`tools/RESEARCH_SOUND.md`](tools/RESEARCH_SOUND.md) | Realism research |
| [`cars/README.md`](cars/README.md) | Fingerprint data policy |

## Licenses and data

- Audio: loops are fragments of real YouTube recordings (**copyright belongs to the uploaders, non-commercial use, takedown on request**); full credits in [`audio/SOURCES.md`](audio/SOURCES.md). `start.wav` is CC0 (`audio/LICENSE.txt`).
- Real-car video audio is **not stored**; only **derived statistics** (`cars/*.json`) are used.
- Open source, non-commercial. The legal status of the derived statistics has **not been verified** (not legal advice). See [`cars/README.md`](cars/README.md).
