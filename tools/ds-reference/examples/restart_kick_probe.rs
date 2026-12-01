#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: what the taker does with a corner and a goal
//! kick. For the pass that follows each, whether it is a cross, how long it
//! is (from the restart spot to where the next act happens) and the share
//! that reaches a mate. Real football (raw Wyscout, `probes/wyscout_aerials.py`):
//! a corner is followed by an air duel 52% of the time, a goal kick 60%.
//!
//! `restart_kick_probe [first last]`
use std::collections::BTreeMap;

use ds_stats::EventType;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    // kind -> (restarts, kicked as a pass, cross, complete, next is an aerial duel, length buckets)
    let mut stats: BTreeMap<&str, (u32, u32, u32, u32, u32, [u32; 4])> = BTreeMap::new();
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let r = ds_match::simulate_from_seed(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        for (i, e) in ev.iter().enumerate() {
            let kind = match e.event_type {
                EventType::Corner => "corner",
                EventType::GoalKick => "goal kick",
                _ => continue,
            };
            let spot = (
                e.fields.get("x").and_then(|v| v.as_i64()),
                e.fields.get("y").and_then(|v| v.as_i64()),
            );
            let s = stats.entry(kind).or_default();
            s.0 += 1;
            let Some(j) = (i + 1..ev.len()).find(|&j| ev[j].event_type == EventType::Pass) else {
                continue;
            };
            let p = &ev[j];
            s.1 += 1;
            if p.fields.get("cross").and_then(|v| v.as_bool()) == Some(true) {
                s.2 += 1;
            }
            if p.fields.get("complete").and_then(|v| v.as_bool()) == Some(true) {
                s.3 += 1;
            }
            if let Some(n) = ev.get(j + 1) {
                if n.event_type == EventType::Duel
                    && n.fields.get("aerial").and_then(|v| v.as_bool()) == Some(true)
                {
                    s.4 += 1;
                }
            }
            // Length: from the spot to the next act's place, if both are told.
            if let (Some(x0), Some(y0)) = spot {
                let next = ev[j + 1..]
                    .iter()
                    .find(|n| n.fields.get("x").is_some() && n.fields.get("y").is_some());
                if let Some(n) = next {
                    let (x1, y1) = (
                        n.fields["x"].as_i64().unwrap_or(x0),
                        n.fields["y"].as_i64().unwrap_or(y0),
                    );
                    let d = (((x1 - x0).pow(2) + (y1 - y0).pow(2)) as f64).sqrt() / 100.0;
                    let b = if d < 10.0 {
                        0
                    } else if d < 20.0 {
                        1
                    } else if d < 35.0 {
                        2
                    } else {
                        3
                    };
                    s.5[b] += 1;
                }
            }
        }
    }
    let n = (last - first + 1) as f64;
    for (k, (r, p, c, ok, air, len)) in &stats {
        let p1 = (*p).max(1) as f64;
        let l: u32 = len.iter().sum();
        let l1 = l.max(1) as f64;
        println!(
            "{k:10} {:.1}/match; the kick: cross {:.0}%, complete {:.0}%, then an aerial duel {:.0}%; length <10 m {:.0}%, 10-20 {:.0}%, 20-35 {:.0}%, >35 {:.0}% (of {l} told)",
            *r as f64 / n,
            *c as f64 * 100.0 / p1,
            *ok as f64 * 100.0 / p1,
            *air as f64 * 100.0 / p1,
            len[0] as f64 * 100.0 / l1,
            len[1] as f64 * 100.0 / l1,
            len[2] as f64 * 100.0 / l1,
            len[3] as f64 * 100.0 / l1,
        );
    }
}
