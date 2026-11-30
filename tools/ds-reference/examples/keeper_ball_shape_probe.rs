#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: where each side's back four stand while its own
//! keeper has the ball, in the side's own frame (depth from its own goal
//! line, distance from the nearer touchline). If the two sides differ, the
//! build-up is not mirror-exact.
//!
//! `keeper_ball_shape_probe [first last]`
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(51);
    // [side][slot 1..=4] -> (sum depth, sum from touchline, n), and the count
    // of ticks a back stands within 3 m of his own goal line.
    let mut acc = [[(0i64, 0i64, 0i64); 5]; 2];
    let mut on_line = [0u64; 2];
    let mut keeper_ticks = [0u64; 2];
    // The opponents while this side's keeper has the ball, in this side's
    // frame: (sum depth, n) by the opponent's number 1..=10.
    let mut opp = [[(0i64, 0i64); 11]; 2];
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let (_, recs) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        for t in &recs {
            let Some(c) = t.carrier else { continue };
            if c.slot() % 100 != 0 {
                continue;
            }
            let side = usize::from(c.slot() >= 100);
            keeper_ticks[side] += 1;
            for a in &t.agents {
                if usize::from(a.id.slot() >= 100) != side {
                    let n = (a.id.slot() % 100) as usize;
                    if (1..=10).contains(&n) {
                        let depth = if side == 0 {
                            a.position.0
                        } else {
                            10500 - a.position.0
                        };
                        opp[side][n].0 += i64::from(depth);
                        opp[side][n].1 += 1;
                    }
                    continue;
                }
                let n = (a.id.slot() % 100) as usize;
                if !(1..=4).contains(&n) {
                    continue;
                }
                let depth = if side == 0 {
                    a.position.0
                } else {
                    10500 - a.position.0
                };
                let wide = a.position.1.min(6800 - a.position.1);
                let e = &mut acc[side][n];
                e.0 += i64::from(depth);
                e.1 += i64::from(wide);
                e.2 += 1;
                if depth < 300 {
                    on_line[side] += 1;
                }
            }
        }
    }
    for (s, name) in ["home", "away"].iter().enumerate() {
        println!(
            "{name}: keeper on the ball {} ticks, a back within 3 m of his goal line {} back-ticks",
            keeper_ticks[s], on_line[s]
        );
        for n in 1..=4 {
            let (d, w, k) = acc[s][n];
            let k = k.max(1);
            println!(
                "  back {n}: depth {} cm, from touchline {} cm",
                d / k,
                w / k
            );
        }
        let o: Vec<String> = (1..=10)
            .map(|n| format!("{n}:{}", opp[s][n].0 / opp[s][n].1.max(1)))
            .collect();
        println!("  opponents' depth in this frame: {}", o.join(" "));
    }
}
