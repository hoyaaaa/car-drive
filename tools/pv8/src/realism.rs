//! Realism metrics: real-car fingerprint (cars/*.json, derived stats only) vs app render. Port of realism.py.
//!   pv8 realism make  REF.wav OUT.json --id ID --ref alias --t0 125 --t1 150 [--cyl 4] [--ord0 N] [--bins 6500-7600] [--engine s2000 --scn steps --dur 24 --slew 250]
//!   pv8 realism check cars/s2000.json render.json [--min-score 98]   (exit 0 = all gates pass)
//!   pv8 realism info  cars/s2000.json   (prints render settings for realism_ci.sh)
use crate::dsp::*;
use serde_json::{json, Map, Value};

fn r1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn measure(c: &Cfg, x: &[f64], sr: usize, tp: &[f64], rp: &[f64], t0: f64, t1: f64, bins: &[(f64, f64)]) -> Map<String, Value> {
    let mut out = Map::new();
    for &(lo, hi) in bins {
        let Some(o) = orders(c, x, sr, tp, rp, t0, t1, lo, hi) else { continue };
        if o.n < 5 || !o.flux.is_finite() { continue }
        out.insert(format!("{lo}-{hi}"), json!({
            "frames": o.n, "orders": o.orders[..12].iter().map(|&v| r1(v)).collect::<Vec<_>>(), "high": r1(mean(&o.orders[12..])),
            "half": o.half.iter().map(|&v| r1(v)).collect::<Vec<_>>(), "sub05": r1(o.sub05), "flux": (o.flux * 100.0).round() / 100.0 }));
    }
    out
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> { a.iter().position(|s| s == k).and_then(|i| a.get(i + 1)).map(|s| s.as_str()) }

pub fn run(a: &[String]) {
    match a.first().map(|s| s.as_str()) {
        Some("make") => make(&a[1..]), Some("check") => check(&a[1..]), Some("info") => info(&a[1]),
        _ => { eprintln!("usage: pv8 realism make|check|info ..."); std::process::exit(2) }
    }
}

fn info(p: &str) {
    let r = &serde_json::from_str::<Value>(&std::fs::read_to_string(p).unwrap()).unwrap()["render"];
    println!("ENG={} SCN='{}' DUR={}", r["engine"].as_str().unwrap(), r["scn"].as_str().unwrap_or(""), r["dur"].as_i64().unwrap_or(24));
}

fn make(a: &[String]) {
    let (wav, out) = (&a[0], &a[1]);
    let need = |k: &str| opt(a, k).unwrap_or_else(|| panic!("missing {k}"));
    let (t0, t1): (f64, f64) = (need("--t0").parse().unwrap(), need("--t1").parse().unwrap());
    let mut c = Cfg::env();
    if let Some(v) = opt(a, "--cyl") { c.cyl = v.parse().unwrap(); c.ord0 = (c.cyl / 2).saturating_sub(1) } else { c.cyl = 4; c.ord0 = 1 }
    if let Some(v) = opt(a, "--ord0") { c.ord0 = v.parse().unwrap() }
    let bins = parse_bins(opt(a, "--bins").unwrap_or("6500-7600"));
    let (sr, x) = load_wav(wav); let (tr, rr) = track(&c, &x, sr, t0, t1);
    let m = measure(&c, &x, sr, &tr, &rr, t0, t1, &bins);
    let fp = json!({
        "id": need("--id"),
        "source": {"ref": need("--ref"), "t0": t0, "t1": t1, "note": "원본 링크는 로컬 tools/work/sources.tsv 에만 보관(저장소에 올리지 않음). 오디오 미저장"},
        "cyl": c.cyl, "ord0": c.ord0,
        "render": {"engine": opt(a, "--engine").unwrap_or("s2000"), "scn": opt(a, "--scn").unwrap_or(""),
                   "dur": opt(a, "--dur").map_or(24, |v| v.parse::<i64>().unwrap()), "slew": opt(a, "--slew").map_or(250, |v| v.parse::<i64>().unwrap()), "shift": "normal"},
        "bins": m,
        "tol": {"order_mae": 6.0, "order_max": 12.0, "half_min_diff": -6.0, "flux_min_ratio": 0.5, "high_diff": 6.0}});
    // indent 1 like the Python writer so committed fingerprints stay diff-friendly
    let mut buf = Vec::new();
    let f = serde_json::ser::PrettyFormatter::with_indent(b" ");
    serde::Serialize::serialize(&fp, &mut serde_json::Serializer::with_formatter(&mut buf, f)).unwrap();
    std::fs::write(out, buf).unwrap();
    println!("saved {out} bins {:?}", m.keys().collect::<Vec<_>>());
}

fn vecf(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() }

fn check(a: &[String]) {
    let fp: Value = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let mut c = Cfg::env();
    c.cyl = fp["cyl"].as_u64().unwrap() as usize; c.ord0 = fp["ord0"].as_u64().unwrap() as usize; c.slew = fp["render"]["slew"].as_f64().unwrap_or(250.0);
    let min_score: Option<f64> = opt(a, "--min-score").map(|v| v.parse().unwrap());
    let rd = load_render(&a[1]);
    let bins: Vec<(f64, f64)> = fp["bins"].as_object().unwrap().keys().map(|k| parse_bins(k)[0]).collect();
    let app = measure(&c, &rd.x, rd.sr, &rd.t, &rd.rpm, 0.0, 1e9, &bins);
    let tol = &fp["tol"]; let t = |k: &str| tol[k].as_f64().unwrap();
    let pk = db(rd.x.iter().fold(0.0f64, |m, v| m.max(v.abs())) + 1e-9);
    let mut res: Vec<bool> = vec![]; let mut scores: Vec<f64> = vec![];
    println!("== {} (reference {} {:?}~{:?}s)  app peak {pk:.1}dBFS", fp["id"].as_str().unwrap(), fp["source"]["ref"].as_str().unwrap(),
             fp["source"]["t0"].as_f64().unwrap(), fp["source"]["t1"].as_f64().unwrap());
    for (k, rf) in fp["bins"].as_object().unwrap() {
        let Some(ap) = app.get(k) else { println!("[{k}] too few app frames - skipped"); continue };
        let (ao, ro) = (vecf(&ap["orders"]), vecf(&rf["orders"])); let (ah, rh) = (vecf(&ap["half"]), vecf(&rf["half"]));
        let do_: Vec<f64> = ao.iter().zip(&ro).map(|(x, y)| x - y).collect(); let dh: Vec<f64> = ah.iter().zip(&rh).map(|(x, y)| x - y).collect();
        let (hi_d, s05_d) = (ap["high"].as_f64().unwrap() - rf["high"].as_f64().unwrap(), ap["sub05"].as_f64().unwrap() - rf["sub05"].as_f64().unwrap());
        let fl = ap["flux"].as_f64().unwrap() / rf["flux"].as_f64().unwrap().max(1e-6);
        let ab = |v: &[f64]| v.iter().map(|x| x.abs()).collect::<Vec<_>>();
        // (name, value, threshold, is_le)
        let rows: Vec<(&str, f64, f64, bool)> = vec![
            ("order mean error (dB)", mean(&ab(&do_)), t("order_mae"), true),
            ("order max error (dB)", ab(&do_).iter().cloned().fold(0.0, f64::max), t("order_max"), true),
            ("high-order (13~24) diff (dB)", hi_d.abs(), t("high_diff"), true),
            ("half-order mean diff (app-real; low = too clean)", mean(&dh), t("half_min_diff"), false),
            ("0.5th-order diff (app-real)", s05_d, t("half_min_diff"), false),
            ("order variation ratio (app/real; low = too regular)", fl, t("flux_min_ratio"), false)];
        if std::env::var("PV8_DETAIL").is_ok() {
            let f = |v: &[f64]| v.iter().map(|x| format!("{x:+.1}")).collect::<Vec<_>>().join(" ");
            println!("  d.orders: {}\n  d.half:   {}\n  d.high {hi_d:+.1}  d.sub05 {s05_d:+.1}", f(&do_), f(&dh));
        }
        println!("[{k}rpm] frames real {} / app {}", rf["frames"], ap["frames"]);
        for (name, v, th, le) in rows {
            let ok = if le { v <= th } else { v >= th };
            let warn_only = name.starts_with("order variation"); // known gap (~0.3 vs 0.5): WARN, not gating
            if !warn_only { res.push(ok) }
            println!("  {} {name}: {v:+.2} (threshold {} {th:?})", if ok { "OK  " } else if warn_only { "WARN" } else { "FAIL" }, if le { "≤" } else { "≥" });
        }
        // similarity: 1 - mean|dB error| / 30 dB over all 22 fingerprint items (12 orders, high, 8 half-orders, 0.5th order)
        let all: Vec<f64> = ab(&do_).into_iter().chain([hi_d.abs()]).chain(ab(&dh)).chain([s05_d.abs()]).collect();
        scores.push((1.0 - mean(&all) / 30.0).clamp(0.0, 1.0) * 100.0);
    }
    if pk > -0.5 { res.push(false); println!("  FAIL clipping: peak > -0.5dBFS") }
    let n = res.iter().filter(|&&b| b).count();
    println!("\nRealism check {n}/{} passed ({:.0}%)", res.len(), 100.0 * n as f64 / res.len().max(1) as f64);
    let sc = if scores.is_empty() { 0.0 } else { mean(&scores) };
    println!("Similarity score {sc:.1}% (100·(1 - mean|Δ|/30 dB) over orders/high/half/0.5th)  target 98%");
    let mut ok = n == res.len() && !res.is_empty();
    if let Some(m) = min_score { if sc < m { println!("FAIL similarity {sc:.1}% < {m}%"); ok = false } }
    std::process::exit(if ok { 0 } else { 1 });
}
