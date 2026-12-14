//! pv8: analysis/dev tools for PocketV8 (replaces the former Python scripts). `pv8 help` lists subcommands.
mod dsp; mod icons; mod realism; mod serve; mod tools;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let rest = if a.is_empty() { &a[..] } else { &a[1..] };
    match a.first().map(|s| s.as_str()) {
        Some("realism") => realism::run(rest), Some("analyze") => tools::analyze(rest), Some("diag") => tools::diag(rest),
        Some("loadsplit") => tools::loadsplit(rest), Some("onoff") => tools::onoff(rest), Some("resonance") => tools::resonance(rest),
        Some("fit") => tools::fit(rest), Some("timeline") => tools::timeline(rest), Some("serve") => serve::run(rest), Some("icons") => icons::run(rest), Some("rpmtrack") => tools::rpmtrack(rest), Some("mkloops") => tools::mkloops(rest), Some("mkorders") => tools::mkorders(rest),
        _ => { eprintln!("usage: pv8 <realism|analyze|diag|loadsplit|onoff|resonance|fit|timeline|serve|icons|rpmtrack|mkloops> ... (see tools/README.md)"); std::process::exit(2) }
    }
}
