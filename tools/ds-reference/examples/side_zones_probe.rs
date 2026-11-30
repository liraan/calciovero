#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: where each side has the ball, by third of the
//! pitch along its own attack, and how far its block stands, from the
//! record. With no home advantage the two sides should look alike.
fn main() {
    let seeds: Vec<u64> = (42..=61).collect();
    let mut zone = [[0u64; 3]; 2];
    // the defending side's deepest outfield man, along its own goal, cm
    let mut deep = [(0f64, 0u64); 2];
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let length = i32::from(m.pitch.length_m) * 100;
        let (_, rec) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        for t in &rec {
            let Some(c) = t.carrier else { continue };
            let home = c.slot() < 100;
            let x = t.ball.position.0;
            let along = if home { x } else { length - x };
            let third = ((along.clamp(0, length - 1) * 3) / length) as usize;
            zone[usize::from(!home)][third] += 1;
            // the other side's last man, measured from its own goal
            let def_home = !home;
            let last = t
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) == def_home && a.id.slot() % 100 != 0)
                .map(|a| {
                    if def_home {
                        a.position.0
                    } else {
                        length - a.position.0
                    }
                })
                .min();
            if let Some(l) = last {
                let s = usize::from(!def_home);
                deep[s].0 += f64::from(l);
                deep[s].1 += 1;
            }
        }
    }
    for (s, name) in ["home", "away"].iter().enumerate() {
        let tot: u64 = zone[s].iter().sum();
        println!(
            "{name} on the ball {} ticks: own third {:.1}%, middle {:.1}%, attacking third {:.1}%",
            tot,
            zone[s][0] as f64 * 100.0 / tot as f64,
            zone[s][1] as f64 * 100.0 / tot as f64,
            zone[s][2] as f64 * 100.0 / tot as f64
        );
        println!(
            "  {name} defending: its last man {:.1} m from its own goal",
            deep[s].0 / deep[s].1.max(1) as f64 / 100.0
        );
    }
}
