//! Golden determinism test, L0 (doctrine/00-foundations.md section 4, OI-14).
//!
//! Simulates N matches from a known seed range, concatenates the state
//! hashes, and compares with the expected value. The expected value is
//! regenerated on every `SIM_VERSION` bump (L0-match/CHANGELOG-SIM.md, step 2).
//!
//! L0 only: a "season" does not exist at L0, so this is N matches, not
//! 10 seasons. The 10-season golden test is an L1 artefact.

use crate::ds_match::simulate_from_seed;
use crate::support::CUP_SHOOTOUT_SEED;
use ds_fixtures::match_fixture;
use ds_match::MatchConfig;

/// Number of matches in the golden run.
const N: u64 = 10;

/// First seed of the range.
const SEED_START: u64 = 42;

/// The expected hash of the concatenated state hashes, at `SIM_VERSION` 240.
/// Regenerate when `SIM_VERSION` changes.
const EXPECTED: &str = "2575770245d3a0ddb6decef6aef1df00c1ea19eae7fba991a0308116f6ab3a7f20b759dec6cd7c0fb9632330fa3171a4ce9e6f01bc2c6f81f58494c25813b6ce3ffb8e647e382c5b823d1236aba542b234aede7ff27550e71a126f0fa034f624442c337a83865f445bb664037dd3a5909904bd37593c6c158323cec51e40343a770cba160e0e74f686f5e3442870092a9ed8dabc443a81a431d51149c83e87a717c717309eed438f6c70db6999385e2a3f8323ac1b5ec0b458fb7c44f361e24080fc82c86c68aedcac8151dab37f410220959653c2fc64fc575e438858989449feeb64528dd095418667b59de2f29f920a3896f2b1da99f6c78577ccc87be25cc8ec2692641650c9a02fd450f48a156b12e489404ee57f813c89757ab0d96e6bc1116e5d20b4ca906bcd8b989d6be0cce743227f9c05fd6e531bfcdd0deece3a";

#[test]
fn golden_l0_is_deterministic() {
    let mut combined = String::new();
    for result in ds_fixtures::each_seed(SEED_START..SEED_START + N, |seed| {
        let m = match_fixture(seed).expect("fixture");
        simulate_from_seed(&m, seed, MatchConfig::default())
    }) {
        for b in result.state_hash.as_bytes() {
            use std::fmt::Write as _;
            let _ = write!(combined, "{b:02x}");
        }
    }
    assert_eq!(
        combined.len(),
        usize::try_from(N).expect("N fits in usize") * 64,
        "each hash is 32 bytes"
    );
    assert_eq!(
        combined, EXPECTED,
        "golden L0 hash changed: SIM_VERSION bump or a simulation regression"
    );
}

/// The expected hash with a fixed instruction stream (ADR-059): the home
/// coach asks for a high, wide block at the 30th minute, the away coach for
/// a low, narrow one at the 60th. Regenerate when `SIM_VERSION` changes.
const EXPECTED_INSTRUCTED: &str = "89f55b1df01cb016640a8970c77ceb53d4e43f3f9a066dd0b695e44f7cc51977a9fad53457342fdc8ae0a301d25c47d154e07e835ecb37019bb90cdeb249c5853806a9d5d1124a4503bf5d492d66d66cd58e1a7fa59f8f71cfd194db90fb340472ccef7ab240fee41d7af03cb0c08900dcbe2e984e1eb58708d017ff9163ba4c5e203cc599acfe1b2db09a25a06fab21dd6e393caf164edad9b79a6ddd735efcc7551155d5c37efdf76caae47ffa50483bbebbdbcb0b57710413249cf91b3313441444bbb1cdd047d98c39aebb019631b46b03b172c16fc446cc00fbc8cc393eeef3da8882e2bf4d68875247081510f45c24cbc88dcdaf5878c3b1c9cfd905c2af430a5402787696bc37f2bb94b33abfb56d6fc88873a735e3a4594c6bbf47c5af9220a9e9e79624ccd947285770063d05d2e9f95194e8bc69d004343ede0a6b";

#[test]
fn golden_l0_with_instructions_is_deterministic() {
    use ds_model::{BlockHeight, Instruction, Intention, Order, Width};
    let order = |block, width| Order::Intention(Intention { block, width });
    let mut combined = String::new();
    for result in ds_fixtures::each_seed(SEED_START..SEED_START + N, |seed| {
        let mut m = match_fixture(seed).expect("fixture");
        m.home = m.home.clone().with_instructions(vec![Instruction {
            tick: 18_000,
            channel: None,
            order: order(BlockHeight::High, Width::Wide),
        }]);
        m.away = m.away.clone().with_instructions(vec![Instruction {
            tick: 36_000,
            channel: None,
            order: order(BlockHeight::Low, Width::Narrow),
        }]);
        simulate_from_seed(&m, seed, MatchConfig::default())
    }) {
        for b in result.state_hash.as_bytes() {
            use std::fmt::Write as _;
            let _ = write!(combined, "{b:02x}");
        }
    }
    assert_eq!(
        combined, EXPECTED_INSTRUCTED,
        "golden L0 with instructions changed: SIM_VERSION bump or a regression"
    );
}

/// The expected hash of a cup match that goes to extra time and to
/// penalties (Laws 7 and 10, plan L0-CLOSE 10h): the first seed from 42
/// whose cup match is level after 120 minutes, decided by the shoot-out;
/// the seed is part of what is hashed. SIM 236.
const EXPECTED_CUP: &str = "63:77a7a415fa5fd8943e5692471f49ad9d946029226f17d6a00a4a740b2d8d7cf9";

fn play_cup(seed: u64) -> ds_match::MatchResult {
    let mut m = match_fixture(seed).expect("fixture");
    m.rules.extra_time = true;
    m.rules.penalty_shootout = true;
    simulate_from_seed(&m, seed, MatchConfig::default())
}

#[test]
fn golden_l0_cup_is_deterministic() {
    // The seed is part of the hash and was found once by the scan below.
    // Playing it directly keeps this golden at one match instead of 75;
    // the 75-match scan stays a one-off diagnostic, not a per-run cost.
    let result = play_cup(CUP_SHOOTOUT_SEED);
    assert!(result.shootout.is_some(), "the cup tie reaches penalties");
    let mut hash = format!("{CUP_SHOOTOUT_SEED}:");
    for b in result.state_hash.as_bytes() {
        use std::fmt::Write as _;
        let _ = write!(hash, "{b:02x}");
    }
    assert_eq!(hash, EXPECTED_CUP, "golden L0 cup hash changed");
}

/// One-off: re-find the first shoot-out seed when `SIM_VERSION` changes, then
/// update `CUP_SHOOTOUT_SEED` and `EXPECTED_CUP`. Not part of the routine run:
/// it plays up to 300 cup matches on purpose (SIM 204: none of the first
/// hundred is level after extra time).
#[test]
#[ignore = "one-off: run only on a SIM_VERSION bump"]
fn cup_seed_scan() {
    let (seed, result) = ds_fixtures::first_seed(
        42..342,
        |seed| {
            let mut m = match_fixture(seed).expect("fixture");
            m.rules.extra_time = true;
            m.rules.penalty_shootout = true;
            simulate_from_seed(&m, seed, MatchConfig::default())
        },
        |r| r.shootout.is_some(),
    )
    .expect("a cup match goes to penalties");
    let mut hash = format!("{seed}:");
    for b in result.state_hash.as_bytes() {
        use std::fmt::Write as _;
        let _ = write!(hash, "{b:02x}");
    }
    eprintln!("cup seed {seed} hash {hash}");
    assert_eq!(seed, CUP_SHOOTOUT_SEED, "update the constant");
    assert!(result.shootout.is_some());
}
