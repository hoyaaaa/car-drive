"""Compare reference video (real car) vs app-rendered sound. Usage: analyze.py REF.wav T0 T1 RENDER_DOM.html LABEL
 - Measures pitch track (rpm), shift rpm, per-engine-order level (dB), and between-order noise level the same way for both and compares them in a table."""
import sys, os, re, json, base64
import numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram

ref_path, T0, T1, dom_path, label = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), sys.argv[4], sys.argv[5]
from dsp import *

# --- reference video ---
sr, x = load_wav(ref_path)
tr, rr = track(x, sr, T0, T1)
ref_sh = shifts(tr, rr)
# --- app render ---
d = json.load(open(dom_path, encoding='utf8'))
if 'error' in d: sys.exit('Render failed: ' + d['error'])
sa = d['rate']; xa = np.frombuffer(base64.b64decode(d['pcm16']), '<i2').astype(float) / 32768
lg = np.array([l[:3] for l in d['log']], dtype=float); ta, ra = lg[:, 0], lg[:, 1]
# Pipeline check: does the same tracker recover the app's rpm from the app sound? (full-throttle section)
tt, rt = track(xa, sa, 2, 11)
err = np.sqrt(np.mean((rt - np.interp(tt, ta, ra)) ** 2))
app_sh = shifts(ta, ra)
print(f'\n===== [{label}] reference {T0:.0f}~{T1:.0f}s  vs  app =====')
print(f'(output level) app peak {20*np.log10(np.abs(xa).max()+1e-9):.1f}dBFS, RMS {20*np.log10(np.sqrt(np.mean(xa**2))+1e-9):.1f}dBFS  (peak near -1dBFS risks clipping)')
print(f'(check) rpm error RMS of tracker recovering app rpm from app sound: {err:.0f} rpm  <- if large, the order comparison below is also unreliable')
print(f'Shifts (rpm before -> lowest rpm after)\n  ref: {ref_sh}\n  app: {app_sh}')
for lo, hi in BINS:
    R = orders(x, sr, tr, rr, T0, T1, lo, hi); Aa = orders(xa, sa, ta, ra, 0, 99, lo, hi)
    print(f'\n[{lo}-{hi}rpm] frames ref {R[0] if R else 0} / app {Aa[0] if Aa else 0}')
    if not (R and Aa): print('  (no data in this rpm range on one side)'); continue
    print('  order |' + ''.join(f'{k:>6}' for k in range(1, 13)))
    print('  ref   |' + ''.join(f'{v:6.0f}' for v in R[1][:12]))
    print('  app   |' + ''.join(f'{v:6.0f}' for v in Aa[1][:12]))
    dif = Aa[1][:12] - R[1][:12]
    print('  diff  |' + ''.join(f'{v:+6.0f}' for v in dif) + '   (app-ref dB; beyond ±6 is clearly audible)')
    print(f'  high orders (13~24) mean: ref {R[1][12:].mean():.0f}dB / app {Aa[1][12:].mean():.0f}dB')
    print('  noise order |' + ''.join(f'{k+.5:>6}' for k in range(1, 9)))
    print('  ref         |' + ''.join(f'{v:6.0f}' for v in R[2]))
    print('  app         |' + ''.join(f'{v:6.0f}' for v in Aa[2]))
    print(f'  between-order noise (vs 2nd order): ref {R[2].mean():.0f}dB / app {Aa[2].mean():.0f}dB  <- if app is much lower, the sound is "too clean"')
