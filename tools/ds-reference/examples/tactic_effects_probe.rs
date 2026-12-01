#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: what a tactic does to the match — the engine's
//! side of `probes/wyscout_style_effects.py`. Each tactic of DD-122's grid
//! (block height x width) is given to the home side against the middle one
//! (Mid, Normal) for the away side, over the same seeds; for the home side,
//! the same measures as the real probe: where it defends (the mean depth of
//! its tackles and interceptions, m from its own goal), how wide it passes
//! (the mean distance of its passes from the long axis, m), and what it does
//! and lets the other side do. The slope from low to high and from narrow to
//! wide is what is compared with the real one.
//!
//! `tactic_effects_probe [first last]`
use ds_core::ids::ActorId;
use ds_match::{BlockHeight, Intention, Width};
use ds_stats::EventType;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(51);
    let mid = Intention {
        block: BlockHeight::Mid,
        width: Width::Normal,
    };
    println!("home tactic against Mid/Normal, seeds {first}..{last}; for the home side, per match");
    println!(
        "{:14} {:>8} {:>8} {:>8} {:>10} {:>10} {:>8} {:>8} {:>9} {:>9} {:>10}",
        "tactic",
        "block m",
        "width m",
        "crosses",
        "fin.third%",
        "forward%",
        "shots",
        "goals",
        "ag.shots",
        "ag.goals",
        "high recov"
    );
    for block in [BlockHeight::Low, BlockHeight::Mid, BlockHeight::High] {
        for width in [Width::Narrow, Width::Normal, Width::Wide] {
            let tactic = Intention { block, width };
            let mut sum = [0f64; 10];
            let mut n = 0f64;
            for seed in first..=last {
                let mut m = ds_fixtures::match_fixture(seed).unwrap();
                m.home = m.home.with_intention(tactic);
                m.away = m.away.with_intention(mid);
                let length = i32::from(m.pitch.length_m) * 100;
                let width_cm = i32::from(m.pitch.width_m) * 100;
                let (r, recs) = ds_match::simulate_from_seed_recorded(
                    &m,
                    seed,
                    ds_match::MatchConfig::default(),
                );
                let ev = r.events.events();
                let mut tick_of = vec![0usize; ev.len()];
                for (i, rec) in recs.iter().enumerate() {
                    for k in rec.events.start..rec.events.end {
                        tick_of[k] = i;
                    }
                }
                let at = |i: usize, id: ds_core::ids::PlayerId| {
                    recs[tick_of[i]]
                        .agents
                        .iter()
                        .find(|a| a.id == id)
                        .map(|a| (a.position.0, a.position.1))
                };
                let (mut def_x, mut def_n) = (0f64, 0f64);
                let (mut wid, mut passes) = (0f64, 0f64);
                let (mut fin, mut fwd, mut crosses, mut high) = (0f64, 0f64, 0f64, 0f64);
                let (mut shots, mut ag_shots) = (0f64, 0f64);
                for (i, e) in ev.iter().enumerate() {
                    let Some(ActorId::Player(p)) = e.actor else {
                        continue;
                    };
                    let home = p.slot() < 100;
                    match e.event_type {
                        EventType::Shot => {
                            if home {
                                shots += 1.0
                            } else {
                                ag_shots += 1.0
                            }
                        }
                        EventType::Tackle | EventType::Interception if home => {
                            if let Some(pos) = at(i, p) {
                                def_x += f64::from(pos.0) / 100.0;
                                def_n += 1.0;
                                if pos.0 * 3 > 2 * length {
                                    high += 1.0;
                                }
                            }
                        }
                        EventType::Pass if home => {
                            if let Some(pos) = at(i, p) {
                                passes += 1.0;
                                wid += f64::from((pos.1 - width_cm / 2).abs()) / 100.0;
                                if pos.0 * 3 > 2 * length {
                                    fin += 1.0;
                                }
                                if e.fields.get("cross").and_then(|v| v.as_bool()) == Some(true) {
                                    crosses += 1.0;
                                }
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
                                if let Some(j) = next {
                                    let to = recs[tick_of[j]].ball.position.0;
                                    if to - pos.0 > 500 {
                                        fwd += 1.0;
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                sum[0] += def_x / def_n.max(1.0);
                sum[1] += wid / passes.max(1.0);
                sum[2] += crosses;
                sum[3] += 100.0 * fin / passes.max(1.0);
                sum[4] += 100.0 * fwd / passes.max(1.0);
                sum[5] += shots;
                sum[6] += f64::from(r.score.home);
                sum[7] += ag_shots;
                sum[8] += f64::from(r.score.away);
                sum[9] += high;
                n += 1.0;
            }
            let v: Vec<f64> = sum.iter().map(|s| s / n).collect();
            println!(
                "{:14} {:8.1} {:8.1} {:8.2} {:10.1} {:10.1} {:8.2} {:8.2} {:9.2} {:9.2} {:10.2}",
                format!("{block:?}/{width:?}"),
                v[0],
                v[1],
                v[2],
                v[3],
                v[4],
                v[5],
                v[6],
                v[7],
                v[8],
                v[9]
            );
        }
    }
}
