#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the ticks before a corner that follows a
//! pressure with no act between (the ball went over the goal line from a
//! carrier's feet or a loose ball). Prints the ball, its velocity proxy and
//! the carrier for the last ticks before the corner.
//!
//! `corner_ticks_probe [first last shown back]`
use ds_core::ids::ActorId;
use ds_stats::EventType;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(51);
    let max_shown: u32 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(6);
    let back: usize = args.get(3).and_then(|a| a.parse().ok()).unwrap_or(25);
    let mut shown = 0;
    for seed in first..=last {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        let (r, recs) =
            ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
        let ev = r.events.events();
        for (i, rec) in recs.iter().enumerate() {
            let corner = (rec.events.start..rec.events.end).find(|&k| {
                ev[k].event_type == EventType::Corner
                    && k > 0
                    && ev[k - 1].event_type == EventType::Pressure
            });
            let Some(k) = corner else { continue };
            let taker_away = matches!(ev[k].actor, Some(ActorId::Player(p)) if p.slot() >= 100);
            if !taker_away {
                continue;
            }
            shown += 1;
            println!(
                "== seed {seed} tick {} (away corner after pressure)",
                rec.tick
            );
            for t in &recs[i.saturating_sub(back)..=i] {
                let names: Vec<String> = (t.events.start..t.events.end)
                    .map(|j| {
                        let who = match ev[j].actor {
                            Some(ActorId::Player(p)) => format!("{}", p.slot()),
                            _ => "-".into(),
                        };
                        format!("{:?}({who}) {}", ev[j].event_type, ev[j].fields)
                    })
                    .collect();
                let carrier_at = t.carrier.and_then(|c| {
                    t.agents
                        .iter()
                        .find(|a| a.id == c)
                        .map(|a| (a.position.0, a.position.1))
                });
                println!(
                    "  {} ball ({},{},{}) carrier {:?} at {:?} | {}",
                    t.tick,
                    t.ball.position.0,
                    t.ball.position.1,
                    t.ball.position.2,
                    t.carrier.map(|p| p.slot()),
                    carrier_at,
                    names.join(" ; ")
                );
            }
            // At the release (the last tick with a carrier): where his mates
            // stand, so the pass's target can be read.
            if let Some(rel) = recs[i.saturating_sub(back)..=i]
                .iter()
                .rev()
                .find(|t| t.carrier.is_some())
            {
                let mut mates: Vec<String> = rel
                    .agents
                    .iter()
                    .filter(|a| a.id.slot() < 100)
                    .map(|a| format!("{}@({},{})", a.id.slot(), a.position.0, a.position.1))
                    .collect();
                mates.sort();
                println!("  home at release {}: {}", rel.tick, mates.join(" "));
            }
            if shown >= max_shown {
                return;
            }
        }
    }
}
