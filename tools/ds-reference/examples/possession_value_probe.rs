#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the engine's side of
//! `probes/wyscout_possession_value.py`. (1) For every act of a side, by the
//! tenth of the length it is played from (from the side's own goal) and
//! flank or inside, the share of those acts after which the same possession
//! has a shot, and a goal; a possession is the run of a side's acts until the
//! other side acts. (2) The share of open-play passes played forward by more
//! than 5 m, by the passing side's score and the time.
//!
//! `possession_value_probe [first last]`
use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_stats::EventType;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    // (tenth, flank) -> (acts, shot after, goal after)
    let mut zone: BTreeMap<(i32, bool), (u64, u64, u64)> = BTreeMap::new();
    // (state, late) -> (passes, forward)
    let mut fwd: BTreeMap<(&str, bool), (u64, u64)> = BTreeMap::new();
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
        // The acts on the ball, in order: (home side?, x along his attack, y, is a shot, is a goal, event index).
        let on_ball = |t: EventType| {
            matches!(
                t,
                EventType::Pass | EventType::Shot | EventType::Clearance | EventType::Dribble
            )
        };
        let mut acts: Vec<(bool, i32, i32, bool, usize)> = Vec::new();
        let mut goal_events: Vec<(bool, usize)> = Vec::new();
        for (i, e) in ev.iter().enumerate() {
            let Some(ActorId::Player(p)) = e.actor else {
                continue;
            };
            let home = p.slot() < 100;
            if e.event_type == EventType::Goal {
                // The actor of a Goal is who last touched the ball: an own
                // goal belongs to the other side, as in the score below.
                let own = e.fields.get("own_goal").and_then(|v| v.as_bool()) == Some(true);
                goal_events.push((home != own, i));
            }
            if !on_ball(e.event_type) {
                continue;
            }
            let Some(a) = recs[tick_of[i]].agents.iter().find(|a| a.id == p) else {
                continue;
            };
            let x = if home {
                a.position.0
            } else {
                length - a.position.0
            };
            acts.push((home, x, a.position.1, e.event_type == EventType::Shot, i));
        }
        // Possessions: runs of the same side.
        let mut start = 0;
        while start < acts.len() {
            let side = acts[start].0;
            let mut end = start;
            while end + 1 < acts.len() && acts[end + 1].0 == side {
                end += 1;
            }
            let run = &acts[start..=end];
            // The other side's next on-ball act ends the possession: a goal
            // after it belongs to that later possession, not to this one.
            let next_ev = acts.get(end + 1).map_or(ev.len(), |a| a.4);
            for (j, a) in run.iter().enumerate() {
                let shot = run[j..].iter().any(|b| b.3);
                // A goal of this side after this act, before that next act.
                let goal = goal_events
                    .iter()
                    .any(|(h, gi)| *h == side && *gi > a.4 && *gi < next_ev);
                let tenth = ((a.1.clamp(0, length - 1) * 10) / length) as i32;
                let flank = a.2 * 5 < width || a.2 * 5 > 4 * width;
                let z = zone.entry((tenth, flank)).or_default();
                z.0 += 1;
                z.1 += u64::from(shot);
                z.2 += u64::from(goal);
            }
            start = end + 1;
        }
        // Forward passes by score and time.
        let (mut hg, mut ag) = (0i32, 0i32);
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
            let Some(ActorId::Player(p)) = e.actor else {
                continue;
            };
            let home = p.slot() < 100;
            if e.event_type == EventType::Goal {
                let own = e.fields.get("own_goal").and_then(|v| v.as_bool()) == Some(true);
                if home != own {
                    hg += 1;
                } else {
                    ag += 1;
                }
                continue;
            }
            if e.event_type != EventType::Pass {
                continue;
            }
            if std::mem::replace(&mut restart, false) {
                continue;
            }
            let Some(a) = recs[tick_of[i]].agents.iter().find(|a| a.id == p) else {
                continue;
            };
            let next = (i + 1..ev.len()).find(|&j| {
                matches!(
                    ev[j].event_type,
                    EventType::Pass
                        | EventType::Shot
                        | EventType::Duel
                        | EventType::Clearance
                        | EventType::Interception
                        | EventType::ThrowIn
                        | EventType::Corner
                        | EventType::GoalKick
                )
            });
            let Some(j) = next else { continue };
            let to = recs[tick_of[j]].ball.position.0;
            let dx = if home {
                to - a.position.0
            } else {
                a.position.0 - to
            };
            let diff = if home { hg - ag } else { ag - hg };
            let state = if diff > 0 {
                "ahead"
            } else if diff < 0 {
                "behind"
            } else {
                "level"
            };
            // `timestamp_minute` is within the half; the half's offset makes
            // it the match minute (the "last 15 + added" of the real probe).
            let minute = u32::from(e.half.offset_minutes()) + u32::from(e.timestamp_minute);
            let late = minute >= 75;
            let f = fwd.entry((state, late)).or_default();
            f.0 += 1;
            f.1 += u64::from(dx > 500);
        }
    }
    println!("1. the value of a possession by zone (a tenth of the length from the own goal)");
    println!("tenth   side     acts      shot after  goal after");
    for ((t, flank), (n, s, g)) in &zone {
        println!(
            "{:3}-{:3}% {:7} {:8}   {:6.2}%    {:6.3}%",
            t * 10,
            t * 10 + 10,
            if *flank { "flank" } else { "inside" },
            n,
            *s as f64 * 100.0 / (*n).max(1) as f64,
            *g as f64 * 100.0 / (*n).max(1) as f64
        );
    }
    println!("\n2. forward passes (> 5 m) by the passing side's score and the time");
    for ((state, late), (n, f)) in &fwd {
        println!(
            "  {:7} {:16} {:7} passes   forward {:5.1}%",
            state,
            if *late { "last 15 + added" } else { "first 75" },
            n,
            *f as f64 * 100.0 / (*n).max(1) as f64
        );
    }
}
