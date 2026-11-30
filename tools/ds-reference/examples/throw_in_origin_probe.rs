#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: what act sends the ball over the touchline.

use std::collections::BTreeMap;

use ds_stats::EventType;

fn flag(e: &ds_stats::MatchEvent, k: &str) -> bool {
    e.fields.get(k).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn main() {
    let seeds: Vec<u64> = (42..=61).collect();
    let n = seeds.len() as f64;
    let mut origin: BTreeMap<String, i64> = BTreeMap::new();
    let mut kinds: BTreeMap<String, i64> = BTreeMap::new();
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let r = ds_match::simulate_from_seed(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        for (i, e) in ev.iter().enumerate() {
            let k = match e.event_type {
                EventType::ThrowIn => "throw_in",
                EventType::Corner => "corner",
                EventType::GoalKick => "goal_kick",
                _ => continue,
            };
            *kinds.entry(k.into()).or_default() += 1;
            if e.event_type != EventType::ThrowIn {
                continue;
            }
            // the last act before the whistle
            let prev = ev[..i].last();
            let label = match prev {
                Some(p) => {
                    let mut s = format!("{:?}", p.event_type);
                    for f in ["cross", "aerial", "loose", "restart", "header", "claim"] {
                        if flag(p, f) {
                            s.push_str(&format!("+{f}"));
                        }
                    }
                    s
                }
                None => "none".into(),
            };
            *origin.entry(label).or_default() += 1;
        }
    }
    println!("restarts per match over {} seeds:", seeds.len());
    for (k, v) in &kinds {
        println!("  {k:12} {:6.2}", *v as f64 / n);
    }
    let t: i64 = origin.values().sum();
    println!("act before the throw-in ({t}):");
    let mut v: Vec<_> = origin.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    for (k, c) in v {
        println!(
            "  {k:28} {c:5} {:6.2}%  {:5.2}/match",
            c as f64 * 100.0 / t as f64,
            c as f64 / n
        );
    }
}
