#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the match statistics split by side, home and
//! away, with the same counting rules as `compare` (`count_by_actor`). With
//! no home advantage in the model the two columns should be about level;
//! the first row where they part is where the asymmetry is born.

use ds_core::ids::ActorId;
use ds_reference::Metric;
use ds_reference::engine::count_by_actor;

fn main() {
    let seeds: Vec<u64> = (42..=81).collect();
    let n = seeds.len() as f64;
    let mut home = [0.0f64; 64];
    let mut away = [0.0f64; 64];
    let (mut poss_home, mut poss_total) = (0u64, 0u64);
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let (r, rec) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        for t in &rec {
            if let Some(c) = t.carrier {
                poss_total += 1;
                if c.slot() < 100 {
                    poss_home += 1;
                }
            }
        }
        for (actor, c) in count_by_actor(r.events.events()) {
            let ActorId::Player(p) = actor else { continue };
            let side = if p.slot() < 100 { &mut home } else { &mut away };
            for (i, m) in Metric::ALL.iter().enumerate() {
                side[i] += c.get(*m);
            }
        }
    }
    println!("{} friendlies, seeds 42..81, per match", seeds.len());
    println!(
        "possession (ticks with a carrier): home {:.1}%",
        poss_home as f64 * 100.0 / poss_total.max(1) as f64
    );
    println!("{:28} {:>9} {:>9}", "metric", "home", "away");
    for (i, m) in Metric::ALL.iter().enumerate() {
        if home[i] == 0.0 && away[i] == 0.0 {
            continue;
        }
        println!("{:28} {:9.2} {:9.2}", m.key(), home[i] / n, away[i] / n);
    }
}
