"""Print a table of per-0.5s loudness (dBFS) and rpm/state from a render result (for checking start/stop scenarios). Usage: timeline.py render.json"""
import sys, json, base64
import numpy as np
d = json.load(open(sys.argv[1])); r = d['rate']
x = np.frombuffer(base64.b64decode(d['pcm16']), dtype='<i2') / 32768.0
log = d['log']
print(f'peak {20*np.log10(np.abs(x).max()+1e-9):.1f}dBFS')
print(' time  | segment RMS dBFS | rpm   | state')
for k in range(int(len(x) / r / 0.5)):
    seg = x[int(k*0.5*r):int((k+1)*0.5*r)]
    t = k*0.5 + 0.25
    e = min(log, key=lambda l: abs(l[0]-t))
    print(f'{k*0.5:5.1f}s | {20*np.log10(np.sqrt(np.mean(seg**2))+1e-9):7.1f}      | {e[1]:6.0f} | {e[3]}')
