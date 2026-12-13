//! Unit/integration test design rules and flakiness
//! accounting (Phase A write-all, verification/proof pack).
//!
//! Plan 3 dimensions: D21 (unit tests) and D22
//! (integration tests) primary. Cross-domain: every domain
//! A-H writes tests; the rules for what counts as a test,
//! what makes an integration test real (real session /
//! renderer / editor / runtime path, not a mock of the
//! thing under test), and when a test is flaky are stated
//! once here.
//!
//! Honest scope: this module judges test *metadata and
//! run history* supplied by CI. It does not run tests,
//! measure coverage, or replace `cargo test` / vitest.
//! Existing suites it accounts for: Rust workspace tests,
//! MCP conformance spawning the real binary, editor vitest,
//! node web tests, headless-Chrome browser proof.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TestLevel {
    Unit,
    /// Real session/renderer/editor/runtime path.
    Integration,
    /// Whole-binary / whole-app scenario (MCP conformance,
    /// browser proof, distributed assemble).
    EndToEnd,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestSpec {
    pub id: String,
    pub level: TestLevel,
    pub workstream: String,
    /// What behavior is pinned, in one sentence. A test
    /// whose intent cannot be stated is a snapshot of
    /// whatever the code happened to do.
    pub intent: String,
    /// Uses wall-clock, network, or unseeded randomness.
    pub nondeterministic_inputs: bool,
    /// Integration/E2E only: drives the real binary/path
    /// rather than a mock of it.
    pub real_path: bool,
    pub ignored: bool,
    pub ignore_reason: Option<String>,
}

/// Design-rule violations for one test spec.
pub fn judge_test_spec(spec: &TestSpec) -> Vec<String> {
    let mut problems = Vec::new();
    if spec.id.trim().is_empty() || spec.intent.trim().is_empty() {
        problems.push("test needs an id and a stated intent".to_string());
    }
    if spec.nondeterministic_inputs {
        problems.push(format!(
            "{}: nondeterministic inputs (clock/network/unseeded random) make failures unreplayable",
            spec.id
        ));
    }
    if spec.level != TestLevel::Unit && !spec.real_path {
        problems.push(format!(
            "{}: {:?} test that mocks the path under test is a unit test with extra steps",
            spec.id, spec.level
        ));
    }
    if spec.ignored
        && spec
            .ignore_reason
            .as_deref()
            .unwrap_or("")
            .trim()
            .is_empty()
    {
        problems.push(format!(
            "{}: ignored without a reason is silent coverage loss",
            spec.id
        ));
    }
    problems
}

/// A workstream's test pyramid sanity: some unit tests,
/// at least one real-path integration or E2E test, and no
/// spec violations. Returns every problem.
pub fn judge_workstream_tests(workstream: &str, specs: &[TestSpec]) -> Vec<String> {
    let mut problems = Vec::new();
    let mine: Vec<&TestSpec> = specs
        .iter()
        .filter(|s| s.workstream == workstream)
        .collect();
    if mine.is_empty() {
        return vec![format!("{workstream}: no tests registered")];
    }
    if !mine
        .iter()
        .any(|s| s.level == TestLevel::Unit && !s.ignored)
    {
        problems.push(format!("{workstream}: no runnable unit tests (D21)"));
    }
    if !mine
        .iter()
        .any(|s| s.level != TestLevel::Unit && s.real_path && !s.ignored)
    {
        problems.push(format!(
            "{workstream}: no real-path integration/E2E test (D22)"
        ));
    }
    let mut seen = BTreeSet::new();
    for spec in mine {
        if !seen.insert(spec.id.clone()) {
            problems.push(format!("{workstream}: duplicate test id '{}'", spec.id));
        }
        problems.extend(judge_test_spec(spec));
    }
    problems.sort();
    problems
}

/// Run history for flakiness accounting. Counts supplied
/// by CI; a test that both passes and fails on the same
/// commit is flaky by definition, whatever the cause.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunHistory {
    pub test_id: String,
    pub passes: u32,
    pub failures: u32,
    /// Same-commit pass+fail pairs observed.
    pub same_commit_contradictions: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flakiness {
    Stable,
    /// Fails sometimes: quarantine candidate.
    Flaky,
    /// Fails (almost) always: broken, not flaky. Retrying
    /// or quarantining it hides a real regression.
    Broken,
    InsufficientData,
}

pub fn classify_flakiness(history: &RunHistory) -> Flakiness {
    let total = history.passes + history.failures;
    if total < 10 {
        return Flakiness::InsufficientData;
    }
    if history.failures == 0 {
        return Flakiness::Stable;
    }
    // >=90% failure is broken, not flaky.
    if history.failures * 10 >= total * 9 {
        return Flakiness::Broken;
    }
    if history.same_commit_contradictions > 0 || history.passes > 0 {
        return Flakiness::Flaky;
    }
    Flakiness::Broken
}

/// Error-code coverage: every stable error code in the
/// taxonomy should be exercised by at least one test, or
/// listed as deliberately untested with the list shrinking
/// over time. Returns untested codes.
pub fn untested_error_codes(all_codes: &[&str], tested_codes: &[&str]) -> Vec<String> {
    let tested: BTreeSet<&str> = tested_codes.iter().copied().collect();
    let mut missing: Vec<String> = all_codes
        .iter()
        .filter(|code| !tested.contains(*code))
        .map(|code| code.to_string())
        .collect();
    missing.sort();
    missing.dedup();
    missing
}

/// Determinism check design (D11 feeding D21/D22): repeat
/// runs and parallel-vs-sequential runs must produce
/// identical fingerprints. Judges supplied fingerprints.
pub fn judge_determinism(
    label: &str,
    repeat_fingerprints: &[&str],
    parallel_fingerprint: Option<&str>,
) -> Vec<String> {
    let mut problems = Vec::new();
    if repeat_fingerprints.len() < 2 {
        problems.push(format!(
            "{label}: determinism needs at least two repeat runs"
        ));
        return problems;
    }
    let first = repeat_fingerprints[0];
    if repeat_fingerprints.iter().any(|f| *f != first) {
        problems.push(format!(
            "{label}: repeat runs disagree: {repeat_fingerprints:?}"
        ));
    }
    if let Some(parallel) = parallel_fingerprint {
        if parallel != first {
            problems.push(format!(
                "{label}: parallel fingerprint {parallel} != sequential {first}"
            ));
        }
    }
    problems
}

/// Negative-test requirement: a validation/preflight
/// surface (D09) is only proven when malformed inputs are
/// refused, not merely when valid inputs pass. Judges the
/// ratio of refusal cases in a suite.
pub fn judge_negative_coverage(label: &str, accept_cases: u32, refusal_cases: u32) -> Vec<String> {
    if accept_cases == 0 && refusal_cases == 0 {
        return vec![format!("{label}: no cases at all")];
    }
    if refusal_cases == 0 {
        return vec![format!(
            "{label}: {accept_cases} accept cases and zero refusal cases: \
             the validator has never been seen to say no"
        )];
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: &str, level: TestLevel) -> TestSpec {
        TestSpec {
            id: id.to_string(),
            level,
            workstream: "B01".to_string(),
            intent: "pins parser behavior".to_string(),
            nondeterministic_inputs: false,
            real_path: true,
            ignored: false,
            ignore_reason: None,
        }
    }

    #[test]
    fn spec_rules_catch_nondeterminism_mocks_and_silent_ignores() {
        assert!(judge_test_spec(&spec("parse_ok", TestLevel::Unit)).is_empty());
        let mut bad = spec("parse_flaky", TestLevel::Integration);
        bad.nondeterministic_inputs = true;
        bad.real_path = false;
        bad.ignored = true;
        assert_eq!(judge_test_spec(&bad).len(), 3);
        bad.ignore_reason = Some("soak suite, run explicitly in CI".to_string());
        assert_eq!(judge_test_spec(&bad).len(), 2);
    }

    #[test]
    fn workstream_needs_unit_and_real_path_integration() {
        let specs = vec![spec("u1", TestLevel::Unit)];
        let problems = judge_workstream_tests("B01", &specs);
        assert_eq!(problems.len(), 1, "{problems:?}");
        let mut specs = specs;
        specs.push(spec("i1", TestLevel::Integration));
        assert!(judge_workstream_tests("B01", &specs).is_empty());
        assert_eq!(judge_workstream_tests("C20", &specs).len(), 1);
    }

    #[test]
    fn duplicate_test_ids_are_reported() {
        let specs = vec![
            spec("u1", TestLevel::Unit),
            spec("u1", TestLevel::Integration),
        ];
        let problems = judge_workstream_tests("B01", &specs);
        assert!(
            problems.iter().any(|p| p.contains("duplicate")),
            "{problems:?}"
        );
    }

    #[test]
    fn flakiness_classification_distinguishes_broken() {
        let history = |passes, failures, contradictions| RunHistory {
            test_id: "t".to_string(),
            passes,
            failures,
            same_commit_contradictions: contradictions,
        };
        assert_eq!(
            classify_flakiness(&history(3, 0, 0)),
            Flakiness::InsufficientData
        );
        assert_eq!(classify_flakiness(&history(50, 0, 0)), Flakiness::Stable);
        assert_eq!(classify_flakiness(&history(48, 2, 1)), Flakiness::Flaky);
        assert_eq!(classify_flakiness(&history(1, 49, 0)), Flakiness::Broken);
        assert_eq!(classify_flakiness(&history(0, 20, 0)), Flakiness::Broken);
    }

    #[test]
    fn untested_error_codes_are_listed_sorted() {
        let missing = untested_error_codes(
            &["world_cycle", "missing_asset", "world_cycle", "bad_range"],
            &["missing_asset"],
        );
        assert_eq!(missing, vec!["bad_range", "world_cycle"]);
    }

    #[test]
    fn determinism_needs_repeats_and_parallel_equality() {
        assert!(judge_determinism("pose-hash", &["abc", "abc"], Some("abc")).is_empty());
        assert_eq!(judge_determinism("pose-hash", &["abc"], None).len(), 1);
        assert_eq!(
            judge_determinism("pose-hash", &["abc", "abd"], None).len(),
            1
        );
        assert_eq!(
            judge_determinism("frame-stats", &["abc", "abc"], Some("xyz")).len(),
            1
        );
    }

    #[test]
    fn validator_must_be_seen_to_refuse() {
        assert!(judge_negative_coverage("preflight", 10, 4).is_empty());
        assert_eq!(judge_negative_coverage("preflight", 10, 0).len(), 1);
        assert_eq!(judge_negative_coverage("preflight", 0, 0).len(), 1);
    }
}
