#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: how free the men ahead of the ball are when a
//! pass is played — the engine's side of `probes/statsbomb_receiver_room.py`,
//! with the same zones and the same window (only the men within 35 m of the
//! ball, as a camera sees them).
//!
//! `receiver_room_probe [first last]`
use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_stats::EventType;

const WINDOW_CM: f64 = 3500.0;

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

fn share(v: &[f64], k: f64) -> f64 {
    v.iter().filter(|x| **x > k).count() as f64 * 100.0 / v.len().max(1) as f64
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    let mut ahead: BTreeMap<(&str, &str), Vec<f64>> = BTreeMap::new();
    let mut receiver: BTreeMap<(&str, &str), Vec<f64>> = BTreeMap::new();
    let mut passes = 0u64;
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let length = i32::from(m.pitch.length_m) * 100;
        let width = i32::from(m.pitch.width_m) * 100;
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
            if e.event_type != EventType::Pass {
                continue;
            }
            if std::mem::replace(&mut restart, false) {
                continue;
            }
            let Some(ActorId::Player(passer)) = e.actor else {
                continue;
            };
            passes += 1;
            let home = passer.slot() < 100;
            let rec = &recs[tick_of[i]];
            let ball = (rec.ball.position.0, rec.ball.position.1);
            let along = |x: i32| if home { x } else { length - x };
            let bx = along(ball.0);
            let depth = if bx * 3 < length {
                "own third"
            } else if bx * 3 < 2 * length {
                "middle third"
            } else {
                "final third"
            };
            let side = if ball.1 * 5 < width || ball.1 * 5 > 4 * width {
                "flank"
            } else {
                "inside"
            };
            let dist =
                |a: (i32, i32), b: (i32, i32)| f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1));
            let near = |p: (i32, i32)| dist(p, ball) <= WINDOW_CM;
            let mates: Vec<(i32, i32)> = rec
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) == home && a.id != passer)
                .map(|a| (a.position.0, a.position.1))
                .filter(|p| near(*p))
                .collect();
            let opps: Vec<(i32, i32)> = rec
                .agents
                .iter()
                .filter(|a| (a.id.slot() < 100) != home)
                .map(|a| (a.position.0, a.position.1))
                .filter(|p| near(*p))
                .collect();
            if opps.is_empty() {
                continue;
            }
            let room = |p: (i32, i32)| {
                opps.iter()
                    .map(|o| dist(p, *o))
                    .fold(f64::INFINITY, f64::min)
                    / 100.0
            };
            for p in &mates {
                if along(p.0) - bx > 500 {
                    ahead.entry((depth, side)).or_default().push(room(*p));
                }
            }
            // The pass's end: where the ball is at the next act on it.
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
            if let Some(j) = next {
                let end = recs[tick_of[j].min(recs.len() - 1)].ball.position;
                let end = (end.0, end.1);
                if along(end.0) - bx > 500 && !mates.is_empty() {
                    let target = mates
                        .iter()
                        .copied()
                        .min_by(|a, b| dist(*a, end).total_cmp(&dist(*b, end)))
                        .unwrap();
                    receiver
                        .entry((depth, side))
                        .or_default()
                        .push(room(target));
                }
            }
        }
    }
    println!("{passes} open-play passes");
    println!(
        "zone of the ball        mates ahead: n  median room  >5 m  >10 m  | forward pass receiver: n  median room  >5 m"
    );
    for (z, a) in &mut ahead {
        let (s5, s10, n) = (share(a, 5.0), share(a, 10.0), a.len());
        let med = median(a);
        let mut r = receiver.get(z).cloned().unwrap_or_default();
        let (rn, r5) = (r.len(), share(&r, 5.0));
        let rmed = median(&mut r);
        println!(
            "{:12} {:7}  {:7}  {:6.2} m  {:5.1}%  {:5.1}%  |  {:6}  {:6.2} m  {:5.1}%",
            z.0, z.1, n, med, s5, s10, rn, rmed, r5
        );
    }
}
