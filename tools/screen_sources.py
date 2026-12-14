"""Screen downloaded mono wavs for clean engine pitch lines.
Usage: /usr/local/bin/python3 tools/screen_sources.py DIR   (run from an empty cwd; numpy required)
Prints per file: tonal% (share of 4096-FFT frames whose strongest 60-1500 Hz peak is >20 dB over a running median),
median prominence, hi/lo (4k+ vs 60-1500 Hz energy, dB; very high = hiss/wind), sweep (p90/p10 of the peak frequency).
"""
import wave,glob,os,numpy as np,sys
res=[]
for p in glob.glob(sys.argv[1]+'/*.wav'):
    try:
        w=wave.open(p); sr=w.getframerate(); x=np.frombuffer(w.readframes(w.getnframes()),dtype=np.int16).astype(float)/32768
    except Exception: continue
    n=4096; win=np.hanning(n); f=np.fft.rfftfreq(n,1/sr); m=(f>=60)&(f<=1500); hi=f>=4000
    pr=[];pf=[];hr=[]
    for i in range(0,len(x)-n,4096):
        s=np.abs(np.fft.rfft(x[i:i+n]*win))**2
        if s.sum()<1e-5: continue
        l=10*np.log10(s[m]+1e-12); k=41
        base=np.array([np.median(l[max(0,j-k):j+k]) for j in range(len(l))]); d=l-base
        pr.append(d.max()); pf.append(f[m][d.argmax()]); hr.append(10*np.log10(s[hi].sum()/s[m].sum()+1e-12))
    if len(pr)<30: continue
    pr=np.array(pr);pf=np.array(pf);hr=np.array(hr)
    good=(pr>20)
    sweep=np.percentile(pf[good],90)/max(1,np.percentile(pf[good],10)) if good.sum()>10 else 0
    res.append((os.path.basename(p)[:-4],100*good.mean(),np.median(pr),np.median(hr),sweep))
res.sort(key=lambda r:-(r[1]-max(0,r[3]+40)*2))
for r in res[:25]: print('%s tonal%%=%.0f prom=%.1f hi/lo=%.0fdB sweep=%.1fx'%r)
print(len(res),'screened')
