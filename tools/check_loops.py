#!/usr/bin/env python3
"""Validate every sample loop (all engines in index.html). Exit 1 on any FAIL.
usage: python3 tools/check_loops.py [--soft car,car]   (--soft: report FAILs of those cars as WARN)
Checks per loop: file/orders/index.html/sw.js counts, clipping, seam, tick ratio, dominant peak is an engine order,
narrow non-order peaks (whistles); per engine: A-weighted loudness follows the 1.5 dB per 1000 rpm curve (tools/loudness_loops.py); across engines: curve offsets within 3 dB."""
import re, sys, json, glob, os, wave
import numpy as np
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
html = open(f'{ROOT}/index.html').read(); sw = open(f'{ROOT}/sw.js').read()
soft = set(sys.argv[sys.argv.index('--soft') + 1].split(',')) if '--soft' in sys.argv else set()
fails = 0
offsets = {}
def aw(f):
    f2 = np.maximum(f, 1.0) ** 2
    return 12194 ** 2 * f2 ** 2 / ((f2 + 20.6 ** 2) * np.sqrt((f2 + 107.7 ** 2) * (f2 + 737.9 ** 2)) * (f2 + 12194 ** 2))
for m in re.finditer(r'^  (\w+): \{.*?^  \},?$', html, re.S | re.M):
    car, blk = m.group(1), m.group(0)
    lp = re.search(r'loops: \[([\d, ]+)\]', blk); fr = re.search(r'fire: (\d+)', blk)
    if not lp or not fr: continue
    rpms = [int(v) for v in lp.group(1).split(',')]; fire = int(fr.group(1)); n = len(rpms); out = []
    def bad(msg): out.append(('FAIL' if car not in soft else 'WARN', msg))
    def note(msg): out.append(('WARN', msg))
    files = sorted(glob.glob(f'{ROOT}/audio/{car}/loop*.wav'), key=lambda p: int(re.findall(r'loop(\d+)', p)[0]))
    od = json.load(open(f'{ROOT}/audio/{car}/orders.json'))
    if len(files) != n: bad(f'{len(files)} wav files vs {n} loops in index.html')
    if len(od['rpm']) != n: bad(f"orders.json has {len(od['rpm'])} rpm vs {n}")
    elif [round(a) for a in od['rpm']] != rpms: bad('orders.json rpm differs from index.html loops')
    cnt = re.search(rf'Array\((\d+)\)\.keys\(\)\]\.map\(i => `audio/{car}/', sw)
    if not cnt or int(cnt.group(1)) != n: bad(f"sw.js Array({cnt.group(1) if cnt else '?'}) vs {n} loops")
    levels = []
    for i, p in enumerate(files[:n]):
        w = wave.open(p); ch, sb, fs = w.getnchannels(), w.getsampwidth(), w.getframerate()
        x = np.frombuffer(w.readframes(w.getnframes()), '<i2').astype(float) / 32768; w.close(); r = rpms[i]; ff = fire * r / 60
        if ch != 1 or sb != 2: bad(f'loop{i} not mono 16-bit'); continue
        rms = np.sqrt((x ** 2).mean())
        if np.isnan(x).any() or abs(x).max() > 0.99: bad(f'loop{i} NaN/clipping')
        if abs(x[-1] - x[0]) / rms > 0.3: bad(f'loop{i} seam jump {abs(x[-1]-x[0])/rms:.2f} x rms')
        X = np.fft.rfft(x); f = np.fft.rfftfreq(len(x), 1 / fs)
        h = np.fft.irfft(X * (f > 300), len(x)); wd = int(0.002 * fs); env = np.sqrt(np.convolve(h ** 2, np.ones(wd) / wd, 'same'))
        tick = env.max() / np.median(env)
        if tick > 8: bad(f'loop{i} ({r} rpm) ticks: max/median {tick:.1f} > 8')
        d = 20 * np.log10(abs(np.fft.rfft(x * np.hanning(len(x)))) + 1e-9); lo = (f > 20) & (f < 1500)
        pk = f[lo][d[lo].argmax()]; ratio = pk / ff
        if abs(ratio * 2 - round(ratio * 2)) > 0.06 or round(ratio * 2) < 1: bad(f'loop{i} ({r} rpm) dominant peak {pk:.1f} Hz is not an engine order (ratio {ratio:.2f})')
        elif round(ratio * 2) != 2: note(f'loop{i} ({r} rpm) dominant peak at {round(ratio*2)/2:g}x firing, not 1x')
        for k in range(len(f)):
            if f[k] < 2000 or f[k] > 10500: continue
            nl = (f - f[k] < -40) & (f - f[k] > -300); nr = (f - f[k] > 40) & (f - f[k] < 300)
            base = max(np.median(d[nl]), np.median(d[nr]))  # louder side, so a low-pass cutoff edge is not a "peak"
            if d[k] - base > 25 and d[k] == d[max(0, k - 20):k + 20].max():
                q = f[k] / ff
                if abs(q - round(q)) * ff > 6: bad(f'loop{i} ({r} rpm) narrow non-order peak {f[k]:.0f} Hz (+{d[k]-base:.0f} dB)')
        levels.append(10 * np.log10((abs(X * aw(f)) ** 2).sum() / len(x) ** 2 + 1e-20))
    if len(levels) == n:
        res = [l - 1.5 * r / 1000 for l, r in zip(levels, rpms)]; med = np.median(res); offsets[car] = med
        for i, v in enumerate(res):
            if abs(v - med) > 3: bad(f'loop{i} ({rpms[i]} rpm) A-weighted level {v-med:+.1f} dB off the 1.5 dB/krpm curve (run tools/loudness_loops.py)')
    print(f'{car}: {n} loops, ' + ('OK' if not [o for o in out if o[0] == 'FAIL'] else 'FAIL'))
    for t, msg in out:
        print(f'  {t} {msg}'); fails += t == 'FAIL'
if offsets:  # engines must be about equally loud at the same rpm (A-weighted curve offset), see tools/README.md
    spread = max(offsets.values()) - min(offsets.values())
    print('engine loudness offsets (dB at 0 rpm of the curve):', {k: round(float(v), 1) for k, v in offsets.items()}, f'spread {spread:.1f} dB')
    if spread > 3: print('  FAIL engine loudness spread > 3 dB (adjust with tools/loudness_loops.py base)'); fails += 1
sys.exit(1 if fails else 0)
