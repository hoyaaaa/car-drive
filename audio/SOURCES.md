# Audio sources and credits

The engine sound is played from short loops cut from **real car recordings on YouTube**, pitch-shifted to the current rpm and crossfaded (see `index.html`, `loadVoices` / `updateAudio`).
This replaced the earlier oscillator synthesis as the default (the synth is still in the app as the "소리: 합성" option and as the regression gate in `tools/realism_ci.sh`).

## Copyright and use

- **The recordings belong to their original uploaders.** They are not licensed under any open license. PocketV8 is a **non-commercial hobby project**; the loops are short (1.3 s each) fragments used only to give the app an engine character.
- If you are an uploader and want a clip removed, open an issue on this repository or contact the repository owner; the loops are deleted promptly (`audio/<engine>/`) and the app falls back to the synth.
- This is not legal advice. Do not reuse these loops commercially.

## Loops

Cut with `pv8 mkloops tools/loops.tsv` (spec = `tools/loops.tsv`): mono, 22.05 kHz, 1.3 s, a 0.2 s equal-power crossfade closes the loop seam, normalized to -18 dBFS RMS, 16-bit WAV. `rpm` is the tracked median engine speed of the segment (`pv8 rpmtrack`); it is what `ENGINES[...].loops` in `index.html` holds.

| Engine | Video | Title / channel | Segments (start s → loop index) |
|---|---|---|---|
| s2000 | [BvjHdaw2OpU](https://www.youtube.com/watch?v=BvjHdaw2OpU) | Honda S2000 ACCELERATION 0-227 km/h 9000 RPM! / AutoTopNL | 139.2 → loop7 (7490 rpm), 143.4 → loop8 (8030), 148.3 → loop9 (8500) |
| s2000 | [Td3Uv2KZuJE](https://www.youtube.com/watch?v=Td3Uv2KZuJE) | S2000 Freeway Pull / channel not recorded | 84.3 → loop2 (3800), 120.4 → loop3 (4530), 66.3 → loop4 (4980), 48.2 → loop5 (5690), 40.0 → loop6 (6350) |
| s2000 | [je7x76lEN5I](https://www.youtube.com/watch?v=je7x76lEN5I) | Honda S2000 quick pull in second and third. / channel not recorded | 16.0 → loop0 (1790), 18.7 → loop1 (2130) |
| gt3 | [cwtu6lSpX6I](https://www.youtube.com/watch?v=cwtu6lSpX6I) | PORSCHE 911 GT3 992 0-319KMH *INSANE* SOUND by AutoTopNL / AutoTopNL | 41.2 → loop0 (1490 rpm), 85.4 → loop1 (2720), 3.6 → loop2 (3740), 45.3 → loop3 (4580), 135.5 → loop4 (5770), 47.3 → loop5 (6300), 61.3 → loop6 (6540), 94.6 → loop7 (7670), 100.5 → loop8 (7810), 218.4 → loop9 (8260), 92.2 → loop10 (8620) |

Known limits: below the lowest loop (S2000 ~1790 rpm, GT3 ~1490 rpm) the loop is just played slower, so idle is not a real idle recording. Loop rpm is estimated from the audio (`pv8 rpmtrack`), not read from the car.

## Other audio

- `start.wav`: "Car Ignition Key - Engine Starting Running Idle 2" by RutgerMuller (Freesound #50898), CC0 1.0. Trimmed to the first 1.9 s, faded out, normalized.
- The previous generic loops `loop0-5.wav` ("racing car engine sound loops" by domasx2, OpenGameArt, CC0 1.0) were removed in v24.
