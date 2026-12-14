# Car fingerprints (`cars/*.json`) — data policy

The JSON files in this folder contain only **derived statistics** extracted from real-car videos (per-order strength in dB, 0.5th order, noise between orders, order variation, source aliases and segments). **Audio (originals, clips, waveforms) is not uploaded to the repository** (`tools/work/` is local-only; do not commit it).

## Project decision (2026-12, owner's decision)
- This project is **released as open source** and is **not used for sale or commercial purposes**.
- YouTube interior videos are **downloaded for analysis only** to produce derived statistics; those statistics are used to match the synthesized sound and as CI criteria (fingerprints). **Video links, titles, and channels must never be uploaded to GitHub (owner's instruction).** Instead, the links of the videos used are always kept in the local-only `tools/work/REFERENCES.local.md` and `tools/work/sources.tsv`; the repository records only aliases (such as S2000-A) and time segments.
- That this approach is acceptable is the **owner's judgment**. It is recorded here that the decision was made knowing the facts below.

## Known facts (honestly)
- **We could not confirm a legal basis for derived statistics falling outside copyright.** No legal review was obtained. This document is not legal advice.
- Downloading YouTube videos may conflict with the YouTube terms of service (local downloads for analysis convenience).
- What is stored is an irreversible summary from which the original cannot be reconstructed, and car sound (mechanical sound) differs in nature from creative works such as music; these are cited as grounds, but they are not legally conclusive either.
- Korea's TDM (text and data mining) exemption was found to be at the legislative-discussion stage (subject to change; needs re-checking).

## Rules to follow
1. Do not upload audio (`tools/work/` and `*.wav` must not be committed).
2. Fingerprints contain only irreversible summaries and source aliases (no URLs). Low-resolution (per-order) statistics only.
3. Where possible, average over several videos per car to move away from any specific recording (currently 1–2 — an improvement task).
4. If a rights holder requests it, delete the corresponding fingerprint and source.
5. Before any commercial use, sale, or paid app-store listing, **legal review must be obtained first**.
6. Use papers and open source for **ideas only**. The PTR paper (arXiv 2603.09391) is CC BY-NC-SA and the license of SpudzzDev/en is unverified, so do not copy code.
