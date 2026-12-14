//! PWA icons (pv8 icons [OUTDIR]): tachometer (bezel, glowing gradient arc, needle, hub) + V8 lettering. Port of make_icons.py.
//! Supersampled per-pixel render; writes icon-192/512, icon-maskable-512, apple-touch-icon PNGs.
type V = [f64; 3];
const TN: f64 = 0.76;

fn ramp(u: f64) -> V {
    let (g, am, rd) = ([53.0, 208.0, 127.0], [255.0, 176.0, 32.0], [255.0, 70.0, 70.0]);
    let l = |a: V, b: V, t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
    if u < 0.55 { l(g, am, u / 0.55) } else { l(am, rd, ((u - 0.55) / 0.3).clamp(0.0, 1.0)) }
}
fn add(img: &mut V, c: V, k: f64) { for i in 0..3 { img[i] += c[i] * k } }

fn pixel(x: f64, y: f64, nn: f64, c: f64, rr: f64, ticks: &[(f64, f64, bool, f64)], an: (f64, f64)) -> V {
    let (xx, yy) = ((x - c) / rr, (y - c) / rr); let r = xx.hypot(yy); let ang = yy.atan2(xx).to_degrees().rem_euclid(360.0);
    // background: deep radial vignette with a faint top highlight
    let bg = 6.0 + 20.0 * (1.0 - (x - c).hypot(y - c) / (nn * 0.75)).clamp(0.0, 1.0).powf(1.5) + 6.0 * (1.0 - y / nn * 1.6).clamp(0.0, 1.0);
    let mut img = [bg, bg + 1.5, bg + 4.0];
    if r > 0.90 && r < 0.985 { let l = 95.0 + 70.0 * (ang - 300.0).to_radians().cos().powi(2); img = [l, l + 3.0, l + 8.0] }
    if r > 0.885 && r <= 0.90 { img = [18.0, 20.0, 24.0] }
    if r <= 0.885 { let f = 13.0 + 10.0 * (1.0 - r / 0.885).powi(2); img = [f, f + 1.5, f + 4.0] }
    // gauge: 270 degree sweep, lit up to the needle (green -> amber -> red), dim redline beyond
    let t = (ang - 135.0).rem_euclid(360.0) / 270.0; let inarc = t <= 1.0;
    let arc = r > 0.68 && r < 0.79 && inarc; let lit = arc && t <= TN; let col = ramp(t.clamp(0.0, 1.0));
    if lit { img = col } else if arc { img = if t > 0.84 { [92.0, 30.0, 32.0] } else { [36.0, 42.0, 50.0] } }
    if inarc && t <= TN { add(&mut img, col, (-((r - 0.735) / 0.07).powi(2)).exp() * 0.30) }
    // ticks: 9 majors + minor ticks between
    for (i, &(co, si, major, frac)) in ticks.iter().enumerate() { let _ = i;
        let (u, v) = (xx * co + yy * si, (-xx * si + yy * co).abs());
        if u > (if major { 0.54 } else { 0.585 }) && u < 0.645 && v < (if major { 0.016 } else { 0.007 }) {
            img = if frac <= TN { [225.0, 230.0, 236.0] } else if frac > 0.84 { [200.0, 70.0, 70.0] } else { [95.0, 104.0, 116.0] } } }
    // needle: tapered, red, with a short counter-weight tail; metallic hub on top
    let (u, v) = (xx * an.0 + yy * an.1, (-xx * an.1 + yy * an.0).abs());
    let wid = 0.030 * (1.0 - u.max(0.0) / 0.72).clamp(0.0, 1.0) + 0.004;
    if u > -0.14 && u < 0.70 && v < wid { img = [255.0, 72.0, 72.0] }
    if u > 0.0 && u < 0.7 { add(&mut img, [255.0, 60.0, 60.0], (-(v / 0.05).powi(2)).exp() * 0.18) }
    if r < 0.105 { let h = 150.0 + 90.0 * (1.0 - (xx + 0.03).hypot(yy + 0.03) / 0.1).clamp(0.0, 1.0); img = [h, h + 3.0, h + 8.0] }
    if r < 0.04 { img = [20.0, 22.0, 26.0] }
    // "V8" below the hub (V = 2 slanted bars, 8 = 2 rings)
    let (sc, oy) = (0.62, 0.46); let (gx, gy) = ((xx + 0.03 * sc) / sc, (yy - oy) / sc);
    let seg = |x0: f64, y0: f64, x1: f64, y1: f64, w: f64| { let (vx, vy) = (x1 - x0, y1 - y0);
        let q = (((gx - x0) * vx + (gy - y0) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0); (gx - (x0 + q * vx)).hypot(gy - (y0 + q * vy)) < w };
    let ring = |cx: f64, cy: f64, r0: f64, w: f64| ((gx - cx).hypot(gy - cy) - r0).abs() < w;
    if seg(-0.36, -0.17, -0.20, 0.20, 0.036) || seg(-0.04, -0.17, -0.20, 0.20, 0.036) || ring(0.19, -0.075, 0.075, 0.033) || ring(0.19, 0.095, 0.095, 0.033) { img = [240.0, 244.0, 248.0] }
    img.map(|v| v.clamp(0.0, 255.0))
}

fn icon(n: usize, safe: f64) -> Vec<u8> {
    let ss = if n >= 400 { 4 } else { 5 }; let nn = (n * ss) as f64; let c = (nn - 1.0) / 2.0; let rr = nn * safe / 2.0;
    let ticks: Vec<_> = (0..41).map(|i| { let a = (135.0 + 270.0 * i as f64 / 40.0).to_radians(); (a.cos(), a.sin(), i % 5 == 0, i as f64 / 40.0) }).collect();
    let an = (135.0 + 270.0 * TN).to_radians(); let an = (an.cos(), an.sin());
    let mut out = Vec::with_capacity(n * n * 3);
    for oy in 0..n { for ox in 0..n {
        let mut acc = [0.0; 3];
        for sy in 0..ss { for sx in 0..ss { let p = pixel((ox * ss + sx) as f64, (oy * ss + sy) as f64, nn, c, rr, &ticks, an); for i in 0..3 { acc[i] += p[i] } } }
        for v in acc { out.push((v / (ss * ss) as f64) as u8) }
    } }
    out
}

fn save(path: &str, n: usize, safe: f64) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), n as u32, n as u32);
    e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight); e.set_compression(png::Compression::High);
    e.write_header().unwrap().write_image_data(&icon(n, safe)).unwrap();
}
pub fn run(a: &[String]) {
    let d = a.first().map_or(".", |s| s.as_str());
    for (name, n, safe) in [("icon-192", 192, 0.92), ("icon-512", 512, 0.92), ("icon-maskable-512", 512, 0.66), ("apple-touch-icon", 180, 0.92)] { save(&format!("{d}/{name}.png"), n, safe) }
}
