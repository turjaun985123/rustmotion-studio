//! Preflight gates, compatibility matrix, release gates and
//! the verification-scope ledger (Phase A write-all).
//!
//! Roadmap: RM-1891 (compatibility matrix), RM-1892 (release
//! gates), RM-1893 (support bundles), RM-1897 (preflight blocks
//! render on invalid rigs / missing assets / insecure
//! scripts), RM-1900 (what is verified in CI, what needs real
//! hardware, what remains unknown). Plan 3: H03/H10/H13 x
//! D09/D47/D49.
//!
//! Pure aggregation logic: producers elsewhere compute the
//! individual checks; this module decides pass/block and
//! refuses to let "not measured" masquerade as "passed".

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckSeverity {
    /// Blocks the operation.
    Blocker,
    /// Reported, does not block.
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Pass,
    Fail,
    /// Not run. For a blocker this blocks exactly like Fail —
    /// an unrun security check is not a passed one (RM-1900).
    NotMeasured,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightCheck {
    pub id: String,
    pub severity: CheckSeverity,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightVerdict {
    pub allowed: bool,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}

/// RM-1897 render preflight: invalid rig, missing asset and
/// insecure script are blockers by construction here — callers
/// supply statuses, severity for these ids cannot be downgraded
/// by a warning label.
pub const RENDER_BLOCKER_IDS: &[&str] = &[
    "rig_valid",
    "assets_present",
    "script_capabilities",
    "secrets_absent",
    "paths_within_root",
];

pub fn evaluate_preflight(checks: &[PreflightCheck]) -> PreflightVerdict {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    for check in checks {
        let is_blocker = check.severity == CheckSeverity::Blocker
            || RENDER_BLOCKER_IDS.contains(&check.id.as_str());
        match check.status {
            CheckStatus::Pass => {}
            CheckStatus::Fail | CheckStatus::NotMeasured => {
                if is_blocker {
                    blockers.push(format!("{}: {}", check.id, check.detail));
                } else {
                    warnings.push(format!("{}: {}", check.id, check.detail));
                }
            }
        }
    }
    // Required render blockers that were never even reported
    // block too: absence of evidence is not evidence.
    for required in RENDER_BLOCKER_IDS {
        if !checks.iter().any(|check| check.id == *required) {
            blockers.push(format!("{required}: check not reported"));
        }
    }
    PreflightVerdict {
        allowed: blockers.is_empty(),
        blockers,
        warnings,
    }
}

/// Compatibility matrix (RM-1891): versioned surfaces and
/// whether a given version is supported, deprecated or
/// rejected. Unknown versions are rejected, not guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatSurface {
    Script,
    Scene,
    Plugin,
    WebRuntime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatRow {
    pub surface: CompatSurface,
    pub version: u32,
    pub status: CompatStatus,
    /// Migration path note, required when deprecated.
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatStatus {
    Supported,
    Deprecated,
    Rejected,
}

pub fn compat_lookup(rows: &[CompatRow], surface: CompatSurface, version: u32) -> CompatStatus {
    rows.iter()
        .find(|row| row.surface == surface && row.version == version)
        .map(|row| row.status)
        .unwrap_or(CompatStatus::Rejected)
}

pub fn validate_compat_matrix(rows: &[CompatRow]) -> Vec<String> {
    let mut problems = Vec::new();
    for surface in [
        CompatSurface::Script,
        CompatSurface::Scene,
        CompatSurface::Plugin,
        CompatSurface::WebRuntime,
    ] {
        if !rows
            .iter()
            .any(|row| row.surface == surface && row.status == CompatStatus::Supported)
        {
            problems.push(format!("{surface:?}: no supported version"));
        }
    }
    for row in rows {
        if row.status == CompatStatus::Deprecated && row.note.trim().is_empty() {
            problems.push(format!(
                "{:?} v{}: deprecated without migration note",
                row.surface, row.version
            ));
        }
    }
    problems
}

/// Release gates (RM-1892): tests, determinism, security, docs,
/// migrations. Same rule as preflight: unmeasured blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseGate {
    Tests,
    Determinism,
    Security,
    Docs,
    Migrations,
    EvidenceBundle,
}

pub const ALL_RELEASE_GATES: &[ReleaseGate] = &[
    ReleaseGate::Tests,
    ReleaseGate::Determinism,
    ReleaseGate::Security,
    ReleaseGate::Docs,
    ReleaseGate::Migrations,
    ReleaseGate::EvidenceBundle,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseVerdict {
    pub releasable: bool,
    pub blocking: Vec<ReleaseGate>,
}

pub fn evaluate_release(gates: &[(ReleaseGate, CheckStatus)]) -> ReleaseVerdict {
    let blocking: Vec<ReleaseGate> = ALL_RELEASE_GATES
        .iter()
        .copied()
        .filter(|gate| {
            gates
                .iter()
                .find(|(candidate, _)| candidate == gate)
                .map(|(_, status)| *status)
                != Some(CheckStatus::Pass)
        })
        .collect();
    ReleaseVerdict {
        releasable: blocking.is_empty(),
        blocking,
    }
}

/// Support bundle manifest (RM-1893): versions, profiles and
/// redacted diagnostics only. The manifest itself declares
/// whether redaction ran; an unredacted bundle is not
/// shareable, by construction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupportBundle {
    pub product_version: String,
    pub platform: String,
    pub profile: String,
    pub redacted: bool,
    /// (name, sha256) per included file.
    pub files: Vec<(String, String)>,
}

impl SupportBundle {
    pub fn shareable(&self) -> Result<(), &'static str> {
        if !self.redacted {
            return Err("support bundle was not redacted");
        }
        if self.files.iter().any(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            lower.contains("secret")
                || lower.contains("token")
                || lower.contains(".env")
                || lower.contains("credential")
        }) {
            return Err("support bundle contains a secret-named file");
        }
        Ok(())
    }
}

/// Verification-scope ledger (RM-1900): every claim is labeled
/// with where it was actually verified. `Unknown` is the
/// default for anything not yet measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationScope {
    Ci,
    RealHardware,
    ManualReview,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationClaim {
    pub claim: String,
    pub scope: VerificationScope,
    pub evidence: String,
}

impl VerificationClaim {
    /// A claim with no evidence reference is Unknown whatever
    /// scope it asserts.
    pub fn effective_scope(&self) -> VerificationScope {
        if self.evidence.trim().is_empty() {
            VerificationScope::Unknown
        } else {
            self.scope
        }
    }
}

pub fn scope_counts(claims: &[VerificationClaim]) -> [(VerificationScope, usize); 4] {
    let mut counts = [
        (VerificationScope::Ci, 0),
        (VerificationScope::RealHardware, 0),
        (VerificationScope::ManualReview, 0),
        (VerificationScope::Unknown, 0),
    ];
    for claim in claims {
        for (scope, count) in counts.iter_mut() {
            if *scope == claim.effective_scope() {
                *count += 1;
            }
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(id: &str, status: CheckStatus) -> PreflightCheck {
        PreflightCheck {
            id: id.into(),
            severity: CheckSeverity::Warning,
            status,
            detail: "detail".into(),
        }
    }

    fn all_passing() -> Vec<PreflightCheck> {
        RENDER_BLOCKER_IDS
            .iter()
            .map(|id| check(id, CheckStatus::Pass))
            .collect()
    }

    #[test]
    fn preflight_blocks_on_fail_unmeasured_and_missing() {
        assert!(evaluate_preflight(&all_passing()).allowed);
        let mut failing = all_passing();
        failing[0].status = CheckStatus::Fail;
        // Even labeled Warning, rig_valid is a blocker by id.
        assert!(!evaluate_preflight(&failing).allowed);
        let mut unmeasured = all_passing();
        unmeasured[2].status = CheckStatus::NotMeasured;
        assert!(!evaluate_preflight(&unmeasured).allowed);
        assert!(!evaluate_preflight(&all_passing()[..3]).allowed);
    }

    #[test]
    fn warnings_do_not_block() {
        let mut checks = all_passing();
        checks.push(check("thumbnail_fresh", CheckStatus::Fail));
        let verdict = evaluate_preflight(&checks);
        assert!(verdict.allowed);
        assert_eq!(verdict.warnings.len(), 1);
    }

    #[test]
    fn compat_unknown_versions_are_rejected() {
        let rows = vec![CompatRow {
            surface: CompatSurface::Scene,
            version: 4,
            status: CompatStatus::Supported,
            note: String::new(),
        }];
        assert_eq!(
            compat_lookup(&rows, CompatSurface::Scene, 4),
            CompatStatus::Supported
        );
        assert_eq!(
            compat_lookup(&rows, CompatSurface::Scene, 99),
            CompatStatus::Rejected
        );
        // Other surfaces have no supported version yet.
        assert_eq!(validate_compat_matrix(&rows).len(), 3);
    }

    #[test]
    fn release_gates_require_every_gate_measured_passing() {
        let gates: Vec<(ReleaseGate, CheckStatus)> = ALL_RELEASE_GATES
            .iter()
            .map(|gate| (*gate, CheckStatus::Pass))
            .collect();
        assert!(evaluate_release(&gates).releasable);
        let mut partial = gates.clone();
        partial[2].1 = CheckStatus::NotMeasured;
        let verdict = evaluate_release(&partial);
        assert!(!verdict.releasable);
        assert_eq!(verdict.blocking, vec![ReleaseGate::Security]);
        assert!(!evaluate_release(&[]).releasable);
    }

    #[test]
    fn support_bundle_must_be_redacted_and_secret_free() {
        let bundle = SupportBundle {
            product_version: "0.2.0".into(),
            platform: "linux".into(),
            profile: "standard".into(),
            redacted: true,
            files: vec![("diagnostics.log".into(), "abc".into())],
        };
        assert!(bundle.shareable().is_ok());
        let mut unredacted = bundle.clone();
        unredacted.redacted = false;
        assert!(unredacted.shareable().is_err());
        let mut secret = bundle;
        secret.files.push((".env".into(), "abc".into()));
        assert!(secret.shareable().is_err());
    }

    #[test]
    fn claims_without_evidence_are_unknown() {
        let claims = vec![
            VerificationClaim {
                claim: "tests pass".into(),
                scope: VerificationScope::Ci,
                evidence: "CI run 123".into(),
            },
            VerificationClaim {
                claim: "fast on real GPU".into(),
                scope: VerificationScope::RealHardware,
                evidence: String::new(),
            },
        ];
        let counts = scope_counts(&claims);
        assert_eq!(counts[0], (VerificationScope::Ci, 1));
        assert_eq!(counts[3], (VerificationScope::Unknown, 1));
    }
}
