"""가속(rpm 상승) vs 감속(rpm 하강) 프레임의 차수별 세기·전체 레벨을 rpm 칸별로 비교. 사용: onoff.py REF.wav T0 T1
 rpm 이 오르는 중=스로틀 열림(on), 빠르게 내려가는 중=스로틀 닫힘(off)으로 본다."""
import sys, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram
src = open(__file__.replace('onoff.py', 'analyze.py'), encoding='utf8').read()
ns = {'np': np, 'spectrogram': spectrogram}; exec(src[src.index('def track'):src.index('def shifts')], ns)
ref, T0, T1 = sys.argv[1], float(sys.argv[2]), float(sys.argv[3])
sr, x = wavfile.read(ref); x = x.astype(float) / 32768
tp, rp = ns['track'](x, sr, T0, T1)
f, t, Z = stft(x, sr, nperseg=int(sr * .15), noverlap=int(sr * .12), nfft=sr * 2); A = np.abs(Z)
rows = {'on': {}, 'off': {}}
for i, tt in enumerate(t):
    if not (T0 + .3 <= tt <= T1 - .3): continue
    r = np.interp(tt, tp, rp); slope = (np.interp(tt + .3, tp, rp) - np.interp(tt - .3, tp, rp)) / .6
    if slope > 400: kind = 'on'
    elif slope < -400: kind = 'off'
    else: continue
    f1 = r / 60; lv = []
    for k in range(1, 25):
        fk = k * f1
        if fk >= sr * .45: lv.append(np.nan); continue
        m = (f > fk * .97) & (f < fk * 1.03); lv.append(20 * np.log10(A[m, i].max() + 1e-9))
    tot = 20 * np.log10(np.sqrt(np.sum(A[:, i] ** 2)) + 1e-9)
    rows[kind].setdefault(int(r // 1000), []).append(lv + [tot])
print('rpm칸 | 종류 | 프레임 | 전체레벨dB | 2차 대비 차수 dB: 1 3 4 6 8 12 16 24 | 고차(13~24)평균')
for b in sorted(set(rows['on']) | set(rows['off'])):
    for kind in ('on', 'off'):
        a = rows[kind].get(b)
        if not a or len(a) < 6: continue
        a = np.array(a); med = np.nanmedian(a, 0); rel = med[:24] - med[1]
        print(f'{b}~{b+1}k | {kind:3s} | {len(a):4d} | {med[24]:6.1f} | ' + ' '.join(f'{rel[k-1]:4.0f}' for k in (1, 3, 4, 6, 8, 12, 16, 24)) + f' | {np.nanmean(rel[12:]):4.0f}')
