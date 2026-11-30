#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the act before each corner, by the side that
//! wins the corner. The away side wins twice the home side's corners: this
//! says which act sends the ball over each goal line.

use std::collections::BTreeMap;

use ds_core::ids::ActorId;
use ds_stats::EventType;

fn main() {
    let seeds: Vec<u64> = (42..=71).collect();
    let mut by: [BTreeMap<String, u32>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut shown = [0u32; 2];
    for &seed in &seeds {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let r = ds_match::simulate_from_seed(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        for (i, e) in ev.iter().enumerate() {
            if e.event_type != EventType::Corner {
                continue;
            }
            let Some(ActorId::Player(taker)) = e.actor else {
                continue;
            };
            let side = usize::from(taker.slot() >= 100);
            let label = match i.checked_sub(1).map(|j| &ev[j]) {
                Some(p) => {
                    let who = match p.actor {
                        Some(ActorId::Player(q)) => {
                            if (q.slot() >= 100) == (side == 1) {
                                "by the corner's side"
                            } else {
                                "by the defenders"
                            }
                        }
                        _ => "nobody",
                    };
                    format!("{:?} {who}", p.event_type)
                }
                None => "none".into(),
            };
            if label.starts_with("Pressure") && shown[side] < 4 {
                shown[side] += 1;
                let from = i.saturating_sub(6);
                let seq: Vec<String> = ev[from..i]
                    .iter()
                    .map(|p| {
                        let who = match p.actor {
                            Some(ActorId::Player(q)) => format!("{}", q.slot()),
                            _ => "-".into(),
                        };
                        format!(
                            "{:?}({who}@{}:{:02})",
                            p.event_type, p.timestamp_minute, p.timestamp_second
                        )
                    })
                    .collect();
                println!(
                    "{} corner after pressure: {}",
                    if side == 0 { "home" } else { "away" },
                    seq.join(" > ")
                );
            }
            *by[side].entry(label).or_default() += 1;
        }
    }
    for (s, name) in ["home", "away"].iter().enumerate() {
        let n: u32 = by[s].values().sum();
        println!("corners won by {name}: {n} in {} matches", seeds.len());
        let mut v: Vec<_> = by[s].iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        for (k, c) in v.iter().take(8) {
            println!("  {k:40} {c}");
        }
    }
}
