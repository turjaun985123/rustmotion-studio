//! Fuzz-corpus governance and property-invariant judging
//! (Phase A write-all, verification/proof pack).
//!
//! Plan 3 dimension D24 (fuzz and property tests) primary,
//! D21 for this module's own tests. Cross-domain: parsers
//! (B01 grammar, G03 project format, G01 asset ingestion),
//! script VM (B11/B12), agent tool input (A04/A13), plugin
//! manifests (H06), web asset delivery (F07).
//!
//! Complement, not duplicate: `verify_fuzz` already owns
//! seeded corpus *generation* and mutation (RM-1855/1856).
//! This module owns what happens around a run: corpus entry
//! bookkeeping and dedup, novelty admission, crash triage,
//! deterministic minimization schedules, property-invariant
//! registration, shrink candidates, and the promotion rule
//! that turns a crash into a permanent regression fixture.
//! Actually executing fuzzers (cargo-fuzz/libFuzzer) and
//! running parsers is CI/fix-phase work; nothing here runs
//! untrusted input.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// FNV-1a 64-bit content fingerprint for corpus dedup.
/// Honest scope: dedup/novelty bookkeeping only, never a
/// security or provenance hash (that is SHA-256 territory,
/// see `proof_manifest` shape checks).
pub fn content_fingerprint(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CorpusOrigin {
    /// Hand-written minimal or known-hostile seed.
    Seed,
    /// Produced by mutation during a fuzz run.
    Mutated,
    /// Input that crashed / timed out / broke an invariant.
    Crash,
    /// Minimized crash kept forever as a regression fixture.
    Regression,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusEntry {
    /// Target family name, e.g. `script-source`, `scene-ron`,
    /// `gltf-json`, `subtitle-text`, `plugin-manifest`.
    pub target: String,
    pub origin: CorpusOrigin,
    pub size_bytes: usize,
    pub fingerprint: u64,
    /// Coverage buckets this entry is known to reach; opaque
    /// ids supplied by the runner, compared as sets.
    pub coverage_buckets: BTreeSet<u32>,
}

/// Hard caps a corpus entry must respect; an input that
/// needs more than this to reproduce is a resource-limit
/// finding, not a fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusCaps {
    pub max_entry_bytes: usize,
    pub max_entries_per_target: usize,
}

impl Default for CorpusCaps {
    fn default() -> Self {
        CorpusCaps {
            max_entry_bytes: 64 * 1024,
            max_entries_per_target: 512,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Admission {
    Admit,
    /// Same fingerprint already in the corpus.
    Duplicate,
    /// No new coverage bucket and not a crash/regression.
    NoNovelty,
    /// Rejected with reasons (oversize, corpus full, ...).
    Reject(Vec<String>),
}

/// Decide whether a candidate entry joins the corpus.
/// Crashes and regressions are always admitted (subject to
/// caps) because they are evidence; mutated inputs must
/// earn their place with a new coverage bucket, otherwise
/// the corpus grows without teaching the fuzzer anything.
pub fn judge_admission(
    existing: &[CorpusEntry],
    candidate: &CorpusEntry,
    caps: &CorpusCaps,
) -> Admission {
    let mut reject = Vec::new();
    if candidate.target.trim().is_empty() {
        reject.push("corpus entry has no target".to_string());
    }
    if candidate.size_bytes > caps.max_entry_bytes {
        reject.push(format!(
            "entry {} bytes exceeds cap {}: minimize before admitting",
            candidate.size_bytes, caps.max_entry_bytes
        ));
    }
    let same_target = existing
        .iter()
        .filter(|e| e.target == candidate.target)
        .count();
    if same_target >= caps.max_entries_per_target && candidate.origin != CorpusOrigin::Regression {
        reject.push(format!(
            "target '{}' corpus full at {same_target} entries: prune before admitting",
            candidate.target
        ));
    }
    if !reject.is_empty() {
        return Admission::Reject(reject);
    }
    if existing
        .iter()
        .any(|e| e.target == candidate.target && e.fingerprint == candidate.fingerprint)
    {
        return Admission::Duplicate;
    }
    if matches!(
        candidate.origin,
        CorpusOrigin::Crash | CorpusOrigin::Regression
    ) {
        return Admission::Admit;
    }
    let known: BTreeSet<u32> = existing
        .iter()
        .filter(|e| e.target == candidate.target)
        .flat_map(|e| e.coverage_buckets.iter().copied())
        .collect();
    if candidate
        .coverage_buckets
        .iter()
        .any(|b| !known.contains(b))
    {
        Admission::Admit
    } else if candidate.origin == CorpusOrigin::Seed && same_target == 0 {
        // First seed for a target bootstraps the corpus even
        // before coverage instrumentation reports buckets.
        Admission::Admit
    } else {
        Admission::NoNovelty
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrashKind {
    Panic,
    Timeout,
    OutOfMemory,
    /// Ran to completion but broke a stated invariant.
    InvariantBroken,
    /// Sanitizer / UB report from the runner.
    SanitizerReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Triage {
    /// Block the change that introduced it; fix before merge.
    Blocking,
    /// Real bug, scheduled fix, corpus keeps the input.
    Scheduled,
    /// Runner/environment fault, not product evidence.
    EnvironmentFault,
}

/// Triage rule: memory-safety and invariant breaks block;
/// timeouts block only when reproducible (a one-off timeout
/// on a shared runner is environment noise until repeated).
pub fn triage_crash(kind: CrashKind, reproducible: bool, on_main: bool) -> Triage {
    match kind {
        CrashKind::SanitizerReport | CrashKind::InvariantBroken => Triage::Blocking,
        CrashKind::Panic | CrashKind::OutOfMemory => {
            if reproducible || on_main {
                Triage::Blocking
            } else {
                Triage::Scheduled
            }
        }
        CrashKind::Timeout => {
            if reproducible {
                Triage::Blocking
            } else {
                Triage::EnvironmentFault
            }
        }
    }
}

/// Deterministic ddmin-style minimization schedule: chunk
/// sizes to try removing, largest first, for an input of
/// `len` bytes. The runner executes removals and keeps any
/// that preserves the crash; the schedule itself is pure
/// so a minimization run replays identically.
pub fn minimization_schedule(len: usize) -> Vec<usize> {
    let mut sizes = Vec::new();
    let mut chunk = len / 2;
    while chunk >= 1 {
        sizes.push(chunk);
        if chunk == 1 {
            break;
        }
        chunk = (chunk / 2).max(1);
    }
    sizes
}

/// Promotion rule: a crash becomes a permanent regression
/// fixture only when minimized, reproducible, and small
/// enough to review. Unpromoted crashes stay in the crash
/// corpus; they are never silently dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashReport {
    pub target: String,
    pub kind: CrashKind,
    pub reproducible: bool,
    pub minimized_bytes: Option<usize>,
    /// Stable error code / panic location, if known.
    pub signature: String,
}

pub const MAX_REGRESSION_FIXTURE_BYTES: usize = 4096;

pub fn judge_promotion(report: &CrashReport) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    if !report.reproducible {
        problems.push("crash is not reproducible: keep investigating, do not fixture".to_string());
    }
    match report.minimized_bytes {
        None => problems.push("crash not minimized yet".to_string()),
        Some(size) if size > MAX_REGRESSION_FIXTURE_BYTES => problems.push(format!(
            "minimized crash still {size} bytes > {MAX_REGRESSION_FIXTURE_BYTES}: minimize further"
        )),
        Some(_) => {}
    }
    if report.signature.trim().is_empty() {
        problems.push("crash has no signature (error code / panic site)".to_string());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// A named property invariant over generated inputs, e.g.
/// "parse(print(x)) == x", "edit then undo restores hash",
/// "chunk assembly refuses missing chunk". Registration
/// requires the generator seed policy so failures replay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyInvariant {
    pub id: String,
    pub statement: String,
    /// Domain/workstream the property guards, e.g. `B01`.
    pub workstream: String,
    pub seeded: bool,
    pub max_cases_per_run: u32,
}

pub fn validate_invariant(invariant: &PropertyInvariant) -> Vec<String> {
    let mut problems = Vec::new();
    if invariant.id.trim().is_empty() || invariant.statement.trim().is_empty() {
        problems.push("invariant needs an id and a statement".to_string());
    }
    if !invariant.seeded {
        problems.push(format!(
            "{}: unseeded property runs do not replay; seed the generator",
            invariant.id
        ));
    }
    if invariant.max_cases_per_run == 0 {
        problems.push(format!(
            "{}: zero cases per run proves nothing",
            invariant.id
        ));
    }
    problems
}

/// Shrink candidates for an integer counterexample, in the
/// order a shrinker should try them: toward zero, then
/// halving. Deterministic and duplicate-free.
pub fn shrink_candidates_i64(value: i64) -> Vec<i64> {
    if value == 0 {
        return Vec::new();
    }
    let mut out: Vec<i64> = Vec::new();
    for candidate in [0, value / 2, value - value.signum()] {
        if candidate != value && !out.contains(&candidate) {
            out.push(candidate);
        }
    }
    out
}

/// Resource-limit judge for parser-facing inputs (D24's
/// "resource limits" clause): declared counts/depths in a
/// header must be rejected before allocation, so the check
/// is on declared numbers, not on bytes already read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredShape {
    pub declared_items: u64,
    pub declared_bytes: u64,
    pub nesting_depth: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeCaps {
    pub max_items: u64,
    pub max_bytes: u64,
    pub max_depth: u32,
}

impl Default for ShapeCaps {
    fn default() -> Self {
        ShapeCaps {
            max_items: 1_000_000,
            max_bytes: 256 * 1024 * 1024,
            max_depth: 128,
        }
    }
}

pub fn judge_declared_shape(shape: &DeclaredShape, caps: &ShapeCaps) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    if shape.declared_items > caps.max_items {
        problems.push(format!(
            "declared {} items exceeds cap {}",
            shape.declared_items, caps.max_items
        ));
    }
    if shape.declared_bytes > caps.max_bytes {
        problems.push(format!(
            "declared {} bytes exceeds cap {}",
            shape.declared_bytes, caps.max_bytes
        ));
    }
    if shape.nesting_depth > caps.max_depth {
        problems.push(format!(
            "nesting depth {} exceeds cap {}",
            shape.nesting_depth, caps.max_depth
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(origin: CorpusOrigin, fingerprint: u64, buckets: &[u32]) -> CorpusEntry {
        CorpusEntry {
            target: "scene-ron".to_string(),
            origin,
            size_bytes: 128,
            fingerprint,
            coverage_buckets: buckets.iter().copied().collect(),
        }
    }

    #[test]
    fn fingerprint_is_deterministic_and_sensitive() {
        assert_eq!(content_fingerprint(b"scene"), content_fingerprint(b"scene"));
        assert_ne!(content_fingerprint(b"scene"), content_fingerprint(b"scenf"));
        assert_ne!(content_fingerprint(b""), content_fingerprint(b"\x00"));
    }

    #[test]
    fn admission_requires_novelty_for_mutations_but_not_crashes() {
        let existing = vec![entry(CorpusOrigin::Seed, 1, &[10, 11])];
        let caps = CorpusCaps::default();
        assert_eq!(
            judge_admission(&existing, &entry(CorpusOrigin::Mutated, 2, &[11]), &caps),
            Admission::NoNovelty
        );
        assert_eq!(
            judge_admission(&existing, &entry(CorpusOrigin::Mutated, 2, &[12]), &caps),
            Admission::Admit
        );
        assert_eq!(
            judge_admission(&existing, &entry(CorpusOrigin::Crash, 3, &[11]), &caps),
            Admission::Admit
        );
        assert_eq!(
            judge_admission(&existing, &entry(CorpusOrigin::Mutated, 1, &[99]), &caps),
            Admission::Duplicate
        );
    }

    #[test]
    fn admission_rejects_oversize_and_full_corpus() {
        let caps = CorpusCaps {
            max_entry_bytes: 1000,
            max_entries_per_target: 1,
        };
        let existing = vec![entry(CorpusOrigin::Seed, 1, &[1])];
        let mut big = entry(CorpusOrigin::Crash, 2, &[2]);
        big.size_bytes = 10_000;
        assert!(matches!(
            judge_admission(&existing, &big, &caps),
            Admission::Reject(_)
        ));
        // Full corpus rejects mutations but never regressions.
        assert!(matches!(
            judge_admission(&existing, &entry(CorpusOrigin::Mutated, 5, &[9]), &caps),
            Admission::Reject(_)
        ));
        assert_eq!(
            judge_admission(&existing, &entry(CorpusOrigin::Regression, 5, &[9]), &caps),
            Admission::Admit
        );
    }

    #[test]
    fn first_seed_bootstraps_empty_corpus() {
        assert_eq!(
            judge_admission(
                &[],
                &entry(CorpusOrigin::Seed, 1, &[]),
                &CorpusCaps::default()
            ),
            Admission::Admit
        );
    }

    #[test]
    fn triage_blocks_safety_and_reproducible_failures() {
        assert_eq!(
            triage_crash(CrashKind::SanitizerReport, false, false),
            Triage::Blocking
        );
        assert_eq!(
            triage_crash(CrashKind::InvariantBroken, false, false),
            Triage::Blocking
        );
        assert_eq!(
            triage_crash(CrashKind::Panic, true, false),
            Triage::Blocking
        );
        assert_eq!(
            triage_crash(CrashKind::Panic, false, false),
            Triage::Scheduled
        );
        assert_eq!(
            triage_crash(CrashKind::Timeout, false, false),
            Triage::EnvironmentFault
        );
        assert_eq!(
            triage_crash(CrashKind::Timeout, true, false),
            Triage::Blocking
        );
    }

    #[test]
    fn minimization_schedule_halves_to_one() {
        assert_eq!(minimization_schedule(64), vec![32, 16, 8, 4, 2, 1]);
        assert_eq!(minimization_schedule(3), vec![1]);
        assert!(minimization_schedule(1).is_empty());
        assert!(minimization_schedule(0).is_empty());
    }

    #[test]
    fn promotion_requires_reproducible_minimized_signed_crash() {
        let good = CrashReport {
            target: "gltf-json".to_string(),
            kind: CrashKind::Panic,
            reproducible: true,
            minimized_bytes: Some(212),
            signature: "accessor_count_overflow".to_string(),
        };
        assert!(judge_promotion(&good).is_ok());
        let mut bad = good.clone();
        bad.reproducible = false;
        bad.minimized_bytes = None;
        bad.signature = String::new();
        assert_eq!(judge_promotion(&bad).unwrap_err().len(), 3);
    }

    #[test]
    fn invariant_registration_requires_seed_and_cases() {
        let good = PropertyInvariant {
            id: "ron-roundtrip".to_string(),
            statement: "parse(print(project)) == project".to_string(),
            workstream: "G03".to_string(),
            seeded: true,
            max_cases_per_run: 256,
        };
        assert!(validate_invariant(&good).is_empty());
        let mut bad = good.clone();
        bad.seeded = false;
        bad.max_cases_per_run = 0;
        assert_eq!(validate_invariant(&bad).len(), 2);
    }

    #[test]
    fn shrink_candidates_move_toward_zero_without_duplicates() {
        assert_eq!(shrink_candidates_i64(100), vec![0, 50, 99]);
        assert_eq!(shrink_candidates_i64(1), vec![0]);
        assert_eq!(shrink_candidates_i64(-8), vec![0, -4, -7]);
        assert!(shrink_candidates_i64(0).is_empty());
    }

    #[test]
    fn declared_shape_caps_reject_bombs_before_allocation() {
        let caps = ShapeCaps::default();
        let bomb = DeclaredShape {
            declared_items: u64::MAX,
            declared_bytes: u64::MAX,
            nesting_depth: 10_000,
        };
        assert_eq!(judge_declared_shape(&bomb, &caps).unwrap_err().len(), 3);
        let sane = DeclaredShape {
            declared_items: 40,
            declared_bytes: 4096,
            nesting_depth: 6,
        };
        assert!(judge_declared_shape(&sane, &caps).is_ok());
    }
}
