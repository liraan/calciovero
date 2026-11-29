//! Health check entry point.
//!
//! Builds a `TestRegistry`, registers all known scenarios (via
//! `features::register_all`), runs them with the given seed, and adapts
//! the resulting `RunReport` into the `CheckReport` shape the CLI expects.
//!
//! The actual test logic lives in `features/l0_match.rs` (and, in the
//! future, `features/l1_*`, `features/l2_*`, `features/l3_*`, plugins).
//! This file only knows how to run a registry and format the report.

use ds_testkit::TestRegistry;

use crate::features;

/// The report of a health check.
///
/// Preserved from the previous implementation for CLI compatibility.
pub struct CheckReport {
    /// The checks that passed.
    pub passed: Vec<&'static str>,
    /// The checks that failed, with a reason.
    pub failed: Vec<(&'static str, String)>,
}

impl CheckReport {
    /// Returns `true` if at least one check ran and all checks passed.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        !self.passed.is_empty() && self.failed.is_empty()
    }

    /// Returns the total number of checks.
    #[must_use]
    pub fn total(&self) -> usize {
        self.passed.len() + self.failed.len()
    }
}

/// Runs the health check.
///
/// # Panics
///
/// Does not panic. Scenarios that panic are caught by the runtime and
/// reported as a failing check named `"scenario"`.
#[must_use]
pub fn run(seed: u64) -> CheckReport {
    let mut registry = TestRegistry::new();
    features::register_all(&mut registry);
    let report = registry.run_all(seed);
    adapt(&report)
}

/// Flatten a `RunReport` into the `CheckReport` shape expected by the CLI.
///
/// One check = one line of output. Scenario-level errors are surfaced as
/// a failing check named `"scenario"`.
fn adapt(report: &ds_testkit::RunReport) -> CheckReport {
    let mut out = CheckReport {
        passed: Vec::new(),
        failed: Vec::new(),
    };
    for outcome in report.outcomes() {
        if let Some(err) = &outcome.result.error {
            out.failed
                .push(("scenario", format!("{}: {}", outcome.name, err)));
        } else if outcome.result.checks.is_empty() {
            // `ScenarioResult::is_ok` refuses an empty scenario, but the
            // flattening must not throw that verdict away: a scenario that
            // checked nothing would leave the CLI's gate green.
            out.failed
                .push(("scenario", format!("{}: checked nothing", outcome.name)));
        }
        for check in &outcome.result.checks {
            if check.passed {
                out.passed.push(check.name);
            } else {
                out.failed
                    .push((check.name, check.detail.clone().unwrap_or_default()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ds_testkit::{Feature, Scenario, ScenarioResult, TestContext, TestRegistry};

    struct ChecksNothing;
    impl Scenario for ChecksNothing {
        fn name(&self) -> &'static str {
            "checks_nothing"
        }
        fn feature(&self) -> Feature {
            Feature::L0Match
        }
        fn run(&self, _: &mut TestContext) -> ScenarioResult {
            ScenarioResult::new()
        }
    }

    /// Twin: a scenario that checked nothing next to the real ones. The
    /// flattening must carry its failure, or `--check` exits green even
    /// though `RunReport::is_ok` is red (the SIM 239 fix stops at testkit).
    #[test]
    fn a_scenario_that_checks_nothing_fails_the_gate() {
        let mut registry = TestRegistry::new();
        registry.register(ChecksNothing);
        let report = adapt(&registry.run_all(42));
        assert!(!report.is_ok(), "an empty scenario left the gate green");
        assert!(
            report
                .failed
                .iter()
                .any(|(name, why)| *name == "scenario" && why.contains("checked nothing"))
        );
    }

    #[test]
    fn an_empty_registry_is_not_green() {
        assert!(!adapt(&TestRegistry::new().run_all(42)).is_ok());
    }
}
