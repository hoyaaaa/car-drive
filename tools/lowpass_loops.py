#!/usr/bin/env python3
"""Zero FFT bins in selected loops: loopN:cutoffHz removes everything above, loopN:loHz-hiHz removes that band
(removes a fixed whistle that is not an engine order).
usage: lowpass_loops.py audio/s2000 loopN:cutoffHz loopM:2000-2100 ...   (run after mkloops; re-run mkorders afterwards)"""
import sys, wave
import numpy as np
d = sys.argv[1]
for a in sys.argv[2:]:
    name, hz = a.split(':'); p = f'{d}/{name}.wav'
    w = wave.open(p); par = w.getparams(); x = np.frombuffer(w.readframes(w.getnframes()), '<i2').astype(float); w.close()
    X = np.fft.rfft(x); f = np.fft.rfftfreq(len(x), 1 / par.framerate)
    if '-' in hz: lo, hi = map(float, hz.split('-')); X[(f >= lo) & (f <= hi)] = 0
    else: X[f > float(hz)] = 0
    y = np.clip(np.fft.irfft(X, len(x)), -32768, 32767).astype('<i2')
    o = wave.open(p, 'wb'); o.setparams(par); o.writeframes(y.tobytes()); o.close()
