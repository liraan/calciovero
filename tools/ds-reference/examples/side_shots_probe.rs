#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the shots of each side, by distance from the
//! goal it attacks and by on-target share, from the `Shot` events.

use ds_core::ids::ActorId;
use ds_stats::EventType;

fn main() {
    let seeds: Vec<u64> = (42..=81).collect();
    // [side][bin] = (shots, on target)
    let mut t = [[(0u32, 0u32); 5]; 2];
    let mut dist_sum = [0.0f64; 2];
    let mut n = [0u32; 2];
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let length = f64::from(m.pitch.length_m) * 100.0;
        let width = f64::from(m.pitch.width_m) * 100.0;
        let r = ds_match::simulate_from_seed(&m, seed, ds_match::MatchConfig::default());
        for e in r.events.events() {
            if e.event_type != EventType::Shot || e.half == ds_stats::Half::Shootout {
                continue;
            }
            let Some(ActorId::Player(p)) = e.actor else {
                continue;
            };
            let home = p.slot() < 100;
            let fx = e.fields["from"]["x"].as_f64().unwrap_or(0.0);
            let fy = e.fields["from"]["y"].as_f64().unwrap_or(0.0);
            let gx = if home { length } else { 0.0 };
            let d = ((gx - fx).powi(2) + (width / 2.0 - fy).powi(2)).sqrt() / 100.0;
            let b = [11.0, 16.5, 25.0, 35.0, f64::MAX]
                .iter()
                .position(|l| d < *l)
                .unwrap();
            let s = usize::from(!home);
            t[s][b].0 += 1;
            if e.fields["on_target"].as_bool() == Some(true) {
                t[s][b].1 += 1;
            }
            dist_sum[s] += d;
            n[s] += 1;
        }
    }
    let lab = ["<11 m", "11-16.5", "16.5-25", "25-35", ">35 m"];
    for (s, name) in ["home", "away"].iter().enumerate() {
        println!(
            "{name}: {} shots, mean distance {:.1} m",
            n[s],
            dist_sum[s] / f64::from(n[s].max(1))
        );
        for b in 0..5 {
            let (k, on) = t[s][b];
            println!(
                "  {:8} {:4} shots, on target {:5.1}%",
                lab[b],
                k,
                f64::from(on) * 100.0 / f64::from(k.max(1))
            );
        }
    }
}
