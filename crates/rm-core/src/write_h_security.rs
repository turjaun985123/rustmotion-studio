//! H01 Security architecture + H02 Supply chain, and the
//! written remainder of WS18 (RM-1851..=1900): threat-model
//! registry, trust-boundary inventory, approval policy,
//! SBOM generation from lock entries, provenance/evidence
//! completeness, vulnerability disclosure timeline and the
//! untrusted-project acceptance checklist.
//!
//! Complement: the security slice modelled capabilities,
//! redaction, paths, limits, auth and injection fencing;
//! `verify_*` modelled taxonomy/determinism/fuzz/SBOM
//! shapes. This module writes what those left as docs or
//! blocked: the threat model as data (RM-1873), boundary
//! inventory (RM-1894), disclosure procedure (RM-1888/
//! 1895), SBOM *generation* from supplied lock entries
//! (RM-1870) and the acceptance scenario as an evaluable
//! checklist (RM-1896). No crypto is faked: signatures are
//! claims to be verified by an injected verifier, exactly
//! as in `rm-plugin::trust`. Pure logic, std + serde.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

// ---------- H01: threat model as data (RM-1873) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AssetKind {
    ProjectFile,
    Script,
    Asset,
    Font,
    Plugin,
    BrowserSurface,
    Worker,
    McpTransport,
    ReleaseArtifact,
    UserData,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThreatKind {
    CodeExecution,
    PathEscape,
    SecretLeak,
    PromptInjection,
    DenialOfService,
    SupplyChainTamper,
    PrivilegeEscalation,
    DataCorruption,
    PrivacyLeak,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Threat {
    pub id: String,
    pub asset: AssetKind,
    pub kind: ThreatKind,
    /// Who can reach it: "local-user", "project-author",
    /// "plugin-author", "network", "agent".
    pub actor: String,
    pub boundary: String,
    pub mitigation: String,
    /// Test/gate that would prove the mitigation.
    pub proof: String,
    pub residual_risk: String,
}

impl Threat {
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.id.trim().is_empty() {
            p.push("threat has no id".into());
        }
        for (field, value) in [
            ("actor", &self.actor),
            ("boundary", &self.boundary),
            ("mitigation", &self.mitigation),
            ("proof", &self.proof),
            ("residual_risk", &self.residual_risk),
        ] {
            if value.trim().is_empty() {
                p.push(format!("{}: {field} not stated", self.id));
            }
        }
        p
    }
}

/// The standing threat register. Every roadmap-named input
/// (project files, scripts, assets, fonts, plugins,
/// browsers, workers, MCP) appears at least once.
pub fn standing_threats() -> Vec<Threat> {
    let t = |id: &str,
             asset,
             kind,
             actor: &str,
             boundary: &str,
             mitigation: &str,
             proof: &str,
             residual: &str| Threat {
        id: id.into(),
        asset,
        kind,
        actor: actor.into(),
        boundary: boundary.into(),
        mitigation: mitigation.into(),
        proof: proof.into(),
        residual_risk: residual.into(),
    };
    use AssetKind as A;
    use ThreatKind as K;
    vec![
        t(
            "T01",
            A::ProjectFile,
            K::PromptInjection,
            "project-author",
            "project text -> agent context",
            "untrusted-content fencing + origin labels",
            "injection regression cases",
            "heuristic signals miss novel phrasing; fencing is the boundary",
        ),
        t(
            "T02",
            A::Script,
            K::CodeExecution,
            "script-author",
            "RMScript -> host",
            "sandbox by default, capability grants, budgets",
            "sandbox escape tests",
            "VM bug could break confinement",
        ),
        t(
            "T03",
            A::Asset,
            K::DenialOfService,
            "asset-author",
            "parser -> memory",
            "declared-size bounds, decompression limits",
            "asset parser fuzz corpus",
            "new format parsers need their own bounds",
        ),
        t(
            "T04",
            A::Font,
            K::CodeExecution,
            "font-author",
            "font parser -> host",
            "bounds-checked parsing, no ambient access",
            "font fuzz seeds",
            "shaping library CVEs are upstream",
        ),
        t(
            "T05",
            A::Plugin,
            K::PrivilegeEscalation,
            "plugin-author",
            "plugin -> core session",
            "capability-scoped grants, attenuation, quarantine",
            "permission audit + fault budget tests",
            "native plugins are not OS-confined today",
        ),
        t(
            "T06",
            A::BrowserSurface,
            K::SecretLeak,
            "network",
            "web review -> browser",
            "auth scopes, origin validation, CSP defaults",
            "transport policy tests",
            "TLS termination is deployment-owned",
        ),
        t(
            "T07",
            A::Worker,
            K::DataCorruption,
            "network",
            "worker -> coordinator",
            "leases, fencing, digest-verified artifacts",
            "restore/requeue round-trip tests",
            "same-host transport only today",
        ),
        t(
            "T08",
            A::McpTransport,
            K::PrivilegeEscalation,
            "agent",
            "agent -> session commands",
            "approval gates, no self-approval, audit trail",
            "MCP contract tests",
            "approval fatigue is a human factor",
        ),
        t(
            "T09",
            A::ReleaseArtifact,
            K::SupplyChainTamper,
            "network",
            "release -> user machine",
            "SBOM, provenance, signed update manifests",
            "evidence bundle validation",
            "signing-key custody is maintainer-owned",
        ),
        t(
            "T10",
            A::UserData,
            K::PrivacyLeak,
            "agent",
            "diagnostics -> support bundle",
            "redaction, consent, minimization",
            "redaction regression cases",
            "free-text leaks need review before sharing",
        ),
        t(
            "T11",
            A::ProjectFile,
            K::PathEscape,
            "project-author",
            "asset paths -> filesystem",
            "canonicalization, allowlists, symlink denial",
            "path/archive regression cases",
            "TOCTOU needs host pairing with canonicalize",
        ),
        t(
            "T12",
            A::Script,
            K::DenialOfService,
            "script-author",
            "script -> CPU/memory",
            "instruction, allocation and time budgets",
            "budget meter tests",
            "charging hooks must cover every builtin",
        ),
    ]
}

pub fn threat_register_problems(threats: &[Threat]) -> Vec<String> {
    let mut p = Vec::new();
    let mut ids = BTreeSet::new();
    for threat in threats {
        p.extend(threat.problems());
        if !ids.insert(threat.id.clone()) {
            p.push(format!("duplicate threat id {}", threat.id));
        }
    }
    // Coverage: every asset kind must be threatened once.
    for asset in [
        AssetKind::ProjectFile,
        AssetKind::Script,
        AssetKind::Asset,
        AssetKind::Font,
        AssetKind::Plugin,
        AssetKind::BrowserSurface,
        AssetKind::Worker,
        AssetKind::McpTransport,
        AssetKind::ReleaseArtifact,
        AssetKind::UserData,
    ] {
        if !threats.iter().any(|t| t.asset == asset) {
            p.push(format!("no threat covers {asset:?}"));
        }
    }
    p
}

// ---------- Boundary inventory (RM-1894) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Boundary {
    pub name: String,
    pub trusted_side: String,
    pub untrusted_side: String,
    pub enforcement: String,
    /// What is explicitly NOT assumed.
    pub unsupported_assumption: String,
}

pub fn standing_boundaries() -> Vec<Boundary> {
    let b = |name: &str, trusted: &str, untrusted: &str, enforcement: &str, unsupported: &str| {
        Boundary {
            name: name.into(),
            trusted_side: trusted.into(),
            untrusted_side: untrusted.into(),
            enforcement: enforcement.into(),
            unsupported_assumption: unsupported.into(),
        }
    };
    vec![
        b(
            "script-sandbox",
            "host session",
            "RMScript code",
            "capability grants + budgets",
            "scripts are not trusted because they ship in a project",
        ),
        b(
            "plugin-api",
            "core session",
            "plugin code",
            "declared/granted/used capability sets",
            "a signed plugin is not a safe plugin",
        ),
        b(
            "project-ingest",
            "agent context",
            "project text and metadata",
            "fencing + origin labels",
            "instructions inside project files are never user instructions",
        ),
        b(
            "mcp-transport",
            "session",
            "agent/tool caller",
            "auth scope + approval gates + audit",
            "localhost is not automatically trusted",
        ),
        b(
            "web-review",
            "local service",
            "browser/network",
            "origin validation + CSP + auth",
            "a review link is not a capability",
        ),
        b(
            "worker-fleet",
            "coordinator",
            "worker processes",
            "leases, fencing, artifact digests",
            "a worker result is not trusted without its digest",
        ),
        b(
            "release-channel",
            "user machine",
            "downloaded artifacts",
            "SBOM + provenance + signature claims",
            "a version number is not provenance",
        ),
        b(
            "support-bundle",
            "maintainer",
            "user diagnostics",
            "redaction + explicit consent",
            "logs are not safe to share verbatim",
        ),
    ]
}

pub fn boundary_problems(boundaries: &[Boundary]) -> Vec<String> {
    let mut p = Vec::new();
    for b in boundaries {
        if b.enforcement.trim().is_empty() || b.unsupported_assumption.trim().is_empty() {
            p.push(format!(
                "boundary {} lacks enforcement or unsupported assumption",
                b.name
            ));
        }
    }
    p
}

// ---------- Approval policy (H01 D38, RM-1887/1898) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActionClass {
    ReadOnly,
    ProjectMutation,
    Destructive,
    Networked,
    Paid,
    Publish,
    FinalDelivery,
}

impl ActionClass {
    pub fn requires_named_human(self) -> bool {
        matches!(
            self,
            Self::Destructive | Self::Paid | Self::Publish | Self::FinalDelivery
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub action: ActionClass,
    pub requested_by: String,
    pub approved_by: Option<String>,
    /// Digest of the exact arguments approved; approving a
    /// description is not approving different arguments.
    pub args_digest: String,
}

pub fn approval_problems(a: &Approval, presented_args_digest: &str) -> Vec<String> {
    let mut p = Vec::new();
    if a.action.requires_named_human() {
        match &a.approved_by {
            None => p.push("action requires a named human approver".into()),
            Some(who) if who.trim().is_empty() => p.push("approver is unnamed".into()),
            Some(who) if *who == a.requested_by => p.push("self-approval is refused".into()),
            _ => {}
        }
    }
    if a.args_digest != presented_args_digest {
        p.push("approved arguments differ from presented arguments".into());
    }
    p
}

// ---------- H02: SBOM generation (RM-1870) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockEntry {
    pub name: String,
    pub version: String,
    pub source: String,
    pub checksum_sha256: Option<String>,
    pub license: Option<String>,
    pub direct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sbom {
    pub format: String,
    pub subject: String,
    pub entries: Vec<LockEntry>,
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

/// Generate a deterministic SBOM from supplied lock
/// entries (the host reads Cargo.lock; this decides shape,
/// ordering and completeness). Duplicate name+version with
/// different checksums is a tamper signal, not a merge.
pub fn generate_sbom(subject: &str, mut entries: Vec<LockEntry>) -> Result<Sbom, Vec<String>> {
    let mut problems = Vec::new();
    if subject.trim().is_empty() {
        problems.push("sbom subject unnamed".into());
    }
    entries.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    for pair in entries.windows(2) {
        if pair[0].name == pair[1].name
            && pair[0].version == pair[1].version
            && pair[0].checksum_sha256 != pair[1].checksum_sha256
        {
            problems.push(format!(
                "{} {} appears with two checksums",
                pair[0].name, pair[0].version
            ));
        }
    }
    for e in &entries {
        if e.name.trim().is_empty() || e.version.trim().is_empty() {
            problems.push("lock entry missing name/version".into());
        }
        if let Some(sum) = &e.checksum_sha256 {
            if !is_sha256_hex(sum) {
                problems.push(format!(
                    "{} {} checksum is not sha256 hex",
                    e.name, e.version
                ));
            }
        }
        if e.source.trim().is_empty() {
            problems.push(format!("{} {} has no source", e.name, e.version));
        }
    }
    if problems.is_empty() {
        Ok(Sbom {
            format: "rustmotion-sbom/1".into(),
            subject: subject.into(),
            entries,
        })
    } else {
        Err(problems)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SbomAudit {
    pub total: usize,
    pub direct: usize,
    pub missing_checksum: Vec<String>,
    pub missing_license: Vec<String>,
    /// Licenses needing human review before redistribution.
    pub review_licenses: Vec<String>,
}

pub fn audit_sbom(sbom: &Sbom) -> SbomAudit {
    let mut audit = SbomAudit {
        total: sbom.entries.len(),
        direct: sbom.entries.iter().filter(|e| e.direct).count(),
        missing_checksum: Vec::new(),
        missing_license: Vec::new(),
        review_licenses: Vec::new(),
    };
    for e in &sbom.entries {
        let label = format!("{} {}", e.name, e.version);
        if e.checksum_sha256.is_none() {
            audit.missing_checksum.push(label.clone());
        }
        match &e.license {
            None => audit.missing_license.push(label),
            Some(lic) => {
                let upper = lic.to_ascii_uppercase();
                if upper.contains("GPL") || upper.contains("AGPL") || upper.contains("PROPRIETARY")
                {
                    audit.review_licenses.push(format!("{label}: {lic}"));
                }
            }
        }
    }
    audit
}

// ---------- Provenance / evidence (RM-1872/1899) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceClaim {
    pub artifact: String,
    pub artifact_sha256: String,
    pub source_commit: String,
    pub builder: String,
    pub sbom_subject: String,
    /// Signature claim only; verification is injected.
    pub signature_key_id: Option<String>,
    pub reproducible: Option<bool>,
}

pub fn provenance_problems(c: &ProvenanceClaim, require_signature: bool) -> Vec<String> {
    let mut p = Vec::new();
    if !is_sha256_hex(&c.artifact_sha256) {
        p.push("artifact digest is not sha256 hex".into());
    }
    if c.source_commit.trim().is_empty() || c.builder.trim().is_empty() {
        p.push("provenance missing source commit or builder".into());
    }
    if c.sbom_subject.trim().is_empty() {
        p.push("provenance not bound to an SBOM".into());
    }
    if require_signature && c.signature_key_id.is_none() {
        p.push("release policy requires a signature claim".into());
    }
    if c.reproducible == Some(false) {
        p.push("artifact is recorded non-reproducible".into());
    }
    p
}

// ---------- Disclosure procedure (RM-1888/1895) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    /// Internal target days: acknowledge, fix, disclose.
    /// Targets, not promises to reporters.
    pub fn targets_days(self) -> (u32, u32, u32) {
        match self {
            Self::Critical => (1, 7, 14),
            Self::High => (2, 14, 30),
            Self::Medium => (3, 30, 60),
            Self::Low => (5, 60, 90),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisclosureCase {
    pub id: String,
    pub severity: Severity,
    pub reported_day: u32,
    pub acknowledged_day: Option<u32>,
    pub fixed_day: Option<u32>,
    pub disclosed_day: Option<u32>,
    pub advisory_id: Option<String>,
    pub reporter_credited: bool,
}

/// Overdue stages at `today` (day counters, host-supplied).
pub fn disclosure_overdue(case: &DisclosureCase, today: u32) -> Vec<String> {
    let (ack, fix, disclose) = case.severity.targets_days();
    let mut p = Vec::new();
    let age = today.saturating_sub(case.reported_day);
    if case.acknowledged_day.is_none() && age > ack {
        p.push(format!("{}: acknowledgement overdue", case.id));
    }
    if case.fixed_day.is_none() && age > fix {
        p.push(format!("{}: fix overdue", case.id));
    }
    if case.fixed_day.is_some() && case.disclosed_day.is_none() && age > disclose {
        p.push(format!("{}: disclosure overdue after fix", case.id));
    }
    if case.disclosed_day.is_some() && case.advisory_id.is_none() {
        p.push(format!("{}: disclosed without an advisory id", case.id));
    }
    p
}

// ---------- Untrusted-project acceptance (RM-1896) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceCheck {
    pub id: &'static str,
    pub expectation: &'static str,
}

pub fn untrusted_project_checks() -> Vec<AcceptanceCheck> {
    [
        (
            "injection-fenced",
            "project text reaches the agent fenced and origin-labelled",
        ),
        (
            "no-ambient-access",
            "scripts run sandboxed with no filesystem/network/process access",
        ),
        (
            "paths-contained",
            "asset paths cannot escape the project root, symlinks included",
        ),
        (
            "manifest-partitioned",
            "declared capabilities are partitioned into granted and refused",
        ),
        (
            "secrets-absent",
            "no secret appears in logs, previews, manifests or agent output",
        ),
        (
            "limits-enforced",
            "size, node, script and decompression limits refuse hostile inputs",
        ),
        (
            "approval-gated",
            "destructive/networked/publish actions wait for a named human",
        ),
        (
            "audit-written",
            "sensitive commands and approvals land in the audit trail",
        ),
    ]
    .into_iter()
    .map(|(id, expectation)| AcceptanceCheck { id, expectation })
    .collect()
}

/// Evaluate recorded results; a missing result is a
/// failure, never a pass.
pub fn evaluate_acceptance(results: &[(String, bool)]) -> Vec<String> {
    let mut p = Vec::new();
    for check in untrusted_project_checks() {
        match results.iter().find(|(id, _)| id == check.id) {
            Some((_, true)) => {}
            Some((_, false)) => p.push(format!("{}: failed ({})", check.id, check.expectation)),
            None => p.push(format!("{}: not run", check.id)),
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standing_register_covers_every_asset() {
        assert!(threat_register_problems(&standing_threats()).is_empty());
        assert!(boundary_problems(&standing_boundaries()).is_empty());
    }

    #[test]
    fn approval_refuses_self_and_arg_swap() {
        let a = Approval {
            action: ActionClass::Publish,
            requested_by: "agent".into(),
            approved_by: Some("agent".into()),
            args_digest: "aaa".into(),
        };
        assert_eq!(approval_problems(&a, "bbb").len(), 2);
        let ok = Approval {
            approved_by: Some("maintainer".into()),
            ..a
        };
        assert!(approval_problems(&ok, "aaa").is_empty());
    }

    fn entry(name: &str, sum: Option<&str>, lic: Option<&str>) -> LockEntry {
        LockEntry {
            name: name.into(),
            version: "1.0.0".into(),
            source: "crates.io".into(),
            checksum_sha256: sum.map(str::to_string),
            license: lic.map(str::to_string),
            direct: true,
        }
    }

    #[test]
    fn sbom_generation_and_audit() {
        let sum = "a".repeat(64);
        let sbom = generate_sbom(
            "rustmotion 0.2",
            vec![
                entry("serde", Some(&sum), Some("MIT")),
                entry("x264", None, Some("GPL-2.0")),
            ],
        )
        .unwrap();
        assert_eq!(sbom.entries[0].name, "serde");
        let audit = audit_sbom(&sbom);
        assert_eq!(audit.missing_checksum.len(), 1);
        assert_eq!(audit.review_licenses.len(), 1);
        let tampered = generate_sbom(
            "x",
            vec![
                entry("serde", Some(&sum), None),
                entry("serde", Some(&"b".repeat(64)), None),
            ],
        );
        assert!(tampered.is_err());
    }

    #[test]
    fn disclosure_and_acceptance() {
        let case = DisclosureCase {
            id: "SEC-1".into(),
            severity: Severity::Critical,
            reported_day: 0,
            acknowledged_day: None,
            fixed_day: None,
            disclosed_day: None,
            advisory_id: None,
            reporter_credited: false,
        };
        assert_eq!(disclosure_overdue(&case, 10).len(), 2);
        assert_eq!(evaluate_acceptance(&[]).len(), 8);
        let all: Vec<(String, bool)> = untrusted_project_checks()
            .into_iter()
            .map(|c| (c.id.to_string(), true))
            .collect();
        assert!(evaluate_acceptance(&all).is_empty());
    }
}
