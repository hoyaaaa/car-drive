"""Diagnostic: why does the synth sound like a laser? Compare REAL vs APP on
  1) rpm dynamics: |d rpm/dt| distribution and rpm micro-hunting (std of detrended rpm)
  2) order peak width: fraction of order-k energy lying outside the +-0.4% core (0 = pure sine, higher = smeared like a real engine)
Usage: laser_diag.py REF.wav T0 T1 render.json [CYL]"""
import sys, os, json, base64, numpy as np
os.environ['CYL'] = sys.argv[5] if len(sys.argv) > 5 else '4'
import dsp
from scipy.signal import stft
sr, x = dsp.load_wav(sys.argv[1]); t0, t1 = float(sys.argv[2]), float(sys.argv[3])
tr, rr = dsp.track(x, sr, t0, t1)
d = json.load(open(sys.argv[4])); sa = d['rate']; xa = np.frombuffer(base64.b64decode(d['pcm16']), '<i2').astype(float) / 32768
lg = np.array([l[:3] for l in d['log']], float); ta, ra = lg[:, 0], lg[:, 1]

def dyn(t, r, name):
    tt = np.arange(t[0], t[-1], .1); rr_ = np.interp(tt, t, r)
    v = np.abs(np.diff(rr_)) / .1; k = 9
    det = rr_ - np.convolve(np.pad(rr_, k // 2, mode='edge'), np.ones(k) / k, 'valid')
    print(f'{name:5s} rpm slew rpm/s  median {np.median(v):7.0f}  p90 {np.percentile(v, 90):7.0f}  p99 {np.percentile(v, 99):7.0f} | micro-hunting std {det.std():6.1f} rpm ({100 * det.std() / rr_.mean():.2f}%)')

def width(xx, s, t, r, lo, hi, name):
    f, tf, Z = stft(xx, s, nperseg=int(s * .5), noverlap=int(s * .4), nfft=s * 2); A = np.abs(Z) ** 2
    res = {k: [] for k in (2, 4, 6, 8)}
    for i, tt in enumerate(tf):
        rp = np.interp(tt, t, r)
        if not (lo <= rp < hi) or abs(np.interp(tt + .4, t, r) - np.interp(tt - .4, t, r)) > 250: continue
        f1 = rp / 60
        for k in res:
            fk = k * f1
            if fk > s * .4: continue
            core = (f > fk * .996) & (f < fk * 1.004); wide = (f > fk * .93) & (f < fk * 1.07)
            # take the strongest local peak first (tracker offset tolerance +-2%)
            m = (f > fk * .98) & (f < fk * 1.02); fp = f[m][np.argmax(A[m, i])]
            core = (f > fp * .996) & (f < fp * 1.004); wide = (f > fp * .93) & (f < fp * 1.07)
            res[k].append(1 - A[core, i].sum() / A[wide, i].sum())
    print(f'{name:5s} off-core energy (higher = smeared/real) ' + '  '.join(f'order{k}: {np.median(v):.2f}' if v else f'order{k}: n/a' for k, v in res.items()) + f'  (frames {len(res[2])})')

lo, hi = 6500, 7600
dyn(tr, rr, 'real'); dyn(ta, ra, 'app')
width(x[int(t0 * sr):int(t1 * sr)], sr, tr - t0, rr, lo, hi, 'real'); width(xa, sa, ta, ra, lo, hi, 'app')

def flux_by_order(xx, s, t, r, lo, hi, name):
    """Detrended frame-to-frame std (dB) of each order's level: how much each harmonic 'breathes' independently"""
    f, tf, Z = stft(xx, s, nperseg=int(s * .5), noverlap=int(s * .4), nfft=s * 2); A = np.abs(Z)
    ks = (1, 2, 4, 8, 12); L = {k: [] for k in ks}
    for i, tt in enumerate(tf):
        rp = np.interp(tt, t, r)
        if not (lo <= rp < hi) or abs(np.interp(tt + .4, t, r) - np.interp(tt - .4, t, r)) > 250: continue
        for k in ks:
            fk = k * rp / 60
            if fk > s * .4: L[k].append(np.nan); continue
            m = (f > fk * .97) & (f < fk * 1.03); L[k].append(20 * np.log10(A[m, i].max() + 1e-9))
    out = []
    for k in ks:
        d = np.array(L[k]); d = d[~np.isnan(d)]
        if len(d) < 8: out.append(f'order{k}: n/a'); continue
        w = max(3, len(d) // 6) | 1; out.append(f'order{k}: {np.std(d - np.convolve(np.pad(d, w // 2, mode="edge"), np.ones(w) / w, "valid")):.2f}')
    print(f'{name:5s} level fluctuation dB (std)  ' + '  '.join(out))
flux_by_order(x[int(t0 * sr):int(t1 * sr)], sr, tr - t0, rr, lo, hi, 'real'); flux_by_order(xa, sa, ta, ra, lo, hi, 'app')
