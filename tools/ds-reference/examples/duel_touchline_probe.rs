#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: where the engine's ground duels happen, and
//! how often the ball goes out for a throw-in right after one.

use ds_stats::EventType;

fn flag(e: &ds_stats::MatchEvent, k: &str) -> bool {
    e.fields.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn main() {
    let seeds: Vec<u64> = (42..=61).collect();
    let n = seeds.len() as f64;
    let bins = [500, 1000, 2000, i32::MAX];
    let mut at = [0i64; 4];
    let (mut duels, mut out_after, mut loose, mut loose_out) = (0i64, 0i64, 0i64, 0i64);
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let width = i32::from(m.pitch.width_m) * 100;
        let (r, rec) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        let mut ball_at = vec![(0, 0); ev.len()];
        for t in &rec {
            for i in t.events.clone() {
                ball_at[i] = (t.ball.position.0, t.ball.position.1);
            }
        }
        for (i, e) in ev.iter().enumerate() {
            if e.event_type != EventType::Duel
                || flag(e, "aerial")
                || e.half == ds_stats::Half::Shootout
            {
                continue;
            }
            duels += 1;
            let y = ball_at[i].1;
            let d = y.min(width - y).max(0);
            let b = bins.iter().position(|&lim| d < lim).unwrap();
            at[b] += 1;
            // next act that is not a bookkeeping label of the same contact
            let next = ev[i + 1..]
                .iter()
                .find(|p| !matches!(p.event_type, EventType::Tackle | EventType::Dribble));
            let out = next.is_some_and(|p| p.event_type == EventType::ThrowIn);
            if out {
                out_after += 1;
            }
            if flag(e, "loose") {
                loose += 1;
                if out {
                    loose_out += 1;
                }
            }
        }
    }
    println!("engine ground duels: {:.2}/match", duels as f64 / n);
    let lab = ["<5 m", "5-10 m", "10-20 m", ">20 m"];
    for k in 0..4 {
        println!(
            "  ball {:8} from the touchline {:6.2}%",
            lab[k],
            at[k] as f64 * 100.0 / duels as f64
        );
    }
    println!(
        "  next act a throw-in: {:.2}% ({:.2}/match); loose {:.2}/match, of them out {:.2}%",
        out_after as f64 * 100.0 / duels as f64,
        out_after as f64 / n,
        loose as f64 / n,
        loose_out as f64 * 100.0 / loose.max(1) as f64
    );
}
