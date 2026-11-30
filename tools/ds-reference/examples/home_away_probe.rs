#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: who wins the friendlies, home or away. With no
//! home advantage in the model, and squads drawn alike for both sides, the
//! two should be about level.
//!
//! `home_away_probe [first last] [psy=0] [kickoff=away]`: the seeds, and two
//! switches of the match to bisect an asymmetry (the psychology plugin, the
//! kick-off toss).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(241);
    let psy_off = args.iter().any(|a| a == "psy=0");
    let away_kicks = args.iter().any(|a| a == "kickoff=away");
    let (mut home_w, mut away_w, mut draws) = (0u32, 0u32, 0u32);
    let (mut home_g, mut away_g) = (0u32, 0u32);
    let mut n = 0u32;
    for seed in first..=last {
        let mut m = ds_fixtures::match_fixture(seed).unwrap();
        if psy_off {
            m.psychology = false;
        }
        if away_kicks {
            m.tosses.kick_off_home = false;
        }
        let r = ds_match::simulate_from_seed(&m, seed, ds_match::MatchConfig::default());
        let (h, a) = (u32::from(r.score.home), u32::from(r.score.away));
        n += 1;
        home_g += h;
        away_g += a;
        match h.cmp(&a) {
            std::cmp::Ordering::Greater => home_w += 1,
            std::cmp::Ordering::Less => away_w += 1,
            std::cmp::Ordering::Equal => draws += 1,
        }
    }
    println!(
        "{n} friendlies, seeds {first}..{last} (psychology {}, kick-off {})",
        if psy_off { "off" } else { "on" },
        if away_kicks { "away" } else { "home" }
    );
    println!(
        "home wins {home_w}, away wins {away_w}, draws {draws}; goals home {home_g}, away {away_g}"
    );
}
