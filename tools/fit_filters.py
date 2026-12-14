"""Approximate the H(f) saved by resonance.py with 3 Web Audio biquads (lowshelf+peaking+highshelf). Usage: fit_filters.py work/H_<name>.npy [ref_rpm=8000]
 Output: filter values for the app, and the H correction order k receives at the reference rpm (subtract from the app's ORDER_DB to keep the existing 7000~8800rpm correction)."""
import sys, numpy as np
from scipy.signal import freqz
from scipy.optimize import least_squares
f, H, n = np.load(sys.argv[1]); REF = float(sys.argv[2]) if len(sys.argv) > 2 else 8000
m = n > 30; f, H, n = f[m], H[m], n[m]; w = np.sqrt(n / n.max()); SR = 44100
def rbj(t, f0, Q, g):
    A = 10 ** (g / 40); w0 = 2 * np.pi * f0 / SR; al = np.sin(w0) / (2 * Q); c = np.cos(w0)
    if t == 'peak': b = [1 + al * A, -2 * c, 1 - al * A]; a = [1 + al / A, -2 * c, 1 - al / A]
    else:
        s = 1 if t == 'hs' else -1; q = 2 * np.sqrt(A) * al
        b = [A * ((A + 1) + s * (A - 1) * c + q), -2 * s * A * ((A - 1) + s * (A + 1) * c), A * ((A + 1) + s * (A - 1) * c - q)]
        a = [(A + 1) - s * (A - 1) * c + q, 2 * s * ((A - 1) - s * (A + 1) * c), (A + 1) - s * (A - 1) * c - q]
    return np.array(b) / a[0], np.array(a) / a[0]
def resp(p, fr):
    tot = np.zeros(len(fr))
    for t, (f0, Q, g) in zip(('ls', 'peak', 'hs'), p.reshape(3, 3)):
        b, a = rbj(t, f0, Q, g); _, h = freqz(b, a, fr, fs=SR); tot += 20 * np.log10(np.abs(h))
    return tot
p0 = np.array([200, .7, 0, 900, .6, 5, 2000, .7, -6.])
lo = [60, .3, -15, 300, .3, -15, 800, .3, -25]; hi = [600, 2, 15, 2500, 3, 15, 5000, 2, 5]
r = least_squares(lambda p: w * (resp(p, f) + (0 if False else 0) - (H - np.average(H, weights=n)) - 0), p0, bounds=(lo, hi))
# The mean offset is meaningless (overall level is handled separately) -> optimize including the offset
def cost(p): R = resp(p, f); off = np.average(H - R, weights=n); return w * (R + off - H)
r = least_squares(cost, r.x, bounds=(lo, hi)); p = r.x.reshape(3, 3)
R = resp(r.x, f); off = np.average(H - R, weights=n)
print('Filters (type, freq Hz, Q, gain dB):')
for t, q in zip(('lowshelf', 'peaking', 'highshelf'), p): print(f'  {t:9s} {q[0]:7.0f} {q[1]:5.2f} {q[2]:+6.1f}')
print(f'fit error RMS {np.sqrt(np.average((R + off - H) ** 2, weights=n)):.1f} dB (std of H itself {np.sqrt(np.average((H-np.average(H,weights=n))**2, weights=n)):.1f} dB)')
print('H_fit(f)  dB (measured H / fit):')
for fi, hi_, ri in zip(f, H, R + off): print(f'  {fi:6.0f}Hz {hi_:+5.1f} {ri:+5.1f}')
ks = np.arange(1, 37); fk = ks * REF / 60; Rk = resp(r.x, np.minimum(fk, 20000))
print(f'\nPer-order filter response (dB) at reference {REF:.0f}rpm - subtract from ORDER_DB to keep the existing correction:')
print([round(float(x), 1) for x in Rk])
np.save('work/fit_params.npy', r.x)
