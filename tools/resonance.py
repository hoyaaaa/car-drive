"""고정 공명(배기·실내) 측정. 사용: resonance.py REF.wav T0 T1 [MIN_RPM]
 rpm 이 변하면 차수 k 의 소리는 절대주파수 f=k*rpm/60 위를 훑고 지나간다.
 L[프레임,k](dB) = S[k](차수 고유 세기) + H(f)(주파수 고정 공명) 으로 나눠 교대 최소제곱으로 푼다.
 → H(f) 는 rpm 과 무관하게 항상 같은 주파수에서 소리를 키우는 '차체/배기 공명', S[k] 는 엔진 자체의 차수 구성."""
import sys, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram
src = open(__file__.replace('resonance.py', 'analyze.py'), encoding='utf8').read()
import os
CYL = int(os.environ.get('CYL', 4)); ORD0 = int(os.environ.get('ORD0', CYL // 2 - 1))
ns = {'np': np, 'spectrogram': spectrogram, 'FIREDIV': 120 // CYL}
exec(src[src.index('def track'):src.index('def shifts')], ns)
ref, T0, T1 = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]); MINR = float(sys.argv[4]) if len(sys.argv) > 4 else 3000
sr, x = wavfile.read(ref); x = x.astype(float) / 32768
tp, rp = ns['track'](x, sr, T0, T1)
f, t, Z = stft(x, sr, nperseg=int(sr * .15), noverlap=int(sr * .12), nfft=sr * 2); A = np.abs(Z)
K = 24; BW = 100; NB = int(4000 / BW)
rows = []  # (k, bin, dB)
fr = []
for i, tt in enumerate(t):
    if not (T0 + .3 <= tt <= T1 - .3): continue
    r = np.interp(tt, tp, rp)
    if r < MINR or abs(np.interp(tt + .3, tp, rp) - np.interp(tt - .3, tp, rp)) > 900: continue
    f1 = r / 60; v = []
    for k in range(1, K + 1):
        fk = k * f1
        if fk >= 4000: v.append(np.nan); continue
        m = (f > fk * .97) & (f < fk * 1.03); v.append(20 * np.log10(A[m, i].max() + 1e-9))
    fr.append((f1, v))
L = np.array([v for _, v in fr]); F1 = np.array([a for a, _ in fr])
print(f'프레임 {len(L)}개, rpm {F1.min()*60:.0f}~{F1.max()*60:.0f}')
Bn = np.minimum((np.arange(1, K + 1)[None, :] * F1[:, None] / BW).astype(int), NB - 1)
S = np.zeros(K); H = np.zeros(NB); ok = ~np.isnan(L)
for _ in range(40):
    for k in range(K):
        m = ok[:, k]; S[k] = np.mean(L[m, k] - H[Bn[m, k]]) if m.any() else 0
    num = np.zeros(NB); cnt = np.zeros(NB)
    for k in range(K):
        m = ok[:, k]; np.add.at(num, Bn[m, k], L[m, k] - S[k]); np.add.at(cnt, Bn[m, k], 1)
    H = np.where(cnt > 2, num / np.maximum(cnt, 1), np.nan)
    H = np.where(np.isnan(H), 0, H - np.nanmean(H))
res = L - S[None, :] - H[Bn]; res[~ok] = np.nan   # 오프셋 이동 전에 잔차 계산
S -= S[ORD0]
print(f'차수 세기 S[k] ({ORD0+1}차=0dB 기준):', ' '.join(f'{k+1}:{s:.0f}' for k, s in enumerate(S)))
print('고정 공명 H(f) (100Hz 칸, 평균 0dB 기준, + 이면 그 주파수가 강조됨):')
for b in range(NB):
    if cnt[b] > 2: print(f'  {b*BW:4d}-{(b+1)*BW:4d}Hz {H[b]:+5.1f} ' + ('#' * int(max(0, H[b] + 8)) ) + f'  (n={int(cnt[b])})')
print(f'적합 잔차 RMS {np.sqrt(np.nanmean(res**2)):.1f} dB (원래 분산 {np.sqrt(np.nanvar(L - S[None,:])):.1f} dB 중 공명 H 가 설명한 만큼 줄어듦)')
np.save(sys.argv[0].replace('resonance.py', 'work/H_' + ref.split('/')[-1][:-4] + '.npy'), np.vstack([np.arange(NB) * BW + BW / 2, H, cnt]))
