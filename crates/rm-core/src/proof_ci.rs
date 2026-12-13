//! CI-gate design and evaluation (Phase A write-all,
//! verification/proof pack).
//!
//! Plan 3 dimensions: D25 (CI gate) primary, D22
//! (integration tests) for suite classification. Cross-
//! domain: every domain A-H merges through the same gate,
//! so the gate rules are stated once here instead of being
//! re-derived per workstream.
//!
//! Ground truth this models: `.github/workflows/ci.yml`
//! today runs build/test/render (fmt check, clippy
//! `-D warnings`, `cargo test --workspace`, release CLI,
//! MCP smoke, headless llvmpipe renders, golden statistics,
//! per-wave proof steps with uploaded artifacts), an editor
//! job (vitest + screenshot), and a wasm job. Workspace law:
//! GitHub Actions is the only judge; no local builds. This
//! module does not change the workflow (new-files rule);
//! `docs/mega/proof-ci-gates.md` carries the Phase B wiring
//! design. Pure evaluation of supplied step results only.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SuiteKind {
    Format,
    Lint,
    Unit,
    Integration,
    Golden,
    Fuzz,
    RenderProof,
    Editor,
    Wasm,
    Docs,
    SecurityScan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepOutcome {
    Passed,
    Failed,
    /// Step did not run (condition, path filter, cancel).
    Skipped,
    /// Failed then passed on retry within policy.
    FlakyPassed,
    /// Never reported; treated as a gate defect, not a pass.
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateStep {
    pub name: String,
    pub suite: SuiteKind,
    /// Required steps block merge; advisory steps only report.
    pub required: bool,
    pub outcome: StepOutcome,
    pub duration_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateVerdict {
    Pass { flaky_steps: Vec<String> },
    Fail { blocking: Vec<String> },
}

/// The merge gate. Rules, in order of the failures they
/// exist to prevent:
/// - a required step that failed, was skipped, or never
///   reported blocks (skipped-required is how gates rot);
/// - flaky-passed required steps pass but are named, so
///   flakiness is visible instead of silently absorbed;
/// - advisory failures never block, and are not hidden
///   either: they ride along in the flaky/report list only
///   when required, so callers surface advisory output from
///   the step list itself.
pub fn judge_gate(steps: &[GateStep]) -> GateVerdict {
    if steps.is_empty() {
        return GateVerdict::Fail {
            blocking: vec!["gate has no steps: nothing was verified".to_string()],
        };
    }
    let mut blocking = Vec::new();
    let mut flaky = Vec::new();
    for step in steps {
        match step.outcome {
            StepOutcome::Passed => {}
            StepOutcome::FlakyPassed => {
                if step.required {
                    flaky.push(step.name.clone());
                }
            }
            StepOutcome::Failed | StepOutcome::Skipped | StepOutcome::Missing => {
                if step.required {
                    blocking.push(format!(
                        "{} ({:?}) required step outcome {:?}",
                        step.name, step.suite, step.outcome
                    ));
                }
            }
        }
    }
    if blocking.is_empty() {
        GateVerdict::Pass { flaky_steps: flaky }
    } else {
        GateVerdict::Fail { blocking }
    }
}

/// Suites that must be present for a change touching a
/// domain, by changed-path prefix. Path rules are data so
/// Phase B can drive workflow `paths:` filters and this
/// judge from one table. Unknown paths require the core
/// suites: silence never means "no gate".
pub fn required_suites_for_paths(paths: &[&str]) -> BTreeSet<SuiteKind> {
    let mut suites: BTreeSet<SuiteKind> = [SuiteKind::Format, SuiteKind::Lint, SuiteKind::Unit]
        .into_iter()
        .collect();
    for path in paths {
        if path.starts_with("crates/rm-render") || path.starts_with("projects/examples") {
            suites.insert(SuiteKind::Golden);
            suites.insert(SuiteKind::RenderProof);
        }
        if path.starts_with("crates/rm-script") || path.starts_with("examples/scripts") {
            suites.insert(SuiteKind::Integration);
            suites.insert(SuiteKind::Fuzz);
        }
        if path.starts_with("crates/rm-mcp") || path.starts_with("crates/rm-session") {
            suites.insert(SuiteKind::Integration);
        }
        if path.starts_with("editor/") {
            suites.insert(SuiteKind::Editor);
        }
        if path.starts_with("crates/rm-web") {
            suites.insert(SuiteKind::Wasm);
            suites.insert(SuiteKind::Integration);
        }
        if path.starts_with("docs/") || path.ends_with(".md") {
            suites.insert(SuiteKind::Docs);
        }
        if path.starts_with(".github/workflows") {
            // A workflow change must re-prove the whole gate.
            suites.extend([
                SuiteKind::Integration,
                SuiteKind::Golden,
                SuiteKind::RenderProof,
                SuiteKind::Editor,
                SuiteKind::Wasm,
                SuiteKind::SecurityScan,
            ]);
        }
    }
    suites
}

/// Check the executed steps cover every required suite with
/// at least one required, passing step. Returns missing or
/// non-passing suites by name.
pub fn judge_suite_coverage(required: &BTreeSet<SuiteKind>, steps: &[GateStep]) -> Vec<String> {
    let mut problems = Vec::new();
    for suite in required {
        let covered = steps.iter().any(|step| {
            step.suite == *suite
                && step.required
                && matches!(step.outcome, StepOutcome::Passed | StepOutcome::FlakyPassed)
        });
        if !covered {
            problems.push(format!(
                "required suite {suite:?} has no passing required step"
            ));
        }
    }
    problems
}

/// Retry policy: at most `max_retries` automatic retries,
/// and only for infrastructure-shaped failures. A test
/// assertion failure is evidence, not flakiness, and is
/// never retried into green.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FailureShape {
    Assertion,
    Infrastructure,
    Timeout,
    Unknown,
}

pub fn may_retry(shape: FailureShape, attempts_so_far: u32, max_retries: u32) -> bool {
    if attempts_so_far > max_retries {
        return false;
    }
    matches!(shape, FailureShape::Infrastructure | FailureShape::Timeout)
}

/// Quarantine discipline for a flaky test: quarantined
/// tests keep running (advisory), carry an owner and an
/// expiry, and an expired quarantine re-blocks the gate.
/// Quarantine without expiry is deletion with extra steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quarantine {
    pub test_id: String,
    pub owner: String,
    /// Unix seconds; supplied by caller, never read here.
    pub expires_unix: i64,
    pub reason: String,
}

pub fn judge_quarantines(quarantines: &[Quarantine], now_unix: i64) -> Vec<String> {
    let mut problems = Vec::new();
    for q in quarantines {
        if q.owner.trim().is_empty() || q.reason.trim().is_empty() {
            problems.push(format!("{}: quarantine needs owner and reason", q.test_id));
        }
        if q.expires_unix <= now_unix {
            problems.push(format!(
                "{}: quarantine expired; fix, delete with rationale, or re-quarantine with a new expiry",
                q.test_id
            ));
        }
    }
    problems
}

/// Deterministic test sharding: assign sorted test ids to
/// `shards` buckets round-robin after a stable hash sort,
/// so shard membership does not depend on discovery order
/// and a failing shard replays with the same membership.
pub fn shard_tests(test_ids: &[String], shards: usize) -> Vec<Vec<String>> {
    if shards == 0 {
        return Vec::new();
    }
    let mut keyed: Vec<(u64, &String)> = test_ids.iter().map(|id| (stable_hash(id), id)).collect();
    keyed.sort();
    let mut buckets: Vec<Vec<String>> = vec![Vec::new(); shards];
    for (index, (_, id)) in keyed.into_iter().enumerate() {
        buckets[index % shards].push(id.clone());
    }
    buckets
}

fn stable_hash(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Job time budget: sum of step durations must leave
/// headroom under the workflow timeout, otherwise the gate
/// fails by cancellation and reports nothing useful.
pub fn judge_time_budget(steps: &[GateStep], timeout_seconds: u32) -> Result<u32, String> {
    let total: u32 = steps.iter().map(|s| s.duration_seconds).sum();
    // Keep 20% headroom for runner variance.
    let budget = timeout_seconds.saturating_mul(4) / 5;
    if total > budget {
        Err(format!(
            "steps total {total}s exceeds 80% of {timeout_seconds}s timeout ({budget}s): split the job"
        ))
    } else {
        Ok(total)
    }
}

/// Artifact discipline: proof artifacts must be uploaded
/// with retention and must fail the job when missing
/// (`if-no-files-found: error` in the live workflow).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSpec {
    pub name: String,
    pub retention_days: u32,
    pub error_if_missing: bool,
}

pub fn judge_artifacts(artifacts: &[ArtifactSpec]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for artifact in artifacts {
        if !seen.insert(artifact.name.clone()) {
            problems.push(format!("duplicate artifact name '{}'", artifact.name));
        }
        if artifact.retention_days == 0 || artifact.retention_days > 90 {
            problems.push(format!(
                "{}: retention {} days outside 1..=90",
                artifact.name, artifact.retention_days
            ));
        }
        if !artifact.error_if_missing {
            problems.push(format!(
                "{}: proof artifact must error when missing, not upload nothing quietly",
                artifact.name
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(name: &str, suite: SuiteKind, required: bool, outcome: StepOutcome) -> GateStep {
        GateStep {
            name: name.to_string(),
            suite,
            required,
            outcome,
            duration_seconds: 60,
        }
    }

    #[test]
    fn gate_passes_when_required_steps_pass_and_names_flaky() {
        let steps = vec![
            step("fmt", SuiteKind::Format, true, StepOutcome::Passed),
            step("unit", SuiteKind::Unit, true, StepOutcome::FlakyPassed),
            step("bench", SuiteKind::RenderProof, false, StepOutcome::Failed),
        ];
        assert_eq!(
            judge_gate(&steps),
            GateVerdict::Pass {
                flaky_steps: vec!["unit".to_string()]
            }
        );
    }

    #[test]
    fn skipped_or_missing_required_step_blocks() {
        for outcome in [
            StepOutcome::Skipped,
            StepOutcome::Missing,
            StepOutcome::Failed,
        ] {
            let steps = vec![step("golden", SuiteKind::Golden, true, outcome)];
            assert!(
                matches!(judge_gate(&steps), GateVerdict::Fail { .. }),
                "{outcome:?}"
            );
        }
        assert!(matches!(judge_gate(&[]), GateVerdict::Fail { .. }));
    }

    #[test]
    fn path_rules_require_domain_suites_and_core_always() {
        let render = required_suites_for_paths(&["crates/rm-render/src/advanced.rs"]);
        assert!(render.contains(&SuiteKind::Golden));
        assert!(render.contains(&SuiteKind::Unit));
        let editor = required_suites_for_paths(&["editor/src/panels.tsx"]);
        assert!(editor.contains(&SuiteKind::Editor));
        assert!(!editor.contains(&SuiteKind::Wasm));
        let workflow = required_suites_for_paths(&[".github/workflows/ci.yml"]);
        assert!(workflow.contains(&SuiteKind::SecurityScan));
        assert!(workflow.contains(&SuiteKind::Wasm));
        let unknown = required_suites_for_paths(&["somewhere/new.txt"]);
        assert_eq!(unknown.len(), 3);
    }

    #[test]
    fn suite_coverage_needs_passing_required_step_per_suite() {
        let required = required_suites_for_paths(&["crates/rm-web/src/lib.rs"]);
        let steps = vec![
            step("fmt", SuiteKind::Format, true, StepOutcome::Passed),
            step("clippy", SuiteKind::Lint, true, StepOutcome::Passed),
            step("unit", SuiteKind::Unit, true, StepOutcome::Passed),
            step("wasm", SuiteKind::Wasm, false, StepOutcome::Passed),
        ];
        let problems = judge_suite_coverage(&required, &steps);
        // Wasm step is advisory and Integration is absent.
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn retries_only_for_infrastructure_shapes_within_budget() {
        assert!(may_retry(FailureShape::Infrastructure, 1, 2));
        assert!(may_retry(FailureShape::Timeout, 2, 2));
        assert!(!may_retry(FailureShape::Assertion, 1, 2));
        assert!(!may_retry(FailureShape::Unknown, 1, 2));
        assert!(!may_retry(FailureShape::Infrastructure, 3, 2));
    }

    #[test]
    fn expired_quarantine_reblocks() {
        let quarantines = vec![
            Quarantine {
                test_id: "render::flaky_shadow".to_string(),
                owner: "render-owner".to_string(),
                expires_unix: 1_000,
                reason: "llvmpipe timing".to_string(),
            },
            Quarantine {
                test_id: "editor::drag".to_string(),
                owner: String::new(),
                expires_unix: 9_999,
                reason: String::new(),
            },
        ];
        let problems = judge_quarantines(&quarantines, 2_000);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(judge_quarantines(&quarantines[..1], 500).is_empty());
    }

    #[test]
    fn sharding_is_deterministic_and_balanced() {
        let ids: Vec<String> = (0..10).map(|i| format!("test_{i}")).collect();
        let a = shard_tests(&ids, 3);
        let mut reversed = ids.clone();
        reversed.reverse();
        assert_eq!(a, shard_tests(&reversed, 3));
        let sizes: Vec<usize> = a.iter().map(|b| b.len()).collect();
        assert_eq!(sizes, vec![4, 3, 3]);
        assert!(shard_tests(&ids, 0).is_empty());
    }

    #[test]
    fn time_budget_keeps_headroom() {
        let steps = vec![step("unit", SuiteKind::Unit, true, StepOutcome::Passed)];
        assert_eq!(judge_time_budget(&steps, 3600), Ok(60));
        assert!(judge_time_budget(&steps, 60).is_err());
    }

    #[test]
    fn artifact_discipline_requires_retention_and_error_if_missing() {
        let good = vec![ArtifactSpec {
            name: "wave-proof".to_string(),
            retention_days: 14,
            error_if_missing: true,
        }];
        assert!(judge_artifacts(&good).is_empty());
        let bad = vec![ArtifactSpec {
            name: "wave-proof".to_string(),
            retention_days: 0,
            error_if_missing: false,
        }];
        assert_eq!(judge_artifacts(&bad).len(), 2);
    }
}
