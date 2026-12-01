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
const EXPECTED: &str = "27ca526ca995c31de7394a71afa0a2a64960e164bfb0688aed3e96e753c3c570fb9ffb87d4de0795c37a64b857265b9a995df8187c376f1ca79a2d3aaf35afc4d3746e34009a2cad2d3197db9c222b69bbf029e55c040354ab53eda78415949ed1be787f49b553be5112a3f62dfacb47c53d878854d7b822474f9898a197264066cc7f6b834b906a26689a51a361687cb4826d08159236fb51a5ced934134e43a3dfc7427738bbaf7d188da0097b4465e0cf0fc4d2915ab2b00267b4a174f72354fbcd134ce16c4bd13274e776c2ed62af7bf97500a7f764627773acbbe72d00967a40459a56b9e27d0d34196c76f3d7eb2a5df5195f2c27f8caa9f1940bea96592dbfdb67b416f78bbddd20e233b2762d6adc54dc6837be43d9f58c38365eb09ef6735f826c76b92f89e04410d3b602e97f22b107b317a00293a2a8864e45fa";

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
const EXPECTED_INSTRUCTED: &str = "e3a40733d9b25a0fedc5464564e9d89bcd21b9f74797da19f9b49b3d415096bf5d9f51ddba285fecd9dbfa886f911a47802969d000dad285da49a6f9d913578927455f90a0e9f8fcaf2e56ec71e22c75655807a3ae92944d4dba5a10ccfe21c37ee6570086af1820aea84ed50ee3dc52fc7d24af49626ab19a1f91a41d6611ea4c03cb4217f744ffec317b3d0a6f7d2e1d074806d834d15def92002608ddeae5a70159977a404b6a39ba2ef923aa33360e7809b48aa6e6b7dd79d9db83061b231836ef82949a68cdf4f970ea02660c063986455c0022688583a55b8ccc8f27245a36a498a539cce05a9ef6fc6f9310cf54639e181a1f942a999bbf53d3108734a294d5581e5a49a3807c22aec25b4dd976db63b2b5bd8f8cd0a50cd98ecf64173a643e403918c89ac6d91d1831b609b396d69a84c844efa3f6d65e872ae027b1";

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
const EXPECTED_CUP: &str = "42:15037fc71d13d2fa8b320c11b673679e05d7339d21401929649053c3b92735ad";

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
