#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: completed passes (the ball from one man to a
//! teammate, from the record) by tenth of the width they start and end in,
//! folded on the nearer touchline: tenth 1 is the outer one.
fn tenth(y: i32, width: i32) -> usize {
    let d = y.min(width - y).max(0);
    ((d * 10 / width) as usize).min(4) + 1
}

fn main() {
    let seeds: Vec<u64> = (42..=61).collect();
    let mut from = [0i64; 6];
    let mut to_outer = [0i64; 6];
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let width = i32::from(m.pitch.width_m) * 100;
        let (_, rec) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let mut last: Option<(ds_core::ids::PlayerId, (i32, i32))> = None;
        for t in &rec {
            let Some(c) = t.carrier else { continue };
            let at = (t.ball.position.0, t.ball.position.1);
            if let Some((p, start)) = last {
                if p != c && (p.slot() < 100) == (c.slot() < 100) {
                    // a completed pass, kept on the same side of the pitch
                    let same_side = (start.1 < width / 2) == (at.1 < width / 2);
                    let f = tenth(start.1, width);
                    from[f] += 1;
                    if same_side && tenth(at.1, width) == 1 {
                        to_outer[f] += 1;
                    }
                }
            }
            last = Some((c, at));
        }
    }
    println!("engine: completed passes from tenth k reaching the outer tenth of its side");
    for k in 1..=5 {
        println!(
            "  from tenth {k}: {:6.2}% of {}",
            to_outer[k] as f64 * 100.0 / from[k].max(1) as f64,
            from[k]
        );
    }
}
