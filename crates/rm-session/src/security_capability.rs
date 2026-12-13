//! Capability grants, sandbox policy, project permission manifests
//! and approval gates (Phase A write-all; not yet wired into
//! dispatch — integration is the fix phase).
//!
//! Roadmap: RM-1863 (sandbox RMScript by default, no ambient
//! filesystem/network/process), RM-1864 (capability grants for
//! assets/scripts/render/export/network/plugins), RM-1867
//! (plugin capability boundary), RM-1881 (least-privilege desktop
//! capabilities), RM-1886 (project permission manifests),
//! RM-1887 (approval gates for destructive/paid/networked/
//! published actions), RM-1898 (human approval of agent-produced
//! final assets). Plan 3: H01 x D14/D38, H06 x D14/D41.
//!
//! Pure logic only: no I/O, no clock reads (callers pass `now`
//! as unix seconds), so every rule is unit-testable and the same
//! code can run in the session, the editor bridge and CI.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One grantable capability. The first three mirror the existing
/// server scopes (`Capabilities { read, write, export }` in
/// `lib.rs`); the rest are the finer grants RM-1864 requires and
/// are denied unless explicitly granted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Read,
    Write,
    Export,
    /// Read project assets (subset of Read, grantable alone).
    Assets,
    /// Execute RMScript / plugin code inside the sandbox.
    ScriptExec,
    /// Any outbound network access (fetch, publish, telemetry).
    Network,
    /// Spawn external processes (ffmpeg, encoders, DCC tools).
    Process,
    /// Load or run a plugin / native extension.
    Plugin,
    /// Publish or upload a finished artifact anywhere.
    Publish,
    /// Spend money: paid renders, cloud workers, licences.
    Paid,
}

impl Capability {
    pub const ALL: [Capability; 10] = [
        Capability::Read,
        Capability::Write,
        Capability::Export,
        Capability::Assets,
        Capability::ScriptExec,
        Capability::Network,
        Capability::Process,
        Capability::Plugin,
        Capability::Publish,
        Capability::Paid,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Capability::Read => "read",
            Capability::Write => "write",
            Capability::Export => "export",
            Capability::Assets => "assets",
            Capability::ScriptExec => "script_exec",
            Capability::Network => "network",
            Capability::Process => "process",
            Capability::Plugin => "plugin",
            Capability::Publish => "publish",
            Capability::Paid => "paid",
        }
    }

    pub fn parse(text: &str) -> Option<Capability> {
        Capability::ALL
            .into_iter()
            .find(|cap| cap.as_str() == text.trim().to_ascii_lowercase())
    }

    /// Capabilities that must never be granted ambiently: a
    /// sandbox, plugin or project manifest asking for one of
    /// these always needs an explicit human grant (RM-1863/1867).
    pub fn is_ambient_denied(self) -> bool {
        matches!(
            self,
            Capability::Network | Capability::Process | Capability::Publish | Capability::Paid
        )
    }
}

/// A single scoped grant: a capability, optionally confined to a
/// path prefix (workspace-relative, `/`-separated) and/or an
/// expiry. `None` prefix means "wherever the capability applies".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub capability: Capability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
}

impl Grant {
    pub fn unscoped(capability: Capability) -> Grant {
        Grant {
            capability,
            path_prefix: None,
            expires_at: None,
        }
    }

    pub fn is_live(&self, now: i64) -> bool {
        self.expires_at.map_or(true, |expiry| now < expiry)
    }

    /// Does this grant cover `capability` at workspace-relative
    /// `path` (pass `None` for non-file actions)? A path-scoped
    /// grant never covers a path-less request: fail closed.
    pub fn covers(&self, capability: Capability, path: Option<&str>, now: i64) -> bool {
        if self.capability != capability || !self.is_live(now) {
            return false;
        }
        match (&self.path_prefix, path) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(prefix), Some(path)) => path_is_within(prefix, path),
        }
    }

    /// Attenuation: `self` is no broader than `parent`. Used when
    /// a session delegates to a script/plugin: the child grant
    /// set must be a subset of the parent's (RM-1867).
    pub fn is_attenuation_of(&self, parent: &Grant) -> bool {
        if self.capability != parent.capability {
            return false;
        }
        let path_ok = match (&parent.path_prefix, &self.path_prefix) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(parent_prefix), Some(child_prefix)) => {
                path_is_within(parent_prefix, child_prefix)
            }
        };
        let expiry_ok = match (parent.expires_at, self.expires_at) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(parent_expiry), Some(child_expiry)) => child_expiry <= parent_expiry,
        };
        path_ok && expiry_ok
    }
}

/// Lexical containment for workspace-relative paths. Rejects
/// absolute paths and `..` outright rather than normalizing
/// them away (normalization lives in `security_paths`).
pub fn path_is_within(prefix: &str, path: &str) -> bool {
    let clean = |p: &str| {
        !p.starts_with('/')
            && !p.starts_with('\\')
            && !p.split(['/', '\\']).any(|part| part == ".." || part == ".")
    };
    if !clean(prefix) || !clean(path) {
        return false;
    }
    let prefix = prefix.trim_end_matches('/');
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// An immutable set of grants plus the check every gated action
/// runs. Deny by default: an empty set grants nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantSet {
    pub grants: Vec<Grant>,
}

impl GrantSet {
    pub fn new(grants: Vec<Grant>) -> GrantSet {
        GrantSet { grants }
    }

    /// The RM-1863 sandbox default: a script may read assets and
    /// execute, nothing else. No filesystem write, no network,
    /// no process, no publish.
    pub fn sandbox_default() -> GrantSet {
        GrantSet::new(vec![
            Grant::unscoped(Capability::Assets),
            Grant::unscoped(Capability::ScriptExec),
        ])
    }

    /// Read-only inspection (mirrors `Capabilities::read_only`).
    pub fn read_only() -> GrantSet {
        GrantSet::new(vec![Grant::unscoped(Capability::Read)])
    }

    pub fn check(
        &self,
        capability: Capability,
        path: Option<&str>,
        now: i64,
    ) -> Result<(), Denial> {
        if self
            .grants
            .iter()
            .any(|grant| grant.covers(capability, path, now))
        {
            Ok(())
        } else {
            Err(Denial {
                capability,
                path: path.map(str::to_string),
                reason: if self
                    .grants
                    .iter()
                    .any(|g| g.capability == capability && !g.is_live(now))
                {
                    DenialReason::Expired
                } else if self.grants.iter().any(|g| g.capability == capability) {
                    DenialReason::OutOfScope
                } else {
                    DenialReason::NotGranted
                },
            })
        }
    }

    pub fn allows(&self, capability: Capability, path: Option<&str>, now: i64) -> bool {
        self.check(capability, path, now).is_ok()
    }

    /// Every grant in `self` must attenuate some grant in
    /// `parent`; otherwise delegation would widen privilege.
    pub fn is_attenuation_of(&self, parent: &GrantSet) -> bool {
        self.grants.iter().all(|child| {
            parent
                .grants
                .iter()
                .any(|candidate| child.is_attenuation_of(candidate))
        })
    }

    /// Capabilities present (live) in this set, sorted, deduped.
    pub fn live_capabilities(&self, now: i64) -> Vec<Capability> {
        let mut caps: Vec<Capability> = self
            .grants
            .iter()
            .filter(|grant| grant.is_live(now))
            .map(|grant| grant.capability)
            .collect();
        caps.sort();
        caps.dedup();
        caps
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DenialReason {
    NotGranted,
    OutOfScope,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Denial {
    pub capability: Capability,
    pub path: Option<String>,
    pub reason: DenialReason,
}

impl Denial {
    /// Stable machine code, aligned with the existing registry
    /// spelling in `error_codes.rs`.
    pub fn code(&self) -> &'static str {
        "capability_denied"
    }

    pub fn message(&self) -> String {
        let scope = self
            .path
            .as_deref()
            .map(|path| format!(" at '{path}'"))
            .unwrap_or_default();
        match self.reason {
            DenialReason::NotGranted => format!(
                "the '{}' capability was not granted{scope}",
                self.capability.as_str()
            ),
            DenialReason::OutOfScope => format!(
                "the '{}' grant does not cover this scope{scope}",
                self.capability.as_str()
            ),
            DenialReason::Expired => {
                format!(
                    "the '{}' grant has expired{scope}",
                    self.capability.as_str()
                )
            }
        }
    }
}

/// RM-1886: a project declares the capabilities it needs. The
/// declaration is a *request*, never a grant: opening an
/// untrusted project must not self-authorize (RM-1873/1896).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionManifest {
    pub schema_version: u32,
    #[serde(default)]
    pub requested: Vec<Grant>,
    /// Human-readable justification per capability name.
    #[serde(default)]
    pub rationale: Vec<(String, String)>,
}

pub const PERMISSION_MANIFEST_SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestProblem {
    UnsupportedSchema(u32),
    DuplicateCapability(Capability),
    /// Ambient-denied capability requested without rationale.
    UnjustifiedAmbient(Capability),
    /// Path prefix escapes the workspace lexically.
    EscapingPrefix(String),
}

impl PermissionManifest {
    pub fn validate(&self) -> Vec<ManifestProblem> {
        let mut problems = Vec::new();
        if self.schema_version != PERMISSION_MANIFEST_SCHEMA {
            problems.push(ManifestProblem::UnsupportedSchema(self.schema_version));
        }
        let mut seen: Vec<Capability> = Vec::new();
        for grant in &self.requested {
            if seen.contains(&grant.capability) {
                problems.push(ManifestProblem::DuplicateCapability(grant.capability));
            }
            seen.push(grant.capability);
            if grant.capability.is_ambient_denied()
                && !self
                    .rationale
                    .iter()
                    .any(|(name, why)| name == grant.capability.as_str() && !why.trim().is_empty())
            {
                problems.push(ManifestProblem::UnjustifiedAmbient(grant.capability));
            }
            if let Some(prefix) = &grant.path_prefix {
                if prefix.starts_with('/') || prefix.split(['/', '\\']).any(|part| part == "..") {
                    problems.push(ManifestProblem::EscapingPrefix(prefix.clone()));
                }
            }
        }
        problems
    }

    /// Split the request against what policy auto-grants (the
    /// sandbox default): returns (auto, needs_human). Ambient-
    /// denied capabilities always land in `needs_human`.
    pub fn partition(&self, auto: &GrantSet, now: i64) -> (Vec<Grant>, Vec<Grant>) {
        let mut auto_granted = Vec::new();
        let mut needs_human = Vec::new();
        for grant in &self.requested {
            let covered = !grant.capability.is_ambient_denied()
                && auto
                    .grants
                    .iter()
                    .any(|candidate| grant.is_attenuation_of(candidate))
                && grant.is_live(now);
            if covered {
                auto_granted.push(grant.clone());
            } else {
                needs_human.push(grant.clone());
            }
        }
        (auto_granted, needs_human)
    }
}

/// RM-1887/1898 approval classes. Extends the registry's
/// `ApprovalClass` (none/destructive/expensive/final_delivery)
/// with the networked/published/paid classes the roadmap names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionClass {
    Routine,
    Destructive,
    Expensive,
    Networked,
    Published,
    Paid,
    FinalDelivery,
}

impl ActionClass {
    pub fn requires_approval(self) -> bool {
        self != ActionClass::Routine
    }

    /// Final delivery and paid actions need a named human, not
    /// just any approver (RM-1898 governance).
    pub fn requires_named_human(self) -> bool {
        matches!(self, ActionClass::FinalDelivery | ActionClass::Paid)
    }
}

/// A pending approval, bound to the exact arguments hash so an
/// approval cannot be replayed onto different arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: String,
    pub action: String,
    pub class: ActionClass,
    /// SHA-256 hex of the canonical argument bytes.
    pub args_sha256: String,
    pub requested_by: String,
    pub requested_at: i64,
    pub expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approved { by: String, at: i64 },
    Rejected { by: String, at: i64, reason: String },
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalError {
    Expired,
    ArgsMismatch,
    SelfApproval,
    AnonymousApprover,
    Rejected(String),
    StillPending,
}

pub fn args_digest(canonical_args: &[u8]) -> String {
    let digest = Sha256::digest(canonical_args);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl ApprovalRequest {
    /// May the action run now, with these exact arguments, under
    /// this decision? Self-approval is denied for every gated
    /// class: the requester (often an agent) cannot approve
    /// itself (RM-1898).
    pub fn authorize(
        &self,
        decision: &ApprovalDecision,
        canonical_args: &[u8],
        now: i64,
    ) -> Result<(), ApprovalError> {
        if !self.class.requires_approval() {
            return Ok(());
        }
        if now >= self.expires_at {
            return Err(ApprovalError::Expired);
        }
        if args_digest(canonical_args) != self.args_sha256 {
            return Err(ApprovalError::ArgsMismatch);
        }
        match decision {
            ApprovalDecision::Pending => Err(ApprovalError::StillPending),
            ApprovalDecision::Rejected { reason, .. } => {
                Err(ApprovalError::Rejected(reason.clone()))
            }
            ApprovalDecision::Approved { by, .. } => {
                if by.trim().is_empty() {
                    Err(ApprovalError::AnonymousApprover)
                } else if *by == self.requested_by {
                    Err(ApprovalError::SelfApproval)
                } else {
                    Ok(())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sandbox_default_denies_ambient_capabilities() {
        let sandbox = GrantSet::sandbox_default();
        assert!(sandbox.allows(Capability::Assets, Some("assets/fox.glb"), 0));
        assert!(sandbox.allows(Capability::ScriptExec, None, 0));
        for denied in [
            Capability::Write,
            Capability::Network,
            Capability::Process,
            Capability::Publish,
            Capability::Paid,
            Capability::Plugin,
        ] {
            let denial = sandbox.check(denied, None, 0).unwrap_err();
            assert_eq!(denial.reason, DenialReason::NotGranted);
            assert_eq!(denial.code(), "capability_denied");
        }
    }

    #[test]
    fn path_scoped_grant_fails_closed() {
        let set = GrantSet::new(vec![Grant {
            capability: Capability::Write,
            path_prefix: Some("exports".into()),
            expires_at: None,
        }]);
        assert!(set.allows(Capability::Write, Some("exports/a.mp4"), 0));
        assert!(set.allows(Capability::Write, Some("exports"), 0));
        assert!(!set.allows(Capability::Write, Some("exports-evil/a.mp4"), 0));
        assert!(!set.allows(Capability::Write, Some("../exports/a.mp4"), 0));
        assert!(!set.allows(Capability::Write, None, 0));
        assert_eq!(
            set.check(Capability::Write, Some("src/main.rs"), 0)
                .unwrap_err()
                .reason,
            DenialReason::OutOfScope
        );
    }

    #[test]
    fn expired_grant_reports_expired() {
        let set = GrantSet::new(vec![Grant {
            capability: Capability::Network,
            path_prefix: None,
            expires_at: Some(100),
        }]);
        assert!(set.allows(Capability::Network, None, 99));
        assert_eq!(
            set.check(Capability::Network, None, 100)
                .unwrap_err()
                .reason,
            DenialReason::Expired
        );
    }

    #[test]
    fn attenuation_never_widens() {
        let parent = GrantSet::new(vec![Grant {
            capability: Capability::Write,
            path_prefix: Some("exports".into()),
            expires_at: Some(1000),
        }]);
        let narrower = GrantSet::new(vec![Grant {
            capability: Capability::Write,
            path_prefix: Some("exports/final".into()),
            expires_at: Some(500),
        }]);
        let wider_path = GrantSet::new(vec![Grant::unscoped(Capability::Write)]);
        let longer = GrantSet::new(vec![Grant {
            capability: Capability::Write,
            path_prefix: Some("exports".into()),
            expires_at: None,
        }]);
        assert!(narrower.is_attenuation_of(&parent));
        assert!(!wider_path.is_attenuation_of(&parent));
        assert!(!longer.is_attenuation_of(&parent));
    }

    #[test]
    fn manifest_validation_and_partition() {
        let manifest = PermissionManifest {
            schema_version: 1,
            requested: vec![
                Grant::unscoped(Capability::Assets),
                Grant::unscoped(Capability::Network),
                Grant::unscoped(Capability::Network),
                Grant {
                    capability: Capability::Write,
                    path_prefix: Some("../outside".into()),
                    expires_at: None,
                },
            ],
            rationale: vec![],
        };
        let problems = manifest.validate();
        assert!(problems.contains(&ManifestProblem::DuplicateCapability(Capability::Network)));
        assert!(problems.contains(&ManifestProblem::UnjustifiedAmbient(Capability::Network)));
        assert!(problems
            .iter()
            .any(|p| matches!(p, ManifestProblem::EscapingPrefix(_))));
        let (auto, human) = manifest.partition(&GrantSet::sandbox_default(), 0);
        assert_eq!(auto.len(), 1);
        assert_eq!(human.len(), 3);
    }

    #[test]
    fn approval_binds_args_and_blocks_self_approval() {
        let args = br#"{"output":"final.mp4"}"#;
        let request = ApprovalRequest {
            id: "appr-1".into(),
            action: "export_mp4".into(),
            class: ActionClass::FinalDelivery,
            args_sha256: args_digest(args),
            requested_by: "agent".into(),
            requested_at: 0,
            expires_at: 600,
        };
        let human = ApprovalDecision::Approved {
            by: "human".into(),
            at: 10,
        };
        assert!(request.authorize(&human, args, 10).is_ok());
        assert_eq!(
            request.authorize(&human, br#"{"output":"other.mp4"}"#, 10),
            Err(ApprovalError::ArgsMismatch)
        );
        let self_approved = ApprovalDecision::Approved {
            by: "agent".into(),
            at: 10,
        };
        assert_eq!(
            request.authorize(&self_approved, args, 10),
            Err(ApprovalError::SelfApproval)
        );
        assert_eq!(
            request.authorize(&human, args, 600),
            Err(ApprovalError::Expired)
        );
        assert_eq!(
            request.authorize(&ApprovalDecision::Pending, args, 10),
            Err(ApprovalError::StillPending)
        );
    }

    #[test]
    fn capability_names_round_trip() {
        for cap in Capability::ALL {
            assert_eq!(Capability::parse(cap.as_str()), Some(cap));
        }
        assert_eq!(Capability::parse("root"), None);
    }
}
