#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the engine's side of
//! `probes/statsbomb_defending_shape.py`, with the same window (the men
//! within 35 m of the ball). (1) For every open-play pass, the opponents
//! within 2 m of its line between the passer and where it ends, and whether
//! it is complete; (2) for every open-play pass in the passer's attacking
//! half, the distance from each opponent left in the passer's own half to
//! the nearest team-mate of the passer; (3) the share of shots blocked.
//!
//! `defending_shape_probe [first last]`
use ds_core::ids::ActorId;
use ds_stats::EventType;

const WINDOW_CM: f64 = 3500.0;
const LANE_CM: f64 = 200.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    let mut lanes = [[0u64; 2]; 3];
    let mut prevent: Vec<f64> = Vec::new();
    let (mut shots, mut blocked) = (0u64, 0u64);
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let length = i32::from(m.pitch.length_m) * 100;
        let (r, recs) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        let mut tick_of = vec![0usize; ev.len()];
        for (i, rec) in recs.iter().enumerate() {
            for k in rec.events.start..rec.events.end {
                tick_of[k] = i;
            }
        }
        let mut restart = false;
        for (i, e) in ev.iter().enumerate() {
            if matches!(
                e.event_type,
                EventType::Corner
                    | EventType::FreeKick
                    | EventType::GoalKick
                    | EventType::ThrowIn
                    | EventType::KickOff
            ) {
                restart = true;
                continue;
            }
            if e.event_type == EventType::Shot {
                restart = false;
                shots += 1;
                if ev[i + 1..]
                    .iter()
                    .find(|n| !matches!(n.event_type, EventType::Pressure))
                    .is_some_and(|n| n.event_type == EventType::Block)
                {
                    blocked += 1;
                }
                continue;
            }
            if e.event_type != EventType::Pass {
                continue;
            }
            if std::mem::replace(&mut restart, false) {
                continue;
            }
            let Some(ActorId::Player(passer)) = e.actor else {
                continue;
            };
            let home = passer.slot() < 100;
            let rec = &recs[tick_of[i]];
            let ball = (rec.ball.position.0, rec.ball.position.1);
            let dist =
                |a: (i32, i32), b: (i32, i32)| f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1));
            let near = |p: (i32, i32)| dist(p, ball) <= WINDOW_CM;
            let opps: Vec<(i32, i32)> = rec
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) != home)
                .map(|a| (a.position.0, a.position.1))
                .filter(|p| near(*p))
                .collect();
            let mates: Vec<(i32, i32)> = rec
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) == home && a.id != passer)
                .map(|a| (a.position.0, a.position.1))
                .filter(|p| near(*p))
                .collect();
            let next = (i + 1..ev.len()).find(|&j| {
                matches!(
                    ev[j].event_type,
                    EventType::Pass
                        | EventType::Shot
                        | EventType::Duel
                        | EventType::Clearance
                        | EventType::Interception
                        | EventType::Block
                        | EventType::ThrowIn
                        | EventType::Corner
                        | EventType::GoalKick
                )
            });
            let Some(j) = next else { continue };
            let end = recs[tick_of[j]].ball.position;
            let end = (end.0, end.1);
            let (dx, dy) = (f64::from(end.0 - ball.0), f64::from(end.1 - ball.1));
            let l2 = dx * dx + dy * dy;
            let mut n = 0usize;
            if l2 > 0.0 {
                for o in &opps {
                    let t = (f64::from(o.0 - ball.0) * dx + f64::from(o.1 - ball.1) * dy) / l2;
                    if t > 0.05 && t < 0.95 {
                        let (px, py) = (f64::from(ball.0) + t * dx, f64::from(ball.1) + t * dy);
                        if (f64::from(o.0) - px).hypot(f64::from(o.1) - py) <= LANE_CM {
                            n += 1;
                        }
                    }
                }
            }
            let n = n.min(2);
            lanes[n][0] += 1;
            if e.fields.get("complete").and_then(|v| v.as_bool()) == Some(true) {
                lanes[n][1] += 1;
            }
            let along = |x: i32| if home { x } else { length - x };
            if along(ball.0) * 2 > length {
                for o in &opps {
                    if along(o.0) * 2 < length && !mates.is_empty() {
                        let d = mates
                            .iter()
                            .map(|m| dist(*o, *m))
                            .fold(f64::INFINITY, f64::min);
                        prevent.push(d / 100.0);
                    }
                }
            }
        }
    }
    println!("1. opponents within 2 m of the pass line (open play)");
    let total: u64 = lanes.iter().map(|l| l[0]).sum();
    for (n, l) in lanes.iter().enumerate() {
        println!(
            "  {}{} men in the lane: {:5.1}% of the passes, complete {:5.1}%",
            n,
            if n == 2 { "+" } else { " " },
            l[0] as f64 * 100.0 / total.max(1) as f64,
            l[1] as f64 * 100.0 / l[0].max(1) as f64
        );
    }
    prevent.sort_by(|a, b| a.total_cmp(b));
    if !prevent.is_empty() {
        println!(
            "2. preventive marking: median {:.1} m, within 5 m {:.1}% ({} cases)",
            prevent[prevent.len() / 2],
            prevent.iter().filter(|d| **d <= 5.0).count() as f64 * 100.0 / prevent.len() as f64,
            prevent.len()
        );
    }
    println!(
        "3. shots blocked: {:.1}% of {}",
        blocked as f64 * 100.0 / shots.max(1) as f64,
        shots
    );
}
