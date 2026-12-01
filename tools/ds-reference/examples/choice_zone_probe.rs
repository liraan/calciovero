#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: what the man on the ball does, by zone, from the
//! record — the engine's side of `probes/wyscout_choice_by_zone.py`, with the
//! same zones (thirds of the length from the acting side's own goal, flank
//! the outer fifth of the width) and the same kinds, counted as acts done:
//!
//!     P  a ground pass          L  a ball in the air (peak above a head)
//!     X  of which a cross       T  a through ball
//!     S  a shot                 K  a clearance
//!
//! Carries are left out on both sides: Wyscout writes only some of them.
//! Open play only: the pass that takes a restart is left out.
//!
//! `choice_zone_probe [first last]`
use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_stats::EventType;

const HIGH_CM: i32 = 250;
const ORDER: [char; 6] = ['P', 'L', 'X', 'T', 'S', 'K'];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    let matches = (last - first + 1) as f64;
    let mut count: BTreeMap<(&'static str, &'static str), BTreeMap<char, u64>> = BTreeMap::new();
    // Where the passes go, by zone: forward, across, back by more than 5 m
    // along the length (the ball at the next act on it).
    let mut way: BTreeMap<(&'static str, &'static str), [u64; 3]> = BTreeMap::new();
    // Of those, how many were complete (the pass's own `complete` field).
    let mut done: BTreeMap<(&'static str, &'static str), [u64; 3]> = BTreeMap::new();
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
                EventType::Corner
                    | EventType::FreeKick
                    | EventType::GoalKick
                    | EventType::ThrowIn
                    | EventType::KickOff
            ) {
                restart = true;
                continue;
            }
            let kind = match e.event_type {
                EventType::Pass => {
                    if std::mem::replace(&mut restart, false) {
                        continue;
                    }
                    let flag = |k: &str| e.fields.get(k).and_then(|v| v.as_bool()) == Some(true);
                    let start = tick_of[i];
                    let next = (i + 1..ev.len()).find(|&j| on_ball(ev[j].event_type));
                    let end = next
                        .map_or(recs.len() - 1, |j| tick_of[j])
                        .min(recs.len() - 1);
                    let peak = recs[start..=end]
                        .iter()
                        .map(|t| t.ball.position.2)
                        .max()
                        .unwrap_or(0);
                    if flag("cross") {
                        'X'
                    } else if flag("through") {
                        'T'
                    } else if peak >= HIGH_CM {
                        'L'
                    } else {
                        'P'
                    }
                }
                EventType::Shot => {
                    if std::mem::replace(&mut restart, false) {
                        continue;
                    }
                    'S'
                }
                EventType::Clearance => 'K',
                _ => continue,
            };
            let Some(ActorId::Player(actor)) = e.actor else {
                continue;
            };
            let rec = &recs[tick_of[i]];
            let Some(a) = rec.agents.iter().find(|a| a.id == actor) else {
                continue;
            };
            let home = actor.slot() < 100;
            let along = if home {
                a.position.0
            } else {
                length - a.position.0
            };
            let depth = if along * 3 < length {
                "own third"
            } else if along * 3 < 2 * length {
                "middle third"
            } else {
                "final third"
            };
            let y = a.position.1;
            let side = if y * 5 < width || y * 5 > 4 * width {
                "flank"
            } else {
                "inside"
            };
            *count
                .entry((depth, side))
                .or_default()
                .entry(kind)
                .or_default() += 1;
            if kind != 'S' && kind != 'K' {
                let next = (i + 1..ev.len()).find(|&j| on_ball(ev[j].event_type));
                let end = next
                    .map_or(recs.len() - 1, |j| tick_of[j])
                    .min(recs.len() - 1);
                let to = recs[end].ball.position.0;
                let dx = if home {
                    to - a.position.0
                } else {
                    a.position.0 - to
                };
                let w = if dx > 500 {
                    0
                } else if dx < -500 {
                    2
                } else {
                    1
                };
                way.entry((depth, side)).or_default()[w] += 1;
                if e.fields.get("complete").and_then(|v| v.as_bool()) == Some(true) {
                    done.entry((depth, side)).or_default()[w] += 1;
                }
            }
        }
    }
    println!(
        "{} matches; per zone, the share of each act (carries left out; L includes X)",
        matches as u64
    );
    println!("zone                    per match   P      L      X      T      S      K");
    for (z, c) in &count {
        let total: u64 = c.values().sum();
        let share = |k: char| *c.get(&k).unwrap_or(&0) as f64 * 100.0 / total.max(1) as f64;
        let mut line = format!("{:12} {:7} {:9.1}  ", z.0, z.1, total as f64 / matches);
        for k in ORDER {
            let s = if k == 'L' {
                share('L') + share('X')
            } else {
                share(k)
            };
            line.push_str(&format!(" {s:5.1}%"));
        }
        println!("{line}");
    }
    println!("the passes, by zone: forward / across / back (more than 5 m along the length)");
    for (z, w) in &way {
        let t: u64 = w.iter().sum();
        let s = |k: usize| w[k] as f64 * 100.0 / t.max(1) as f64;
        let d = done.get(z).copied().unwrap_or([0; 3]);
        let c = |k: usize| d[k] as f64 * 100.0 / w[k].max(1) as f64;
        println!(
            "{:12} {:7}   {:5.1}%  {:5.1}%  {:5.1}%   complete: forward {:5.1}%  across {:5.1}%  back {:5.1}%",
            z.0,
            z.1,
            s(0),
            s(1),
            s(2),
            c(0),
            c(1),
            c(2)
        );
    }
}
