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

/// The expected hash of the concatenated state hashes, at `SIM_VERSION` 233.
/// Regenerate when `SIM_VERSION` changes.
const EXPECTED: &str = "bcd4851fca2b5756938b0b0f43e0d333d1985a141b3abaa75d57931d7bc7a424928413e6c06d71bee01f0ac36857f2b1888d37bf4ecb4130660c7f3846062153b836645b65f6bd43c18e681c6cc789f64ef828801e9e1989abea3da879f3bf2275bba44c96cb403ff9e435fad8abd3b7366785e030647684fed95dd4b7056a0b60f01879c54d052b456f84ac3b79afd389f935ac72093a7830c20b6f76ae1498780f0ce7527434f75058743e9f4bcc4d0b6b42a63bed68e9bca96b6ca4fad1ad78b85703224114854a84450426930b7209a8f8d12d6ebc71a198e96f1b99b9fb2b382d2bbdb0aaf8ca2e3d8958d4570addf5b94bef799c9947ba38fd7a65a00fec49ea4d83d07226d5f346f034c9c7a0a39a9b0b5dfcb96792bf4c9ce853604b1b8a95c8c99df1895d329b00b9f9c79b8aa00ed03b7f90d4559b6f5c24459485";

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
const EXPECTED_INSTRUCTED: &str = "41b70e734ba9ec746e1252d044d2d8ba7402ca9059744d951e4b3d9e4afafc5a24c8ed30cfe913a85066d90e4fcf77b0712cffc61a523effb3561f0ee5698cb7edcb7acc54931c79e7c36a0517645d4873538afaa3ec2e92b5a686368f78c601aba483eb75cda17889f862851e97f1b1a649ea55ec598b15ec471270b9c9334b2a9b3c375a465badf3118bd7a0aca58c0cca8300e0ef527c2d3c2f7220b715d43ffafcd3a2c775b187d030633adc360db55a55722dbd5024042aa70b43d720c9d842137f77c83f4553ce88c14ce3c6a2e928cdc8b53e6da6b54ba2561fd71ac6b2893474a0ce7762b828b8ab284e60572f3148a65bd11b73f63f82fbddff7fa88fb2987791c50ff293caf316c3282dc52fab60ecb67b75d87b0ef27b30f5c4295f4436c9a490c7c8a2cfd030d17f3efa7913466ae21aa0cd8c3a45a4d5feeaae";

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
/// the seed is part of what is hashed. SIM 233.
const EXPECTED_CUP: &str = "50:b4340c065d89ef73c31eb896fb04b0ba16c58e3a2c95aec945b1e678d4709ca2";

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
    assert_eq!(seed, CUP_SHOOTOUT_SEED, "update the constant");
    assert!(result.shootout.is_some());
}
