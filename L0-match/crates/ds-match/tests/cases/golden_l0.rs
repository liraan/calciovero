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

/// The expected hash of the concatenated state hashes, at `SIM_VERSION` 235.
/// Regenerate when `SIM_VERSION` changes.
const EXPECTED: &str = "7464fa1b06a6d71273eaa2a4187c038edb6cdddd644c9ee3cf1af87595da6c691381a0d30bda86ac2049c5b0affa50166c9fc66cfbd8b55367e118c8e94b6d90b836645b65f6bd43c18e681c6cc789f64ef828801e9e1989abea3da879f3bf22d987a7a2aa368dd84ae2ae421ab4b8b28492fb6459dea88bdbcc7c526bac4d7a459a3aac80d20724e220fc68a64570564240fb107cd1a6bb819fc772925893f172ea1882548bec5f5fb8b53cd603b22ba4300d1e288b889c60f6fb7b41ba17ea78b85703224114854a84450426930b7209a8f8d12d6ebc71a198e96f1b99b9fb278e3bd586b5721fdf652e8a51362b88040bdbdd4e392b3770950ddfc1d98a285b75eaf562c100d1e483fb0595a88a254d1d971ebf25e0c0035fc78257a151ef20b858ac42c5977cf7bf0115ea8a452459610218942519f194e59d8c4aa4d34b";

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
const EXPECTED_INSTRUCTED: &str = "43c50aca82476a2dc92ba0ddadc4af7a66aa0a8cf14764b7f53a70bad6f008ee31157d0679b0617b48465c3ee81bf6246a6a2b51c05419dd73f5ffb03364ae3d160e02fa35015e325af7b763ea4a0b47a4a0de1af05cd60e3e0a294d86dccafaa450cc06146ebbd277bd623a4a14fda2fc6ff75d6296839bd5e90868d1e3d7354345c355954dcdb00bbccc3d3fcae516e6b914e1d1a24bf3492b06f65c3730874163c7f02a48f6060081a9f21213b7e8102a6becff29ebe0f551663737ac952342fb9c49d3997ae2e2fb0f9faf0552cba8c7e0f1b2d491ba23fe4230813b3c15b2893474a0ce7762b828b8ab284e60572f3148a65bd11b73f63f82fbddff7fa885585016814b2f96e463d52151772a7d7971dd7409672aa7872331e229a630ce125d1a2e9528bd537053466cb12e3de2373b9ffda10551b9d526eb8192d3d583";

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
/// the seed is part of what is hashed. SIM 235.
const EXPECTED_CUP: &str = "42:ed37c30b4facc9dea5c1165c9b38e9aea3dc61e8ee8b17a0dc5e0fd4d6868024";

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
