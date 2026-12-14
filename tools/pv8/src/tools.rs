//! Analysis subcommands: analyze, diag (laser_diag), loadsplit, onoff, resonance, fit (fit_filters), timeline.
use crate::dsp::*;
use rustfft::num_complex::Complex;
use std::collections::BTreeMap;

fn f(s: &str) -> f64 { s.parse().unwrap_or_else(|_| panic!("number expected: {s}")) }
fn wav_or_render(p: &str) -> (usize, Vec<f64>) { if p.ends_with(".json") { let r = load_render(p); (r.sr, r.x) } else { load_wav(p) } }
fn jf(v: &[f64], w: usize, p: usize) -> String { v.iter().map(|x| format!("{x:w$.p$}")).collect() }

/// analyze REF.wav T0 T1 render.json LABEL: reference vs app (pitch track, shifts, per-order level, between-order noise)
pub fn analyze(a: &[String]) {
    let c = Cfg::env(); let (t0, t1, label) = (f(&a[1]), f(&a[2]), &a[4]);
    let (sr, x) = load_wav(&a[0]); let (tr, rr) = track(&c, &x, sr, t0, t1); let ref_sh = shifts(&tr, &rr);
    let d = load_render(&a[3]); let (sa, xa) = (d.sr, &d.x);
    // pipeline check: does the same tracker recover the app's rpm from the app sound? (full-throttle section)
    let (tt, rt) = track(&c, xa, sa, 2.0, 11.0);
    let err = (tt.iter().zip(&rt).map(|(t, r)| (r - interp(*t, &d.t, &d.rpm)).powi(2)).sum::<f64>() / tt.len() as f64).sqrt();
    let app_sh = shifts(&d.t, &d.rpm);
    let rms = (xa.iter().map(|v| v * v).sum::<f64>() / xa.len() as f64).sqrt();
    println!("\n===== [{label}] reference {t0:.0}~{t1:.0}s  vs  app =====");
    println!("(output level) app peak {:.1}dBFS, RMS {:.1}dBFS  (peak near -1dBFS risks clipping)", db(xa.iter().fold(0.0f64, |m, v| m.max(v.abs())) + 1e-9), db(rms + 1e-9));
    println!("(check) rpm error RMS of tracker recovering app rpm from app sound: {err:.0} rpm  <- if large, the order comparison below is also unreliable");
    println!("Shifts (rpm before -> lowest rpm after)\n  ref: {ref_sh:?}\n  app: {app_sh:?}");
    for &(lo, hi) in &c.bins {
        let r = orders(&c, &x, sr, &tr, &rr, t0, t1, lo, hi); let p = orders(&c, xa, sa, &d.t, &d.rpm, 0.0, 99.0, lo, hi);
        println!("\n[{lo}-{hi}rpm] frames ref {} / app {}", r.as_ref().map_or(0, |o| o.n), p.as_ref().map_or(0, |o| o.n));
        let (Some(r), Some(p)) = (r, p) else { println!("  (no data in this rpm range on one side)"); continue };
        println!("  order |{}", (1..=12).map(|k| format!("{k:>6}")).collect::<String>());
        println!("  ref   |{}", jf(&r.orders[..12], 6, 0)); println!("  app   |{}", jf(&p.orders[..12], 6, 0));
        let dif: Vec<f64> = (0..12).map(|i| p.orders[i] - r.orders[i]).collect();
        println!("  diff  |{}   (app-ref dB; beyond ±6 is clearly audible)", dif.iter().map(|v| format!("{v:+6.0}")).collect::<String>());
        println!("  high orders (13~24) mean: ref {:.0}dB / app {:.0}dB", mean(&r.orders[12..]), mean(&p.orders[12..]));
        println!("  noise order |{}", (1..=8).map(|k| format!("{:>6}", k as f64 + 0.5)).collect::<String>());
        println!("  ref         |{}", jf(&r.half, 6, 0)); println!("  app         |{}", jf(&p.half, 6, 0));
        println!("  between-order noise (vs 2nd order): ref {:.0}dB / app {:.0}dB  <- if app is much lower, the sound is \"too clean\"", mean(&r.half), mean(&p.half));
    }
}

/// diag REF.wav T0 T1 render.json [CYL]: why does the synth sound like a laser? rpm dynamics, peak smear, per-order level fluctuation
pub fn diag(a: &[String]) {
    let mut c = Cfg::env(); if let Some(v) = a.get(4) { c.cyl = v.parse().unwrap(); c.ord0 = (c.cyl / 2).saturating_sub(1) }
    let (t0, t1) = (f(&a[1]), f(&a[2])); let (sr, x) = load_wav(&a[0]); let (tr, rr) = track(&c, &x, sr, t0, t1);
    let d = load_render(&a[3]); let xr = &x[(t0 * sr as f64) as usize..((t1 * sr as f64) as usize).min(x.len())];
    let trr: Vec<f64> = tr.iter().map(|t| t - t0).collect(); let (lo, hi) = (6500.0, 7600.0);
    dyn_(&tr, &rr, "real"); dyn_(&d.t, &d.rpm, "app");
    width(xr, sr, &trr, &rr, lo, hi, "real"); width(&d.x, d.sr, &d.t, &d.rpm, lo, hi, "app");
    flux_by_order(xr, sr, &trr, &rr, lo, hi, "real"); flux_by_order(&d.x, d.sr, &d.t, &d.rpm, lo, hi, "app");
}
fn dyn_(t: &[f64], r: &[f64], name: &str) {
    let n = ((t[t.len() - 1] - t[0]) / 0.1).ceil() as usize;
    let rr: Vec<f64> = (0..n).map(|i| interp(t[0] + i as f64 * 0.1, t, r)).collect();
    let v: Vec<f64> = rr.windows(2).map(|w| (w[1] - w[0]).abs() / 0.1).collect(); let det = std(&detrend_ma(&rr, 9));
    println!("{name:5} rpm slew rpm/s  median {:7.0}  p90 {:7.0}  p99 {:7.0} | micro-hunting std {det:6.1} rpm ({:.2}%)", median(&v), percentile(&v, 90.0), percentile(&v, 99.0), 100.0 * det / mean(&rr));
}
/// frames of 0.5 s STFT whose rpm is in lo..hi and steady; callback gets (rpm, |Z|)
fn steady(x: &[f64], s: usize, t: &[f64], r: &[f64], lo: f64, hi: f64, mut g: impl FnMut(f64, &[f64])) {
    stft_each(x, s, (s as f64 * 0.5) as usize, (s as f64 * 0.4) as usize, |tt, a| {
        let rp = interp(tt, t, r);
        if !(lo <= rp && rp < hi) || (interp(tt + 0.4, t, r) - interp(tt - 0.4, t, r)).abs() > 250.0 { return }
        g(rp, a);
    });
}
fn width(x: &[f64], s: usize, t: &[f64], r: &[f64], lo: f64, hi: f64, name: &str) {
    let mut res: Vec<(usize, Vec<f64>)> = [2, 4, 6, 8].iter().map(|&k| (k, vec![])).collect(); let df = 0.5;
    steady(x, s, t, r, lo, hi, |rp, a| {
        for (k, v) in res.iter_mut() {
            let fk = *k as f64 * rp / 60.0; if fk > s as f64 * 0.4 { continue }
            let rng = |l: f64, h: f64| (((l / df).floor() as usize).saturating_sub(1)..a.len()).filter(move |&j| { let fr = j as f64 * df; fr > l && fr < h });
            let Some(jp) = rng(fk * 0.98, fk * 1.02).max_by(|&i, &j| a[i].partial_cmp(&a[j]).unwrap().then(j.cmp(&i))) else { continue };
            let fp = jp as f64 * df; let sq = |it: Box<dyn Iterator<Item = usize>>| it.map(|j| a[j] * a[j]).sum::<f64>();
            v.push(1.0 - sq(Box::new(rng(fp * 0.996, fp * 1.004))) / sq(Box::new(rng(fp * 0.93, fp * 1.07))));
        }
    });
    let cols: Vec<String> = res.iter().map(|(k, v)| if v.is_empty() { format!("order{k}: n/a") } else { format!("order{k}: {:.2}", median(v)) }).collect();
    println!("{name:5} off-core energy (higher = smeared/real) {}  (frames {})", cols.join("  "), res[0].1.len());
}
fn flux_by_order(x: &[f64], s: usize, t: &[f64], r: &[f64], lo: f64, hi: f64, name: &str) {
    let ks = [1usize, 2, 4, 8, 12]; let mut l: Vec<Vec<f64>> = vec![vec![]; ks.len()];
    steady(x, s, t, r, lo, hi, |rp, a| for (i, &k) in ks.iter().enumerate() {
        let fk = k as f64 * rp / 60.0; if fk > s as f64 * 0.4 { continue }
        if let Some(p) = peak(a, s, fk, 0.03) { l[i].push(db(p + 1e-9)) }
    });
    let out: Vec<String> = ks.iter().zip(&l).map(|(k, d)| if d.len() < 8 { format!("order{k}: n/a") } else { format!("order{k}: {:.2}", std(&detrend_ma(d, 3.max(d.len() / 6) | 1))) }).collect();
    println!("{name:5} level fluctuation dB (std)  {}", out.join("  "));
}

/// loadsplit REF.wav|render.json T0 T1 [bins]: per-order level by load state (accel/cruise/decel) in the same rpm bin
pub fn loadsplit(a: &[String]) {
    let c = Cfg::env(); let (t0, t1) = (f(&a[1]), f(&a[2]));
    let bins = parse_bins(a.get(3).map_or("3000-4500,4500-6000,6000-7500", |s| s.as_str()));
    let (sr, x) = wav_or_render(&a[0]); let (tp, rp) = track(&c, &x, sr, t0, t1);
    let names = ["accel", "cruise", "decel"]; let mut rows: BTreeMap<(usize, usize), Vec<Vec<f64>>> = BTreeMap::new();
    stft_each(&x, sr, (sr as f64 * 0.5) as usize, (sr as f64 * 0.4) as usize, |tt, am| {
        if !(t0 + 0.5 <= tt && tt <= t1 - 0.5) { return }
        let r = interp(tt, &tp, &rp); let sl = (interp(tt + 0.4, &tp, &rp) - interp(tt - 0.4, &tp, &rp)) / 0.8;
        let ci = if sl > 300.0 { 0 } else if sl < -300.0 { 2 } else if sl.abs() < 120.0 { 1 } else { return };
        for (bi, &(lo, hi)) in bins.iter().enumerate() { if lo <= r && r < hi {
            let w = 0.03 + if ci != 1 { 0.03 } else { 0.0 };
            let mut v: Vec<f64> = (1..=NMAX).map(|k| at(am, sr, k as f64 * r / 60.0, w)).collect();
            v.push((0..am.len()).filter(|&j| { let fr = j as f64 * 0.5; fr > 40.0 && fr < 6000.0 }).map(|j| am[j] * am[j]).sum::<f64>().sqrt());
            rows.entry((bi, ci)).or_default().push(v);
        } }
    });
    for (bi, &(lo, hi)) in bins.iter().enumerate() {
        println!("\n[{lo}-{hi}rpm]  (2nd order = 0dB, orders 1~12 / 13~24 mean / overall level)"); let mut base: Option<f64> = None;
        for ci in 0..3 {
            let v = rows.get(&(bi, ci)).map_or(&[][..], |v| &v[..]);
            if v.len() < 8 { println!("  {}: frames {} (too few)", names[ci], v.len()); continue }
            let m: Vec<f64> = (0..=NMAX).map(|k| median(&v.iter().map(|r| r[k]).collect::<Vec<_>>())).collect();
            let lv: Vec<f64> = (0..NMAX).map(|k| db(m[k] / m[1])).collect(); let tot = db(m[NMAX]); let b = *base.get_or_insert(tot);
            println!("  {} n={:3} |{} | 13~24: {:4.0} | overall {:+.1}dB", names[ci], v.len(), jf(&lv[..12], 5, 0), mean(&lv[12..]), tot - b);
        }
    }
}

fn nanmedian(v: &[f64]) -> f64 { let w: Vec<f64> = v.iter().cloned().filter(|x| !x.is_nan()).collect(); if w.is_empty() { f64::NAN } else { median(&w) } }
fn dbk(am: &[f64], sr: usize, k: usize, f1: f64) -> f64 { peak(am, sr, k as f64 * f1, 0.03).map_or(f64::NAN, |p| db(p + 1e-9)) }

/// onoff REF.wav T0 T1: per-order and overall level, throttle-on (rpm rising) vs off (falling), per 1000 rpm bin
pub fn onoff(a: &[String]) {
    let c = Cfg::env(); let (t0, t1) = (f(&a[1]), f(&a[2])); let (sr, x) = load_wav(&a[0]); let (tp, rp) = track(&c, &x, sr, t0, t1);
    let mut rows: [BTreeMap<i64, Vec<Vec<f64>>>; 2] = Default::default();
    stft_each(&x, sr, (sr as f64 * 0.15) as usize, (sr as f64 * 0.12) as usize, |tt, am| {
        if !(t0 + 0.3 <= tt && tt <= t1 - 0.3) { return }
        let r = interp(tt, &tp, &rp); let sl = (interp(tt + 0.3, &tp, &rp) - interp(tt - 0.3, &tp, &rp)) / 0.6;
        let kind = if sl > 400.0 { 0 } else if sl < -400.0 { 1 } else { return };
        let mut v: Vec<f64> = (1..=24).map(|k| dbk(am, sr, k, r / 60.0)).collect();
        v.push(db(am.iter().map(|x| x * x).sum::<f64>().sqrt() + 1e-9)); rows[kind].entry((r / 1000.0).floor() as i64).or_default().push(v);
    });
    println!("rpm bin | kind | frames | overall dB | order dB vs 2nd: 1 3 4 6 8 12 16 24 | high (13~24) mean");
    let mut keys: Vec<i64> = rows[0].keys().chain(rows[1].keys()).cloned().collect(); keys.sort(); keys.dedup();
    for b in keys { for (kind, name) in [(0, "on "), (1, "off")] {
        let Some(v) = rows[kind].get(&b).filter(|v| v.len() >= 6) else { continue };
        let med: Vec<f64> = (0..25).map(|k| nanmedian(&v.iter().map(|r| r[k]).collect::<Vec<_>>())).collect(); let rel: Vec<f64> = (0..24).map(|k| med[k] - med[1]).collect();
        let hi: Vec<f64> = rel[12..].iter().cloned().filter(|x| !x.is_nan()).collect();
        println!("{b}~{}k | {name} | {:4} | {:6.1} | {} | {:4.0}", b + 1, v.len(), med[24], [1, 3, 4, 6, 8, 12, 16, 24].iter().map(|&k| format!("{:4.0}", rel[k - 1])).collect::<Vec<_>>().join(" "), mean(&hi));
    } }
}

/// resonance REF.wav T0 T1 [MIN_RPM]: fixed (exhaust/cabin) resonance H(f) by alternating least squares on L[frame,k] = S[k] + H(f)
pub fn resonance(a: &[String]) {
    let c = Cfg::env(); let (t0, t1) = (f(&a[1]), f(&a[2])); let minr = a.get(3).map_or(3000.0, |s| f(s));
    let (sr, x) = load_wav(&a[0]); let (tp, rp) = track(&c, &x, sr, t0, t1);
    const K: usize = 24; const BW: f64 = 100.0; const NB: usize = 40;
    let (mut l, mut f1s): (Vec<Vec<f64>>, Vec<f64>) = (vec![], vec![]);
    stft_each(&x, sr, (sr as f64 * 0.15) as usize, (sr as f64 * 0.12) as usize, |tt, am| {
        if !(t0 + 0.3 <= tt && tt <= t1 - 0.3) { return }
        let r = interp(tt, &tp, &rp);
        if r < minr || (interp(tt + 0.3, &tp, &rp) - interp(tt - 0.3, &tp, &rp)).abs() > 900.0 { return }
        let f1 = r / 60.0; f1s.push(f1);
        l.push((1..=K).map(|k| if k as f64 * f1 >= 4000.0 { f64::NAN } else { dbk(am, sr, k, f1) }).collect());
    });
    println!("{} frames, rpm {:.0}~{:.0}", l.len(), f1s.iter().cloned().fold(f64::MAX, f64::min) * 60.0, f1s.iter().cloned().fold(f64::MIN, f64::max) * 60.0);
    let bn = |i: usize, k: usize| ((((k + 1) as f64 * f1s[i]) / BW) as usize).min(NB - 1);
    let (mut s, mut h, mut cnt) = ([0.0; K], [0.0; NB], [0usize; NB]);
    for _ in 0..40 {
        for k in 0..K {
            let v: Vec<f64> = (0..l.len()).filter(|&i| !l[i][k].is_nan()).map(|i| l[i][k] - h[bn(i, k)]).collect();
            s[k] = if v.is_empty() { 0.0 } else { mean(&v) };
        }
        let mut num = [0.0; NB]; cnt = [0; NB];
        for k in 0..K { for i in 0..l.len() { if !l[i][k].is_nan() { num[bn(i, k)] += l[i][k] - s[k]; cnt[bn(i, k)] += 1 } } }
        let hh: Vec<f64> = (0..NB).map(|b| if cnt[b] > 2 { num[b] / cnt[b] as f64 } else { f64::NAN }).collect();
        let m = mean(&hh.iter().cloned().filter(|x| !x.is_nan()).collect::<Vec<_>>());
        for b in 0..NB { h[b] = if hh[b].is_nan() { 0.0 } else { hh[b] - m } }
    }
    let mut res = vec![]; let mut orig = vec![];
    let o = s[c.ord0]; for v in s.iter_mut() { *v -= o }
    for i in 0..l.len() { for k in 0..K { if !l[i][k].is_nan() { res.push(l[i][k] - (s[k] + o) - h[bn(i, k)]); orig.push(l[i][k] - s[k]) } } }
    println!("Order level S[k] (order {} = 0dB): {}", c.ord0 + 1, s.iter().enumerate().map(|(k, v)| format!("{}:{:.0}", k + 1, v)).collect::<Vec<_>>().join(" "));
    println!("Fixed resonance H(f) (100Hz bins, mean = 0dB, positive = that frequency is boosted):");
    for b in 0..NB { if cnt[b] > 2 { println!("  {:4}-{:4}Hz {:+5.1} {}  (n={})", b * 100, (b + 1) * 100, h[b], "#".repeat((h[b] + 8.0).max(0.0) as usize), cnt[b]) } }
    println!("fit residual RMS {:.1} dB (original std {:.1} dB, reduced by the amount resonance H explains)", (res.iter().map(|v| v * v).sum::<f64>() / res.len() as f64).sqrt(), std(&orig));
    let name = a[0].rsplit('/').next().unwrap().trim_end_matches(".wav");
    let j = serde_json::json!({"f": (0..NB).map(|b| b as f64 * BW + BW / 2.0).collect::<Vec<_>>(), "H": h.to_vec(), "n": cnt.to_vec()});
    std::fs::write(format!("work/H_{name}.json"), j.to_string()).unwrap();
}

/// timeline render.json: per-0.5 s loudness and rpm/state table (start/stop scenarios)
pub fn timeline(a: &[String]) {
    let d = load_render(&a[0]); let r = d.sr as f64;
    println!("peak {:.1}dBFS", db(d.x.iter().fold(0.0f64, |m, v| m.max(v.abs())) + 1e-9));
    println!(" time  | segment RMS dBFS | rpm   | state");
    for k in 0..(d.x.len() as f64 / r / 0.5) as usize {
        let seg = &d.x[(k as f64 * 0.5 * r) as usize..(((k + 1) as f64) * 0.5 * r) as usize]; let t = k as f64 * 0.5 + 0.25;
        let mut e = 0; for i in 0..d.t.len() { if (d.t[i] - t).abs() < (d.t[e] - t).abs() { e = i } }
        println!("{:5.1}s | {:7.1}      | {:6.0} | {}", k as f64 * 0.5, db((seg.iter().map(|v| v * v).sum::<f64>() / seg.len() as f64).sqrt() + 1e-9), d.rpm[e], d.state[e]);
    }
}

const SR: f64 = 44100.0;
/// RBJ biquad (type 0 = lowshelf, 1 = peaking, 2 = highshelf) -> (b, a) normalised by a0
fn rbj(t: usize, f0: f64, q: f64, g: f64) -> ([f64; 3], [f64; 3]) {
    let (aa, w0) = (10f64.powf(g / 40.0), 2.0 * std::f64::consts::PI * f0 / SR); let (al, c) = (w0.sin() / (2.0 * q), w0.cos());
    let (b, a) = if t == 1 { ([1.0 + al * aa, -2.0 * c, 1.0 - al * aa], [1.0 + al / aa, -2.0 * c, 1.0 - al / aa]) } else {
        let s = if t == 2 { 1.0 } else { -1.0 }; let q2 = 2.0 * aa.sqrt() * al;
        ([aa * ((aa + 1.0) + s * (aa - 1.0) * c + q2), -2.0 * s * aa * ((aa - 1.0) + s * (aa + 1.0) * c), aa * ((aa + 1.0) + s * (aa - 1.0) * c - q2)],
         [(aa + 1.0) - s * (aa - 1.0) * c + q2, 2.0 * s * ((aa - 1.0) - s * (aa + 1.0) * c), (aa + 1.0) - s * (aa - 1.0) * c - q2])
    };
    ([b[0] / a[0], b[1] / a[0], b[2] / a[0]], [1.0, a[1] / a[0], a[2] / a[0]])
}
fn resp(p: &[f64], fr: &[f64]) -> Vec<f64> {
    let mut tot = vec![0.0; fr.len()];
    for t in 0..3 {
        let (b, a) = rbj(t, p[3 * t], p[3 * t + 1], p[3 * t + 2]);
        for (i, &fq) in fr.iter().enumerate() {
            let w = 2.0 * std::f64::consts::PI * fq / SR; let z1 = Complex::new(w.cos(), -w.sin()); let z2 = z1 * z1;
            tot[i] += 20.0 * ((b[0] + z1 * b[1] + z2 * b[2]) / (a[0] + z1 * a[1] + z2 * a[2])).norm().log10();
        }
    }
    tot
}
/// Bounded Levenberg-Marquardt (forward-difference Jacobian) - stands in for scipy least_squares
fn lm(fun: &dyn Fn(&[f64]) -> Vec<f64>, p0: &[f64], lo: &[f64], hi: &[f64]) -> Vec<f64> {
    let n = p0.len(); let mut p: Vec<f64> = (0..n).map(|i| p0[i].clamp(lo[i], hi[i])).collect(); let mut lam = 1e-2;
    let cost = |r: &[f64]| r.iter().map(|v| v * v).sum::<f64>();
    let mut r = fun(&p); let mut cur = cost(&r);
    for _ in 0..400 {
        let jac: Vec<Vec<f64>> = (0..n).map(|i| { let mut q = p.clone(); let h = 1e-6 * p[i].abs().max(1e-3); q[i] += h; fun(&q).iter().zip(&r).map(|(a, b)| (a - b) / h).collect() }).collect();
        let mut improved = false;
        for _ in 0..12 {
            let mut m = vec![vec![0.0; n + 1]; n];
            for i in 0..n { for j in 0..n { m[i][j] = jac[i].iter().zip(&jac[j]).map(|(a, b)| a * b).sum::<f64>() + if i == j { lam * (1.0 + jac[i].iter().map(|v| v * v).sum::<f64>()) } else { 0.0 } }
                m[i][n] = -jac[i].iter().zip(&r).map(|(a, b)| a * b).sum::<f64>(); }
            for i in 0..n { // Gaussian elimination with partial pivoting
                let pv = (i..n).max_by(|&a, &b| m[a][i].abs().partial_cmp(&m[b][i].abs()).unwrap()).unwrap(); m.swap(i, pv);
                for j in i + 1..n { let fct = m[j][i] / m[i][i]; for k in i..=n { m[j][k] -= fct * m[i][k] } }
            }
            let mut d = vec![0.0; n]; for i in (0..n).rev() { d[i] = (m[i][n] - (i + 1..n).map(|j| m[i][j] * d[j]).sum::<f64>()) / m[i][i] }
            let q: Vec<f64> = (0..n).map(|i| (p[i] + d[i]).clamp(lo[i], hi[i])).collect(); let rq = fun(&q); let cq = cost(&rq);
            if cq.is_finite() && cq < cur { let gain = cur - cq; p = q; r = rq; cur = cq; lam = (lam / 3.0).max(1e-9); improved = gain > 1e-12; break } else { lam *= 4.0 }
        }
        if !improved { break }
    }
    p
}
/// fit work/H_<name>.json [ref_rpm=8000]: approximate H(f) from resonance with lowshelf+peaking+highshelf biquads
pub fn fit(a: &[String]) {
    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap(); let refr = a.get(1).map_or(8000.0, |s| f(s));
    let g = |k: &str| j[k].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
    let (f0, h0, n0) = (g("f"), g("H"), g("n")); let idx: Vec<usize> = (0..f0.len()).filter(|&i| n0[i] > 30.0).collect();
    let (fr, h, n): (Vec<f64>, Vec<f64>, Vec<f64>) = (idx.iter().map(|&i| f0[i]).collect(), idx.iter().map(|&i| h0[i]).collect(), idx.iter().map(|&i| n0[i]).collect());
    let nmax = n.iter().cloned().fold(0.0, f64::max); let w: Vec<f64> = n.iter().map(|v| (v / nmax).sqrt()).collect();
    let wavg = |v: &[f64]| v.iter().zip(&n).map(|(a, b)| a * b).sum::<f64>() / n.iter().sum::<f64>();
    let p0 = [200.0, 0.7, 0.0, 900.0, 0.6, 5.0, 2000.0, 0.7, -6.0];
    let lo = [60.0, 0.3, -15.0, 300.0, 0.3, -15.0, 800.0, 0.3, -25.0]; let hi = [600.0, 2.0, 15.0, 2500.0, 3.0, 15.0, 5000.0, 2.0, 5.0];
    let hm = wavg(&h);
    let p1 = lm(&|p| resp(p, &fr).iter().zip(&h).zip(&w).map(|((r, h), w)| w * (r - (h - hm))).collect(), &p0, &lo, &hi);
    // the mean offset is meaningless (overall level is handled separately) -> optimise including the offset
    let cost = |p: &[f64]| { let r = resp(p, &fr); let off = wavg(&h.iter().zip(&r).map(|(a, b)| a - b).collect::<Vec<_>>()); r.iter().zip(&h).zip(&w).map(|((r, h), w)| w * (r + off - h)).collect::<Vec<f64>>() };
    let p = lm(&cost, &p1, &lo, &hi);
    let r = resp(&p, &fr); let off = wavg(&h.iter().zip(&r).map(|(a, b)| a - b).collect::<Vec<_>>());
    println!("Filters (type, freq Hz, Q, gain dB):");
    for (t, q) in ["lowshelf", "peaking", "highshelf"].iter().zip(p.chunks(3)) { println!("  {t:9} {:7.0} {:5.2} {:+6.1}", q[0], q[1], q[2]) }
    let e: Vec<f64> = r.iter().zip(&h).map(|(r, h)| (r + off - h).powi(2)).collect(); let hv: Vec<f64> = h.iter().map(|v| (v - hm).powi(2)).collect();
    println!("fit error RMS {:.1} dB (std of H itself {:.1} dB)", wavg(&e).sqrt(), wavg(&hv).sqrt());
    println!("H_fit(f)  dB (measured H / fit):");
    for i in 0..fr.len() { println!("  {:6.0}Hz {:+5.1} {:+5.1}", fr[i], h[i], r[i] + off) }
    let fk: Vec<f64> = (1..=36).map(|k| (k as f64 * refr / 60.0).min(20000.0)).collect();
    println!("\nPer-order filter response (dB) at reference {refr:.0}rpm - subtract from ORDER_DB to keep the existing correction:");
    println!("{:?}", resp(&p, &fk).iter().map(|v| (v * 10.0).round() / 10.0).collect::<Vec<_>>());
    std::fs::write("work/fit_params.json", serde_json::to_string(&p).unwrap()).unwrap();
}

/// `pv8 rpmtrack REF.wav T0 T1 [CYL]`: print "time rpm" lines of the tracked engine rpm (used to pick loop segments).
pub fn rpmtrack(a: &[String]) {
    if a.len() < 3 { eprintln!("usage: pv8 rpmtrack REF.wav T0 T1 [CYL]"); std::process::exit(2) }
    let mut c = Cfg::env(); if let Some(v) = a.get(3) { c.cyl = v.parse().unwrap(); c.ord0 = (c.cyl / 2).saturating_sub(1) }
    let (sr, x) = load_wav(&a[0]); let (t, r) = track(&c, &x, sr, f(&a[1]), f(&a[2]));
    for (t, r) in t.iter().zip(&r) { println!("{t:.2} {r:.0}") }
}

/// `pv8 mkloops SPEC.tsv [OUTROOT]`: cut seamless engine loops from the reference recordings in tools/work/<id>.wav.
/// SPEC lines: `car <TAB> video_id <TAB> start_s <TAB> cylinders` (`#` comments). Per car, loops are written to OUTROOT/audio/<car>/loop<i>.wav in line order.
/// Each loop is 1.3 s, closed with a 0.2 s equal-power crossfade, normalized to -25 dBFS RMS in the 50 Hz..4 kHz band (peak capped at -0.9 dBFS), 16-bit mono at the source rate. Prints the tracked median rpm
/// of every loop (paste the per-car list into ENGINES[...].loopRpm in index.html; keep lines sorted by rpm).
pub fn mkloops(a: &[String]) {
    if a.is_empty() { eprintln!("usage: pv8 mkloops SPEC.tsv [OUTROOT]"); std::process::exit(2) }
    let root = a.get(1).map(|s| s.as_str()).unwrap_or(".");
    let spec = std::fs::read_to_string(&a[0]).unwrap_or_else(|e| panic!("cannot read {}: {e}", a[0]));
    let mut cnt: std::collections::BTreeMap<String, usize> = Default::default(); let mut rpms: std::collections::BTreeMap<String, Vec<i64>> = Default::default();
    let work = std::path::Path::new(&a[0]).parent().map(|p| p.join("work")).unwrap_or_else(|| "work".into());
    for l in spec.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let p: Vec<&str> = l.split('\t').collect(); if p.len() < 4 { panic!("bad spec line: {l}") }
        let (car, id, t0, cyl): (&str, &str, f64, usize) = (p[0], p[1], f(p[2]), p[3].parse().unwrap());
        let (sr, x) = load_wav(work.join(format!("{id}.wav")).to_str().unwrap());
        let (n, c) = ((1.3 * sr as f64) as usize, (0.2 * sr as f64) as usize); let s0 = (t0 * sr as f64) as usize;
        assert!(s0 + n + c <= x.len(), "{id} {t0}: segment past end of file");
        let nr: f64 = std::env::var("NR").ok().and_then(|v| v.parse().ok()).unwrap_or(0.35); // stop-band gain of the noise reduction (1 = off)
        let mut c4 = Cfg::env(); c4.cyl = cyl; c4.ord0 = (cyl / 2).saturating_sub(1);
        let (tt, rr) = track(&c4, &x, sr, t0, t0 + 1.5);
        let seg: Vec<f64> = if nr < 1.0 { denoise(&x[s0..s0 + n + c], sr, &tt, &rr, t0, nr, 0.0) } else { x[s0..s0 + n + c].to_vec() };
        let raw = &seg[..]; let mut y: Vec<f64> = raw[..n].to_vec();
        for i in 0..c { let w = (i as f64 / c as f64) * std::f64::consts::FRAC_PI_2; y[i] = raw[i] * w.sin() + raw[n + i] * w.cos() } // loop head blends into the material that follows the loop end
        { // flatten slow level wobble inside the loop (it would repeat every 1.3 s as a pulse): 70% of the deviation of the 100 ms RMS envelope, capped at +-6 dB
            let wl = sr / 10; let cs = [0.0, y.iter().map(|v| v * v).sum::<f64>()];
            let env: Vec<f64> = (0..n).map(|i| { // circular window: the loop ends must get the same gain or the seam clicks
                let sq = |j: usize| y[j % n] * y[j % n]; let e: f64 = (0..wl).map(|d| sq(i + n - wl / 2 + d)).sum::<f64>() / wl as f64; e.sqrt().max(1e-9) }).collect();
            let m = (cs[1] / n as f64).sqrt(); for i in 0..n { y[i] *= (m / env[i]).powf(0.7).clamp(0.5, 2.0) }
        }
        let rms = { // level = RMS of the 50 Hz..4 kHz band (engine band), so rumble/hiss does not decide how loud a loop is
            use rustfft::{FftPlanner, num_complex::Complex}; let mut b: Vec<Complex<f64>> = y.iter().map(|v| Complex::new(*v, 0.0)).collect(); FftPlanner::<f64>::new().plan_fft_forward(n).process(&mut b);
            let e: f64 = (0..=n / 2).filter(|k| { let f = *k as f64 * sr as f64 / n as f64; (50.0..4000.0).contains(&f) }).map(|k| b[k].norm_sqr()).sum::<f64>() * 2.0;
            (e / (n as f64 * n as f64)).sqrt().max(1e-9) };
        let pk = y.iter().fold(1e-9f64, |m, v| m.max(v.abs())); let g = (10f64.powf(-25.0 / 20.0) / rms).min(0.9 / pk); // peak cap: never clip
        let i = { let e = cnt.entry(car.to_string()).or_insert(0); *e += 1; *e - 1 };
        let dir = format!("{root}/audio/{car}"); std::fs::create_dir_all(&dir).unwrap();
        let mut w = hound::WavWriter::create(format!("{dir}/loop{i}.wav"), hound::WavSpec { channels: 1, sample_rate: sr as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).unwrap();
        for v in &y { w.write_sample((v * g * 32767.0).round().clamp(-32768.0, 32767.0) as i16).unwrap() } w.finalize().unwrap();
        let r = rr.clone(); let med = (median(&r) / 10.0).round() as i64 * 10;
        let (lo, hi) = (r.iter().cloned().fold(f64::MAX, f64::min), r.iter().cloned().fold(0.0, f64::max));
        println!("{car} loop{i} {id}@{t0}s rpm median {med} (range {lo:.0}-{hi:.0})"); rpms.entry(car.to_string()).or_default().push(med);
    }
    for (car, v) in rpms { println!("{car} loopRpm: {v:?}") }
}

/// Spectral noise reduction for a loop segment: attenuates everything that is not near a half-order of the tracked engine speed (below order 10).
/// `g` = linear gain of the stop band (1 = off); returns the processed signal and the comb-energy share (dB, before -> after in the caller).
fn denoise(x: &[f64], sr: usize, tt: &[f64], rr: &[f64], t0: f64, g: f64, fire_ord: f64) -> Vec<f64> {
    use rustfft::{FftPlanner, num_complex::Complex};
    let (n, hop) = (2048usize, 512usize);
    let w: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos()).collect();
    let mut pl = FftPlanner::<f64>::new(); let (fw, bw) = (pl.plan_fft_forward(n), pl.plan_fft_inverse(n));
    let (mut out, mut norm) = (vec![0.0; x.len() + n + n], vec![0.0; x.len() + n + n]); let _ = fire_ord;
    let x: Vec<f64> = x.iter().cloned().chain(std::iter::repeat(0.0).take(n)).collect(); let len0 = x.len() - n; // zero-pad the tail so the last samples are covered by full windows
    let mut s0 = 0usize;
    while s0 + n <= x.len() {
        let _ = (t0, tt); let frev = median(rr) / 60.0; // loops are near-steady: one rpm per loop (per-frame tracking glitches caused clicks)
        let mut b: Vec<Complex<f64>> = (0..n).map(|i| Complex::new(x[s0 + i] * w[i], 0.0)).collect(); fw.process(&mut b);
        let mag: Vec<f64> = b[..=n / 2].iter().map(|c| c.norm()).collect();
        let dense = frev * (n as f64) / (sr as f64) < 3.0; // harmonics closer than 3 bins (idle): above order 10 a narrow peak is a whistle/tone, not the engine
        for k in 0..=n / 2 {
            let f = k as f64 * sr as f64 / n as f64; let ord = f / frev; // engine order of this bin
            let pk = if dense && ord >= 10.0 && k >= 16 && k + 16 <= n / 2 { let mut w: Vec<f64> = mag[k - 15..=k + 15].to_vec(); w.sort_by(|a, b| a.partial_cmp(b).unwrap()); (2.0 * w[15] / (mag[k] + 1e-12)).min(1.0) } else { 1.0 };
            let m = if f < 25.0 { 0.0 } else if ord >= 10.0 { 1.0 } else {
                let d = ((ord * 2.0).round() / 2.0 - ord).abs() * frev; // Hz distance to the nearest half-order
                let hw = 0.04 * frev + 0.01 * f; let bump = (-(d / hw).powi(2)).exp(); g + (1.0 - g) * bump };
            let m = m * pk; b[k] *= m; if k > 0 && k < n / 2 { b[n - k] *= m }
        }
        bw.process(&mut b);
        for i in 0..n { out[s0 + i] += b[i].re / n as f64 * w[i]; norm[s0 + i] += w[i] * w[i] }
        s0 += hop;
    }
    // floor on the divisor: at the segment edges the window overlap is incomplete (dividing by ~0 amplified noise into a spike)
    (0..len0).map(|i| out[i] / norm[i].max(0.5)).collect()
}

/// `pv8 mkorders OUT.json rpm1 loop1.wav rpm2 loop2.wav ...`: per loop, the amplitude of every half-order (harmonic n of rpm/120 Hz) and the
/// residual (non-harmonic) power in NB log bands. The app re-synthesizes the engine from these tables instead of playing the recording.
pub fn mkorders(a: &[String]) {
    use rustfft::FftPlanner;
    const NH: usize = 48; const NB: usize = 14; let (blo, bhi) = (60.0f64, 10000.0f64);
    let nfft = 16384usize; let mut pl = FftPlanner::<f64>::new(); let fw = pl.plan_fft_forward(nfft);
    let w: Vec<f64> = (0..nfft).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / nfft as f64).cos()).collect();
    let (mut rpms, mut tone, mut noise) = (vec![], vec![], vec![]);
    for pr in a[1..].chunks(2) {
        let rpm = f(&pr[0]); let (sr, x) = load_wav(&pr[1]); let n = x.len(); assert!(n >= nfft / 2 && sr >= 20000, "{}: loop too short or sample rate too low for mkorders", pr[1]);
        let xx: Vec<f64> = (0..n * 3).map(|i| x[i % n]).collect(); // the loop is seamless: tile it
        let ptot = x.iter().map(|v| v * v).sum::<f64>() / n as f64;
        let mut p = vec![0.0; nfft / 2 + 1]; let mut cnt = 0.0;
        let mut s0 = 0; while s0 + nfft <= xx.len() {
            let mut b: Vec<Complex<f64>> = (0..nfft).map(|i| Complex::new(xx[s0 + i] * w[i], 0.0)).collect(); fw.process(&mut b);
            for k in 0..=nfft / 2 { p[k] += b[k].norm_sqr() } cnt += 1.0; s0 += nfft / 4 }
        let s: f64 = p.iter().sum(); for v in p.iter_mut() { *v *= ptot / s } // sum over bins = signal power
        let (df, fb) = (sr as f64 / nfft as f64, rpm / 120.0);
        let mut taken = vec![false; p.len()]; let mut t = vec![0.0; NH]; let mut left: Vec<(f64, f64)> = vec![];
        for nn in 1..=NH {
            let fc = nn as f64 * fb; if fc > 5000.0 { break }
            let hw = (0.45 * fb).min((0.15 * fb).max(0.01 * fc).max(2.0 * df));
            let (k0, k1) = (((fc - hw) / df).round().max(1.0) as usize, (((fc + hw) / df).round() as usize).min(nfft / 2));
            let mut pw = 0.0; for k in k0..=k1 { if !taken[k] { pw += p[k]; taken[k] = true } }
            // only the part rising above the local floor is tone: subtract the median density of the neighbours
            let floor = { let mut v: Vec<f64> = (k0.saturating_sub(40)..=(k1 + 40).min(nfft / 2)).filter(|k| *k < k0 || *k > k1).map(|k| p[k]).collect(); if v.is_empty() { 0.0 } else { median(&v) } };
            // a steady tone is a narrow peak (Hann main lobe ~1.5 bins); energy beyond that is smeared by rpm drift = noise, not a tone
            let net = (pw - floor * (k1 - k0 + 1) as f64).max(0.0);
            let pk = (k0..=k1).map(|k| p[k]).fold(0.0, f64::max); let tonal = net.min(1.5 * (pk - floor).max(0.0));
            t[nn - 1] = (2.0 * tonal).sqrt(); left.push((fc, net - tonal));
        }
        let mut nz = vec![0.0; NB];
        for k in 1..=nfft / 2 { let fr = k as f64 * df; if fr < blo || fr >= bhi { continue }
            let bi = ((fr / blo).ln() / (bhi / blo).ln() * NB as f64) as usize; let tonal = {
                let nn = (fr / fb).round(); nn >= 1.0 && nn <= NH as f64 && (fr - nn * fb).abs() <= (0.45 * fb).min((0.15 * fb).max(0.01 * nn * fb).max(2.0 * df)) };
            nz[bi.min(NB - 1)] += if tonal { 0.0 } else { p[k] }; }
        // tonal bins were removed from noise: refill them with the neighbouring density so band power stays right
        let mut fill = vec![0.0; NB]; let mut tot = vec![0.0; NB]; let mut nt = vec![0.0; NB];
        for k in 1..=nfft / 2 { let fr = k as f64 * df; if fr < blo || fr >= bhi { continue }
            let bi = (((fr / blo).ln() / (bhi / blo).ln() * NB as f64) as usize).min(NB - 1); tot[bi] += 1.0; if !taken[k] { nt[bi] += 1.0; fill[bi] += p[k] } }
        for b in 0..NB { nz[b] = if nt[b] > 0.0 { fill[b] / nt[b] * tot[b] } else { 0.0 } }
        for (fc, e) in &left { if *fc >= blo && *fc < bhi { nz[(((fc / blo).ln() / (bhi / blo).ln() * NB as f64) as usize).min(NB - 1)] += e } }
        let _ = (cnt, &nz); rpms.push(rpm); tone.push(t); noise.push(nz);
    }
    let r = |v: &[f64], d: usize| format!("[{}]", v.iter().map(|x| format!("{x:.d$}")).collect::<Vec<_>>().join(","));
    let nj: Vec<String> = noise.iter().map(|v| r(&v.iter().map(|x| x.sqrt()).collect::<Vec<_>>(), 5)).collect();
    let tj: Vec<String> = tone.iter().map(|v| r(v, 5)).collect();
    let edges: Vec<f64> = (0..=NB).map(|i| blo * (bhi / blo).powf(i as f64 / NB as f64)).collect();
    std::fs::write(&a[0], format!("{{\"rpm\":{},\"tone\":[{}],\"noiseRms\":[{}],\"edges\":{}}}", r(&rpms, 0), tj.join(","), nj.join(","), r(&edges, 1))).unwrap();
    for (i, t) in tone.iter().enumerate() { let tp: f64 = t.iter().map(|v| v * v / 2.0).sum(); let np: f64 = noise[i].iter().sum(); println!("rpm {:5.0}: tone power {:.5} noise power {:.5} ({:.0}% tonal)", rpms[i], tp, np, 100.0 * tp / (tp + np)); }
}
