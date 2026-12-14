//! Shared analysis core (port of dsp.py). STFT/spectrogram follow scipy's defaults so results stay comparable.
use base64::{engine::general_purpose::STANDARD, Engine};
use rustfft::{num_complex::Complex, FftPlanner};
use std::f64::consts::PI;

pub const NMAX: usize = 24;

/// Analysis settings (env vars CYL, ORD0, BINS, SLEW; see README).
pub struct Cfg { pub cyl: usize, pub ord0: usize, pub slew: f64, pub bins: Vec<(f64, f64)> }
impl Cfg {
    pub fn env() -> Cfg {
        let g = |k: &str| std::env::var(k).ok();
        let cyl: usize = g("CYL").and_then(|v| v.parse().ok()).unwrap_or(4);
        Cfg {
            cyl,
            ord0: g("ORD0").and_then(|v| v.parse().ok()).unwrap_or((cyl / 2).saturating_sub(1)),
            slew: g("SLEW").and_then(|v| v.parse().ok()).unwrap_or(250.0),
            bins: parse_bins(&g("BINS").unwrap_or_else(|| "6500-7600,7600-8800".into())),
        }
    }
    /// firing frequency = rpm / firediv Hz (4-cyl 30, 6-cyl 20)
    pub fn firediv(&self) -> f64 { (120 / self.cyl) as f64 }
}
pub fn parse_bins(s: &str) -> Vec<(f64, f64)> {
    s.split(',').map(|b| { let (l, h) = b.split_once('-').expect("bin lo-hi"); (l.parse().unwrap(), h.parse().unwrap()) }).collect()
}

pub fn load_wav(p: &str) -> (usize, Vec<f64>) {
    let mut r = hound::WavReader::open(p).unwrap_or_else(|e| panic!("cannot open {p}: {e}"));
    let s = r.spec();
    let x = match s.sample_format {
        hound::SampleFormat::Float => r.samples::<f32>().map(|v| v.unwrap() as f64).collect(),
        hound::SampleFormat::Int => { let d = (1u64 << (s.bits_per_sample - 1)) as f64; r.samples::<i32>().map(|v| v.unwrap() as f64 / d).collect() }
    };
    (s.sample_rate as usize, x)
}

/// App render result posted by tools/render.html: pcm16 audio + per-tick log rows [t, rpm, _, state].
pub struct Render { pub sr: usize, pub x: Vec<f64>, pub t: Vec<f64>, pub rpm: Vec<f64>, pub state: Vec<String> }
pub fn load_render(p: &str) -> Render {
    let d: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    if let Some(e) = d.get("error") { eprintln!("Render failed: {e}"); std::process::exit(1) }
    let b = STANDARD.decode(d["pcm16"].as_str().unwrap()).unwrap();
    let x = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f64 / 32768.0).collect();
    let log = d["log"].as_array().unwrap();
    let f = |l: &serde_json::Value, i: usize| l[i].as_f64().unwrap_or(0.0);
    Render {
        sr: d["rate"].as_u64().unwrap() as usize, x,
        t: log.iter().map(|l| f(l, 0)).collect(), rpm: log.iter().map(|l| f(l, 1)).collect(),
        state: log.iter().map(|l| l.get(3).map(|s| s.as_str().map(String::from).unwrap_or(s.to_string())).unwrap_or_default()).collect(),
    }
}

pub fn db(v: f64) -> f64 { 20.0 * v.log10() }
pub fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len(); if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}
pub fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }
pub fn std(v: &[f64]) -> f64 { let m = mean(v); (v.iter().map(|a| (a - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() }
pub fn percentile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = q / 100.0 * (s.len() - 1) as f64; let i = p.floor() as usize; let fr = p - i as f64;
    if i + 1 < s.len() { s[i] + (s[i + 1] - s[i]) * fr } else { s[i] }
}
/// np.interp: clamps outside the range, xp ascending
pub fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    if x <= xp[0] { return fp[0] }
    if x >= xp[xp.len() - 1] { return fp[fp.len() - 1] }
    let i = xp.partition_point(|&v| v <= x) - 1;
    fp[i] + (fp[i + 1] - fp[i]) * (x - xp[i]) / (xp[i + 1] - xp[i])
}
/// Moving-average detrend with edge padding (window k odd): d - mean_k(d)
pub fn detrend_ma(d: &[f64], k: usize) -> Vec<f64> {
    let h = k / 2; let n = d.len();
    (0..n).map(|i| { let s: f64 = (0..k).map(|j| d[(i + j).saturating_sub(h).min(n - 1)]).sum(); d[i] - s / k as f64 }).collect()
}

fn hann(n: usize) -> Vec<f64> { (0..n).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / n as f64).cos()).collect() }
/// scipy.signal.windows.tukey(n, 0.25, sym=False)
fn tukey(n: usize, alpha: f64) -> Vec<f64> {
    let m = n + 1; let w = (alpha * (m - 1) as f64 / 2.0).floor() as usize; let d = alpha * (m - 1) as f64;
    (0..n).map(|i| {
        if i <= w { 0.5 * (1.0 + (PI * (-1.0 + 2.0 * i as f64 / d)).cos()) }
        else if i < m - w - 1 { 1.0 }
        else { 0.5 * (1.0 + (PI * (-2.0 / alpha + 1.0 + 2.0 * i as f64 / d)).cos()) }
    }).collect()
}

fn fft_frames(x: &[f64], win: &[f64], step: usize, nfft: usize, detrend: bool, mut f: impl FnMut(usize, &[Complex<f64>])) {
    let np = win.len(); if x.len() < np { return }
    let fft = FftPlanner::new().plan_fft_forward(nfft);
    let mut buf = vec![Complex::new(0.0, 0.0); nfft];
    for i in 0..(x.len() - np) / step + 1 {
        let seg = &x[i * step..i * step + np];
        let m = if detrend { mean(seg) } else { 0.0 };
        for j in 0..nfft { buf[j] = if j < np { Complex::new((seg[j] - m) * win[j], 0.0) } else { Complex::new(0.0, 0.0) } }
        fft.process(&mut buf); f(i, &buf);
    }
}

/// scipy.signal.stft defaults (hann, boundary zeros, padded, scaling 'spectrum'), nfft = 2*sr (0.5 Hz bins).
/// Calls f(frame_time_s, |Z| over bins 0..=nfft/2) per frame.
pub fn stft_each(x: &[f64], sr: usize, nperseg: usize, noverlap: usize, mut f: impl FnMut(f64, &[f64])) {
    let (nfft, step) = (sr * 2, nperseg - noverlap); let win = hann(nperseg); let ws: f64 = win.iter().sum();
    let mut xp = vec![0.0; nperseg / 2]; xp.extend_from_slice(x); xp.extend(vec![0.0; nperseg / 2]);
    let nadd = ((step - (xp.len().saturating_sub(nperseg)) % step) % step) % nperseg; xp.extend(vec![0.0; nadd]);
    let mut a = vec![0.0; nfft / 2 + 1];
    fft_frames(&xp, &win, step, nfft, false, |i, b| {
        for (j, v) in a.iter_mut().enumerate() { *v = b[j].norm() / ws }
        f((i * step) as f64 / sr as f64, &a);
    });
}

/// Peak |A| within fk*(1±w); None if fk is beyond 0.45*sr or no bin falls in the band (bin spacing 0.5 Hz)
pub fn peak(a: &[f64], sr: usize, fk: f64, w: f64) -> Option<f64> {
    if fk >= sr as f64 * 0.45 { return None }
    let (lo, hi, df) = (fk * (1.0 - w), fk * (1.0 + w), sr as f64 / (sr * 2) as f64);
    let mut best: Option<f64> = None;
    for j in ((lo / df).floor() as usize).saturating_sub(1)..a.len() {
        let fr = j as f64 * df;
        if fr <= lo { continue }
        if fr >= hi { break }
        best = Some(best.map_or(a[j], |b| b.max(a[j])));
    }
    best
}
pub fn at(a: &[f64], sr: usize, fk: f64, w: f64) -> f64 { peak(a, sr, fk, w).unwrap_or(1e-9) }

/// Track the firing-frequency (rpm/firediv Hz) trajectory with a continuity-constrained Viterbi. Returns (time, rpm).
pub fn track(c: &Cfg, x: &[f64], sr: usize, t0: f64, t1: f64) -> (Vec<f64>, Vec<f64>) {
    let x = &x[((t0 * sr as f64) as usize).min(x.len())..((t1 * sr as f64) as usize).min(x.len())];
    let (np, fd) = ((sr as f64 * 0.25) as usize, c.firediv());
    let step = np - (sr as f64 * 0.25 * 0.8) as usize; let (nfft, df): (usize, f64) = (sr * 2, 0.5);
    let (j0, j1) = ((40.0 / df).ceil() as usize, (9900.0 / fd / df).floor() as usize);
    let win = tukey(np, 0.25);
    let scale = 1.0 / (sr as f64 * win.iter().map(|w| w * w).sum::<f64>());
    let (mut p, mut t): (Vec<Vec<f64>>, Vec<f64>) = (vec![], vec![]);
    fft_frames(x, &win, step, nfft, true, |i, b| {
        p.push((j0..=j1).map(|j| (b[j].norm_sqr() * scale * 2.0 + 1e-12).log10()).collect());
        t.push((np as f64 / 2.0 + (i * step) as f64) / sr as f64 + t0);
    });
    let (n, nb) = (p.len(), j1 - j0 + 1); let mj = (25.0 * 30.0 / fd / df) as usize;
    let mut cost = p[0].clone(); let mut bp = vec![vec![0usize; nb]; n];
    for i in 1..n {
        let prev = cost.clone();
        for k in 0..nb {
            let (lo, hi) = (k.saturating_sub(mj), (k + mj + 1).min(nb));
            let mut j = lo; for q in lo..hi { if prev[q] > prev[j] { j = q } }
            cost[k] = prev[j] + p[i][k] - 0.002 * (k as f64 - j as f64).abs(); bp[i][k] = j;
        }
    }
    let mut cur = 0; for k in 0..nb { if cost[k] > cost[cur] { cur = k } }
    let mut path = vec![cur]; for i in (1..n).rev() { cur = bp[i][cur]; path.push(cur) }
    path.reverse();
    (t, path.iter().map(|&k| (j0 + k) as f64 * df * fd).collect())
}

/// rpm drop events: (previous peak rpm, lowest rpm within the next 0.8 s)
pub fn shifts(t: &[f64], r: &[f64]) -> Vec<(i64, i64)> {
    let dts: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let w = (0.8 / median(&dts)) as usize; let n = r.len();
    let r: Vec<f64> = (0..n).map(|i| (if i > 0 { r[i - 1] } else { 0.0 } + r[i] + if i + 1 < n { r[i + 1] } else { 0.0 }) / 3.0).collect();
    let (mut out, mut i) = (vec![], 0);
    while i + w < n {
        let mn = r[i..i + w].iter().cloned().fold(f64::MAX, f64::min);
        let mx = r[i.saturating_sub(6)..=i].iter().cloned().fold(f64::MIN, f64::max);
        if r[i] - mn >= 700.0 && r[i] == mx { out.push((r[i].round_ties_even() as i64, mn.round_ties_even() as i64)); i += w } else { i += 1 }
    }
    out
}

pub struct Orders { pub n: usize, pub orders: Vec<f64>, pub half: Vec<f64>, pub sub05: f64, pub flux: f64 }
/// Median per-order level (dB re firing order) over frames in t0..t1 whose rpm is in lo..hi and steady (|d rpm| < SLEW over 0.8 s)
pub fn orders(c: &Cfg, x: &[f64], sr: usize, tp: &[f64], rp: &[f64], t0: f64, t1: f64, lo: f64, hi: f64) -> Option<Orders> {
    let (mut amps, mut half, mut sub, mut dom): (Vec<Vec<f64>>, Vec<Vec<f64>>, Vec<f64>, Vec<f64>) = Default::default();
    stft_each(x, sr, (sr as f64 * 0.5) as usize, (sr as f64 * 0.4) as usize, |tt, a| {
        if !(t0 <= tt && tt <= t1) { return }
        let r = interp(tt, tp, rp);
        if (interp(tt + 0.4, tp, rp) - interp(tt - 0.4, tp, rp)).abs() > c.slew || !(lo <= r && r < hi) { return }
        let f1 = r / 60.0;
        amps.push((1..=NMAX).map(|k| at(a, sr, k as f64 * f1, 0.03)).collect());
        half.push((1..=8).map(|k| at(a, sr, (k as f64 + 0.5) * f1, 0.015)).collect());
        sub.push(at(a, sr, 0.5 * f1, 0.03)); dom.push(amps.last().unwrap()[c.ord0]);
    });
    if amps.is_empty() { return None }
    let col = |m: &Vec<Vec<f64>>, k: usize| median(&m.iter().map(|r| r[k]).collect::<Vec<_>>());
    let a: Vec<f64> = (0..NMAX).map(|k| col(&amps, k)).collect(); let h: Vec<f64> = (0..8).map(|k| col(&half, k)).collect();
    // flux: frame-to-frame variation of the dominant order (dB std, detrended) = proxy for jitter/amplitude modulation/roughness
    let d: Vec<f64> = dom.iter().map(|v| db(v + 1e-9)).collect();
    let flux = if d.len() >= 6 { std(&detrend_ma(&d, (3.max(d.len() / 6)) | 1)) } else { f64::NAN };
    Some(Orders { n: amps.len(), orders: a.iter().map(|v| db(v / a[c.ord0])).collect(), half: h.iter().map(|v| db(v / a[c.ord0])).collect(),
                  sub05: db(median(&sub) / a[c.ord0]), flux })
}
