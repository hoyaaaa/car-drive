"""기준 영상(실제 차) vs 앱 렌더링 소리 비교. 사용: analyze.py REF.wav T0 T1 RENDER_DOM.html LABEL
 - 피치 궤적(rpm), 변속 rpm, 엔진 차수별 세기(dB), 차수 사이 잡음 수준을 같은 방법으로 측정해 표로 비교한다."""
import sys, os, re, json, base64
import numpy as np
from scipy.io import wavfile
from scipy.signal import stft, spectrogram

ref_path, T0, T1, dom_path, label = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), sys.argv[4], sys.argv[5]
NMAX = 24
CYL = int(os.environ.get('CYL', 4)); FIREDIV = 120 // CYL; ORD0 = int(os.environ.get('ORD0', CYL // 2 - 1))  # 점화주파수 = rpm/FIREDIV Hz (4기통 30, 6기통 20). ORD0 = 0dB 기준 차수 인덱스(4기통 2차=1, 6기통 3차=2)
BINS = [tuple(map(int, b.split('-'))) for b in os.environ.get('BINS', '6500-7600,7600-8800').split(',')]  # 비교할 rpm 칸 (환경변수 BINS=3500-4500,4500-5500 로 변경)
SLEW = float(os.environ.get('SLEW', 250))  # 0.8초 사이 rpm 이 이만큼 넘게 변하면 그 프레임은 제외 (가속 중 소리 번짐 방지)

def load_wav(p):
    sr, x = wavfile.read(p); return sr, x.astype(float) / (32768 if x.dtype == np.int16 else 1)

def track(x, sr, t0, t1):
    """연속성 제약 Viterbi로 점화주파수(rpm/FIREDIV Hz) 궤적 추적"""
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
    """rpm 낙하 이벤트: (직전 피크 rpm, 이후 0.8초 내 최저 rpm)"""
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
    amps, half = [], []
    for i, tt in enumerate(t):
        if not (t0 <= tt <= t1): continue
        r = np.interp(tt, tp, rp)
        if abs(np.interp(tt + .4, tp, rp) - np.interp(tt - .4, tp, rp)) > SLEW or not (lo <= r < hi): continue
        f1 = r / 60
        def at(fk, w): mm = (f > fk * (1 - w)) & (f < fk * (1 + w)); return A[mm, i].max() if mm.any() and fk < sr * .45 else 1e-9
        amps.append([at(k * f1, .03) for k in range(1, NMAX + 1)])
        half.append([at((k + .5) * f1, .015) for k in range(1, 9)])
    if not amps: return None
    a = np.median(np.array(amps), 0); h = np.median(np.array(half), 0)
    return len(amps), 20 * np.log10(a / a[ORD0]), 20 * np.log10(h / a[ORD0])  # 점화 차수 기준 dB

# --- 기준 영상 ---
sr, x = load_wav(ref_path)
tr, rr = track(x, sr, T0, T1)
ref_sh = shifts(tr, rr)
# --- 앱 렌더링 ---
d = json.load(open(dom_path, encoding='utf8'))
if 'error' in d: sys.exit('렌더링 실패: ' + d['error'])
sa = d['rate']; xa = np.frombuffer(base64.b64decode(d['pcm16']), '<i2').astype(float) / 32768
lg = np.array([l[:3] for l in d['log']], dtype=float); ta, ra = lg[:, 0], lg[:, 1]
# 파이프라인 검증: 같은 추적기가 앱 소리에서 앱 rpm을 되찾는가 (풀가속 구간)
tt, rt = track(xa, sa, 2, 11)
err = np.sqrt(np.mean((rt - np.interp(tt, ta, ra)) ** 2))
app_sh = shifts(ta, ra)
print(f'\n===== [{label}] 기준영상 {T0:.0f}~{T1:.0f}s  vs  앱 =====')
print(f'(출력 레벨) 앱 피크 {20*np.log10(np.abs(xa).max()+1e-9):.1f}dBFS, RMS {20*np.log10(np.sqrt(np.mean(xa**2))+1e-9):.1f}dBFS  (피크가 -1dBFS 근처면 클리핑 위험)')
print(f'(검증) 추적기가 앱 소리에서 되찾은 rpm 오차 RMS: {err:.0f} rpm  ← 크면 아래 차수 비교도 믿을 수 없음')
print(f'변속 (직전 rpm → 직후 최저 rpm)\n  영상: {ref_sh}\n  앱  : {app_sh}')
for lo, hi in BINS:
    R = orders(x, sr, tr, rr, T0, T1, lo, hi); Aa = orders(xa, sa, ta, ra, 0, 99, lo, hi)
    print(f'\n[{lo}-{hi}rpm] 프레임 영상 {R[0] if R else 0} / 앱 {Aa[0] if Aa else 0}')
    if not (R and Aa): print('  (한쪽에 해당 rpm 구간 데이터 없음)'); continue
    print('  차수 |' + ''.join(f'{k:>6}' for k in range(1, 13)))
    print('  영상 |' + ''.join(f'{v:6.0f}' for v in R[1][:12]))
    print('  앱   |' + ''.join(f'{v:6.0f}' for v in Aa[1][:12]))
    dif = Aa[1][:12] - R[1][:12]
    print('  차이 |' + ''.join(f'{v:+6.0f}' for v in dif) + '   (앱-영상 dB, ±6 넘으면 눈에 띄게 다름)')
    print(f'  고차(13~24) 평균: 영상 {R[1][12:].mean():.0f}dB / 앱 {Aa[1][12:].mean():.0f}dB')
    print('  잡음 차수 |' + ''.join(f'{k+.5:>6}' for k in range(1, 9)))
    print('  영상      |' + ''.join(f'{v:6.0f}' for v in R[2]))
    print('  앱        |' + ''.join(f'{v:6.0f}' for v in Aa[2]))
    print(f'  차수 사이 잡음(2차 대비): 영상 {R[2].mean():.0f}dB / 앱 {Aa[2].mean():.0f}dB  ← 앱이 훨씬 낮으면 "너무 깨끗한" 소리')
