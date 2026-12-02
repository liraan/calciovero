#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: what becomes of a shot the engine records as on
//! target. In a real match a shot on target is a goal or a save (Wyscout,
//! StatsBomb: blocked shots are off target); 8,97 on target against 3,98
//! saves and 1,93 goals a match (SIM 259) leave about three a match that are
//! neither. For every shot with `on_target`, the next act on the ball.
//!
//! `on_target_probe [first last]`
use std::collections::BTreeMap;

use ds_stats::EventType;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(61);
    let matches = (last - first + 1) as f64;
    let mut next: BTreeMap<String, u64> = BTreeMap::new();
    let mut on = 0u64;
    let mut types: BTreeMap<String, u64> = BTreeMap::new();
    let mut out: Vec<(i32, i32)> = Vec::new();
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let _length = i32::from(m.pitch.length_m) * 100;
        let (r, recs) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let mut tick_of = vec![0usize; r.events.events().len()];
        for (i, rec) in recs.iter().enumerate() {
            for k in rec.events.start..rec.events.end {
                tick_of[k] = i;
            }
        }
        let ev = r.events.events();
        for (i, e) in ev.iter().enumerate() {
            if e.event_type != EventType::Shot
                || e.fields.get("on_target").and_then(|v| v.as_bool()) != Some(true)
            {
                continue;
            }
            on += 1;
            let st = e
                .fields
                .get("shot_type")
                .and_then(|v| v.as_str())
                .unwrap_or("?")
                .to_owned();
            *types.entry(st).or_default() += 1;
            let label = ev[i + 1..]
                .iter()
                .find(|n| {
                    !matches!(
                        n.event_type,
                        EventType::Pressure
                            | EventType::KeyPass
                            | EventType::Assist
                            | EventType::ProgressivePass
                            | EventType::ProgressiveCarry
                    )
                })
                .map_or("none".to_owned(), |n| format!("{:?}", n.event_type));
            // Where a shot told on target and then out for a goal kick
            // crossed the goal line: across from the goal's centre and how
            // high, cm (the goal is 366 cm either side, 244 high).
            if label == "GoalKick" {
                let start = tick_of[i];
                if let Some(j) = ev[i + 1..]
                    .iter()
                    .position(|n| n.event_type == EventType::GoalKick)
                {
                    let gk = tick_of[i + 1 + j];
                    let before = &recs[gk.saturating_sub(1).max(start)];
                    let (x, y, z) = before.ball.position;
                    let y = y - 3400;
                    out.push((y, z));
                    eprintln!(
                        "ZC goal kick {} ticks after the shot; ball just before: x {x} y {y} z {z}",
                        gk - start
                    );
                }
            }
            *next.entry(label).or_default() += 1;
        }
    }
    println!(
        "{} matches: {:.2} shots on target a match",
        matches as u64,
        on as f64 / matches
    );
    let mut v: Vec<_> = next.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("the next act after a shot on target:");
    for (k, n) in v {
        println!(
            "  {k:16} {:5.1}%  ({:.2} a match)",
            n as f64 * 100.0 / on.max(1) as f64,
            n as f64 / matches
        );
    }
    println!("by shot type: {types:?}");
    let wide = out.iter().filter(|(y, _)| y.abs() > 366).count();
    let over = out
        .iter()
        .filter(|(y, z)| y.abs() <= 366 && *z > 244)
        .count();
    let mut by: Vec<i32> = out.iter().map(|(y, _)| y.abs() - 366).collect();
    by.sort_unstable();
    println!(
        "told on target, out for a goal kick: {} crossings found, wide {wide}, over {over}; how far wide of the post, cm, quartiles {:?}",
        out.len(),
        [
            by.get(by.len() / 4),
            by.get(by.len() / 2),
            by.get(3 * by.len() / 4)
        ]
    );
}
