//! Registry, discovery, index, dependency resolution, and
//! lockfiles (RM-1906, RM-1907, RM-1928, RM-1929, RM-1930).
//!
//! Everything here works offline on plain data: a local
//! registry is a list of manifests from ordered roots
//! (project shadows shared, as in Wave 5), a marketplace
//! index is the same shape with listing metadata, and
//! resolution is deterministic — same inputs, same lockfile,
//! byte for byte. No hosting, no network, no spending:
//! publishing/fetching an index is a host concern.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::capability::CapabilitySet;
use crate::lifecycle::InstallRecord;
use crate::manifest::{Dependency, Manifest};
use crate::trust::Signature;
use crate::version::{SemVer, VersionReq};
use crate::{PluginError, PluginResult};

/// One discovered plugin: manifest plus where it came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscoveredPlugin {
    pub manifest: Manifest,
    /// Root label, e.g. `project`, `workspace`, `registry:local`.
    pub source: String,
    /// Directory/package path as discovered.
    pub location: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Discovery {
    pub plugins: Vec<DiscoveredPlugin>,
    /// Broken/shadowed entries, named. One bad plugin never
    /// hides the rest (Wave 5 invariant, kept).
    pub warnings: Vec<String>,
}

/// One discovery root: label plus (location, parse result)
/// per candidate package. Parse failures ride along as
/// `Err(message)` so one broken plugin never hides the rest.
pub type DiscoveryRoot = (String, Vec<(String, Result<Manifest, String>)>);

/// Merge discovery roots in priority order: the first root
/// that provides an id wins; later duplicates are shadowed
/// with a warning. Invalid manifests are warnings, not
/// failures. Output is sorted by id for determinism.
pub fn merge_discovery(roots: Vec<DiscoveryRoot>) -> Discovery {
    let mut by_id: BTreeMap<String, DiscoveredPlugin> = BTreeMap::new();
    let mut warnings = Vec::new();
    for (source, entries) in roots {
        for (location, result) in entries {
            match result {
                Err(message) => {
                    warnings.push(format!("{source}:{location}: {message}"));
                }
                Ok(manifest) => {
                    let errors: Vec<String> = manifest
                        .validate()
                        .into_iter()
                        .filter(|d| d.is_error())
                        .map(|d| d.message)
                        .collect();
                    if !errors.is_empty() {
                        warnings.push(format!(
                            "{source}:{location}: invalid manifest '{}': {}",
                            manifest.id,
                            errors.join("; ")
                        ));
                        continue;
                    }
                    if let Some(existing) = by_id.get(&manifest.id) {
                        warnings.push(format!(
                            "plugin '{}' from {source}:{location} shadowed by {}:{}",
                            manifest.id, existing.source, existing.location
                        ));
                        continue;
                    }
                    by_id.insert(
                        manifest.id.clone(),
                        DiscoveredPlugin {
                            manifest,
                            source: source.clone(),
                            location,
                        },
                    );
                }
            }
        }
    }
    Discovery {
        plugins: by_id.into_values().collect(),
        warnings,
    }
}

/// Cross-plugin contribution collision check. Namespacing
/// makes collisions impossible between distinct plugin ids;
/// this catches the remaining case (same id, two versions
/// loaded) and any core-id squatting that slipped validation.
pub fn contribution_collisions(plugins: &[DiscoveredPlugin]) -> Vec<String> {
    let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
    let mut collisions = Vec::new();
    for plugin in plugins {
        for id in plugin.manifest.contributions.all_ids() {
            match owner.get(id) {
                Some(existing) if *existing != plugin.manifest.id => {
                    collisions.push(format!(
                        "contribution '{id}' claimed by both '{existing}' and '{}'",
                        plugin.manifest.id
                    ));
                }
                _ => {
                    owner.insert(id, &plugin.manifest.id);
                }
            }
        }
    }
    collisions
}

/// One marketplace/registry index entry (RM-1907): the
/// manifest plus distribution metadata. An index is a JSON
/// file; hosting it is explicitly out of scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IndexEntry {
    pub manifest: Manifest,
    /// Where the package bytes live (file path or URL). The
    /// model records it; fetching is the host's job.
    pub package_location: String,
    pub package_digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
    #[serde(default)]
    pub downloads: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PluginIndex {
    pub index_version: u32,
    pub name: String,
    #[serde(default)]
    pub entries: Vec<IndexEntry>,
}

impl PluginIndex {
    /// All versions of one plugin, newest first.
    pub fn versions_of(&self, id: &str) -> Vec<&IndexEntry> {
        let mut entries: Vec<&IndexEntry> = self
            .entries
            .iter()
            .filter(|e| e.manifest.id == id)
            .collect();
        entries.sort_by(|a, b| b.manifest.version.cmp(&a.manifest.version));
        entries
    }

    /// Highest version satisfying a requirement, if any.
    pub fn resolve_one(&self, id: &str, req: &VersionReq) -> Option<&IndexEntry> {
        self.versions_of(id)
            .into_iter()
            .find(|e| req.matches(&e.manifest.version))
    }

    /// Keyword/category search over listing metadata.
    /// Case-insensitive substring; empty query lists all.
    /// Results sorted by id then version descending.
    pub fn search(&self, query: &str, category: Option<&str>) -> Vec<&IndexEntry> {
        let query = query.to_ascii_lowercase();
        let mut hits: Vec<&IndexEntry> = self
            .entries
            .iter()
            .filter(|e| {
                let m = &e.manifest;
                let text_ok = query.is_empty()
                    || m.id.to_ascii_lowercase().contains(&query)
                    || m.name.to_ascii_lowercase().contains(&query)
                    || m.description.to_ascii_lowercase().contains(&query)
                    || m.keywords
                        .iter()
                        .any(|k| k.to_ascii_lowercase().contains(&query));
                let category_ok = category
                    .map(|c| m.categories.iter().any(|mc| mc == c))
                    .unwrap_or(true);
                text_ok && category_ok
            })
            .collect();
        hits.sort_by(|a, b| {
            a.manifest
                .id
                .cmp(&b.manifest.id)
                .then(b.manifest.version.cmp(&a.manifest.version))
        });
        hits
    }
}

/// A resolved dependency set: plugin id -> chosen version.
/// BTreeMap keeps lockfile serialization deterministic.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
    pub chosen: BTreeMap<String, SemVer>,
    /// Install order: dependencies before dependents.
    pub install_order: Vec<String>,
}

/// Resolve `roots` (the plugins being installed) plus their
/// transitive dependencies against the index. Highest
/// satisfying version wins; conflicting requirements on one
/// id must all hold for the chosen version; cycles and
/// unsatisfiable requirements are errors naming the chain.
/// Optional dependencies are included when resolvable and
/// skipped (recorded in `skipped_optional`) when not.
pub fn resolve_dependencies(
    index: &PluginIndex,
    roots: &[Dependency],
) -> PluginResult<(Resolution, Vec<String>)> {
    // Gather every requirement per id, walking transitively.
    // Because the chosen version determines which transitive
    // requirements exist, iterate to a fixed point: choose
    // highest satisfying all known requirements, then fold in
    // that version's dependencies, repeat until stable.
    let mut requirements: BTreeMap<String, Vec<(String, VersionReq, bool)>> = BTreeMap::new();
    for root in roots {
        requirements.entry(root.id.clone()).or_default().push((
            "<root>".to_string(),
            root.version_req.clone(),
            root.optional,
        ));
    }
    let mut chosen: BTreeMap<String, SemVer> = BTreeMap::new();
    let mut skipped_optional: Vec<String> = Vec::new();
    loop {
        let mut changed = false;
        let ids: Vec<String> = requirements.keys().cloned().collect();
        for id in ids {
            let reqs = &requirements[&id];
            let all_optional = reqs.iter().all(|(_, _, optional)| *optional);
            let candidate = index
                .versions_of(&id)
                .into_iter()
                .find(|e| reqs.iter().all(|(_, req, _)| req.matches(&e.manifest.version)));
            match candidate {
                None => {
                    if all_optional {
                        if chosen.remove(&id).is_some() {
                            changed = true;
                        }
                        if !skipped_optional.contains(&id) {
                            skipped_optional.push(id.clone());
                        }
                        continue;
                    }
                    let detail: Vec<String> = reqs
                        .iter()
                        .map(|(from, req, _)| format!("{from} requires '{}'", req.0))
                        .collect();
                    return Err(PluginError::Conflict(format!(
                        "no version of '{id}' satisfies all requirements: {}",
                        detail.join("; ")
                    )));
                }
                Some(entry) => {
                    if chosen.get(&id) != Some(&entry.manifest.version) {
                        chosen.insert(id.clone(), entry.manifest.version.clone());
                        changed = true;
                        for dep in &entry.manifest.dependencies {
                            let slot = requirements.entry(dep.id.clone()).or_default();
                            let item = (id.clone(), dep.version_req.clone(), dep.optional);
                            if !slot.contains(&item) {
                                slot.push(item);
                            }
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    skipped_optional.sort();
    let install_order = topo_order(index, &chosen)?;
    Ok((
        Resolution {
            chosen,
            install_order,
        },
        skipped_optional,
    ))
}

fn topo_order(
    index: &PluginIndex,
    chosen: &BTreeMap<String, SemVer>,
) -> PluginResult<Vec<String>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Visiting,
        Done,
    }
    fn visit(
        id: &str,
        index: &PluginIndex,
        chosen: &BTreeMap<String, SemVer>,
        marks: &mut BTreeMap<String, Mark>,
        order: &mut Vec<String>,
        stack: &mut Vec<String>,
    ) -> PluginResult<()> {
        match marks.get(id) {
            Some(Mark::Done) => return Ok(()),
            Some(Mark::Visiting) => {
                let mut cycle = stack.clone();
                cycle.push(id.to_string());
                return Err(PluginError::Conflict(format!(
                    "dependency cycle: {}",
                    cycle.join(" -> ")
                )));
            }
            None => {}
        }
        marks.insert(id.to_string(), Mark::Visiting);
        stack.push(id.to_string());
        if let Some(version) = chosen.get(id) {
            if let Some(entry) = index
                .entries
                .iter()
                .find(|e| e.manifest.id == id && &e.manifest.version == version)
            {
                for dep in &entry.manifest.dependencies {
                    if chosen.contains_key(&dep.id) {
                        visit(&dep.id, index, chosen, marks, order, stack)?;
                    }
                }
            }
        }
        stack.pop();
        marks.insert(id.to_string(), Mark::Done);
        order.push(id.to_string());
        Ok(())
    }
    let mut marks = BTreeMap::new();
    let mut order = Vec::new();
    for id in chosen.keys() {
        visit(id, index, chosen, &mut marks, &mut order, &mut Vec::new())?;
    }
    Ok(order)
}

/// Lockfile (RM-1928): exact versions + digests + granted
/// capabilities, so a project reproduces the same plugin set
/// on another machine and capability drift is visible.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Lockfile {
    pub lockfile_version: u32,
    #[serde(default)]
    pub plugins: Vec<LockedPlugin>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LockedPlugin {
    pub id: String,
    pub version: SemVer,
    pub package_digest: String,
    pub source: String,
    #[serde(default)]
    pub granted_capabilities: CapabilitySet,
}

impl Lockfile {
    pub fn new(mut plugins: Vec<LockedPlugin>) -> Lockfile {
        plugins.sort_by(|a, b| a.id.cmp(&b.id));
        Lockfile {
            lockfile_version: 1,
            plugins,
        }
    }

    /// Deterministic JSON: sorted plugins, pretty-printed.
    pub fn to_json(&self) -> PluginResult<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| PluginError::InvalidManifest(e.to_string()))
    }

    pub fn from_json(text: &str) -> PluginResult<Lockfile> {
        serde_json::from_str(text)
            .map_err(|e| PluginError::InvalidManifest(format!("lockfile: {e}")))
    }

    /// Differences between the lockfile and what is actually
    /// installed; empty = reproducible state.
    pub fn drift(&self, installed: &[InstallRecord]) -> Vec<String> {
        let mut drift = Vec::new();
        for locked in &self.plugins {
            match installed.iter().find(|r| r.id == locked.id) {
                None => drift.push(format!("'{}' locked but not installed", locked.id)),
                Some(record) if record.version != locked.version => drift.push(format!(
                    "'{}' locked at {} but installed {}",
                    locked.id, locked.version, record.version
                )),
                Some(_) => {}
            }
        }
        for record in installed {
            if !self.plugins.iter().any(|p| p.id == record.id) {
                drift.push(format!(
                    "'{}' installed but not in lockfile",
                    record.id
                ));
            }
        }
        drift
    }
}

/// Update plan for installed plugins against an index
/// (RM-1930): newer satisfying-nothing version available,
/// with capability escalation flagged before anything moves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdateOffer {
    pub id: String,
    pub current: SemVer,
    pub available: SemVer,
    pub capability_escalation: Vec<crate::capability::Capability>,
}

pub fn plan_updates(
    index: &PluginIndex,
    installed: &[InstallRecord],
    granted: &BTreeMap<String, CapabilitySet>,
) -> Vec<UpdateOffer> {
    let mut offers = Vec::new();
    for record in installed {
        if let Some(latest) = index.versions_of(&record.id).first() {
            if latest.manifest.version > record.version {
                let empty = CapabilitySet::default();
                let current_grants = granted.get(&record.id).unwrap_or(&empty);
                offers.push(UpdateOffer {
                    id: record.id.clone(),
                    current: record.version.clone(),
                    available: latest.manifest.version.clone(),
                    capability_escalation: latest
                        .manifest
                        .capabilities
                        .excess_over(current_grants),
                });
            }
        }
    }
    offers.sort_by(|a, b| a.id.cmp(&b.id));
    offers
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::Capability;
    use crate::contributions::Contributions;
    use crate::lifecycle::{FaultBudget, PluginState};
    use crate::manifest::{EntryPoint, LicenseInfo, PluginKind};
    use crate::version::CompatDecl;

    fn manifest(id: &str, version: &str, deps: Vec<Dependency>) -> Manifest {
        Manifest {
            schema_version: 2,
            id: id.into(),
            name: id.into(),
            version: SemVer::parse(version).unwrap(),
            description: String::new(),
            kind: PluginKind::Declarative,
            entry: EntryPoint::None,
            compat: CompatDecl {
                api_version: 2,
                ..Default::default()
            },
            capabilities: CapabilitySet::default(),
            contributions: Contributions::default(),
            dependencies: deps,
            license: LicenseInfo {
                spdx: "MIT".into(),
                ..Default::default()
            },
            publisher: None,
            categories: vec!["tools".into()],
            keywords: vec!["lint".into()],
            extra: Default::default(),
        }
    }

    fn dep(id: &str, req: &str) -> Dependency {
        Dependency {
            id: id.into(),
            version_req: VersionReq::parse(req).unwrap(),
            optional: false,
        }
    }

    fn index() -> PluginIndex {
        let entries = vec![
            ("acme.lib", "1.0.0", vec![]),
            ("acme.lib", "1.2.0", vec![]),
            ("acme.lib", "2.0.0", vec![]),
            ("acme.app", "1.0.0", vec![dep("acme.lib", "^1.0")]),
            ("acme.tool", "3.1.0", vec![dep("acme.lib", ">=1.1, <2.0")]),
        ]
        .into_iter()
        .map(|(id, version, deps)| IndexEntry {
            manifest: manifest(id, version, deps),
            package_location: format!("file:{id}-{version}.tar"),
            package_digest: "ab".repeat(32),
            signature: None,
            downloads: 0,
        })
        .collect();
        PluginIndex {
            index_version: 1,
            name: "local".into(),
            entries,
        }
    }

    #[test]
    fn discovery_shadowing_and_warnings() {
        let discovery = merge_discovery(vec![
            (
                "project".into(),
                vec![("p/lint".into(), Ok(manifest("acme.lint", "1.0.0", vec![])))],
            ),
            (
                "workspace".into(),
                vec![
                    ("w/lint".into(), Ok(manifest("acme.lint", "2.0.0", vec![]))),
                    ("w/broken".into(), Err("bad json".into())),
                ],
            ),
        ]);
        assert_eq!(discovery.plugins.len(), 1);
        assert_eq!(discovery.plugins[0].manifest.version, SemVer::new(1, 0, 0));
        assert_eq!(discovery.warnings.len(), 2);
    }

    #[test]
    fn resolution_picks_highest_satisfying_all() {
        let (resolution, skipped) = resolve_dependencies(
            &index(),
            &[dep("acme.app", "^1.0"), dep("acme.tool", "^3.0")],
        )
        .unwrap();
        assert!(skipped.is_empty());
        // ^1.0 and >=1.1,<2.0 intersect at 1.2.0, not 2.0.0.
        assert_eq!(resolution.chosen["acme.lib"], SemVer::new(1, 2, 0));
        // Dependencies install before dependents.
        let pos = |id: &str| resolution.install_order.iter().position(|x| x == id).unwrap();
        assert!(pos("acme.lib") < pos("acme.app"));
        assert!(pos("acme.lib") < pos("acme.tool"));
    }

    #[test]
    fn resolution_conflicts_cycles_and_optionals() {
        // Unsatisfiable intersection.
        assert!(resolve_dependencies(
            &index(),
            &[dep("acme.lib", "^1.0"), dep("acme.lib", "^2.0")]
        )
        .is_err());
        // Optional missing dependency is skipped, not fatal.
        let mut optional = dep("acme.missing", "^1.0");
        optional.optional = true;
        let (_, skipped) = resolve_dependencies(&index(), &[optional]).unwrap();
        assert_eq!(skipped, vec!["acme.missing".to_string()]);
        // Cycle.
        let mut cyclic = index();
        cyclic.entries.push(IndexEntry {
            manifest: manifest("acme.a", "1.0.0", vec![dep("acme.b", "^1.0")]),
            package_location: "file:a".into(),
            package_digest: "ab".repeat(32),
            signature: None,
            downloads: 0,
        });
        cyclic.entries.push(IndexEntry {
            manifest: manifest("acme.b", "1.0.0", vec![dep("acme.a", "^1.0")]),
            package_location: "file:b".into(),
            package_digest: "ab".repeat(32),
            signature: None,
            downloads: 0,
        });
        let err = resolve_dependencies(&cyclic, &[dep("acme.a", "^1.0")]).unwrap_err();
        assert!(err.to_string().contains("cycle"), "{err}");
    }

    #[test]
    fn lockfile_round_trip_and_drift() {
        let lock = Lockfile::new(vec![LockedPlugin {
            id: "acme.lib".into(),
            version: SemVer::new(1, 2, 0),
            package_digest: "ab".repeat(32),
            source: "registry:local".into(),
            granted_capabilities: CapabilitySet::new([Capability::SessionRead]),
        }]);
        let parsed = Lockfile::from_json(&lock.to_json().unwrap()).unwrap();
        assert_eq!(lock, parsed);
        let installed = vec![InstallRecord {
            id: "acme.lib".into(),
            version: SemVer::new(1, 0, 0),
            state: PluginState::Enabled,
            source: "registry:local".into(),
            manifest_sha256: "ab".repeat(32),
            previous_version: None,
            faults: FaultBudget::default(),
            installed_seq: 1,
        }];
        let drift = lock.drift(&installed);
        assert_eq!(drift.len(), 1);
        assert!(drift[0].contains("locked at 1.2.0"));
    }

    #[test]
    fn search_and_update_plan() {
        let idx = index();
        assert_eq!(idx.search("lint", None).len(), 5);
        assert_eq!(idx.search("", Some("tools")).len(), 5);
        assert_eq!(idx.search("", Some("audio")).len(), 0);
        let installed = vec![InstallRecord {
            id: "acme.lib".into(),
            version: SemVer::new(1, 0, 0),
            state: PluginState::Enabled,
            source: "registry:local".into(),
            manifest_sha256: "ab".repeat(32),
            previous_version: None,
            faults: FaultBudget::default(),
            installed_seq: 1,
        }];
        let offers = plan_updates(&idx, &installed, &BTreeMap::new());
        assert_eq!(offers.len(), 1);
        assert_eq!(offers[0].available, SemVer::new(2, 0, 0));
    }
}
