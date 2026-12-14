//! Domain H fix-phase registry (Trust/Ecosystem
//! RM-9001..10000). Enforces the true partition in CI and
//! executes the counted artifacts; invents no surface.
//! See `docs/mega/fix-h-audit.md` for the adjudication.
//!
//! Partition: prior counted 84 (Phase B trust slice, the
//! exact claimed list in `docs/mega/trust-cells.md`) +
//! w-h candidates 916 = 1,000 distinct cells. w-h wrote
//! all 1,000 including the prior 84 (overlap, never
//! recounted). The h-gh bind4 H slice (RM-9014/9021/
//! 9264/9271) sits inside the candidates and counts
//! zero cells here: its live adoption was already counted
//! as Domain G execution instances. Plan 2 WS18/19/20
//! whole items are separate from the 1,000 (Phase G
//! counted 13 of them; never recounted).
//!
//! Newly countable H cells: D01 x15 (distinct authored
//! outcome in `write_h_catalog` plus non-goal/target-user
//! below; 5 prior-counted), D34 x20 (distinct authored
//! named-loss low-resource plans below, authored in this
//! fix phase; Domain C/D/G D34 precedent, not yet
//! enforced in runtime selection), D26 x17 (real
//! per-workstream documents verified on disk in CI;
//! H02/H07/H08 have no substantive guide and stay zero).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rm_core::write_h_catalog as catalog;
use rm_core::write_h_security as security;

/// Phase B trust cells, exact list from
/// `docs/mega/trust-cells.md` (84 claimed, counted).
pub const PRIOR_COUNTED: &[u32] = &[
    9052, 9059, 9070, 9071, 9102, 9109, 9110, 9121, 9351, 9352, 9359, 9360, 9370, 9371, 9391, 9395,
    9397, 9400, 9402, 9404, 9409, 9410, 9415, 9421, 9438, 9452, 9459, 9460, 9466, 9471, 9501, 9502,
    9509, 9510, 9514, 9521, 9537, 9538, 9543, 9552, 9559, 9560, 9566, 9571, 9602, 9609, 9621, 9652,
    9659, 9668, 9671, 9699, 9702, 9709, 9721, 9801, 9802, 9809, 9810, 9815, 9818, 9821, 9847, 9852,
    9854, 9859, 9860, 9866, 9871, 9900, 9901, 9902, 9909, 9916, 9921, 9936, 9944, 9951, 9952, 9959,
    9971, 9987, 9997, 10000,
];

/// h-gh bind4 H-slice evidences (H01/H06 D14/D21);
/// adjudicated zero cells, instances counted in Domain G.
pub const BIND4_H_CELLS: &[u32] = &[9014, 9021, 9264, 9271];

/// WS18/19/20 items counted in Phase G (13).
pub const WS_PRIOR_COUNTED: &[u32] = &[
    1857, 1858, 1869, 1885, 1895, 1902, 1903, 1950, 1956, 1975, 1984, 1985, 1987,
];

/// WS items whose owed document w-h delivered and this
/// registry gates in CI: threat model, incident/advisory
/// procedures, boundary inventory.
pub const WS_NEWLY_COUNTED: &[u32] = &[1873, 1888, 1894];

/// D01 scope completion: (workstream, non-goal, target
/// user). Outcomes live in `write_h_catalog::WORKSTREAMS`.
pub const SCOPE: &[(&str, &str, &str)] = &[
    (
        "H01",
        "Not a guarantee against a malicious local user",
        "Maintainers and security reviewers",
    ),
    (
        "H02",
        "Not a vulnerability database or scanner service",
        "Release managers",
    ),
    (
        "H03",
        "Not a hosted update service",
        "Maintainers cutting releases",
    ),
    ("H04", "Not marketing copy", "New users and integrators"),
    (
        "H05",
        "Not a stock-asset library",
        "Creators starting a first scene",
    ),
    (
        "H06",
        "Not a general-purpose app platform",
        "Extension authors",
    ),
    (
        "H07",
        "Not a payment processor",
        "Plugin and template publishers",
    ),
    (
        "H08",
        "Not bespoke per-partner forks",
        "DCC and platform partners",
    ),
    (
        "H09",
        "Not a foundation or legal entity",
        "Contributors and moderators",
    ),
    ("H10", "Not a paid SLA promise", "Users filing diagnostics"),
    (
        "H11",
        "Not gating the MIT core",
        "Maintainers and commercial users",
    ),
    (
        "H12",
        "Not cherry-picked marketing numbers",
        "Evaluators comparing engines",
    ),
    (
        "H13",
        "Not indefinite backward compatibility",
        "Users upgrading projects",
    ),
    (
        "H14",
        "Not pixel-identical conversion",
        "Teams leaving Three.js",
    ),
    (
        "H15",
        "Not an accredited certification authority",
        "Learners and agent operators",
    ),
    (
        "H16",
        "Not machine translation without review",
        "Bangla and RTL users",
    ),
    (
        "H17",
        "Not consent theatre over content collection",
        "Users and privacy reviewers",
    ),
    (
        "H18",
        "Not a staffed on-call rota",
        "Maintainers handling incidents",
    ),
    (
        "H19",
        "Not vanity download counts",
        "Maintainers judging product health",
    ),
    (
        "H20",
        "Not unbounded research without exit criteria",
        "Maintainers funding experiments",
    ),
];

/// D34 low-resource plans: (workstream, named loss,
/// scale plan, memory plan). Distinct authored loss per
/// workstream; plans are not runtime-enforced yet.
pub const LOW_RESOURCE: &[(&str, &str, &str, &str)] = &[
    (
        "H01",
        "Deep scans defer to explicit re-check",
        "Audit one boundary at a time",
        "Stream findings, cap register",
    ),
    (
        "H02",
        "License text omitted from offline SBOM",
        "Hash-only entries for leaf crates",
        "Stream lockfile, no full graph",
    ),
    (
        "H03",
        "Nightly artifacts expire sooner",
        "Delta packages over full tarballs",
        "Build one channel at a time",
    ),
    (
        "H04",
        "Search index ships without examples",
        "Text-only offline bundle",
        "Page-at-a-time rendering",
    ),
    (
        "H05",
        "Template previews are stills, not renders",
        "Lower preview resolution",
        "Load one template at a time",
    ),
    (
        "H06",
        "Conformance runs subset suites",
        "Per-area test selection",
        "Cap example fixture size",
    ),
    (
        "H07",
        "Index search is exact-match only",
        "Sharded offline index",
        "Stream listings, cap cache",
    ),
    (
        "H08",
        "Partner matrix drops niche rows",
        "Core partners first",
        "Row-at-a-time validation",
    ),
    (
        "H09",
        "Roadmap history is summarised",
        "Current cycle only",
        "Cap decision-record cache",
    ),
    (
        "H10",
        "Support bundle omits project files",
        "Diagnostics-only bundle",
        "Stream bundle assembly",
    ),
    (
        "H11",
        "Entitlement checks are offline-only",
        "Cached license matrix",
        "Bounded seat cache",
    ),
    (
        "H12",
        "Benchmarks run fewer repetitions",
        "Single-scene showcase",
        "Stream samples, keep median",
    ),
    (
        "H13",
        "Matrix covers current release only",
        "Adjacent-version rows",
        "Generate rows on demand",
    ),
    (
        "H14",
        "Migration fidelity sampling is sparse",
        "Scene-by-scene conversion",
        "Stream assets, cap diff",
    ),
    (
        "H15",
        "Exercises grade without media fixtures",
        "Text-only rubric runs",
        "One course module loaded",
    ),
    (
        "H16",
        "Locale packs load on demand",
        "Bangla plus one RTL pack",
        "Bounded string cache",
    ),
    (
        "H17",
        "Subject export is paginated",
        "Category-at-a-time export",
        "Stream export, no full copy",
    ),
    (
        "H18",
        "Drills run tabletop-only",
        "Single-scenario drills",
        "Cap timeline retention",
    ),
    (
        "H19",
        "Metrics roll up daily, not hourly",
        "Coarse k-anonymous buckets",
        "Bounded aggregate state",
    ),
    (
        "H20",
        "Experiments run sequentially",
        "One active experiment",
        "Cap portfolio evidence store",
    ),
];

/// D26 documents: (workstream, repo-relative path,
/// required keyword). H02/H07/H08 intentionally absent.
pub const DOCS: &[(&str, &str, &str)] = &[
    ("H01", "docs/mega/w-h-threat-model.md", "threat"),
    ("H03", "docs/mega/product-release-policy.md", "release"),
    ("H04", "docs/mega/product-docs-map.md", "documentation"),
    ("H05", "docs/TEMPLATES.md", "template"),
    ("H06", "docs/PLUGINS.md", "capability"),
    (
        "H09",
        "docs/mega/product-community-governance.md",
        "governance",
    ),
    ("H10", "docs/mega/product-support-runbook.md", "support"),
    ("H11", "docs/mega/product-licensing.md", "licen"),
    ("H12", "docs/mega/product-showcases.md", "showcase"),
    ("H13", "docs/COMPATIBILITY.md", "compatib"),
    (
        "H14",
        "docs/mega/product-migration-deprecation.md",
        "migration",
    ),
    (
        "H15",
        "docs/mega/product-tutorial-first-render.md",
        "tutorial",
    ),
    ("H16", "docs/mega/product-accessibility.md", "accessibility"),
    ("H17", "docs/mega/trust-privacy-retention.md", "privacy"),
    ("H18", "docs/mega/w-h-disclosure-runbook.md", "incident"),
    ("H19", "docs/mega/product-adoption-metrics.md", "metric"),
    ("H20", "docs/mega/product-roadmap-executable.md", "roadmap"),
];

fn base_of(code: &str) -> Option<u32> {
    catalog::WORKSTREAMS
        .iter()
        .find(|ws| ws.code == code)
        .map(|ws| ws.base)
}

/// Exact newly countable H cells: D01 where not prior,
/// D34 for all 20, D26 where a real document is gated.
pub fn newly_counted_cells() -> Vec<u32> {
    let mut cells = Vec::new();
    for ws in catalog::WORKSTREAMS {
        if !PRIOR_COUNTED.contains(&ws.base) {
            cells.push(ws.base);
        }
        cells.push(ws.base + 33);
    }
    for (code, _, _) in DOCS {
        if let Some(base) = base_of(code) {
            cells.push(base + 25);
        }
    }
    cells.sort_unstable();
    cells
}

/// Walk up from the current directory to the repo root
/// (Cargo.lock + PROGRAM_STATUS.md). Host-check use.
pub fn discover_repo_root() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join("Cargo.lock").is_file() && dir.join("PROGRAM_STATUS.md").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn read_doc(root: &Path, rel: &str, keyword: &str, issues: &mut Vec<String>) -> String {
    match std::fs::read_to_string(root.join(rel)) {
        Ok(text) => {
            if text.lines().count() < 20 {
                issues.push(format!("{rel} under 20 lines"));
            }
            if !text.to_lowercase().contains(keyword) {
                issues.push(format!("{rel} missing keyword {keyword}"));
            }
            text
        }
        Err(e) => {
            issues.push(format!("{rel} unreadable: {e}"));
            String::new()
        }
    }
}

/// Parse the real Cargo.lock into SBOM lock entries.
/// Workspace crates have no registry source/checksum and
/// are labelled as such; nothing is invented.
fn lock_entries(root: &Path, issues: &mut Vec<String>) -> Vec<security::LockEntry> {
    let text = match std::fs::read_to_string(root.join("Cargo.lock")) {
        Ok(text) => text,
        Err(e) => {
            issues.push(format!("Cargo.lock unreadable: {e}"));
            return Vec::new();
        }
    };
    let mut entries = Vec::new();
    let mut current: Option<security::LockEntry> = None;
    for line in text.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            if let Some(entry) = current.take() {
                entries.push(entry);
            }
            current = Some(security::LockEntry {
                name: String::new(),
                version: String::new(),
                source: "workspace-path".to_string(),
                checksum_sha256: None,
                license: None,
                direct: false,
            });
            continue;
        }
        let Some(entry) = current.as_mut() else {
            continue;
        };
        for (key, slot) in [
            ("name", &mut entry.name),
            ("version", &mut entry.version),
            ("source", &mut entry.source),
        ] {
            if let Some(rest) = line.strip_prefix(key).and_then(|r| r.strip_prefix(" = \"")) {
                if let Some(value) = rest.strip_suffix('"') {
                    *slot = value.to_string();
                }
            }
        }
        if let Some(rest) = line
            .strip_prefix("checksum")
            .and_then(|r| r.strip_prefix(" = \""))
        {
            if let Some(value) = rest.strip_suffix('"') {
                // Cargo.lock checksums are sha256 hex.
                entry.checksum_sha256 = Some(value.to_string());
            }
        }
    }
    if let Some(entry) = current.take() {
        entries.push(entry);
    }
    entries
}

/// Full Domain H audit against the real repo tree.
/// Empty result = partition exact, counted artifacts
/// executed, gated documents present, SBOM generated
/// from the real lockfile.
pub fn audit_domain_h(root: &Path) -> Vec<String> {
    let mut issues = Vec::new();
    let cells = catalog::all_cells();
    if cells.len() != 1000 {
        issues.push(format!("catalog {} cells != 1000", cells.len()));
    }
    issues.extend(catalog::catalog_problems());
    issues.extend(catalog::ws_problems());
    let prior: BTreeSet<u32> = PRIOR_COUNTED.iter().copied().collect();
    if prior.len() != 84 {
        issues.push(format!("prior counted {} unique != 84", prior.len()));
    }
    let candidates: BTreeSet<u32> = cells
        .iter()
        .map(|c| c.id)
        .filter(|id| !prior.contains(id))
        .collect();
    if candidates.len() != 916 || prior.len() + candidates.len() != 1000 {
        issues.push("partition 84 + 916 != 1000".to_string());
    }
    for id in BIND4_H_CELLS {
        if !candidates.contains(id) {
            issues.push(format!("bind4 RM-{id} outside candidates"));
        }
    }
    let newly = newly_counted_cells();
    let newly_set: BTreeSet<u32> = newly.iter().copied().collect();
    if newly.len() != 52 || newly_set.len() != 52 {
        issues.push(format!("newly countable {} != 52 unique", newly.len()));
    }
    for id in &newly {
        if !candidates.contains(id) {
            issues.push(format!("counted RM-{id} not a candidate"));
        }
    }
    // D01: distinct outcomes, non-goals, target users.
    let distinct = |values: Vec<&str>, label: &str, issues: &mut Vec<String>| {
        let set: BTreeSet<&str> = values.iter().copied().collect();
        if set.len() != values.len() || values.iter().any(|v| v.trim().is_empty()) {
            issues.push(format!("{label} not distinct/non-empty"));
        }
    };
    distinct(
        catalog::WORKSTREAMS.iter().map(|ws| ws.outcome).collect(),
        "D01 outcomes",
        &mut issues,
    );
    if SCOPE.len() != 20 {
        issues.push("SCOPE != 20 workstreams".to_string());
    }
    distinct(
        SCOPE.iter().map(|s| s.1).collect(),
        "D01 non-goals",
        &mut issues,
    );
    distinct(
        SCOPE.iter().map(|s| s.2).collect(),
        "D01 users",
        &mut issues,
    );
    // D34: distinct named losses with scale/memory plans.
    if LOW_RESOURCE.len() != 20 {
        issues.push("LOW_RESOURCE != 20 workstreams".to_string());
    }
    distinct(
        LOW_RESOURCE.iter().map(|s| s.1).collect(),
        "D34 named losses",
        &mut issues,
    );
    for (code, _, scale, memory) in LOW_RESOURCE {
        if scale.trim().is_empty() || memory.trim().is_empty() || base_of(code).is_none() {
            issues.push(format!("D34 plan incomplete for {code}"));
        }
    }
    // D26: real documents on disk.
    if DOCS.len() != 17 {
        issues.push("DOCS != 17 workstreams".to_string());
    }
    for (_, rel, keyword) in DOCS {
        read_doc(root, rel, keyword, &mut issues);
    }
    // WS items: prior disjoint, newly gated by documents.
    let ws_ids: BTreeSet<u32> = catalog::ws_items().iter().map(|i| i.id).collect();
    for id in WS_PRIOR_COUNTED.iter().chain(WS_NEWLY_COUNTED) {
        if !ws_ids.contains(id) {
            issues.push(format!("WS RM-{id} not in catalog"));
        }
    }
    for id in WS_NEWLY_COUNTED {
        if WS_PRIOR_COUNTED.contains(id) {
            issues.push(format!("WS RM-{id} already counted in Phase G"));
        }
    }
    let threat =
        read_doc(root, "docs/mega/w-h-threat-model.md", "threat", &mut issues).to_lowercase();
    for surface in [
        "project", "script", "asset", "font", "plugin", "browser", "worker", "mcp",
    ] {
        if !threat.contains(surface) {
            issues.push(format!("threat model missing {surface}"));
        }
    }
    if !threat.contains("not assumed") {
        issues.push("boundary inventory missing trust assumptions".to_string());
    }
    let runbook = read_doc(
        root,
        "docs/mega/w-h-disclosure-runbook.md",
        "incident",
        &mut issues,
    )
    .to_lowercase();
    for stage in ["advisory", "postmortem", "rollback"] {
        if !runbook.contains(stage) {
            issues.push(format!("disclosure runbook missing {stage}"));
        }
    }
    // Threat register + boundaries as data must be sound.
    issues.extend(security::threat_register_problems(
        &security::standing_threats(),
    ));
    issues.extend(security::boundary_problems(&security::standing_boundaries()));
    // SBOM generated from the real Cargo.lock.
    let entries = lock_entries(root, &mut issues);
    if entries.len() < 100 {
        issues.push(format!("lock entries {} < 100", entries.len()));
    }
    match security::generate_sbom("rustmotion-studio", entries) {
        Ok(sbom) => {
            let audit = security::audit_sbom(&sbom);
            if audit.total != sbom.entries.len() || audit.total < 100 {
                issues.push("SBOM audit total mismatch".to_string());
            }
            // Only workspace crates may lack a checksum.
            for label in &audit.missing_checksum {
                if !label.starts_with("rm-") && !label.starts_with("rustmotion") {
                    issues.push(format!("registry crate without checksum: {label}"));
                }
            }
        }
        Err(problems) => issues.extend(problems),
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_and_counted_artifacts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("repo root");
        assert_eq!(audit_domain_h(&root), Vec::<String>::new());
        assert_eq!(newly_counted_cells().len(), 52);
        assert_eq!(PRIOR_COUNTED.len(), 84);
        assert_eq!(WS_NEWLY_COUNTED.len(), 3);
    }
}
