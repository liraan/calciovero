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
const EXPECTED: &str = "deebaea4142dc4c960e877ee8d9430c9bd5aa3403cd21fcd74a8537ad4e1cfe864ebea6ed974b081b9f37759062de331b5698de846b417aacb5791b23d1c4743d956ae33796fa41e405cfa40aec5e18d8950d3ea2f4aaa0573e50b6bd17338746dcfcff7d62ccb56e0d55a32111516ac8454ebd6b0d088ab676b35eaae7df68fd68c17c1029f9decaab7d3d44ef1e1a3241aa60a1a356ae9c726bfb5a0d061376864932b145feac2f351a1d6c333bce41d4eec0bbe3ef112f9421334d948940c2d7f92ffea4e88cecd3558e0a4ed39a5658b4e9b0e22905c02173c5b9446243a15618fafaffbade2211fcf44c79cff97062f5d15595501d491f7bf7a759faf840be816be6df3c746c63c29e2968371aa7a1b4b08464607d7381d3774504bc4f44dcae9a8598c4a6517672c16b355cbe73bb03b74c104be7df2514767f1fb6b3f";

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
const EXPECTED_INSTRUCTED: &str = "2cc2a56c2832b583a2e3b78273340bde8b6971dc038a90a7e693aeffd65ec27033b0361d5abb5933320815a8494ae792dba5fa9d31a093bc96f636f004f942ae7d7dbaa7234dfc4ca30d4a26632d556c3bc6f5da4e70aa09880747b38c164c8d2f224ed91d616eb7b711c1852fc3e0eff11312d8a8c87f1c8fd5136f16c5aa866b9b771f9e6b8e1fc8f42c9390acc0221eb1fac4e2ef6db55334726dd0acd4fab655e8e88002ed6e7a9e1fa8e83afc09a23c56ccdd731d5b04d4dbd343f6b7088b231579a6ed0531980a5b1e08c7928262988cd932e0b813777bd363ad8edec77fe179d47ef5950f55ccb171896e59ec3da8357c1f6359dd110e3e47cdaffca53963c4ecf1639b4800be2530638e56ac1045e80a745fa7288153917b8e247932106053671e8428d24783e953ac05180d0ae8ce0cdd44fc77b88068bb48982132";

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
const EXPECTED_CUP: &str = "99:9be31d5baba74653257cf21ad8d1078045895f551a763898f4a0a3197d1e4a50";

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
