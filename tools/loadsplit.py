"""Measure per-order levels in the same rpm bin from the reference video, split by load state (accel/cruise/decel).
Usage: loadsplit.py REF.wav|render_*.json T0 T1 [rpm bins e.g. 3000-4500,4500-6000,6000-7500]
 - accel: frames where rpm rises faster than +300rpm/s / decel: falls faster than -300rpm/s / cruise: |change| < 120rpm/s
 - Values are the median dB relative to the 2nd (firing) order, plus the median absolute level (dB) relative to the whole-range mean"""
import sys, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram
ref, T0, T1 = sys.argv[1], float(sys.argv[2]), float(sys.argv[3])
BINS = [tuple(map(int, b.split('-'))) for b in (sys.argv[4] if len(sys.argv) > 4 else '3000-4500,4500-6000,6000-7500').split(',')]
NMAX = 24
if ref.endswith('.json'):  # app render result (render_*.json from tools/compare.sh): measure the app sound the same way
    import json, base64
    d = json.load(open(ref, encoding='utf8')); sr = d['rate']; x = np.frombuffer(base64.b64decode(d['pcm16']), '<i2').astype(float) / 32768
else:
    sr, x = wavfile.read(ref); x = x.astype(float) / (32768 if x.dtype == np.int16 else 1)
def track(x, sr, t0, t1):
    x = x[int(t0 * sr):int(t1 * sr)]
    f, t, S = spectrogram(x, sr, nperseg=int(sr * .25), noverlap=int(sr * .25 * .8), nfft=sr * 2)
    m = (f >= 40) & (f <= 330); fb = f[m]; P = np.log10(S[m] + 1e-12)
    n = P.shape[1]; cost = np.full(P.shape, -1e9); bp = np.zeros(P.shape, int); cost[:, 0] = P[:, 0]
    mj = int(25 / (fb[1] - fb[0]))
    for i in range(1, n):
        for k in range(len(fb)):
            lo, hi = max(0, k - mj), min(len(fb), k + mj + 1)
            j = lo + np.argmax(cost[lo:hi, i - 1]); cost[k, i] = cost[j, i - 1] + P[k, i] - .002 * abs(k - j); bp[k, i] = j
    path = [np.argmax(cost[:, -1])]
    for i in range(n - 1, 0, -1): path.append(bp[path[-1], i])
    return t + t0, fb[path[::-1]] * 30
tp, rp = track(x, sr, T0, T1)
f, t, Z = stft(x, sr, nperseg=int(sr * .5), noverlap=int(sr * .4), nfft=sr * 2); A = np.abs(Z)
rows = {c: {b: [] for b in BINS} for c in ('accel', 'cruise', 'decel')}
for i, tt in enumerate(t):
    if not (T0 + .5 <= tt <= T1 - .5): continue
    r = np.interp(tt, tp, rp); sl = (np.interp(tt + .4, tp, rp) - np.interp(tt - .4, tp, rp)) / .8
    c = 'accel' if sl > 300 else 'decel' if sl < -300 else 'cruise' if abs(sl) < 120 else None
    if not c: continue
    for b in BINS:
        if b[0] <= r < b[1]:
            f1 = r / 60
            def at(fk, w): mm = (f > fk * (1 - w)) & (f < fk * (1 + w)); return A[mm, i].max() if mm.any() and fk < sr * .45 else 1e-9
            rows[c][b].append([at(k * f1, .03 + (.03 if c != 'cruise' else 0)) for k in range(1, NMAX + 1)] + [np.sqrt(np.sum(A[(f > 40) & (f < 6000), i] ** 2))])
for b in BINS:
    print(f'\n[{b[0]}-{b[1]}rpm]  (2nd order = 0dB, orders 1~12 / 13~24 mean / overall level)')
    base = None
    for c in ('accel', 'cruise', 'decel'):
        v = rows[c][b]
        if len(v) < 8: print(f'  {c}: frames {len(v)} (too few)'); continue
        a = np.median(np.array(v), 0); lv = 20 * np.log10(a[:NMAX] / a[1])
        tot = 20 * np.log10(a[NMAX])
        if base is None: base = tot
        print(f'  {c} n={len(v):3d} |' + ''.join(f'{q:5.0f}' for q in lv[:12]) + f' | 13~24: {lv[12:].mean():4.0f} | overall {tot-base:+.1f}dB')
