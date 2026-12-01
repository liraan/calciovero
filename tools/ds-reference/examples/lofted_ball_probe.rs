#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the balls played high, and what happens where
//! they come down. For each pass whose flight rises above a man's head, the
//! kind of pass (restart kick, cross, other), how it ends (the next act on
//! the ball) and how many opponents and mates of the passer are within a
//! contest's reach of the ball at that moment. It tells "few high balls"
//! apart from "nobody goes to contest them" (OI-102).
//!
//! `lofted_ball_probe [first last]`
use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_stats::EventType;

/// Above a man's head, cm.
const HIGH_CM: i32 = 250;
/// Within a contest's reach of the ball, cm (a reach and a body's width).
const NEAR_CM: i64 = 300;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(51);
    let matches = (last - first + 1) as f64;
    let mut passes = 0u64;
    let mut high = 0u64;
    // kind -> (count, ended in an aerial duel, mean opponents near, mean mates near)
    let mut by_kind: BTreeMap<&'static str, (u64, u64, u64, u64)> = BTreeMap::new();
    let mut ends: BTreeMap<String, u64> = BTreeMap::new();
    let mut opp_hist = [0u64; 4];
    let mut aerial_duels = 0u64;
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let (r, recs) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        aerial_duels += ev
            .iter()
            .filter(|e| {
                e.event_type == EventType::Duel
                    && e.fields.get("aerial").and_then(|v| v.as_bool()) == Some(true)
            })
            .count() as u64;
        // The tick of every event.
        let mut tick_of = vec![0usize; ev.len()];
        for (i, rec) in recs.iter().enumerate() {
            for k in rec.events.start..rec.events.end {
                tick_of[k] = i;
            }
        }
        let on_ball = |t: EventType| {
            matches!(
                t,
                EventType::Pass
                    | EventType::Shot
                    | EventType::Duel
                    | EventType::Clearance
                    | EventType::Interception
                    | EventType::Block
                    | EventType::Save
                    | EventType::ThrowIn
                    | EventType::Corner
                    | EventType::GoalKick
                    | EventType::FreeKick
                    | EventType::Foul
            )
        };
        let mut restart = false;
        for (i, e) in ev.iter().enumerate() {
            if matches!(
                e.event_type,
                EventType::Corner | EventType::FreeKick | EventType::GoalKick | EventType::ThrowIn
            ) {
                restart = true;
                continue;
            }
            if e.event_type != EventType::Pass {
                continue;
            }
            let was_restart = std::mem::replace(&mut restart, false);
            passes += 1;
            let Some(ActorId::Player(passer)) = e.actor else {
                continue;
            };
            let passer_home = passer.slot() < 100;
            // The pass's flight: from its tick to the next act on the ball.
            let start = tick_of[i];
            let next = (i + 1..ev.len()).find(|&j| on_ball(ev[j].event_type));
            let end = next.map_or(recs.len() - 1, |j| tick_of[j]);
            let peak = recs[start..=end.min(recs.len() - 1)]
                .iter()
                .map(|t| t.ball.position.2)
                .max()
                .unwrap_or(0);
            if peak < HIGH_CM {
                continue;
            }
            high += 1;
            let cross = e.fields.get("cross").and_then(|v| v.as_bool()) == Some(true);
            let kind = if was_restart {
                "restart kick"
            } else if cross {
                "open-play cross"
            } else {
                "other high pass"
            };
            // Who is near the ball at the moment it is next played.
            let at = &recs[end.min(recs.len() - 1)];
            let ball = (at.ball.position.0, at.ball.position.1);
            let near = |home: bool| {
                at.agents
                    .iter()
                    .filter(|a| (a.id.slot() < 100) == home)
                    .filter(|a| {
                        let (dx, dy) = (
                            i64::from(a.position.0 - ball.0),
                            i64::from(a.position.1 - ball.1),
                        );
                        dx * dx + dy * dy <= NEAR_CM * NEAR_CM
                    })
                    .count() as u64
            };
            let (opp, mates) = (near(!passer_home), near(passer_home));
            opp_hist[(opp as usize).min(3)] += 1;
            let label = next.map_or("none".to_owned(), |j| {
                let n = &ev[j];
                if n.event_type == EventType::Duel {
                    if n.fields.get("aerial").and_then(|v| v.as_bool()) == Some(true) {
                        "aerial duel".to_owned()
                    } else {
                        "ground duel".to_owned()
                    }
                } else {
                    format!("{:?}", n.event_type)
                }
            });
            let aerial = label == "aerial duel";
            *ends.entry(label).or_default() += 1;
            let k = by_kind.entry(kind).or_default();
            k.0 += 1;
            k.1 += u64::from(aerial);
            k.2 += opp;
            k.3 += mates;
        }
    }
    println!(
        "{} matches: passes {:.1}/match, high (peak >= {HIGH_CM} cm) {:.1}/match, aerial duels {:.2}/match",
        matches as u64,
        passes as f64 / matches,
        high as f64 / matches,
        aerial_duels as f64 / matches
    );
    for (kind, (n, a, o, mt)) in &by_kind {
        let n1 = (*n).max(1) as f64;
        println!(
            "  {kind:16} {:6.1}/match  ended in an aerial duel {:5.1}%  opponents near {:.2}  mates near {:.2}",
            *n as f64 / matches,
            *a as f64 * 100.0 / n1,
            *o as f64 / n1,
            *mt as f64 / n1
        );
    }
    let h: u64 = opp_hist.iter().sum();
    println!(
        "  opponents within {NEAR_CM} cm where it comes down: 0 {:.1}%  1 {:.1}%  2 {:.1}%  3+ {:.1}%",
        opp_hist[0] as f64 * 100.0 / h.max(1) as f64,
        opp_hist[1] as f64 * 100.0 / h.max(1) as f64,
        opp_hist[2] as f64 * 100.0 / h.max(1) as f64,
        opp_hist[3] as f64 * 100.0 / h.max(1) as f64
    );
    let mut v: Vec<_> = ends.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("  the next act after a high pass:");
    for (k, n) in v.iter().take(8) {
        println!("    {k:16} {:5.1}%", *n as f64 * 100.0 / high.max(1) as f64);
    }
}
