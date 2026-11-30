#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: the ticks around a block, with their events and
//! the carrier. `block_rebound_probe seed from to`
use ds_core::ids::ActorId;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let from: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(13336);
    let to: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(13350);
    let m = ds_fixtures::match_fixture(seed).unwrap();
    let (r, recs) =
        ds_match::simulate_from_seed_recorded(&m, seed, ds_match::MatchConfig::default());
    let ev = r.events.events();
    for rec in recs.iter().filter(|t| (from..=to).contains(&t.tick)) {
        let shown: Vec<String> = (rec.events.start..rec.events.end)
            .map(|k| {
                let e = &ev[k];
                let who = match e.actor {
                    Some(ActorId::Player(p)) => format!("{}", p.slot()),
                    _ => "-".into(),
                };
                format!("{:?}({who}) {}", e.event_type, e.fields)
            })
            .collect();
        println!(
            "tick {} ball ({},{},{}) carrier {:?} | {}",
            rec.tick,
            rec.ball.position.0,
            rec.ball.position.1,
            rec.ball.position.2,
            rec.carrier.map(|p| p.slot()),
            shown.join(" ; ")
        );
    }
}
