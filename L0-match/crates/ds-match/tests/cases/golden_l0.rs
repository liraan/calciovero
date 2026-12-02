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
const EXPECTED: &str = "b6fbfc3a57d378b61b2c90756b51d64c8c91b9475f8f97e8a4eeecafbfa9b22aa608b210be9333906e37fbbaa32ec558859faf3956efc90791449c0411befe8473dd931f23d241f280a909c10cb6db5438cf9abc7a530eee9a92392af2534c69b8b562b83a2ca94d2a8cfc8c16ab893bc36a40250681158ae1f2261c0b9f4d7db3c2d80ddc342d3d56c2e89ccae3ee606afd769e8a67126ca1256a84df428f93c440b69159abf4bbe90b35f8917387ff22132c6808b6ca05613b98cc7a18a8185125bcf0ed3bdc1b65e8ee78da6eadee17688b118ad59fb6cd442865ca90964994679224af38a1e21878ad0e5700e3869592acb3deeadcaff377654d862285056a59fd063ef417245096f34fd39d64500cd006b30e05522abc41e993ce2538587718f5c039d47f912d85b1eb9cbbc1433db0826b44eb9e67fde25d26a90b95d8";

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
const EXPECTED_INSTRUCTED: &str = "1bb98caeace3daa6e46ab67e61db8fe19731f67b2d9301bde57ff4c4faffce524dc40d055de34ed063ad9d730bfec5c0f6d85b134c1e8761724b8440f08e2d4327ae0b31370a8e7f6e8edfa5984f8bfb66dbf454c07abc2cfd5982d1b00504e026f3684af7008a0da0ed4477460d3e5b07d7214a6a903354e59231efca80921280603403c5e45ca7ea8c14f09097644b26c6f9363d4e782c120902cbfce4bfe14275b2666271778a7c694bd2b23ed4ec9e8eac5d32e58096f555dcb749e5baa717f896a02ccac123901e9c7b24f1b5d9866d459abde26576fea62ee236a8147f5535ad6011b43569b45ec3938bc40faee309efc75cc6559ee86ad77e0fb0bf731680a13d03eed8472ea913693e9f10114c1322a4ecc4a6149636c120715fcccee4329f6da36772f69c1d24618295e01cc1b09128c97673ab56abf3cf939b4ee7";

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
const EXPECTED_CUP: &str = "42:8d6c0d26ab13d38ee44978ae45754b2190bfd3520726cbd806281697592a8c26";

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
