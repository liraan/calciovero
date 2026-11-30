#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: two identical sides. The away squad is the home
//! squad itself (each away place keyed to the same man as the home place),
//! so any difference between home and away is the engine's.
//!
//! `clone_probe [first last]`
use ds_core::ids::PlayerId;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let first: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(42);
    let last: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(81);
    let (mut hw, mut aw, mut d, mut hg, mut ag) = (0u32, 0u32, 0u32, 0u32, 0u32);
    for seed in first..=last {
        let mut m = ds_fixtures::match_fixture(seed).unwrap();
        let mut keys: Vec<(PlayerId, PlayerId)> = Vec::new();
        let mut roles: Vec<(PlayerId, String)> = Vec::new();
        let mut away = m.home.clone();
        away.id = m.away.id;
        for (i, p) in away.players.iter_mut().enumerate() {
            let home_id = m.home.players[i].id;
            p.id = PlayerId::new(100 + i as u32, 0);
            keys.push((p.id, home_id));
        }
        for (i, p) in away.bench.iter_mut().enumerate() {
            let home_id = m.home.bench[i].id;
            p.id = PlayerId::new(120 + i as u32, 0);
            keys.push((p.id, home_id));
        }
        away.substitutions.clear();
        m.home.substitutions.clear();
        for p in m.home.players.iter().chain(m.home.bench.iter()) {
            keys.push((p.id, p.id));
            roles.push((p.id, p.role.as_str().to_string()));
        }
        m.away = away;
        let r = ds_match::simulate_keyed(&m, seed, &keys, &roles, ds_match::MatchConfig::default());
        let (h, a) = (u32::from(r.score.home), u32::from(r.score.away));
        hg += h;
        ag += a;
        match h.cmp(&a) {
            std::cmp::Ordering::Greater => hw += 1,
            std::cmp::Ordering::Less => aw += 1,
            std::cmp::Ordering::Equal => d += 1,
        }
    }
    println!(
        "clones, seeds {first}..{last}: home wins {hw}, away wins {aw}, draws {d}; goals home {hg}, away {ag}"
    );
}
