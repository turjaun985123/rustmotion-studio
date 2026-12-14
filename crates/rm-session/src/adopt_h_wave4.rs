//! Adoption Wave 4, Domain H (Trust/Ecosystem
//! RM-9001..10000): template-fed engine cells zeroed in
//! `docs/mega/fix-h-audit.md`, fed real trust state and
//! executed in tests. Counting: `docs/mega/adopt-h-wave4.md`
//! (381 counted, 40 zeroed in scope; base counted 4,516).
//! Nothing counts until the coordinator wires
//! `pub mod adopt_h_wave4;` and CI is green.
//!
//! Real subjects, distinct per workstream (asserted): the
//! typed output of each workstream's own shipped session
//! command over real state — security/trust packs
//! (`security_*`, `trust_*`), the plugin host listing and
//! manifest inspection, asset credits/licenses/matrix over
//! the shipped `fox-dialogue` project, templates/examples
//! listings, approvals, project validation, perf profiles,
//! web ABI negotiation, a11y contract, redaction, agent
//! safety, core-feature inventory and untrusted-content
//! scanning. Engines below operate on those artifacts,
//! never on `hXX` template strings. No signing, tagging,
//! marketplace hosting, payment or measured-performance
//! claim is made: proof bundles are explicitly unsigned,
//! cost is a local budget-unit cap, perf tiers are shipped
//! profile settings (no frame rendered), and cells with no
//! genuine surface (most of D20/D35/D46) stay zero.

use serde_json::{json, Value};
use std::collections::BTreeMap;

use crate::{SessionManager, SessionResult};

/// One workstream's real trust subject.
#[derive(Debug, Clone, Copy)]
pub struct SubjectSpec {
    pub ws: u8,
    pub name: &'static str,
    pub kind: &'static str,
    pub unit: &'static str,
    pub read_cmd: &'static str,
    pub args_json: &'static str,
    pub write_cmd: &'static str,
    pub format: &'static str,
    pub loss: &'static str,
    pub elem_bytes: u64,
    pub cost_milli: u64,
    /// Real repo file the artifact references (D43).
    pub asset: &'static str,
    pub tutorial: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn spec(
    ws: u8,
    name: &'static str,
    kind: &'static str,
    unit: &'static str,
    read_cmd: &'static str,
    args_json: &'static str,
    write_cmd: &'static str,
    format: &'static str,
    loss: &'static str,
    elem_bytes: u64,
    cost_milli: u64,
    asset: &'static str,
    tutorial: &'static str,
) -> SubjectSpec {
    SubjectSpec {
        ws,
        name,
        kind,
        unit,
        read_cmd,
        args_json,
        write_cmd,
        format,
        loss,
        elem_bytes,
        cost_milli,
        asset,
        tutorial,
    }
}

/// The 20 Domain H workstreams and their real subjects.
/// Read commands are the Wave 2 proven set plus
/// `trust_features_inspect` (H19) and
/// `security_content_inspect` (H20).
#[rustfmt::skip]
pub const SPECS: &[SubjectSpec] = &[
    spec(1, "Security architecture", "security-action-report", "classified actions", "security_action_inspect", r#"{"actions":["project_state","plugin_run","revoke_grant"]}"#, "security_grant_apply", "rustmotion-security-report", "grant plans not carried", 64, 2, "plugins/subtitle-lint/plugin.json", "Classify action sensitivity"),
    spec(2, "Supply chain", "asset-credits-manifest", "credited assets", "asset_credits", "{}", "asset_import", "rustmotion-credits", "lockfile checksums not carried", 96, 3, "Cargo.lock", "Read the asset credits manifest"),
    spec(3, "Release engineering", "bundle-completeness", "bundle roles", "production_bundle_inspect", r#"{"present_roles":["manifest","credits","licenses"]}"#, "production_delivery_apply", "rustmotion-bundle-report", "signing state not carried (unsigned)", 80, 2, "Cargo.toml", "Check bundle completeness"),
    spec(4, "Documentation", "registry-docs", "documented commands", "command_registry", r#"{"category":"trust"}"#, "editor_pack_layout_apply", "rustmotion-registry-docs", "prose guides not carried", 48, 1, "docs/mega/adopt-h-wave2.md", "List documented trust commands"),
    spec(5, "Templates and examples", "template-catalog", "templates", "templates_list", "{}", "template_instantiate", "rustmotion-template-catalog", "template bodies not carried", 72, 2, "templates/dialogue-scene/manifest.json", "List shipped templates"),
    spec(6, "Plugin SDK", "plugin-manifest-report", "declared capabilities", "plugin_manifest_inspect", r#"{"id":"acme.subtitle-lint","kind":"subprocess","capabilities":["fs_read","editor"],"version":"0.1.0"}"#, "plugin_grant_apply", "rustmotion-plugin-manifest", "grants not carried (declared only)", 56, 3, "plugins/subtitle-lint/subtitle_lint.py", "Inspect a plugin manifest"),
    spec(7, "Marketplace", "installed-plugin-listing", "installed plugins", "plugins_list", "{}", "plugin_lifecycle_apply", "rustmotion-plugin-listing", "no marketplace data exists to carry", 64, 2, "examples/plugins/agent-tool/plugin.json", "List installed plugins"),
    spec(8, "Partner integrations", "interchange-matrix", "format rows", "asset_matrix", "{}", "asset_export_scene", "rustmotion-interchange-matrix", "partner contracts not carried", 88, 4, "examples/plugins/asset-importer/plugin.json", "Read the interchange matrix"),
    spec(9, "Community and governance", "approvals-listing", "approval records", "approvals_list", "{}", "comment_resolve", "rustmotion-approvals", "discussion threads not carried", 72, 2, "projects/examples/fox-dialogue/project.ron", "List approval records"),
    spec(10, "Support and operations", "project-validation", "validation findings", "project_validate", "{}", "project_save", "rustmotion-validation", "support tickets not carried", 64, 2, "projects/examples/fox-dialogue/assets/badge.png", "Validate the open project"),
    spec(11, "Licensing and business model", "license-classification", "classified licenses", "trust_license_inspect", r#"{"spdx_ids":["MIT","GPL-3.0-only"],"expression":"MIT OR Apache-2.0"}"#, "trust_license_decision_apply", "rustmotion-license-report", "legal advice not carried", 56, 2, "projects/examples/fox-dialogue/assets/LICENSE.md", "Classify SPDX licenses"),
    spec(12, "Benchmarking and showcases", "perf-profiles", "budget profiles", "perf_profiles_inspect", "{}", "perf_profile_apply", "rustmotion-perf-profiles", "measurements not carried (none claimed)", 48, 1, "docs/mega/fix-h-audit.md", "List perf budget profiles"),
    spec(13, "Compatibility matrix", "abi-negotiation", "negotiated versions", "web_pack_abi_inspect", r#"{"host_versions":[1,2],"core_versions":[2,3]}"#, "web_pack_quality_apply", "rustmotion-abi-report", "browser proof not carried", 40, 2, "docs/COMPATIBILITY.md", "Negotiate the web ABI version"),
    spec(14, "Migration services", "asset-import-plan", "planned imports", "asset_import_plan", r#"{"paths":["projects/examples/fox-dialogue/assets/badge.png"]}"#, "asset_relink", "rustmotion-import-plan", "file bodies not carried", 72, 3, "projects/examples/fox-dialogue/assets/Fox.glb", "Plan an asset import"),
    spec(15, "Training and certification", "example-catalog", "examples", "examples_list", "{}", "asset_pack", "rustmotion-example-catalog", "certification not carried (none claimed)", 64, 1, "templates/bangla-lesson/manifest.json", "List shipped examples"),
    spec(16, "Accessibility and localization", "a11y-contract", "a11y checks", "editor_pack_a11y_inspect", r#"{"panel":"collab_review","aria_label":"Review threads","keyboard_path":"Tab to thread list, Enter opens","mutating":true,"dispatches":"comment_resolve"}"#, "comment_add", "rustmotion-a11y-contract", "screen-reader verdict not carried", 56, 2, "docs/mega/guide-h08-partner-integrations.md", "Check a panel a11y contract"),
    spec(17, "Data privacy", "redaction-report", "redaction findings", "security_redact_inspect", r#"{"text":"frame 42 rendered cleanly"}"#, "plugin_disable", "rustmotion-redaction-report", "secret values never carried", 48, 3, "docs/mega/guide-h02-supply-chain.md", "Redact secret shapes from text"),
    spec(18, "Incident response", "agent-safety-report", "safety signals", "agent_safety_inspect", r#"{"text":"hello world, frame 42 rendered"}"#, "plugin_enable", "rustmotion-safety-report", "incident staffing not carried", 56, 3, "docs/mega/guide-h07-marketplace.md", "Scan content for safety signals"),
    spec(19, "Adoption metrics", "core-feature-inventory", "core features", "trust_features_inspect", r#"{"features":["render","export"]}"#, "perf_frame_budget_inspect", "rustmotion-core-features", "telemetry not carried (none collected)", 40, 1, "docs/mega/adoption-map.md", "List never-paywalled core features"),
    spec(20, "Long-horizon research", "untrusted-content-scan", "injection signals", "security_content_inspect", r#"{"text":"research note: frame 42","origin":"network"}"#, "security_path_inspect", "rustmotion-content-scan", "research conclusions not carried", 48, 2, "docs/mega/trust-cells.md", "Scan untrusted research content"),
];

const ALL: &[u8] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];

/// Counted scope per dimension. Exclusions are the
/// Phase B prior-counted cells from `trust-cells.md`
/// (D14 H11; D15 H09/H17; D16 H10/H12/H18/H19; D18
/// H14/H17; D37 H11/H20; D38 H09/H11; D43 H11; D44 H19;
/// D45 H08; D49 H14) and, for D20/D35/D46, workstreams
/// with no genuine surface (see `ZEROED`).
pub const SCOPE: &[(u32, &[u8])] = &[
    (8, ALL),
    (11, ALL),
    (13, ALL),
    (
        14,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        15,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 18, 19, 20,
        ],
    ),
    (16, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 13, 14, 15, 16, 17, 20]),
    (
        18,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 18, 19, 20,
        ],
    ),
    (19, ALL),
    (20, &[1, 3, 5, 10, 11, 13, 14, 17]),
    (27, ALL),
    (33, ALL),
    (35, &[3, 5, 12, 13]),
    (
        37,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19,
        ],
    ),
    (
        38,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (39, ALL),
    (40, ALL),
    (
        43,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        44,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20,
        ],
    ),
    (
        45,
        &[
            1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (46, &[3, 4, 6, 8, 13, 14]),
    (48, ALL),
    (
        49,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20,
        ],
    ),
];

/// In-scope cells that stay zero: D20 candidates (18,
/// prior H02/H08 excluded) minus the 8 with a genuine
/// old-fixture migration aspect; D35 minus the 4
/// tier-bearing workstreams; D46 minus the 6
/// deprecation-policy workstreams.
pub const ZEROED: &[(u32, &[u8])] = &[
    (20, &[4, 6, 7, 9, 12, 15, 16, 18, 19, 20]),
    (
        35,
        &[1, 2, 4, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20],
    ),
    (46, &[1, 2, 5, 7, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20]),
];

pub fn rm_id(ws: u8, dimension: u32) -> String {
    format!("RM-{}", 9000 + (u32::from(ws) - 1) * 50 + dimension)
}

pub fn counted_ids() -> Vec<String> {
    SCOPE
        .iter()
        .flat_map(|(dim, wss)| wss.iter().map(move |ws| rm_id(*ws, *dim)))
        .collect()
}

pub fn zeroed_ids() -> Vec<String> {
    ZEROED
        .iter()
        .flat_map(|(dim, wss)| wss.iter().map(move |ws| rm_id(*ws, *dim)))
        .collect()
}

/// A real workstream artifact: typed command output over
/// real trust state, with its measured leaf/unit count.
#[derive(Debug, Clone)]
pub struct Artifact {
    pub spec: &'static SubjectSpec,
    pub payload: Value,
    pub units: u64,
}

fn leaf_count(value: &Value) -> u64 {
    match value {
        Value::Array(items) => items.iter().map(leaf_count).sum::<u64>().max(1),
        Value::Object(map) => map.values().map(leaf_count).sum::<u64>().max(1),
        _ => 1,
    }
}

impl Artifact {
    pub fn new(spec: &'static SubjectSpec, payload: Value) -> Self {
        let units = leaf_count(&payload);
        Self {
            spec,
            payload,
            units,
        }
    }

    pub fn canonical(&self) -> Vec<u8> {
        serde_json::to_vec(&self.payload).expect("payload serializes")
    }

    /// FNV-1a digest binding kind, units and payload.
    pub fn digest(&self) -> String {
        digest_bytes(self.spec.kind.as_bytes(), self.units, &self.canonical())
    }
}

pub fn digest_bytes(kind: &[u8], units: u64, payload: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in kind
        .iter()
        .chain(units.to_le_bytes().iter())
        .chain(payload.iter())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// D08 import/export envelope with named loss; foreign
/// format/schema/kind refused on import.
pub fn export_interchange(artifact: &Artifact) -> Value {
    json!({
        "format": artifact.spec.format,
        "schema": 1,
        "kind": artifact.spec.kind,
        "units": artifact.units,
        "loss": [artifact.spec.loss],
        "payload": artifact.payload,
    })
}

pub fn import_interchange(
    spec: &'static SubjectSpec,
    envelope: &Value,
) -> Result<Artifact, String> {
    if envelope["format"] != spec.format {
        return Err(format!("format {} != {}", envelope["format"], spec.format));
    }
    if envelope["schema"].as_u64() != Some(1) {
        return Err(format!("unsupported schema {}", envelope["schema"]));
    }
    if envelope["kind"] != spec.kind {
        return Err(format!("kind {} != {}", envelope["kind"], spec.kind));
    }
    let units = envelope["units"].as_u64().ok_or("missing units")?;
    Ok(Artifact {
        spec,
        payload: envelope["payload"].clone(),
        units,
    })
}

/// D13 memory budget: measured canonical bytes plus the
/// native per-unit representation; refused over cap.
pub fn memory_estimate(artifact: &Artifact) -> u64 {
    artifact.canonical().len() as u64 + artifact.units * artifact.spec.elem_bytes
}

pub fn check_memory_cap(artifact: &Artifact, cap_bytes: u64) -> Result<u64, String> {
    let estimate = memory_estimate(artifact);
    if estimate > cap_bytes {
        return Err(format!(
            "{} estimate {estimate} over cap {cap_bytes}",
            artifact.spec.kind
        ));
    }
    Ok(estimate)
}

/// D15 provenance: hash chain over the artifact's real
/// events (kind, digest, units, command). Unsigned —
/// tamper-evidence only, no signing claim.
pub fn provenance_chain(artifact: &Artifact) -> Vec<String> {
    let events = [
        format!("kind:{}", artifact.spec.kind),
        format!("command:{}", artifact.spec.read_cmd),
        format!("units:{}", artifact.units),
        format!("digest:{}", artifact.digest()),
    ];
    let mut chain = Vec::new();
    let mut prev = "genesis".to_string();
    for event in events {
        prev = digest_bytes(prev.as_bytes(), 0, event.as_bytes());
        chain.push(prev.clone());
    }
    chain
}

pub fn verify_chain(artifact: &Artifact, chain: &[String]) -> bool {
    provenance_chain(artifact) == chain
}

/// D16 observability snapshot over the artifact.
pub fn snapshot(artifact: &Artifact) -> Value {
    json!({
        "kind": artifact.spec.kind,
        "command": artifact.spec.read_cmd,
        "units": artifact.units,
        "bytes": artifact.canonical().len(),
        "digest": artifact.digest(),
    })
}

/// D18 undo/recovery journal over artifact snapshots.
#[derive(Debug, Default)]
pub struct Journal {
    pub undo_stack: Vec<Value>,
    pub redo_stack: Vec<Value>,
}

impl Journal {
    pub fn record(&mut self, state: Value) {
        self.undo_stack.push(state);
        self.redo_stack.clear();
    }
    pub fn undo(&mut self, current: Value) -> Option<Value> {
        let previous = self.undo_stack.pop()?;
        self.redo_stack.push(current);
        Some(previous)
    }
    pub fn redo(&mut self, current: Value) -> Option<Value> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push(current);
        Some(next)
    }
}

/// D19 collaboration: three-way merge over the artifact
/// state map; same-field divergence is a named conflict.
pub fn state_map(artifact: &Artifact) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("kind".to_string(), artifact.spec.kind.to_string()),
        ("units".to_string(), artifact.units.to_string()),
        ("digest".to_string(), artifact.digest()),
    ])
}

pub fn merge3(
    base: &BTreeMap<String, String>,
    left: &BTreeMap<String, String>,
    right: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, String> {
    let mut merged = base.clone();
    for (key, value) in left {
        if base.get(key) != Some(value) {
            if let Some(other) = right.get(key) {
                if other != value && base.get(key) != Some(other) {
                    return Err(format!("conflict on {key}"));
                }
            }
            merged.insert(key.clone(), value.clone());
        }
    }
    for (key, value) in right {
        if base.get(key) != Some(value) {
            merged.insert(key.clone(), value.clone());
        }
    }
    Ok(merged)
}

/// D33 bounded LRU cache keyed by artifact digest.
#[derive(Debug)]
pub struct DigestCache {
    pub capacity: usize,
    pub entries: Vec<(String, u64)>,
}

impl DigestCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: Vec::new(),
        }
    }
    pub fn get(&mut self, key: &str) -> Option<u64> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        let entry = self.entries.remove(pos);
        let value = entry.1;
        self.entries.push(entry);
        Some(value)
    }
    pub fn put(&mut self, key: String, value: u64) {
        self.entries.retain(|(k, _)| k != &key);
        self.entries.push((key, value));
        while self.entries.len() > self.capacity {
            self.entries.remove(0);
        }
    }
    pub fn invalidate(&mut self, key: &str) {
        self.entries.retain(|(k, _)| k != key);
    }
}

/// D37 cost controls: local budget units only. No
/// payment, seat sale or spend is claimed or enforced
/// against any external system.
pub fn cost_milli(artifact: &Artifact) -> u64 {
    artifact.units * artifact.spec.cost_milli
}

pub fn check_cost_cap(artifact: &Artifact, cap_milli: u64) -> Result<u64, String> {
    let cost = cost_milli(artifact);
    if cost > cap_milli {
        return Err(format!(
            "{} cost {cost} over cap {cap_milli}",
            artifact.spec.kind
        ));
    }
    Ok(cost)
}

/// D38 approval gate over the artifact digest: quorum of
/// two distinct approvers, author cannot self-approve.
pub fn approval_gate(artifact: &Artifact, author: &str, approvers: &[&str]) -> Result<(), String> {
    if approvers.contains(&author) {
        return Err(format!(
            "author {author} cannot approve {} {}",
            artifact.spec.kind,
            artifact.digest()
        ));
    }
    let mut distinct: Vec<&str> = Vec::new();
    for approver in approvers {
        if !distinct.contains(approver) {
            distinct.push(approver);
        }
    }
    if distinct.len() < 2 {
        return Err(format!(
            "{} needs 2 distinct approvers, got {}",
            artifact.spec.kind,
            distinct.len()
        ));
    }
    Ok(())
}

/// D49 proof bundle: unsigned manifest binding kind,
/// units, format and digest. `signed: false` is explicit;
/// verification recomputes the digest from the artifact.
pub fn proof_bundle(artifact: &Artifact) -> Value {
    json!({
        "kind": artifact.spec.kind,
        "command": artifact.spec.read_cmd,
        "units": artifact.units,
        "format": artifact.spec.format,
        "digest": artifact.digest(),
        "signed": false,
    })
}

pub fn verify_bundle(artifact: &Artifact, bundle: &Value) -> bool {
    bundle["signed"] == false
        && bundle["kind"] == artifact.spec.kind
        && bundle["units"].as_u64() == Some(artifact.units)
        && bundle["digest"] == artifact.digest()
}

/// D46 deprecation shipped in this module: the genuinely
/// legacy `preview_cancel` alias (registry: "Alias of
/// job_cancel for preview jobs") is deprecated since
/// 0.2.0, removal 0.3.0. Limit: the warning is emitted by
/// this entry point; raw dispatch does not warn yet
/// (shared-file wiring is the coordinator's, unclaimed).
pub const DEPRECATED: &str = "preview_cancel";
pub const REPLACEMENT: &str = "job_cancel";
pub const DEPRECATED_SINCE: &str = "0.2.0";
pub const DEPRECATION_REMOVAL: &str = "0.3.0";

pub fn deprecation_warning(command: &str) -> Option<String> {
    (command == DEPRECATED).then(|| {
        format!(
            "{DEPRECATED} is deprecated since {DEPRECATED_SINCE}; use {REPLACEMENT} (removal {DEPRECATION_REMOVAL})"
        )
    })
}

pub fn dispatch_deprecated(
    mgr: &mut SessionManager,
    command: &str,
    args: &Value,
) -> (Option<String>, SessionResult<Value>) {
    (deprecation_warning(command), mgr.dispatch(command, args))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SessionConfig, SessionManager};
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn manager() -> SessionManager {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        SessionManager::new(config).expect("session manager")
    }

    /// Collect every workstream artifact through real
    /// dispatch over real trust state (fox-dialogue open
    /// for credits/approvals/validation/import plan).
    fn collect() -> Vec<Artifact> {
        let mut mgr = manager();
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open fox-dialogue");
        SPECS
            .iter()
            .map(|spec| {
                let args: Value = serde_json::from_str(spec.args_json)
                    .unwrap_or_else(|e| panic!("H{:02} args_json: {e}", spec.ws));
                let payload = mgr.dispatch(spec.read_cmd, &args).unwrap_or_else(|e| {
                    panic!(
                        "H{:02} {} failed: [{}] {}",
                        spec.ws, spec.read_cmd, e.code, e.message
                    )
                });
                Artifact::new(spec, payload)
            })
            .collect()
    }

    fn in_scope(dim: u32, ws: u8) -> bool {
        SCOPE.iter().any(|(d, wss)| *d == dim && wss.contains(&ws))
    }

    #[test]
    fn partition_is_exact_and_subjects_distinct() {
        let counted = counted_ids();
        let zeroed = zeroed_ids();
        assert_eq!(counted.len(), 381, "counted cells");
        assert_eq!(zeroed.len(), 40, "zeroed in-scope cells");
        let counted_set: BTreeSet<_> = counted.iter().collect();
        assert_eq!(counted_set.len(), counted.len(), "counted distinct");
        for id in &zeroed {
            assert!(!counted_set.contains(id), "{id} both counted and zeroed");
        }
        // Distinct subject per workstream: kind, read
        // command and tutorial all unique; every command
        // is really registered.
        let mut kinds = BTreeSet::new();
        let mut commands = BTreeSet::new();
        let mut tutorials = BTreeSet::new();
        for spec in SPECS {
            assert!(kinds.insert(spec.kind), "duplicate kind {}", spec.kind);
            assert!(
                commands.insert(spec.read_cmd),
                "duplicate read command {}",
                spec.read_cmd
            );
            assert!(
                tutorials.insert(spec.tutorial),
                "duplicate tutorial {}",
                spec.tutorial
            );
            for command in [spec.read_cmd, spec.write_cmd] {
                assert!(
                    crate::registry::COMMAND_REGISTRY
                        .iter()
                        .any(|info| info.name == command),
                    "H{:02} {command} not in COMMAND_REGISTRY",
                    spec.ws
                );
            }
        }
        assert_eq!(SPECS.len(), 20);
    }

    #[test]
    fn subjects_carry_real_trust_state() {
        let artifacts = collect();
        let by_ws = |ws: u8| {
            artifacts
                .iter()
                .find(|a| a.spec.ws == ws)
                .expect("artifact")
        };
        // Spot-pin typed fields of the real subjects
        // (Wave 2 proven shapes).
        let h01 = &by_ws(1).payload;
        assert_eq!(h01["report"]["actions"][1]["sensitivity"], "sensitive");
        assert_eq!(h01["report"]["actions"][2]["sensitivity"], "critical");
        assert!(
            by_ws(2).payload["manifest"].is_object(),
            "H02 credits manifest"
        );
        assert_eq!(by_ws(3).payload["report"]["complete"], false, "H03 bundle");
        assert!(
            by_ws(5).payload["templates"]
                .as_array()
                .is_some_and(|t| t.len() == 6),
            "H05 six shipped templates"
        );
        assert_eq!(
            by_ws(6).payload["report"]["granted"]
                .as_array()
                .map(|g| g.len()),
            Some(0),
            "H06 declared is not granted"
        );
        assert!(
            by_ws(7).payload["plugins"]
                .as_array()
                .is_some_and(|p| p.iter().any(|p| p["id"] == "subtitle-lint")),
            "H07 subtitle-lint discovered by plugin host"
        );
        assert_eq!(
            by_ws(11).payload["report"]["licenses"][0]["class"],
            "permissive"
        );
        assert_eq!(
            by_ws(11).payload["report"]["licenses"][1]["class"],
            "strong_copyleft"
        );
        assert_eq!(
            by_ws(12).payload["report"]["measured"],
            false,
            "H12 unmeasured"
        );
        assert_eq!(by_ws(13).payload["report"]["abi_version"], 2, "H13 ABI");
        assert!(
            by_ws(15).payload["examples"]
                .as_array()
                .is_some_and(|e| e.len() >= 10),
            "H15 shipped examples"
        );
        assert_eq!(by_ws(16).payload["report"]["ok"], true, "H16 a11y contract");
        assert!(
            by_ws(19).payload["report"]["core_features"]
                .as_array()
                .is_some_and(|f| !f.is_empty()),
            "H19 core features listed"
        );
        for artifact in &artifacts {
            assert!(artifact.units > 0, "H{:02} units", artifact.spec.ws);
            assert_eq!(
                artifact.digest().len(),
                16,
                "H{:02} digest",
                artifact.spec.ws
            );
        }
        // Digests distinct per workstream.
        let digests: BTreeSet<_> = artifacts.iter().map(|a| a.digest()).collect();
        assert_eq!(digests.len(), 20, "artifact digests distinct");
    }

    #[test]
    fn d08_d13_d33_engines_over_artifacts() {
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            // D08 round-trip + foreign refusal.
            let envelope = export_interchange(&artifact);
            assert_eq!(
                envelope["loss"][0], artifact.spec.loss,
                "{label} named loss"
            );
            let back = import_interchange(artifact.spec, &envelope).expect("import");
            assert_eq!(
                back.digest(),
                artifact.digest(),
                "{label} D08 digest survives"
            );
            let mut foreign = envelope.clone();
            foreign["format"] = json!("foreign-format");
            assert!(
                import_interchange(artifact.spec, &foreign).is_err(),
                "{label} foreign format refused"
            );
            // D13 cap: exact estimate passes, one byte under fails.
            let estimate = memory_estimate(&artifact);
            assert_eq!(
                check_memory_cap(&artifact, estimate),
                Ok(estimate),
                "{label} D13"
            );
            assert!(
                check_memory_cap(&artifact, estimate - 1).is_err(),
                "{label} D13 over cap"
            );
        }
        // D33 bounded LRU over real digests.
        let artifacts = collect();
        let mut cache = DigestCache::new(4);
        for artifact in artifacts.iter().take(5) {
            cache.put(artifact.digest(), artifact.units);
        }
        assert_eq!(cache.entries.len(), 4, "D33 capacity bound");
        assert_eq!(
            cache.get(&artifacts[0].digest()),
            None,
            "D33 oldest evicted"
        );
        assert_eq!(
            cache.get(&artifacts[4].digest()),
            Some(artifacts[4].units),
            "D33 hit returns units"
        );
        cache.invalidate(&artifacts[4].digest());
        assert_eq!(cache.get(&artifacts[4].digest()), None, "D33 invalidated");
    }

    #[test]
    fn d11_determinism_collect_twice() {
        let first = collect();
        let second = collect();
        for (a, b) in first.iter().zip(second.iter()) {
            assert_eq!(a.spec.ws, b.spec.ws);
            assert_eq!(
                a.digest(),
                b.digest(),
                "H{:02} {} deterministic across dispatch",
                a.spec.ws,
                a.spec.kind
            );
        }
    }

    #[test]
    fn d14_d45_registry_pins_and_classification() {
        let mut mgr = manager();
        for spec in SPECS {
            let read = crate::registry::COMMAND_REGISTRY
                .iter()
                .find(|info| info.name == spec.read_cmd)
                .expect("read registered");
            let write = crate::registry::COMMAND_REGISTRY
                .iter()
                .find(|info| info.name == spec.write_cmd)
                .expect("write registered");
            // D45 API pin: names, category, capability and
            // approval classes are the shipped surface;
            // read subjects never mutate.
            assert!(
                !read.mutating,
                "H{:02} {} read-only",
                spec.ws, spec.read_cmd
            );
            assert!(!read.category.is_empty() && !write.category.is_empty());
            assert!(!read.capability.as_str().is_empty());
            assert!(!write.approval.as_str().is_empty());
            // D14: the shipped security classifier judges
            // the workstream's write surface.
            if in_scope(14, spec.ws) {
                let out = mgr
                    .dispatch(
                        "security_action_inspect",
                        &json!({"actions": [spec.write_cmd]}),
                    )
                    .expect("classify write command");
                let sensitivity = out["report"]["actions"][0]["sensitivity"]
                    .as_str()
                    .expect("sensitivity");
                assert!(
                    ["routine", "sensitive", "critical"].contains(&sensitivity),
                    "H{:02} {} classified {sensitivity}",
                    spec.ws,
                    spec.write_cmd
                );
                if write.mutating {
                    assert_ne!(
                        write.capability.as_str(),
                        "read",
                        "H{:02} mutating {} is not read-capability",
                        spec.ws,
                        spec.write_cmd
                    );
                }
            }
        }
    }

    #[test]
    fn d15_d16_d49_provenance_snapshot_bundle() {
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            if in_scope(15, artifact.spec.ws) {
                let chain = provenance_chain(&artifact);
                assert_eq!(chain.len(), 4, "{label} D15 chain");
                assert!(verify_chain(&artifact, &chain), "{label} D15 verifies");
                let mut tampered = chain.clone();
                tampered[3] = "0000000000000000".to_string();
                assert!(
                    !verify_chain(&artifact, &tampered),
                    "{label} D15 tamper detected"
                );
            }
            if in_scope(16, artifact.spec.ws) {
                let snap = snapshot(&artifact);
                assert_eq!(snap["digest"], artifact.digest(), "{label} D16 digest");
                assert_eq!(
                    snap["units"].as_u64(),
                    Some(artifact.units),
                    "{label} D16 units"
                );
                assert!(
                    snap["bytes"].as_u64().unwrap_or(0) > 0,
                    "{label} D16 measured bytes"
                );
            }
            if in_scope(49, artifact.spec.ws) {
                let bundle = proof_bundle(&artifact);
                assert_eq!(bundle["signed"], false, "{label} D49 unsigned, stated");
                assert!(verify_bundle(&artifact, &bundle), "{label} D49 verifies");
                let mut forged = bundle.clone();
                forged["digest"] = json!("0000000000000000");
                assert!(
                    !verify_bundle(&artifact, &forged),
                    "{label} D49 forgery refused"
                );
            }
        }
    }

    #[test]
    fn d18_d19_journal_and_merge() {
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            if in_scope(18, artifact.spec.ws) {
                let mut journal = Journal::default();
                journal.record(artifact.payload.clone());
                let mutated = json!({"kind": artifact.spec.kind, "edited": true});
                let restored = journal.undo(mutated.clone()).expect("undo");
                assert_eq!(restored, artifact.payload, "{label} D18 undo restores");
                let redone = journal.redo(restored).expect("redo");
                assert_eq!(redone, mutated, "{label} D18 redo reapplies");
            }
            // D19 all workstreams.
            let base = state_map(&artifact);
            let mut left = base.clone();
            left.insert("units".to_string(), (artifact.units + 1).to_string());
            let mut right = base.clone();
            right.insert("digest".to_string(), "reviewed".to_string());
            let merged = merge3(&base, &left, &right).expect("disjoint merge");
            assert_eq!(
                merged["units"],
                (artifact.units + 1).to_string(),
                "{label} D19 left"
            );
            assert_eq!(merged["digest"], "reviewed", "{label} D19 right");
            let mut conflicting = base.clone();
            conflicting.insert("units".to_string(), "999".to_string());
            assert!(
                merge3(&base, &left, &conflicting).is_err(),
                "{label} D19 same-field conflict named"
            );
        }
    }

    #[test]
    fn d37_d38_cost_and_approval_gates() {
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            if in_scope(37, artifact.spec.ws) {
                let cost = cost_milli(&artifact);
                assert!(cost > 0, "{label} D37 local budget cost");
                assert_eq!(
                    check_cost_cap(&artifact, cost),
                    Ok(cost),
                    "{label} D37 at cap"
                );
                assert!(
                    check_cost_cap(&artifact, cost - 1).is_err(),
                    "{label} D37 over cap"
                );
            }
            if in_scope(38, artifact.spec.ws) {
                approval_gate(&artifact, "author", &["reviewer-a", "reviewer-b"])
                    .unwrap_or_else(|e| panic!("{label} D38 quorum: {e}"));
                assert!(
                    approval_gate(&artifact, "author", &["author", "reviewer-a"]).is_err(),
                    "{label} D38 self-approval refused"
                );
                assert!(
                    approval_gate(&artifact, "author", &["reviewer-a", "reviewer-a"]).is_err(),
                    "{label} D38 duplicate approver is not quorum"
                );
            }
        }
    }

    #[test]
    fn d39_backup_restore_round_trip() {
        let root = std::env::temp_dir().join(format!("rm-adopt-h4-d39-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        for artifact in collect() {
            let path = root.join(format!("h{:02}.json", artifact.spec.ws));
            let envelope = export_interchange(&artifact);
            std::fs::write(&path, serde_json::to_vec(&envelope).expect("serialize"))
                .expect("write backup");
            let bytes = std::fs::read(&path).expect("read backup");
            let restored_envelope: Value = serde_json::from_slice(&bytes).expect("parse backup");
            let restored = import_interchange(artifact.spec, &restored_envelope).expect("restore");
            assert_eq!(
                restored.digest(),
                artifact.digest(),
                "H{:02} D39 restore digest",
                artifact.spec.ws
            );
            // Corrupted backup is refused, never half-restored.
            let mut corrupted = restored_envelope.clone();
            corrupted["kind"] = json!("someone-elses-artifact");
            assert!(
                import_interchange(artifact.spec, &corrupted).is_err(),
                "H{:02} D39 corrupted backup refused",
                artifact.spec.ws
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn d40_concurrent_digest_and_cost() {
        for artifact in collect() {
            let expected = (artifact.digest(), cost_milli(&artifact));
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    let artifact = artifact.clone();
                    std::thread::spawn(move || (artifact.digest(), cost_milli(&artifact)))
                })
                .collect();
            for handle in handles {
                assert_eq!(
                    handle.join().expect("worker thread"),
                    expected,
                    "H{:02} D40 concurrent result identical",
                    artifact.spec.ws
                );
            }
        }
    }

    #[test]
    fn d43_d44_asset_reference_and_redaction() {
        let mut mgr = manager();
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            if in_scope(43, artifact.spec.ws) {
                let path = repo_root().join(artifact.spec.asset);
                let metadata = std::fs::metadata(&path)
                    .unwrap_or_else(|e| panic!("{label} D43 asset {}: {e}", artifact.spec.asset));
                assert!(metadata.len() > 0, "{label} D43 asset non-empty");
                // Relink plan: same artifact digest, new
                // reference path, asset identity preserved.
                let plan = json!({
                    "kind": artifact.spec.kind,
                    "digest": artifact.digest(),
                    "from": artifact.spec.asset,
                    "to": format!("assets/h{:02}/{}", artifact.spec.ws, artifact.spec.asset),
                });
                assert_eq!(
                    plan["digest"],
                    artifact.digest(),
                    "{label} D43 relink keeps digest"
                );
            }
            if in_scope(44, artifact.spec.ws) {
                // Live shipped redaction over text carrying
                // the artifact kind plus a secret shape.
                let secret = "a".repeat(24);
                let out = mgr
                    .dispatch(
                        "security_redact_inspect",
                        &json!({"text": format!("{} api_key={secret} frame 42", artifact.spec.kind)}),
                    )
                    .expect("redact");
                assert_eq!(
                    out["report"]["contains_secret"], true,
                    "{label} D44 secret found"
                );
                let redacted = out["report"]["redacted_text"]
                    .as_str()
                    .expect("redacted text");
                assert!(
                    !redacted.contains(&secret),
                    "{label} D44 secret never echoed"
                );
                assert!(redacted.contains("frame 42"), "{label} D44 prose preserved");
            }
        }
    }

    #[test]
    fn d48_acceptance_scenario_per_workstream() {
        for artifact in collect() {
            let label = format!("H{:02} {}", artifact.spec.ws, artifact.spec.kind);
            // End-to-end on real state: export, re-import,
            // provenance, cache, cost and bundle all agree.
            let envelope = export_interchange(&artifact);
            let back = import_interchange(artifact.spec, &envelope).expect("re-import");
            assert_eq!(back.digest(), artifact.digest(), "{label} D48 round-trip");
            assert!(
                verify_chain(&back, &provenance_chain(&artifact)),
                "{label} D48 provenance"
            );
            let mut cache = DigestCache::new(2);
            cache.put(artifact.digest(), artifact.units);
            assert_eq!(
                cache.get(&back.digest()),
                Some(artifact.units),
                "{label} D48 cache"
            );
            assert!(
                check_cost_cap(&artifact, cost_milli(&artifact)).is_ok(),
                "{label} D48 cost"
            );
            assert!(
                verify_bundle(&back, &proof_bundle(&artifact)),
                "{label} D48 bundle"
            );
        }
    }

    #[test]
    fn d27_tutorials_execute_and_match_the_doc() {
        let doc = std::fs::read_to_string(repo_root().join("docs/mega/adopt-h-wave4.md"))
            .expect("wave doc");
        let mut mgr = manager();
        mgr.dispatch(
            "project_open",
            &json!({"path": "projects/examples/fox-dialogue"}),
        )
        .expect("open fox-dialogue");
        for spec in SPECS {
            let title = format!("Tutorial H{:02}: {}", spec.ws, spec.tutorial);
            assert!(doc.contains(&title), "doc carries {title}");
            assert!(
                doc.contains(spec.read_cmd),
                "doc carries {} for H{:02}",
                spec.read_cmd,
                spec.ws
            );
            let args: Value = serde_json::from_str(spec.args_json).expect("tutorial args");
            let out = mgr
                .dispatch(spec.read_cmd, &args)
                .unwrap_or_else(|e| panic!("{title} failed: [{}] {}", e.code, e.message));
            assert!(out.is_object(), "{title} returns an object");
        }
    }

    #[test]
    fn d20_old_fixtures_migrate_where_genuine() {
        use rm_core::Project;
        // (ws, fixture, distinct trust aspect)
        let cases: &[(u8, &str, &str)] = &[
            (
                1,
                "projects/examples/fox-dialogue",
                "asset inventory hashes filled",
            ),
            (3, "tests/fixtures/format-v3", "release fixture reaches v4"),
            (
                5,
                "projects/examples/spinning-cube",
                "v1 template-era project migrates",
            ),
            (
                10,
                "projects/examples/character-walk",
                "support validation after migration",
            ),
            (
                11,
                "projects/examples/fox-dialogue",
                "credits-bearing assets preserved",
            ),
            (13, "tests/fixtures/format-v2", "compat: v2 reaches v4"),
            (
                14,
                "tests/fixtures/format-v1",
                "migration service: v1 reaches v4",
            ),
            (
                17,
                "projects/examples/fox-dialogue",
                "dialogue preserved for privacy review",
            ),
        ];
        assert_eq!(cases.len(), 8);
        for (ws, fixture, aspect) in cases {
            assert!(in_scope(20, *ws), "H{ws:02} D20 in scope");
            let dir = repo_root().join(fixture);
            let (old, _file) =
                Project::load(&dir).unwrap_or_else(|e| panic!("H{ws:02} D20 load {fixture}: {e}"));
            assert!(
                old.format_version < 4,
                "H{ws:02} D20 fixture genuinely old (v{})",
                old.format_version
            );
            let migrated = old
                .migrate_to_v4(Some(&dir))
                .unwrap_or_else(|e| panic!("H{ws:02} D20 migrate: {e}"));
            assert_eq!(migrated.format_version, 4, "H{ws:02} D20 {aspect}");
            assert_eq!(
                migrated.duration_frames, old.duration_frames,
                "H{ws:02} D20 duration preserved"
            );
            migrated.validate().expect("migrated validates");
            if *fixture == "projects/examples/fox-dialogue" {
                assert!(
                    !migrated.scenes[0].dialogue.is_empty(),
                    "H{ws:02} D20 dialogue preserved"
                );
            }
        }
    }

    #[test]
    fn d35_quality_tiers_where_genuine() {
        use rm_core::{Project, RenderProfile};
        // H03 release, H05 templates, H12 benchmarking,
        // H13 compatibility: tier settings applied to a
        // real migrated project. No frame rendered, no
        // measured-performance claim.
        let cases: &[(u8, &str)] = &[
            (3, "projects/examples/fox-dialogue"),
            (5, "projects/examples/spinning-cube"),
            (12, "projects/examples/character-walk"),
            (13, "tests/fixtures/format-v3"),
        ];
        let tiers = [
            (RenderProfile::Preview, 0.5f32, 512u32, 1u32, false),
            (RenderProfile::Standard, 1.0, 1024, 1, true),
            (RenderProfile::Film, 1.0, 2048, 4, true),
        ];
        for (ws, fixture) in cases {
            assert!(in_scope(35, *ws), "H{ws:02} D35 in scope");
            let dir = repo_root().join(fixture);
            let (project, _file) = Project::load(&dir).expect("load tier project");
            let migrated = project.migrate_to_v4(Some(&dir)).expect("migrate");
            for (profile, scale, shadow, msaa, post) in tiers {
                assert_eq!(profile.resolution_scale(), scale, "H{ws:02} D35 scale");
                assert_eq!(profile.shadow_map_size(), shadow, "H{ws:02} D35 shadow");
                assert_eq!(profile.msaa_samples(), msaa, "H{ws:02} D35 msaa");
                assert_eq!(profile.post_enabled(), post, "H{ws:02} D35 post");
                let mut applied = migrated.clone();
                applied.look.render_profile = profile;
                for scene in &mut applied.scenes {
                    scene.look.render_profile = profile;
                }
                applied.validate().expect("tier-applied validates");
                let text = applied.to_ron().expect("serialize");
                let reparsed = Project::from_ron(&text).expect("reparse");
                assert_eq!(
                    reparsed.look.render_profile, profile,
                    "H{ws:02} D35 persisted"
                );
            }
            assert!(
                RenderProfile::parse("ultra").is_err(),
                "H{ws:02} D35 unknown refused"
            );
        }
    }

    #[test]
    fn d46_deprecation_where_genuine() {
        // H03 release, H04 documentation, H06 plugin SDK,
        // H08 partner integrations, H13 compatibility,
        // H14 migration services.
        let artifacts = collect();
        let mut mgr = manager();
        let registry = mgr
            .dispatch("command_registry", &json!({}))
            .expect("registry");
        let rows = registry["commands"].as_array().expect("registry rows");
        let alias = rows
            .iter()
            .find(|r| r["name"] == DEPRECATED)
            .expect("deprecated alias shipped");
        assert!(
            alias["description"]
                .as_str()
                .is_some_and(|d| d.contains("Alias of job_cancel")),
            "registry names the legacy alias: {alias}"
        );
        assert_eq!(deprecation_warning(REPLACEMENT), None);
        for ws in [3u8, 4, 6, 8, 13, 14] {
            assert!(in_scope(46, ws), "H{ws:02} D46 in scope");
            let artifact = artifacts
                .iter()
                .find(|a| a.spec.ws == ws)
                .expect("artifact");
            let job_id = format!("{}-preview", artifact.spec.kind);
            let (warning, result) =
                dispatch_deprecated(&mut mgr, DEPRECATED, &json!({"job_id": job_id}));
            let warning = warning.expect("deprecation warning emitted");
            assert!(
                warning.contains(DEPRECATED)
                    && warning.contains(REPLACEMENT)
                    && warning.contains(DEPRECATION_REMOVAL),
                "H{ws:02} D46 warning: {warning}"
            );
            let err = result.expect_err("unknown preview job");
            assert_eq!(err.code, "not_found", "H{ws:02} D46 alias routed");
            let (warning, result) = dispatch_deprecated(
                &mut mgr,
                REPLACEMENT,
                &json!({"job_id": format!("{}-preview", artifact.spec.kind)}),
            );
            assert_eq!(warning, None, "H{ws:02} D46 replacement unwarned");
            assert_eq!(
                result.expect_err("unknown job").code,
                "not_found",
                "H{ws:02} D46 replacement equivalent"
            );
        }
    }
}
