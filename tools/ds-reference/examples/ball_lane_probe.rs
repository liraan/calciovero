#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: how far from the touchline the ball is at the
//! carrier's feet, and how near a touchline the side with the ball has a man.
fn main() {
    let seeds: Vec<u64> = (42..=61).collect();
    let mut at = [0i64; 4];
    let mut tot = 0i64;
    let mut nearest: Vec<i32> = Vec::new();
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let width = i32::from(m.pitch.width_m) * 100;
        let (_, rec) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        for t in &rec {
            let Some(c) = t.carrier else { continue };
            let y = t.ball.position.1;
            let d = y.min(width - y).max(0);
            let b = [500, 1000, 2000, i32::MAX]
                .iter()
                .position(|&l| d < l)
                .unwrap();
            at[b] += 1;
            tot += 1;
            let home = c.slot() < 100;
            // the possession side's man nearest a touchline, keepers out
            if let Some(n) = t
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) == home && a.id.slot() % 100 != 0)
                .map(|a| a.position.1.min(width - a.position.1).max(0))
                .min()
            {
                nearest.push(n);
            }
        }
    }
    let lab = ["<5", "5-10", "10-20", ">20"];
    println!("engine, ticks with a carrier: ball from the touchline");
    for k in 0..4 {
        println!(
            "  {:6} m {:6.2}%",
            lab[k],
            at[k] as f64 * 100.0 / tot as f64
        );
    }
    nearest.sort_unstable();
    println!(
        "with the ball, the side's man nearest a touchline: median {:.1} m",
        f64::from(nearest[nearest.len() / 2]) / 100.0
    );
}
