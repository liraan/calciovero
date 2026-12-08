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

/// The expected hash of the concatenated state hashes, at `SIM_VERSION` 263.
/// Regenerate when `SIM_VERSION` changes.
const EXPECTED: &str = "69d0c1d3816990907e316bb44f20be6b05c7ad1e92f4327b6dfed3198467e65e551ed87a7dfa4dfb52b4bd632874feb283f646c80b9840e389a1d0640fd0f3b1aa333d1fceaab7d377416536b78ccd36f5fb5226484bd9c1a9485c2af9aec7482db2d14e6e1bb5714cfbba57f105760f300b6bfa1010e286bb02f68ed7e260b2ac10bcb9bc21a6f4e10b24390865fe89e29764051849b1f9a8ce834ceeb6810770426837fe902652ca3b9516381ad23e2dc5e570e7e5cd3324bbf8500cf2ceed0ce4548f1299f001bfaff14ae95727a9484e6905ef6897f1dca14a18e81b2fbe206d2a54431fd239b58a740645e4e73e7fc3b35ce1e4838c6483018c4629d2e6c5c593dba46fb82435137bf870036e47726d88741873a4b90240eb904f6833c3a60cc62fe6740d70617f385c6cb9e2987cf0309c8272b8584b7f999c0b8011ed";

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
const EXPECTED_INSTRUCTED: &str = "e9bcc81b0b09a6c1436e1168ba1b3b19ece458c2950f83c2c7c05f367c0dfa8a507598ad58c6efde46ace2669cbb20db8de8b2088d36687d1504f5d7b490344cafaad498e388c7230e8a983d53d092dcf4fdadae9be5f05aa5a6940d7b58e1da807d15850360f9668a5d8827f9892c303239469120c96be71e863479e0136997f492384bb9752dd294694cdeaa9421f6d7b3f33dd3cb638b96952c2a9f94cf07897be79d503256820aaef1f7e12062842e87100c3d06e9fce5eff42b261c8dd0950e016acecbfa59ec320a235d0b0323e53d5ec3903ddfcdd08abc58738c785a7ad24e06bf1d06fc259250699071d00b9fad6f2b60a60b52b6b426efd941d4484bc13ba1a2d8fc20fe2a731d286efea51f8cb5e6cdd8fed368b20d1675e6a27cf3d6e5f05b5d970c664b22f8519571bc7ff3b4d38328cbd6fc821a09654511a3";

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
/// the seed is part of what is hashed. SIM 263.
const EXPECTED_CUP: &str = "43:e54b30659977c8585cef8581fcf7b2a8437520c8d2f7300452126c69c66678c3";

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
