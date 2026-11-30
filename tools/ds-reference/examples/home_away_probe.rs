#![allow(clippy::all, clippy::pedantic, clippy::nursery, dead_code)]
//! One-off read-only probe: who wins the friendlies, home or away. With no
//! home advantage in the model, and squads drawn alike for both sides, the
//! two should be about level.
fn main() {
    let (mut home_w, mut away_w, mut draws) = (0u32, 0u32, 0u32);
    let (mut home_g, mut away_g) = (0u32, 0u32);
    let mut n = 0u32;
    for seed in 42..=241u64 {
        let m = ds_fixtures::match_fixture(seed).unwrap();
        for mm in [&m] {
            let r = ds_match::simulate_from_seed(mm, seed, ds_match::MatchConfig::default());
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
    }
    println!("{n} friendlies, seeds 42..241");
    println!(
        "home wins {home_w}, away wins {away_w}, draws {draws}; goals home {home_g}, away {away_g}"
    );
}
