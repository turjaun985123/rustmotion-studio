//! Granular capability model (RM-1903, RM-1915, RM-1926;
//! Plan 3 D14).
//!
//! Wave 5 plugins declare coarse `read|write|export`. API 2
//! splits that into scoped capabilities: filesystem access is
//! per-path and read/write separated, network is per-host,
//! and editor / render / asset / agent surfaces are distinct
//! grants. A capability is only ever *declared* by the
//! manifest, *granted* by the user/host policy, and *checked*
//! at call time — three separate sets, so an update that
//! quietly widens its declarations is detected as escalation
//! and re-approved, never auto-granted.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// One scoped permission. Serialized as a tagged object so
/// manifests stay readable and diffable:
/// `{"kind":"fs_read","path":"assets"}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Capability {
    /// Read project state through the session API.
    SessionRead,
    /// Mutate the project through typed edits.
    SessionWrite,
    /// Render / export outputs.
    SessionExport,
    /// Read files under a project-relative path prefix.
    FsRead {
        path: String,
    },
    /// Write files under a project-relative path prefix.
    FsWrite {
        path: String,
    },
    /// Outbound network to one host (exact or `*.suffix`).
    Network {
        host: String,
    },
    /// Contribute editor panels/inspectors/overlays.
    EditorUi,
    /// Register editor commands / keybindings.
    EditorCommand,
    /// Provide a render pass / material / post effect.
    RenderHook,
    /// Import assets or provide derivatives.
    AssetAdapter,
    /// Expose an agent/MCP tool (schema-validated, RM-1915).
    AgentTool,
    /// Run RMScript package code inside the script sandbox.
    ScriptPackage,
    /// Spawn subprocesses. Highest risk; never implied.
    ProcessSpawn,
    /// Read clipboard. Write is a separate, higher grant.
    ClipboardRead,
    ClipboardWrite,
}

impl Capability {
    pub fn as_str(&self) -> &'static str {
        match self {
            Capability::SessionRead => "session_read",
            Capability::SessionWrite => "session_write",
            Capability::SessionExport => "session_export",
            Capability::FsRead { .. } => "fs_read",
            Capability::FsWrite { .. } => "fs_write",
            Capability::Network { .. } => "network",
            Capability::EditorUi => "editor_ui",
            Capability::EditorCommand => "editor_command",
            Capability::RenderHook => "render_hook",
            Capability::AssetAdapter => "asset_adapter",
            Capability::AgentTool => "agent_tool",
            Capability::ScriptPackage => "script_package",
            Capability::ProcessSpawn => "process_spawn",
            Capability::ClipboardRead => "clipboard_read",
            Capability::ClipboardWrite => "clipboard_write",
        }
    }

    /// Human-facing risk, shown at install/approval time.
    pub fn risk(&self) -> Risk {
        match self {
            Capability::SessionRead | Capability::EditorUi | Capability::ClipboardRead => Risk::Low,
            Capability::EditorCommand
            | Capability::RenderHook
            | Capability::AssetAdapter
            | Capability::ScriptPackage
            | Capability::FsRead { .. } => Risk::Medium,
            Capability::SessionWrite
            | Capability::SessionExport
            | Capability::AgentTool
            | Capability::ClipboardWrite
            | Capability::FsWrite { .. }
            | Capability::Network { .. } => Risk::High,
            Capability::ProcessSpawn => Risk::Critical,
        }
    }

    /// Capabilities a host must never grant silently: install
    /// and update flows require an explicit approval naming
    /// each one (Plan 3 D38).
    pub fn requires_explicit_approval(&self) -> bool {
        matches!(self.risk(), Risk::High | Risk::Critical)
    }

    /// Does this grant cover the requested capability? Scoped
    /// grants cover narrower scopes: `fs_read assets` covers
    /// `fs_read assets/tex`, never the reverse; `network
    /// *.example.com` covers `api.example.com`, not
    /// `example.com` itself or `evilexample.com`.
    pub fn covers(&self, requested: &Capability) -> bool {
        match (self, requested) {
            (Capability::FsRead { path: grant }, Capability::FsRead { path: want })
            | (Capability::FsWrite { path: grant }, Capability::FsWrite { path: want }) => {
                path_covers(grant, want)
            }
            (Capability::Network { host: grant }, Capability::Network { host: want }) => {
                host_covers(grant, want)
            }
            _ => self == requested,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Low,
    Medium,
    High,
    Critical,
}

fn normalize_path(path: &str) -> String {
    path.trim_matches('/').replace('\\', "/")
}

pub fn path_covers(grant: &str, want: &str) -> bool {
    let grant = normalize_path(grant);
    let want = normalize_path(want);
    if grant.is_empty() || grant == "." {
        return !want.starts_with("..");
    }
    want == grant || want.starts_with(&format!("{grant}/"))
}

pub fn host_covers(grant: &str, want: &str) -> bool {
    let grant = grant.trim().to_ascii_lowercase();
    let want = want.trim().to_ascii_lowercase();
    if let Some(suffix) = grant.strip_prefix("*.") {
        want.len() > suffix.len() + 1 && want.ends_with(&format!(".{suffix}"))
    } else {
        grant == want
    }
}

/// An ordered, deduplicated capability set. BTreeSet keeps
/// serialization deterministic (lockfiles, audit logs, diffs).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CapabilitySet(pub BTreeSet<Capability>);

impl CapabilitySet {
    pub fn new(caps: impl IntoIterator<Item = Capability>) -> Self {
        CapabilitySet(caps.into_iter().collect())
    }
    pub fn contains(&self, cap: &Capability) -> bool {
        self.0.iter().any(|grant| grant.covers(cap))
    }
    pub fn is_subset_of(&self, other: &CapabilitySet) -> bool {
        self.0.iter().all(|cap| other.contains(cap))
    }
    pub fn max_risk(&self) -> Option<Risk> {
        self.0.iter().map(Capability::risk).max()
    }
    /// Capabilities in `self` not covered by `other` — the
    /// escalation an update is asking for.
    pub fn excess_over(&self, other: &CapabilitySet) -> Vec<Capability> {
        self.0
            .iter()
            .filter(|cap| !other.contains(cap))
            .cloned()
            .collect()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Capability> {
        self.0.iter()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Outcome of checking declared capabilities against what the
/// user/host has granted and what policy forbids outright.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantDecision {
    pub granted: Vec<Capability>,
    /// Declared but not yet approved; plugin may load with
    /// these calls denied, or install pauses for approval.
    pub pending_approval: Vec<Capability>,
    /// Declared but forbidden by host policy (e.g. a managed
    /// install forbidding network). Loading must refuse or
    /// run with the capability hard-denied, per host policy.
    pub forbidden: Vec<Capability>,
}

impl GrantDecision {
    pub fn fully_granted(&self) -> bool {
        self.pending_approval.is_empty() && self.forbidden.is_empty()
    }
}

/// Host policy: capabilities no plugin may hold on this
/// install, regardless of user approval.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityPolicy {
    #[serde(default)]
    pub forbidden: CapabilitySet,
    /// When true, low/medium capabilities are auto-granted at
    /// install; high/critical always need explicit approval.
    #[serde(default)]
    pub auto_grant_below_high: bool,
}

pub fn decide_grants(
    declared: &CapabilitySet,
    approved: &CapabilitySet,
    policy: &CapabilityPolicy,
) -> GrantDecision {
    let mut decision = GrantDecision {
        granted: Vec::new(),
        pending_approval: Vec::new(),
        forbidden: Vec::new(),
    };
    for cap in declared.iter() {
        if policy.forbidden.contains(cap) {
            decision.forbidden.push(cap.clone());
        } else if approved.contains(cap)
            || (policy.auto_grant_below_high && !cap.requires_explicit_approval())
        {
            decision.granted.push(cap.clone());
        } else {
            decision.pending_approval.push(cap.clone());
        }
    }
    decision
}

/// Map a Wave 5 coarse capability onto API 2 grants, for
/// legacy manifest migration. `export` implies read (the host
/// always allowed reading state to decide what to export);
/// nothing implies process spawn or network.
pub fn from_legacy(name: &str) -> Option<Vec<Capability>> {
    match name {
        "read" => Some(vec![Capability::SessionRead]),
        "write" => Some(vec![Capability::SessionRead, Capability::SessionWrite]),
        "export" => Some(vec![Capability::SessionRead, Capability::SessionExport]),
        _ => None,
    }
}

/// Which session commands each capability unlocks. This is
/// the API 2 refinement of the Wave 5 gate table in
/// `docs/PLUGINS.md`; anything not listed is denied,
/// including `plugin_run` (no nested plugins) and
/// `project_open` (no switching projects).
pub fn session_command_capability(command: &str) -> Option<Capability> {
    Some(match command {
        "state" | "project_state" | "validate" | "project_validate" | "scene_summary"
        | "timeline_summary" | "asset_list" | "subtitles_list" | "comments_list"
        | "review_report" | "approvals_list" | "diff" | "project_diff" | "templates_list"
        | "template_validate" | "plugins_list" | "job_status" | "audio_analyze" => {
            Capability::SessionRead
        }
        "edit"
        | "edit_apply"
        | "edit_apply_batch"
        | "undo"
        | "redo"
        | "comment_add"
        | "comment_reply"
        | "comment_resolve"
        | "comment_reopen"
        | "comment_assign"
        | "approval_set"
        | "project_save"
        | "project_save_as"
        | "template_instantiate" => Capability::SessionWrite,
        "export" | "export_mp4" | "render" | "render_frames" | "preview_frame"
        | "preview_start" | "subtitles_export" | "audio_mix" => Capability::SessionExport,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fs_read(p: &str) -> Capability {
        Capability::FsRead { path: p.into() }
    }
    fn net(h: &str) -> Capability {
        Capability::Network { host: h.into() }
    }

    #[test]
    fn scoped_coverage_is_one_directional() {
        assert!(fs_read("assets").covers(&fs_read("assets/tex/a.png")));
        assert!(!fs_read("assets/tex").covers(&fs_read("assets")));
        assert!(!fs_read("assets").covers(&fs_read("assets2/secret")));
        assert!(!fs_read("assets").covers(&Capability::FsWrite {
            path: "assets".into()
        }));
        assert!(net("*.example.com").covers(&net("api.example.com")));
        assert!(!net("*.example.com").covers(&net("example.com")));
        assert!(!net("*.example.com").covers(&net("evilexample.com")));
        assert!(net("api.example.com").covers(&net("API.example.com")));
    }

    #[test]
    fn escalation_is_the_excess_over_previous_grants() {
        let before = CapabilitySet::new([Capability::SessionRead, fs_read("assets")]);
        let after = CapabilitySet::new([
            Capability::SessionRead,
            fs_read("assets/tex"),
            net("api.example.com"),
        ]);
        // Narrower fs scope is not escalation; network is.
        assert_eq!(after.excess_over(&before), vec![net("api.example.com")]);
        assert!(!after.is_subset_of(&before));
        assert!(before.is_subset_of(&CapabilitySet::new(
            [Capability::SessionRead, fs_read("."),]
        )));
    }

    #[test]
    fn grant_decision_splits_pending_and_forbidden() {
        let declared = CapabilitySet::new([
            Capability::SessionRead,
            Capability::SessionWrite,
            net("api.example.com"),
        ]);
        let approved = CapabilitySet::new([Capability::SessionWrite]);
        let policy = CapabilityPolicy {
            forbidden: CapabilitySet::new([net("*.example.com")]),
            auto_grant_below_high: true,
        };
        let d = decide_grants(&declared, &approved, &policy);
        assert_eq!(d.granted.len(), 2); // read auto, write approved
        assert_eq!(d.forbidden, vec![net("api.example.com")]);
        assert!(d.pending_approval.is_empty());
        assert!(!d.fully_granted());
    }

    #[test]
    fn legacy_mapping_never_implies_spawn_or_network() {
        for name in ["read", "write", "export"] {
            let caps = from_legacy(name).unwrap();
            assert!(!caps.contains(&Capability::ProcessSpawn));
            assert!(caps
                .iter()
                .all(|c| !matches!(c, Capability::Network { .. })));
        }
        assert!(from_legacy("root").is_none());
    }

    #[test]
    fn session_gate_denies_nested_plugins_and_project_switch() {
        assert_eq!(session_command_capability("plugin_run"), None);
        assert_eq!(session_command_capability("project_open"), None);
        assert_eq!(
            session_command_capability("edit_apply"),
            Some(Capability::SessionWrite)
        );
        assert_eq!(
            session_command_capability("subtitles_list"),
            Some(Capability::SessionRead)
        );
    }

    #[test]
    fn risk_orders_and_approval_threshold() {
        assert!(Risk::Critical > Risk::High);
        assert!(Capability::ProcessSpawn.requires_explicit_approval());
        assert!(!Capability::SessionRead.requires_explicit_approval());
        assert_eq!(
            CapabilitySet::new([Capability::SessionRead, Capability::ProcessSpawn]).max_risk(),
            Some(Risk::Critical)
        );
    }
}
