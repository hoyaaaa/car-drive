"""Shared analysis functions (analyze.py / realism.py). For env vars CYL, ORD0, BINS, SLEW see analyze.py."""
import os, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram
NMAX = 24
CYL = int(os.environ.get('CYL', 4)); FIREDIV = 120 // CYL; ORD0 = int(os.environ.get('ORD0', CYL // 2 - 1))  # firing frequency = rpm/FIREDIV Hz (4-cyl 30, 6-cyl 20). ORD0 = index of the 0dB reference order (4-cyl 2nd=1, 6-cyl 3rd=2)
BINS = [tuple(map(int, b.split('-'))) for b in os.environ.get('BINS', '6500-7600,7600-8800').split(',')]  # rpm bins to compare (override with env BINS=3500-4500,4500-5500)
SLEW = float(os.environ.get('SLEW', 250))  # frames where rpm changes by more than this within 0.8 s are excluded (avoids smearing during acceleration)

def load_wav(p):
    sr, x = wavfile.read(p); return sr, x.astype(float) / (32768 if x.dtype == np.int16 else 1)

def track(x, sr, t0, t1):
    """Track the firing-frequency (rpm/FIREDIV Hz) trajectory with a continuity-constrained Viterbi"""
    x = x[int(t0 * sr):int(t1 * sr)]
    f, t, S = spectrogram(x, sr, nperseg=int(sr * .25), noverlap=int(sr * .25 * .8), nfft=sr * 2)
    m = (f >= 40) & (f <= 9900 / FIREDIV); fb = f[m]; P = np.log10(S[m] + 1e-12)
    n = P.shape[1]; cost = np.full(P.shape, -1e9); bp = np.zeros(P.shape, int); cost[:, 0] = P[:, 0]
    mj = int(25 * 30 / FIREDIV / (fb[1] - fb[0]))
    for i in range(1, n):
        for k in range(len(fb)):
            lo, hi = max(0, k - mj), min(len(fb), k + mj + 1)
            j = lo + np.argmax(cost[lo:hi, i - 1]); cost[k, i] = cost[j, i - 1] + P[k, i] - .002 * abs(k - j); bp[k, i] = j
    path = [np.argmax(cost[:, -1])]
    for i in range(n - 1, 0, -1): path.append(bp[path[-1], i])
    return t + t0, fb[path[::-1]] * FIREDIV

def shifts(t, r):
    """rpm drop events: (previous peak rpm, lowest rpm within the next 0.8 s)"""
    out = []; i = 0; dt = np.median(np.diff(t)); w = int(.8 / dt)
    r = np.convolve(r, np.ones(3) / 3, 'same')
    while i < len(r) - w:
        seg = r[i:i + w]
        if r[i] - seg.min() >= 700 and r[i] == r[max(0, i - 6):i + 1].max():
            out.append((round(r[i]), round(seg.min()))); i += w
        else: i += 1
    return out

def orders(x, sr, tp, rp, t0, t1, lo, hi):
    f, t, Z = stft(x, sr, nperseg=int(sr * .5), noverlap=int(sr * .4), nfft=sr * 2); A = np.abs(Z)
    amps, half, sub, dom = [], [], [], []
    for i, tt in enumerate(t):
        if not (t0 <= tt <= t1): continue
        r = np.interp(tt, tp, rp)
        if abs(np.interp(tt + .4, tp, rp) - np.interp(tt - .4, tp, rp)) > SLEW or not (lo <= r < hi): continue
        f1 = r / 60
        def at(fk, w): mm = (f > fk * (1 - w)) & (f < fk * (1 + w)); return A[mm, i].max() if mm.any() and fk < sr * .45 else 1e-9
        amps.append([at(k * f1, .03) for k in range(1, NMAX + 1)])
        half.append([at((k + .5) * f1, .015) for k in range(1, 9)])
        sub.append(at(.5 * f1, .03)); dom.append(amps[-1][ORD0])
    if not amps: return None
    a = np.median(np.array(amps), 0); h = np.median(np.array(half), 0)
    # extra: 0.5th-order (rpm/120Hz) level, frame-to-frame variation of the dominant order (dB std, detrended) = proxy for jitter/amplitude modulation/roughness
    d = 20 * np.log10(np.array(dom) + 1e-9); k = max(3, len(d) // 6) | 1
    flux = float(np.std(d - np.convolve(np.pad(d, k // 2, mode='edge'), np.ones(k) / k, 'valid'))) if len(d) >= 6 else float('nan')
    extra = {'sub05': float(20 * np.log10(np.median(sub) / a[ORD0])), 'flux': flux}
    return len(amps), 20 * np.log10(a / a[ORD0]), 20 * np.log10(h / a[ORD0]), extra  # dB relative to the firing order

