# Audio sources and credits

The engine sound is played from short loops cut from **real car recordings on YouTube**, pitch-shifted to the current rpm and crossfaded (see `index.html`, `loadVoices` / `updateAudio`).
This replaced the earlier oscillator synthesis as the default (the synth is still in the app as the "소리: 합성" option and as the regression gate in `tools/realism_ci.sh`).

## Copyright and use

- **The recordings belong to their original uploaders.** They are not licensed under any open license. PocketV8 is a **non-commercial hobby project**; the loops are short (1.3 s each) fragments used only to give the app an engine character.
- If you are an uploader and want a clip removed, open an issue on this repository or contact the repository owner; the loops are deleted promptly (`audio/<engine>/`) and the app falls back to the synth.
- This is not legal advice. Do not reuse these loops commercially.

## Loops

Cut with `pv8 mkloops tools/loops.tsv` (spec = `tools/loops.tsv`): mono, 22.05 kHz, 1.3 s, 16-bit WAV. Processing, in order: (1) noise reduction: spectral mask keeping only the half-orders of the tracked engine rpm below order 10 (stop band -9 dB; `NR` env var, 1 = off), below 25 Hz removed, and at idle narrow non-engine peaks (whistles) above order 10 clamped; (2) the slow level wobble inside the loop flattened by 70% (max ±6 dB); (3) a 0.2 s equal-power crossfade closes the loop seam; (4) level = RMS of the 50 Hz..4 kHz band set to -25 dBFS (peak capped at -0.9 dBFS); the app raises the sample bus by +7 dB (`SAMPLE_GAIN`). `rpm` is the tracked median engine speed of the segment (`pv8 rpmtrack`); it is what `ENGINES[...].loops` in `index.html` holds.

| Engine | Video | Title / channel | Segments (start s → loop index) |
|---|---|---|---|
| s2000 | [Ftp3g7lQRII](https://www.youtube.com/watch?v=Ftp3g7lQRII) | S2000 POV Cruising down Country Roads!! (LOUD 9000 RPMS VTEC!!!) / Francis D. | 21.0 → loop0 (1640 rpm; 17.67 was dropped: 7 ticks in the recording), 234.72 → loop2 (3080), 43.76 → loop4 (4310), 120.82 → loop6 (4970), 94.28 → loop8 (6420), 201.08 → loop9 (6920); later-part file seconds (video time ≈ file + 295): 151.21 → loop1 (1890), 230.32 → loop3 (3560), 184.39 → loop5 (4710), 40.11 → loop7 (5670) |
| s2000 | [DhU-nW6TMVE](https://www.youtube.com/watch?v=DhU-nW6TMVE) | Honda S2000 F20C1 AP1 JDM Spec 9.000 RPM OF PURE VTEC / Playerindo | 112.47 → loop10 (7440 rpm), 125.97 → loop11 (8130); both low-passed at 7.5 kHz and notched 1995-2090 Hz (fixed whistle) |
| gt86 | [iGyn4NzmcUU](https://www.youtube.com/watch?v=iGyn4NzmcUU) | 2015 Toyota GT86 - Tomei Type 60S - POV drive with pure sound / Óscar Faraday | 204.8 → loop0 (2810 rpm), 12.9 → loop1 (3230), 58.4 → loop2 (3480), 42.8 → loop3 (4160), 76.0 → loop4 (4790), 194.4 → loop5 (5100), 278.7 → loop6 (5660), 249.8 → loop7 (6290) |
| supra | [cEjBdJED8Yg](https://www.youtube.com/watch?v=cEjBdJED8Yg) | 800hp Supra POV *PURE SOUND* / Krispy Media (2JZ-GTE, modified, turbocharged) | first 300 s: 53.8 → loop0 (1150 rpm), 14.3 → loop1 (1260), 138.1 → loop2 (2070). Later part (cut from the 300 s–end section, file seconds = video time − about 290, offset inferred): 3.1 → loop3 (2420), 12.2 → loop4 (2990), 244.0 → loop5 (3290), 155.1 → loop6 (3480), 173.6 → loop7 (4990) |

Known limits: the S2000 loops come from two videos (Ftp3g7lQRII for 1640~6920 rpm, DhU-nW6TMVE for 7440~8130); loops 7440/8130 carry a fixed whistle (9.1 kHz and ~2.0 kHz, not engine orders) that is removed with tools/lowpass_loops.py (the 7.5 kHz cut also makes them darker than the 6920 loop above 7.5 kHz); loop 1890 has a strong half-order component; rpm 1900~3000 and 3600~4300 have no loop (interpolated); the app still reaches 9000 rpm, so 8130~9000 is extrapolated from the top loop. Nothing was checked by ear. Known limits: the Supra (modified, turbo) has no clean loop between 3480 and 4990 rpm (a 3780 candidate was dropped: half-order dominant plus a narrow 2.8 kHz peak) or above 5010 rpm (redline set to 7000): those ranges are interpolated or extrapolated, and a fixed ~3.2 kHz tone appears in several of its loops (not an engine order; not checked by ear). The GT86 source (Tomei aftermarket exhaust) has no usable steady window above ~6300 rpm (redline ~7400) or below ~2800 rpm, so those ranges are extrapolated from the nearest loop. The earlier GT3 loops (video cwtu6lSpX6I) were removed in v29. below the lowest loop (S2000 ~1640 rpm, GT86 ~2810 rpm, Supra ~1150 rpm) the loop is just played slower, so idle is not a real idle recording. Loop rpm is estimated from the audio (`pv8 rpmtrack`), not read from the car.

## Other audio

- `start.wav`: "Car Ignition Key - Engine Starting Running Idle 2" by RutgerMuller (Freesound #50898), CC0 1.0. Trimmed to the first 1.9 s, faded out, normalized.
- The previous generic loops `loop0-5.wav` ("racing car engine sound loops" by domasx2, OpenGameArt, CC0 1.0) were removed in v24.

## Re-synthesis tables (v26)

`audio/<car>/orders.json` is derived data, not audio: for each loop, `pv8 mkorders` measures the amplitude of every half-order (harmonics of rpm/120 Hz, up to 48) and the residual (non-harmonic) power in 14 log bands (60 Hz-10 kHz). The default sound mode ("재합성") builds the engine from these numbers with oscillators and band-passed noise; no recording is played back in that mode. The loops above are still played in the "샘플" mode.
