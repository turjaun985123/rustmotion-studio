//! Proof-manifest model and claim-evidence judging
//! (Phase A write-all, verification/proof pack).
//!
//! Plan 3 dimension D49 (proof artifact) primary. Cross-
//! domain: a wave, release, acceptance demo or benchmark
//! claim in any domain A-H ships a manifest binding the
//! claim to named evidence at a named commit.
//!
//! Complement, not duplicate: `trust_audit` models build
//! attestation, chain-of-custody and evidence-bundle
//! completeness for supply chain (H02); render/finish
//! manifests already exist as producer outputs. This module
//! is the claim side: which evidence kinds a claim type
//! requires, freshness against the claimed commit, and a
//! canonical text form whose digest can be quoted in a
//! report. Digest checks here are shape-only (64 lowercase
//! hex); hashing real bytes is producer/CI work, and no
//! signature is claimed or verified here.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EvidenceKind {
    CiRun,
    TestReport,
    GoldenStats,
    StillImage,
    VideoFile,
    ProbeReport,
    BenchmarkReport,
    Sbom,
    Checksums,
    Screenshot,
    LogExcerpt,
    HumanVerdict,
    MigrationFixture,
    FuzzReport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceEntry {
    pub kind: EvidenceKind,
    /// Repo-relative path or artifact name; never absolute,
    /// never containing traversal.
    pub location: String,
    /// SHA-256 hex of the evidence bytes, if hashed.
    pub sha256: Option<String>,
    pub size_bytes: Option<u64>,
    /// Commit the evidence was produced at.
    pub commit: String,
    /// Who/what produced it, e.g. `ci`, `user-pc`, `reviewer-b`.
    pub producer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClaimKind {
    /// "It renders / exports correctly."
    RenderOutput,
    /// "This wave's items are implemented and tested."
    WaveClose,
    /// "This release is ready to publish."
    Release,
    /// "It is faster / smaller / better by X."
    Performance,
    /// "Old projects still load and render the same."
    Compatibility,
    /// "The acceptance scenario demonstrates the feature."
    AcceptanceDemo,
}

/// Evidence a claim type must carry. Deliberately strict:
/// a render claim without stills is how "green CI, broken
/// picture" ships; a performance claim without a benchmark
/// report is marketing, not proof.
pub fn required_evidence(claim: ClaimKind) -> BTreeSet<EvidenceKind> {
    use EvidenceKind::*;
    let kinds: &[EvidenceKind] = match claim {
        ClaimKind::RenderOutput => &[CiRun, StillImage, GoldenStats, ProbeReport],
        ClaimKind::WaveClose => &[CiRun, TestReport, StillImage],
        ClaimKind::Release => &[CiRun, TestReport, Sbom, Checksums, HumanVerdict],
        ClaimKind::Performance => &[BenchmarkReport, CiRun],
        ClaimKind::Compatibility => &[CiRun, MigrationFixture, GoldenStats],
        ClaimKind::AcceptanceDemo => &[VideoFile, StillImage, HumanVerdict],
    };
    kinds.iter().copied().collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofManifest {
    pub claim: ClaimKind,
    pub claim_text: String,
    /// Commit the claim is about; evidence must match it
    /// (or be explicitly marked older with a reason in the
    /// entry producer field — freshness judge below only
    /// accepts exact matches, so stale evidence is visible).
    pub commit: String,
    pub entries: Vec<EvidenceEntry>,
}

pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

fn location_problems(location: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if location.trim().is_empty() {
        problems.push("evidence location is empty".to_string());
    }
    if location.starts_with('/') || location.contains("..") || location.contains('\\') {
        problems.push(format!(
            "evidence location '{location}' must be repo-relative without traversal"
        ));
    }
    problems
}

/// Judge a manifest against its claim: required kinds
/// present, every entry well-formed, evidence produced at
/// the claimed commit, hashed entries shape-valid.
/// Returns every problem; empty means the claim is backed.
pub fn judge_manifest(manifest: &ProofManifest) -> Vec<String> {
    let mut problems = Vec::new();
    if manifest.claim_text.trim().is_empty() {
        problems.push("claim text is empty: state what is being proven".to_string());
    }
    if manifest.commit.trim().is_empty() {
        problems.push("manifest has no commit: unbound evidence proves nothing".to_string());
    }
    let present: BTreeSet<EvidenceKind> = manifest.entries.iter().map(|e| e.kind).collect();
    for kind in required_evidence(manifest.claim) {
        if !present.contains(&kind) {
            problems.push(format!(
                "{:?} claim is missing required {:?} evidence",
                manifest.claim, kind
            ));
        }
    }
    let mut seen_locations = BTreeSet::new();
    for entry in &manifest.entries {
        problems.extend(location_problems(&entry.location));
        if !seen_locations.insert(entry.location.clone()) {
            problems.push(format!("duplicate evidence location '{}'", entry.location));
        }
        if entry.commit != manifest.commit {
            problems.push(format!(
                "{}: evidence at commit {} does not match claimed commit {} (stale evidence)",
                entry.location, entry.commit, manifest.commit
            ));
        }
        if entry.producer.trim().is_empty() {
            problems.push(format!("{}: evidence has no producer", entry.location));
        }
        if let Some(hash) = &entry.sha256 {
            if !is_sha256_hex(hash) {
                problems.push(format!(
                    "{}: sha256 is not 64 lowercase hex digits",
                    entry.location
                ));
            }
        }
        if entry.size_bytes == Some(0) {
            problems.push(format!("{}: evidence is zero bytes", entry.location));
        }
    }
    problems.sort();
    problems
}

/// Canonical text form: header plus entries sorted by
/// (kind, location), one per line. Two manifests with the
/// same content canonicalize identically regardless of
/// entry order, so the digest below is quotable in reports.
pub fn canonical_manifest(manifest: &ProofManifest) -> String {
    let mut entries: Vec<&EvidenceEntry> = manifest.entries.iter().collect();
    entries.sort_by(|a, b| {
        format!("{:?}", a.kind)
            .cmp(&format!("{:?}", b.kind))
            .then_with(|| a.location.cmp(&b.location))
    });
    let mut out = format!(
        "claim={:?}\ncommit={}\ntext={}\n",
        manifest.claim, manifest.commit, manifest.claim_text
    );
    for entry in entries {
        out.push_str(&format!(
            "{:?} {} sha256={} size={} producer={}\n",
            entry.kind,
            entry.location,
            entry.sha256.as_deref().unwrap_or("-"),
            entry
                .size_bytes
                .map(|size| size.to_string())
                .unwrap_or_else(|| "-".to_string()),
            entry.producer
        ));
    }
    out
}

/// FNV-1a fingerprint of the canonical form. Honest scope:
/// a short quotable identity for reports and dedup, not a
/// cryptographic digest and not a signature.
pub fn manifest_fingerprint(manifest: &ProofManifest) -> String {
    let text = canonical_manifest(manifest);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Superlative/quantitative claim guard: text claiming
/// "fastest", "N fps", "Nx" etc. must be a Performance
/// claim with a benchmark report, otherwise it is an
/// unsupported claim even if the manifest is well-formed.
pub fn judge_claim_wording(manifest: &ProofManifest) -> Vec<String> {
    let text = manifest.claim_text.to_lowercase();
    let quantitative = [
        "fastest",
        "fps",
        "x faster",
        "times faster",
        "realtime",
        "real-time",
    ]
    .iter()
    .any(|needle| text.contains(needle));
    if quantitative && manifest.claim != ClaimKind::Performance {
        return vec![
            "quantitative performance wording on a non-Performance claim: \
             reclassify and attach a benchmark report"
                .to_string(),
        ];
    }
    Vec::new()
}

/// Evidence freshness by age for time-bound claims (e.g. a
/// benchmark quoted months later). Caller supplies ages;
/// this module never reads a clock.
pub fn judge_evidence_age(max_age_days: u32, ages_days: &[u32]) -> Vec<String> {
    ages_days
        .iter()
        .enumerate()
        .filter(|(_, age)| **age > max_age_days)
        .map(|(index, age)| {
            format!(
                "evidence[{index}] is {age} days old, over the {max_age_days}-day freshness bound"
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: EvidenceKind, location: &str) -> EvidenceEntry {
        EvidenceEntry {
            kind,
            location: location.to_string(),
            sha256: Some("a".repeat(64)),
            size_bytes: Some(1024),
            commit: "abc1234".to_string(),
            producer: "ci".to_string(),
        }
    }

    fn wave_manifest() -> ProofManifest {
        ProofManifest {
            claim: ClaimKind::WaveClose,
            claim_text: "Wave items implemented and tested in CI".to_string(),
            commit: "abc1234".to_string(),
            entries: vec![
                entry(EvidenceKind::CiRun, "ci/run-123"),
                entry(EvidenceKind::TestReport, "output/test-report.json"),
                entry(EvidenceKind::StillImage, "output/stills/frame_000001.png"),
            ],
        }
    }

    #[test]
    fn complete_manifest_at_claimed_commit_passes() {
        assert!(judge_manifest(&wave_manifest()).is_empty());
    }

    #[test]
    fn missing_required_evidence_is_named() {
        let mut manifest = wave_manifest();
        manifest
            .entries
            .retain(|e| e.kind != EvidenceKind::StillImage);
        let problems = judge_manifest(&manifest);
        assert!(
            problems.iter().any(|p| p.contains("StillImage")),
            "{problems:?}"
        );
    }

    #[test]
    fn stale_evidence_from_other_commit_is_rejected() {
        let mut manifest = wave_manifest();
        manifest.entries[0].commit = "old9999".to_string();
        let problems = judge_manifest(&manifest);
        assert!(problems.iter().any(|p| p.contains("stale")), "{problems:?}");
    }

    #[test]
    fn malformed_entries_are_all_reported() {
        let mut manifest = wave_manifest();
        manifest.entries[0].location = "../escape".to_string();
        manifest.entries[1].sha256 = Some("XYZ".to_string());
        manifest.entries[2].size_bytes = Some(0);
        manifest.entries[2].producer = String::new();
        assert_eq!(judge_manifest(&manifest).len(), 4);
    }

    #[test]
    fn required_evidence_differs_by_claim() {
        assert!(required_evidence(ClaimKind::Release).contains(&EvidenceKind::Sbom));
        assert!(required_evidence(ClaimKind::Performance).contains(&EvidenceKind::BenchmarkReport));
        assert!(!required_evidence(ClaimKind::WaveClose).contains(&EvidenceKind::Sbom));
    }

    #[test]
    fn canonical_form_is_order_independent() {
        let a = wave_manifest();
        let mut b = wave_manifest();
        b.entries.reverse();
        assert_eq!(canonical_manifest(&a), canonical_manifest(&b));
        assert_eq!(manifest_fingerprint(&a), manifest_fingerprint(&b));
        let mut c = wave_manifest();
        c.commit = "def5678".to_string();
        assert_ne!(manifest_fingerprint(&a), manifest_fingerprint(&c));
    }

    #[test]
    fn sha256_shape_check() {
        assert!(is_sha256_hex(&"0123456789abcdef".repeat(4)));
        assert!(!is_sha256_hex(&"A".repeat(64)));
        assert!(!is_sha256_hex("abc"));
    }

    #[test]
    fn quantitative_wording_needs_performance_claim() {
        let mut manifest = wave_manifest();
        manifest.claim_text = "Now renders at 120 fps, fastest yet".to_string();
        assert_eq!(judge_claim_wording(&manifest).len(), 1);
        manifest.claim = ClaimKind::Performance;
        assert!(judge_claim_wording(&manifest).is_empty());
    }

    #[test]
    fn evidence_age_bound_is_enforced() {
        assert!(judge_evidence_age(30, &[1, 29]).is_empty());
        assert_eq!(judge_evidence_age(30, &[1, 90]).len(), 1);
    }
}
