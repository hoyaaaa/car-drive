"""Set A-weighted loudness of loops to a smooth curve that rises 1.5 dB per 1000 rpm (anchored at the quietest-vs-rpm fit).
usage: loudness_loops.py audio/s2000 rpm0 rpm1 ...   (one rpm per loop; run after mkloops/lowpass_loops; re-run mkorders afterwards)"""
import sys, glob, wave, numpy as np
def aw(f):
    f2 = np.maximum(f, 1.0) ** 2
    ra = 12194 ** 2 * f2 ** 2 / ((f2 + 20.6 ** 2) * np.sqrt((f2 + 107.7 ** 2) * (f2 + 737.9 ** 2)) * (f2 + 12194 ** 2))
    return ra
files = sorted(glob.glob(sys.argv[1] + '/loop*.wav'), key=lambda p: int(p.split('loop')[-1][:-4]))
data = []
for p in files:
    w = wave.open(p); par = w.getparams(); x = np.frombuffer(w.readframes(w.getnframes()), '<i2').astype(float) / 32768; w.close()
    X = np.fft.rfft(x); f = np.fft.rfftfreq(len(x), 1 / par.framerate)
    lev = 10 * np.log10((abs(X * aw(f)) ** 2).sum() / len(x) ** 2 + 1e-20)
    data.append((p, par, x, lev))
rpm = [float(a) for a in sys.argv[2:]]
base = min(d[3] - 1.5 * (r - rpm[0]) / 1000 for d, r in zip(data, rpm))  # no loop gets louder than it is now
for (p, par, x, lev), r in zip(data, rpm):
    tgt = base + 1.5 * (r - rpm[0]) / 1000
    y = np.clip(x * 10 ** ((tgt - lev) / 20), -1, 1)
    w = wave.open(p, 'wb'); w.setparams(par); w.writeframes((y * 32767).astype('<i2').tobytes()); w.close()
    print(p.split('/')[-1], 'A-level %.1f -> %.1f dB (gain %.1f dB)' % (lev, tgt, tgt - lev))
