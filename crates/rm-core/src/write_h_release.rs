//! H03 Release engineering + H13 Compatibility matrix:
//! channels, versioned surfaces, release gate evaluation,
//! rollback planning, generated compatibility matrix and
//! deprecation windows. Complements `trust_release`
//! (semver/checklist shapes) with the channel/promotion
//! and matrix-generation decisions those left partial,
//! plus WS20 release items (RM-1973/1974/1978/1997/1999)
//! as evaluable policy. Signing/hosting remain external:
//! this module refuses to call an unsigned, unprovenanced
//! artifact releasable instead of faking either.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel {
    Nightly,
    Beta,
    Stable,
}

impl Channel {
    /// Promotion order; skipping a channel is refused.
    pub fn next(self) -> Option<Channel> {
        match self {
            Self::Nightly => Some(Self::Beta),
            Self::Beta => Some(Self::Stable),
            Self::Stable => None,
        }
    }
    pub fn requires_signature(self) -> bool {
        matches!(self, Self::Beta | Self::Stable)
    }
    pub fn support_window_days(self) -> u32 {
        match self {
            Self::Nightly => 14,
            Self::Beta => 60,
            Self::Stable => 365,
        }
    }
}

/// Versioned public surfaces (RM-1974). A breaking change
/// on any surface forces a major bump of that surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Surface {
    App,
    Scene,
    Script,
    PluginApi,
    Web,
    Mcp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SurfaceVersion {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().trim_start_matches('v').split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
    pub fn is_breaking_from(self, older: SurfaceVersion) -> bool {
        self.major > older.major
    }
    /// Same-major reader compatibility (pre-1.0: minor is
    /// the breaking axis, per semver).
    pub fn reads(self, written: SurfaceVersion) -> bool {
        if self.major != written.major {
            return false;
        }
        if self.major == 0 {
            self.minor >= written.minor
        } else {
            true
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseCandidate {
    pub version: String,
    pub channel: Channel,
    pub source_commit: String,
    pub artifact_sha256: Option<String>,
    pub sbom_present: bool,
    pub signature_key_id: Option<String>,
    pub changelog_entry: bool,
    pub ci_green: Option<bool>,
    pub determinism_checked: Option<bool>,
    pub security_gate: Option<bool>,
    pub docs_updated: bool,
    pub migration_guide: Option<bool>,
    pub breaking_surfaces: Vec<Surface>,
    pub rollback_target: Option<String>,
}

/// Release gate: unknown (`None`) blocks exactly like a
/// failure. Nothing here runs CI; it judges recorded
/// evidence so a missing check cannot slip through.
pub fn release_blockers(rc: &ReleaseCandidate) -> Vec<String> {
    let mut p = Vec::new();
    if SurfaceVersion::parse(&rc.version).is_none() {
        p.push(format!("version {:?} is not semver", rc.version));
    }
    if rc.source_commit.trim().is_empty() {
        p.push("no source commit recorded".into());
    }
    match &rc.artifact_sha256 {
        Some(sum) if sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit()) => {}
        _ => p.push("artifact digest missing or malformed".into()),
    }
    if !rc.sbom_present {
        p.push("SBOM missing".into());
    }
    if rc.channel.requires_signature() && rc.signature_key_id.is_none() {
        p.push("channel requires a signature claim".into());
    }
    if !rc.changelog_entry {
        p.push("changelog entry missing".into());
    }
    for (name, verdict) in [
        ("ci", rc.ci_green),
        ("determinism", rc.determinism_checked),
        ("security", rc.security_gate),
    ] {
        match verdict {
            Some(true) => {}
            Some(false) => p.push(format!("{name} gate failed")),
            None => p.push(format!("{name} gate not recorded")),
        }
    }
    if !rc.docs_updated {
        p.push("docs not updated for this release".into());
    }
    if !rc.breaking_surfaces.is_empty() && rc.migration_guide != Some(true) {
        p.push("breaking surfaces without a migration guide".into());
    }
    if rc.channel == Channel::Stable && rc.rollback_target.is_none() {
        p.push("stable release without a rollback target".into());
    }
    p
}

pub fn promotable(from: Channel, to: Channel, rc: &ReleaseCandidate) -> Vec<String> {
    let mut p = release_blockers(rc);
    if from.next() != Some(to) {
        p.push(format!("promotion {from:?} -> {to:?} skips a channel"));
    }
    if rc.channel != to {
        p.push("candidate channel does not match promotion target".into());
    }
    p
}

// ---------- Rollback (H03 D18/D39) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackPlan {
    pub from_version: String,
    pub to_version: String,
    pub preserves_projects: bool,
    pub plugin_compat_checked: bool,
    pub data_migration_reversible: Option<bool>,
    pub announcement: String,
}

pub fn rollback_problems(plan: &RollbackPlan) -> Vec<String> {
    let mut p = Vec::new();
    if plan.from_version == plan.to_version {
        p.push("rollback target equals current version".into());
    }
    if !plan.preserves_projects {
        p.push("rollback would not preserve user projects".into());
    }
    if !plan.plugin_compat_checked {
        p.push("plugin compatibility after rollback unchecked".into());
    }
    match plan.data_migration_reversible {
        Some(true) => {}
        Some(false) => {
            p.push("data migration is irreversible; rollback needs a restore path".into())
        }
        None => p.push("migration reversibility unknown".into()),
    }
    if plan.announcement.trim().is_empty() {
        p.push("no user-facing rollback announcement".into());
    }
    p
}

// ---------- H13: generated compatibility matrix ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Compat {
    Compatible,
    CompatibleDeprecated,
    Incompatible,
    /// Default. Unknown is never rendered as compatible.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatRow {
    pub surface: Surface,
    pub release: String,
    pub reader: SurfaceVersion,
    pub written_by: SurfaceVersion,
    pub deprecated: bool,
    pub verdict: Compat,
}

pub fn compat_verdict(reader: SurfaceVersion, written: SurfaceVersion, deprecated: bool) -> Compat {
    if !reader.reads(written) {
        Compat::Incompatible
    } else if deprecated {
        Compat::CompatibleDeprecated
    } else {
        Compat::Compatible
    }
}

/// Generate the matrix for one release from declared
/// surface versions; undeclared surfaces stay Unknown.
pub fn generate_matrix(
    release: &str,
    reader: &BTreeMap<Surface, SurfaceVersion>,
    written_by: &BTreeMap<Surface, SurfaceVersion>,
    deprecated: &[Surface],
) -> Vec<CompatRow> {
    [
        Surface::App,
        Surface::Scene,
        Surface::Script,
        Surface::PluginApi,
        Surface::Web,
        Surface::Mcp,
    ]
    .into_iter()
    .map(|surface| {
        let (r, w) = (reader.get(&surface), written_by.get(&surface));
        let verdict = match (r, w) {
            (Some(r), Some(w)) => compat_verdict(*r, *w, deprecated.contains(&surface)),
            _ => Compat::Unknown,
        };
        CompatRow {
            surface,
            release: release.to_string(),
            reader: r.copied().unwrap_or(SurfaceVersion {
                major: 0,
                minor: 0,
                patch: 0,
            }),
            written_by: w.copied().unwrap_or(SurfaceVersion {
                major: 0,
                minor: 0,
                patch: 0,
            }),
            deprecated: deprecated.contains(&surface),
            verdict,
        }
    })
    .collect()
}

pub fn matrix_blockers(rows: &[CompatRow]) -> Vec<String> {
    rows.iter()
        .filter(|r| matches!(r.verdict, Compat::Incompatible | Compat::Unknown))
        .map(|r| format!("{:?} surface is {:?}", r.surface, r.verdict))
        .collect()
}

// ---------- Deprecation windows (D46) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deprecation {
    pub surface: Surface,
    pub item: String,
    pub deprecated_in: SurfaceVersion,
    pub removal_in: SurfaceVersion,
    pub replacement: Option<String>,
    pub migration_guide: bool,
}

pub fn deprecation_problems(d: &Deprecation) -> Vec<String> {
    let mut p = Vec::new();
    if d.removal_in.major <= d.deprecated_in.major && d.deprecated_in.major > 0 {
        p.push("removal must wait for a major bump".into());
    }
    if d.deprecated_in.major == 0 && d.removal_in.minor <= d.deprecated_in.minor {
        p.push("pre-1.0 removal must wait at least one minor".into());
    }
    if d.replacement.is_none() && !d.migration_guide {
        p.push("deprecated without replacement or migration guide".into());
    }
    p
}

// ---------- Update manifest (RM-1978, proof-carrying) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    pub channel: Channel,
    pub artifact_sha256: String,
    pub signature_key_id: Option<String>,
    pub min_reader: BTreeMap<Surface, SurfaceVersion>,
    pub preserves_projects: bool,
}

/// An update is acceptable only if signed (beta/stable),
/// digest-bound, project-preserving and readable by the
/// installed surfaces. Verification of the signature
/// itself is injected by the host; absence blocks.
pub fn update_problems(
    m: &UpdateManifest,
    installed: &BTreeMap<Surface, SurfaceVersion>,
) -> Vec<String> {
    let mut p = Vec::new();
    if m.artifact_sha256.len() != 64 || !m.artifact_sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        p.push("update digest malformed".into());
    }
    if m.channel.requires_signature() && m.signature_key_id.is_none() {
        p.push("unsigned update on a signed channel".into());
    }
    if !m.preserves_projects {
        p.push("update does not preserve projects".into());
    }
    for (surface, need) in &m.min_reader {
        match installed.get(surface) {
            Some(have) if have.reads(*need) => {}
            _ => p.push(format!("installed {surface:?} cannot read this update")),
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate() -> ReleaseCandidate {
        ReleaseCandidate {
            version: "0.2.0".into(),
            channel: Channel::Stable,
            source_commit: "abc123".into(),
            artifact_sha256: Some("a".repeat(64)),
            sbom_present: true,
            signature_key_id: Some("key-1".into()),
            changelog_entry: true,
            ci_green: Some(true),
            determinism_checked: Some(true),
            security_gate: Some(true),
            docs_updated: true,
            migration_guide: None,
            breaking_surfaces: vec![],
            rollback_target: Some("0.1.0".into()),
        }
    }

    #[test]
    fn gate_blocks_unknowns() {
        assert!(release_blockers(&candidate()).is_empty());
        let mut rc = candidate();
        rc.ci_green = None;
        assert!(release_blockers(&rc).iter().any(|b| b.contains("ci")));
        rc = candidate();
        rc.breaking_surfaces = vec![Surface::Scene];
        assert_eq!(release_blockers(&rc).len(), 1);
    }

    #[test]
    fn promotion_cannot_skip_channels() {
        let rc = candidate();
        assert!(!promotable(Channel::Nightly, Channel::Stable, &rc).is_empty());
        assert!(promotable(Channel::Beta, Channel::Stable, &rc).is_empty());
    }

    #[test]
    fn matrix_defaults_unknown_and_blocks() {
        let mut reader = BTreeMap::new();
        reader.insert(
            Surface::Scene,
            SurfaceVersion {
                major: 2,
                minor: 0,
                patch: 0,
            },
        );
        let mut written = BTreeMap::new();
        written.insert(
            Surface::Scene,
            SurfaceVersion {
                major: 2,
                minor: 1,
                patch: 0,
            },
        );
        let rows = generate_matrix("0.2.0", &reader, &written, &[]);
        assert_eq!(rows.len(), 6);
        assert_eq!(matrix_blockers(&rows).len(), 5);
        assert_eq!(rows[1].verdict, Compat::Compatible);
    }

    #[test]
    fn deprecation_and_rollback_rules() {
        let d = Deprecation {
            surface: Surface::Script,
            item: "old_fn".into(),
            deprecated_in: SurfaceVersion {
                major: 1,
                minor: 2,
                patch: 0,
            },
            removal_in: SurfaceVersion {
                major: 1,
                minor: 3,
                patch: 0,
            },
            replacement: None,
            migration_guide: false,
        };
        assert_eq!(deprecation_problems(&d).len(), 2);
        let plan = RollbackPlan {
            from_version: "0.2.0".into(),
            to_version: "0.1.0".into(),
            preserves_projects: true,
            plugin_compat_checked: true,
            data_migration_reversible: None,
            announcement: "rolling back".into(),
        };
        assert_eq!(rollback_problems(&plan).len(), 1);
    }
}
