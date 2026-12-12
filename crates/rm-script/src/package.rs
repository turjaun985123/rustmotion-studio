//! RMScript packages (Wave 8): manifests, version requirements,
//! a filesystem registry, transitive resolution with capability
//! checks, and lockfiles with SHA-256 entry checksums.
//!
//! Registry layout:
//! ```text
//! <registry>/<name>/<version>/rmscript-package.json
//! <registry>/<name>/<version>/<entry>.rms
//! ```
//! Resolution is deterministic: dependencies iterate in sorted
//! (BTreeMap) order, the highest satisfying version wins, and the
//! result is in topological order (dependencies before dependents)
//! so a host can load packages in the order returned.

use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Manifest file name inside each `<name>/<version>/` directory.
pub const MANIFEST_FILE: &str = "rmscript-package.json";

/// The capability vocabulary a package may declare. A package's
/// capabilities must be a subset of what the host grants.
pub const KNOWN_CAPABILITIES: &[&str] = &["read", "write", "export", "query"];

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PackageManifest {
    pub name: String,
    /// Semver `x.y.z`.
    pub version: String,
    /// Relative `.rms` path inside the package directory.
    pub entry: String,
    #[serde(default)]
    pub description: String,
    /// Subset of [`KNOWN_CAPABILITIES`].
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// Dependency name -> version requirement (`"1.2.3"` exact,
    /// `"^1.2"` / `"^1"` caret, or `"*"`).
    #[serde(default)]
    pub dependencies: BTreeMap<String, String>,
    /// Engine version requirement, same syntax; empty = any.
    #[serde(default)]
    pub engine: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LockedPackage {
    pub name: String,
    pub version: String,
    pub checksum: String,
    pub entry: String,
    pub capabilities: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Lockfile {
    pub version: u32,
    pub packages: Vec<LockedPackage>,
}

/// A resolved dependency: manifest, package directory, entry
/// source (already read), and its checksum.
#[derive(Debug, Clone)]
pub struct ResolvedPackage {
    pub manifest: PackageManifest,
    pub dir: PathBuf,
    pub entry_source: String,
    pub checksum: String,
}

// ---- versions ----------------------------------------------------------

/// Strict `x.y.z` parse: three dot-separated unsigned integers.
fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.');
    let major = parse_component(parts.next()?)?;
    let minor = parse_component(parts.next()?)?;
    let patch = parse_component(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn parse_component(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

enum Req {
    Any,
    Exact((u64, u64, u64)),
    /// Caret with the number of specified components (1..=3);
    /// unspecified components are zero.
    Caret((u64, u64, u64), usize),
}

fn parse_req(req: &str) -> Option<Req> {
    let req = req.trim();
    if req == "*" {
        return Some(Req::Any);
    }
    if let Some(rest) = req.strip_prefix('^') {
        let parts: Vec<&str> = rest.split('.').collect();
        if parts.is_empty() || parts.len() > 3 {
            return None;
        }
        let mut components = [0u64; 3];
        for (slot, part) in components.iter_mut().zip(parts.iter()) {
            *slot = parse_component(part)?;
        }
        return Some(Req::Caret(
            (components[0], components[1], components[2]),
            parts.len(),
        ));
    }
    parse_version(req).map(Req::Exact)
}

/// Does `version` (`x.y.z`) satisfy requirement `req`?
/// `"*"` matches anything; `"1.2.3"` is exact; caret (`^1`,
/// `^1.2`, `^1.2.3`) means same major and at least the required
/// version — except `0.x`, where the minor must also match
/// (semver caret semantics). Malformed input satisfies nothing.
pub fn version_satisfies(version: &str, req: &str) -> bool {
    let (Some(version), Some(req)) = (parse_version(version), parse_req(req)) else {
        return false;
    };
    match req {
        Req::Any => true,
        Req::Exact(want) => version == want,
        Req::Caret(base, specified) => {
            if version < base {
                return false;
            }
            if base.0 > 0 {
                version.0 == base.0
            } else if specified >= 2 {
                // 0.x: same minor (covers ^0.y and ^0.y.z).
                version.0 == 0 && version.1 == base.1
            } else {
                // ^0: any 0.x.y.
                version.0 == 0
            }
        }
    }
}

/// Order two `x.y.z` versions. Malformed components compare as 0
/// so this never panics on unvalidated input.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn lenient(version: &str) -> (u64, u64, u64) {
        let mut parts = version.split('.');
        let next = |parts: &mut std::str::Split<'_, char>| {
            parts.next().and_then(parse_component).unwrap_or(0)
        };
        (next(&mut parts), next(&mut parts), next(&mut parts))
    }
    lenient(a).cmp(&lenient(b))
}

// ---- manifest ----------------------------------------------------------

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() || first.is_ascii_digit() => {}
        _ => return false,
    }
    name.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// Parse and validate a manifest JSON document. Unknown JSON
/// fields are ignored; missing optional fields default.
pub fn parse_manifest(json: &str) -> Result<PackageManifest, String> {
    let mut manifest: PackageManifest =
        serde_json::from_str(json).map_err(|e| format!("invalid package manifest: {e}"))?;
    validate_manifest(&mut manifest)?;
    Ok(manifest)
}

fn validate_manifest(manifest: &mut PackageManifest) -> Result<(), String> {
    if !valid_name(&manifest.name) {
        return Err(format!(
            "invalid package name '{}': lowercase letters, digits, '-' and '_' only, starting with a letter or digit",
            manifest.name
        ));
    }
    if parse_version(&manifest.version).is_none() {
        return Err(format!(
            "package '{}': version '{}' is not semver x.y.z",
            manifest.name, manifest.version
        ));
    }
    let entry = &manifest.entry;
    let entry_path = Path::new(entry);
    let has_parent = entry_path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir));
    if entry.is_empty()
        || entry_path.is_absolute()
        || has_parent
        || entry.contains('\\')
        || !entry.ends_with(".rms")
    {
        return Err(format!(
            "package '{}': entry '{entry}' must be a relative .rms path without '..'",
            manifest.name
        ));
    }
    for capability in &manifest.capabilities {
        if !KNOWN_CAPABILITIES.contains(&capability.as_str()) {
            return Err(format!(
                "package '{}': unknown capability '{capability}' (known: {})",
                manifest.name,
                KNOWN_CAPABILITIES.join(", ")
            ));
        }
    }
    manifest.capabilities.sort();
    manifest.capabilities.dedup();
    for (dep_name, req) in &manifest.dependencies {
        if !valid_name(dep_name) {
            return Err(format!(
                "package '{}': invalid dependency name '{dep_name}'",
                manifest.name
            ));
        }
        if parse_req(req).is_none() {
            return Err(format!(
                "package '{}': invalid version requirement '{req}' for dependency '{dep_name}'",
                manifest.name
            ));
        }
    }
    if !manifest.engine.is_empty() && parse_req(&manifest.engine).is_none() {
        return Err(format!(
            "package '{}': invalid engine version requirement '{}'",
            manifest.name, manifest.engine
        ));
    }
    Ok(())
}

// ---- checksum ----------------------------------------------------------

/// Lowercase hex SHA-256 of the entry source.
pub fn checksum_source(source: &str) -> String {
    Sha256::digest(source.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ---- registry ----------------------------------------------------------

/// Scan a registry directory into `(manifest, package_dir)` pairs
/// sorted by name, then version ascending. A missing registry
/// directory is an empty registry; an invalid manifest is an
/// error naming its path. Directories without a manifest file
/// are skipped (stray files in the registry are not fatal), but
/// a manifest whose name/version disagrees with its directory is
/// an error — the layout is the index.
pub fn scan_registry(registry: &Path) -> Result<Vec<(PackageManifest, PathBuf)>, String> {
    if !registry.exists() {
        return Ok(Vec::new());
    }
    if !registry.is_dir() {
        return Err(format!(
            "registry path '{}' is not a directory",
            registry.display()
        ));
    }
    let mut found = Vec::new();
    for name_dir in sorted_subdirs(registry)? {
        for version_dir in sorted_subdirs(&name_dir)? {
            let manifest_path = version_dir.join(MANIFEST_FILE);
            if !manifest_path.is_file() {
                continue;
            }
            let json = std::fs::read_to_string(&manifest_path)
                .map_err(|e| format!("cannot read manifest '{}': {e}", manifest_path.display()))?;
            let manifest = parse_manifest(&json)
                .map_err(|e| format!("invalid manifest '{}': {e}", manifest_path.display()))?;
            let dir_name = file_name(&name_dir);
            let dir_version = file_name(&version_dir);
            if manifest.name != dir_name || manifest.version != dir_version {
                return Err(format!(
                    "manifest '{}' declares {}@{} but lives in {}/{}",
                    manifest_path.display(),
                    manifest.name,
                    manifest.version,
                    dir_name,
                    dir_version
                ));
            }
            found.push((manifest, version_dir));
        }
    }
    found.sort_by(|a, b| {
        a.0.name
            .cmp(&b.0.name)
            .then_with(|| compare_versions(&a.0.version, &b.0.version))
    });
    Ok(found)
}

fn sorted_subdirs(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read directory '{}': {e}", dir.display()))?;
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read directory '{}': {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// ---- resolution --------------------------------------------------------

fn check_engine(manifest: &PackageManifest, engine_version: &str) -> Result<(), String> {
    if manifest.engine.is_empty() || version_satisfies(engine_version, &manifest.engine) {
        Ok(())
    } else {
        Err(format!(
            "package '{}' requires engine '{}' but engine version is {engine_version}",
            manifest.name, manifest.engine
        ))
    }
}

fn check_capabilities(
    manifest: &PackageManifest,
    granted_capabilities: &[String],
) -> Result<(), String> {
    for capability in &manifest.capabilities {
        if !granted_capabilities.iter().any(|g| g == capability) {
            return Err(format!(
                "package '{}' requires capability '{capability}' which was not granted",
                manifest.name
            ));
        }
    }
    Ok(())
}

struct Resolver<'a> {
    /// name -> candidates, highest version first.
    available: BTreeMap<String, Vec<(PackageManifest, PathBuf)>>,
    engine_version: &'a str,
    granted_capabilities: &'a [String],
    resolved: Vec<ResolvedPackage>,
}

impl Resolver<'_> {
    fn visit(
        &mut self,
        name: &str,
        req: &str,
        requirer: &str,
        stack: &mut Vec<String>,
    ) -> Result<(), String> {
        if let Some(position) = stack.iter().position(|n| n == name) {
            let mut cycle: Vec<&str> = stack[position..].iter().map(|n| n.as_str()).collect();
            cycle.push(name);
            return Err(format!("dependency cycle: {}", cycle.join(" -> ")));
        }
        if let Some(existing) = self.resolved.iter().find(|p| p.manifest.name == name) {
            if version_satisfies(&existing.manifest.version, req) {
                return Ok(());
            }
            return Err(format!(
                "version conflict: '{requirer}' requires '{name}' {req} but {} is already selected",
                existing.manifest.version
            ));
        }
        let candidates = self.available.get(name);
        let chosen = candidates.and_then(|list| {
            list.iter()
                .find(|(manifest, _)| version_satisfies(&manifest.version, req))
        });
        let Some((manifest, dir)) = chosen else {
            return Err(match candidates {
                None => format!(
                    "package '{name}' required by '{requirer}' was not found in the registry"
                ),
                Some(list) => format!(
                    "no version of '{name}' required by '{requirer}' satisfies '{req}' (available: {})",
                    list.iter()
                        .map(|(m, _)| m.version.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        };
        let manifest = manifest.clone();
        let dir = dir.clone();
        check_engine(&manifest, self.engine_version)?;
        check_capabilities(&manifest, self.granted_capabilities)?;

        stack.push(name.to_string());
        for (dep_name, dep_req) in &manifest.dependencies {
            self.visit(dep_name, dep_req, name, stack)?;
        }
        stack.pop();

        let entry_path = dir.join(&manifest.entry);
        let entry_source = std::fs::read_to_string(&entry_path).map_err(|e| {
            format!(
                "package '{}': cannot read entry '{}': {e}",
                manifest.name,
                entry_path.display()
            )
        })?;
        let checksum = checksum_source(&entry_source);
        self.resolved.push(ResolvedPackage {
            manifest,
            dir,
            entry_source,
            checksum,
        });
        Ok(())
    }
}

/// Resolve `root`'s transitive dependencies against `registry`.
/// The root itself is not in the result; its engine requirement
/// and capabilities are still checked. Every package's declared
/// capabilities must be a subset of `granted_capabilities`.
/// Result order is topological: dependencies before dependents.
pub fn resolve(
    root: &PackageManifest,
    registry: &Path,
    engine_version: &str,
    granted_capabilities: &[String],
) -> Result<Vec<ResolvedPackage>, String> {
    check_engine(root, engine_version)?;
    check_capabilities(root, granted_capabilities)?;

    let mut available: BTreeMap<String, Vec<(PackageManifest, PathBuf)>> = BTreeMap::new();
    for (manifest, dir) in scan_registry(registry)? {
        available
            .entry(manifest.name.clone())
            .or_default()
            .push((manifest, dir));
    }
    for list in available.values_mut() {
        list.sort_by(|a, b| compare_versions(&b.0.version, &a.0.version));
    }

    let mut resolver = Resolver {
        available,
        engine_version,
        granted_capabilities,
        resolved: Vec::new(),
    };
    // Seeding the stack with the root makes a dependency back on
    // the root a cycle rather than a registry lookup.
    let mut stack = vec![root.name.clone()];
    for (dep_name, dep_req) in &root.dependencies {
        resolver.visit(dep_name, dep_req, &root.name, &mut stack)?;
    }
    Ok(resolver.resolved)
}

// ---- lockfile ----------------------------------------------------------

/// Lockfile pinning the resolved set (name, version, entry
/// checksum) in resolution order.
pub fn lockfile_from(resolved: &[ResolvedPackage]) -> Lockfile {
    Lockfile {
        version: 1,
        packages: resolved
            .iter()
            .map(|package| LockedPackage {
                name: package.manifest.name.clone(),
                version: package.manifest.version.clone(),
                checksum: package.checksum.clone(),
                entry: package.manifest.entry.clone(),
                capabilities: package.manifest.capabilities.clone(),
            })
            .collect(),
    }
}

/// Verify a resolved set against a lockfile: every locked package
/// must be present with the same version and checksum, and no
/// extra packages may be resolved.
pub fn verify_lockfile(lock: &Lockfile, resolved: &[ResolvedPackage]) -> Result<(), String> {
    for locked in &lock.packages {
        let Some(package) = resolved.iter().find(|p| p.manifest.name == locked.name) else {
            return Err(format!(
                "lockfile package '{}' is missing from the resolved set",
                locked.name
            ));
        };
        if package.manifest.version != locked.version {
            return Err(format!(
                "lockfile mismatch for '{}': locked version {} but resolved {}",
                locked.name, locked.version, package.manifest.version
            ));
        }
        if package.checksum != locked.checksum {
            return Err(format!(
                "lockfile checksum mismatch for '{}': locked {} but entry hashes to {}",
                locked.name, locked.checksum, package.checksum
            ));
        }
    }
    for package in resolved {
        if !lock
            .packages
            .iter()
            .any(|l| l.name == package.manifest.name)
        {
            return Err(format!(
                "resolved package '{}' is not in the lockfile",
                package.manifest.name
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    fn temp_registry(tag: &str) -> PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, AtomicOrdering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "rm-script-package-test-{tag}-{}-{unique}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Write `<registry>/<name>/<version>/` with a manifest built
    /// from `extra` JSON fields and the given entry source.
    fn write_package(registry: &Path, name: &str, version: &str, extra: &str, entry_source: &str) {
        let dir = registry.join(name).join(version);
        std::fs::create_dir_all(&dir).unwrap();
        let json = format!(
            "{{\"name\":\"{name}\",\"version\":\"{version}\",\"entry\":\"main.rms\"{extra}}}"
        );
        std::fs::write(dir.join(MANIFEST_FILE), json).unwrap();
        std::fs::write(dir.join("main.rms"), entry_source).unwrap();
    }

    fn root_manifest(dependencies: &str) -> PackageManifest {
        parse_manifest(&format!(
            "{{\"name\":\"root\",\"version\":\"0.1.0\",\"entry\":\"main.rms\",\"dependencies\":{dependencies}}}"
        ))
        .unwrap()
    }

    fn granted(caps: &[&str]) -> Vec<String> {
        caps.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn manifest_validation() {
        let ok = parse_manifest(
            "{\"name\":\"my-pkg_1\",\"version\":\"1.2.3\",\"entry\":\"src/main.rms\"}",
        )
        .unwrap();
        assert_eq!(ok.description, "");
        assert!(ok.capabilities.is_empty());
        assert!(ok.dependencies.is_empty());
        assert_eq!(ok.engine, "");

        for (json, why) in [
            (
                "{\"name\":\"Bad Name\",\"version\":\"1.0.0\",\"entry\":\"main.rms\"}",
                "uppercase/space name",
            ),
            (
                "{\"name\":\"-bad\",\"version\":\"1.0.0\",\"entry\":\"main.rms\"}",
                "name starting with '-'",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.2\",\"entry\":\"main.rms\"}",
                "non-semver version",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.0.0\",\"entry\":\"../main.rms\"}",
                "parent-dir entry",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.0.0\",\"entry\":\"/abs/main.rms\"}",
                "absolute entry",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.0.0\",\"entry\":\"main.txt\"}",
                "non-.rms entry",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.0.0\",\"entry\":\"main.rms\",\"capabilities\":[\"network\"]}",
                "unknown capability",
            ),
            (
                "{\"name\":\"ok\",\"version\":\"1.0.0\",\"entry\":\"main.rms\",\"dependencies\":{\"dep\":\">=1\"}}",
                "unsupported req syntax",
            ),
            ("not json", "malformed JSON"),
        ] {
            assert!(parse_manifest(json).is_err(), "expected error: {why}");
        }
    }

    #[test]
    fn version_requirements() {
        assert!(version_satisfies("1.2.3", "*"));
        assert!(version_satisfies("1.2.3", "1.2.3"));
        assert!(!version_satisfies("1.2.4", "1.2.3"));
        assert!(version_satisfies("1.9.0", "^1"));
        assert!(version_satisfies("1.2.9", "^1.2"));
        assert!(version_satisfies("1.2.3", "^1.2.3"));
        assert!(!version_satisfies("1.2.2", "^1.2.3"));
        assert!(!version_satisfies("2.0.0", "^1.2.3"));
        assert!(!version_satisfies("1.1.9", "^1.2"));
        // 0.x caret pins the minor.
        assert!(version_satisfies("0.2.9", "^0.2"));
        assert!(!version_satisfies("0.3.0", "^0.2"));
        assert!(version_satisfies("0.9.9", "^0"));
        assert!(!version_satisfies("1.0.0", "^0"));
        assert!(!version_satisfies("1.2", "^1"));
        assert!(!version_satisfies("1.2.3", ">=1"));

        assert_eq!(compare_versions("1.2.3", "1.2.3"), Ordering::Equal);
        assert_eq!(compare_versions("1.10.0", "1.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("0.9.9", "1.0.0"), Ordering::Less);
    }

    #[test]
    fn resolve_transitive_topo_order_highest_version() {
        let registry = temp_registry("transitive");
        write_package(&registry, "beta", "1.0.0", "", "let b = 1;");
        write_package(
            &registry,
            "alpha",
            "1.0.0",
            ",\"dependencies\":{\"beta\":\"^1\"}",
            "let a = 1;",
        );
        write_package(
            &registry,
            "alpha",
            "1.2.0",
            ",\"dependencies\":{\"beta\":\"^1\"}",
            "let a = 2;",
        );
        write_package(&registry, "alpha", "2.0.0", "", "let a = 3;");

        let root = root_manifest("{\"alpha\":\"^1\"}");
        let resolved = resolve(&root, &registry, "1.0.0", &[]).unwrap();
        let names: Vec<&str> = resolved.iter().map(|p| p.manifest.name.as_str()).collect();
        assert_eq!(names, ["beta", "alpha"]); // dependency first
        assert_eq!(resolved[1].manifest.version, "1.2.0"); // highest ^1
        assert_eq!(resolved[1].entry_source, "let a = 2;");
        assert_eq!(resolved[1].checksum, checksum_source("let a = 2;"));
        let _ = std::fs::remove_dir_all(&registry);
    }

    #[test]
    fn resolve_cycle_missing_and_conflict() {
        let registry = temp_registry("cycle");
        write_package(
            &registry,
            "aaa",
            "1.0.0",
            ",\"dependencies\":{\"bbb\":\"^1\"}",
            "",
        );
        write_package(
            &registry,
            "bbb",
            "1.0.0",
            ",\"dependencies\":{\"aaa\":\"^1\"}",
            "",
        );
        let root = root_manifest("{\"aaa\":\"^1\"}");
        let error = resolve(&root, &registry, "1.0.0", &[]).unwrap_err();
        assert_eq!(error, "dependency cycle: aaa -> bbb -> aaa");

        let root = root_manifest("{\"ghost\":\"^1\"}");
        let error = resolve(&root, &registry, "1.0.0", &[]).unwrap_err();
        assert!(error.contains("ghost") && error.contains("root"), "{error}");

        // Missing registry directory = empty registry.
        let missing = registry.join("no-such-dir");
        assert!(scan_registry(&missing).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&registry);
    }

    #[test]
    fn resolve_capability_and_engine_rejection() {
        let registry = temp_registry("caps");
        write_package(
            &registry,
            "writer",
            "1.0.0",
            ",\"capabilities\":[\"write\"]",
            "",
        );
        let root = root_manifest("{\"writer\":\"^1\"}");
        let error = resolve(&root, &registry, "1.0.0", &granted(&["read"])).unwrap_err();
        assert!(
            error.contains("writer") && error.contains("write"),
            "{error}"
        );
        assert!(resolve(&root, &registry, "1.0.0", &granted(&["read", "write"])).is_ok());

        write_package(&registry, "future", "1.0.0", ",\"engine\":\"^2\"", "");
        let root = root_manifest("{\"future\":\"^1\"}");
        let error = resolve(&root, &registry, "1.0.0", &[]).unwrap_err();
        assert!(
            error.contains("future") && error.contains("engine"),
            "{error}"
        );
        let _ = std::fs::remove_dir_all(&registry);
    }

    #[test]
    fn checksum_and_lockfile_tamper_detection() {
        // Known SHA-256 of the empty string.
        assert_eq!(
            checksum_source(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        let registry = temp_registry("lockfile");
        write_package(&registry, "alpha", "1.0.0", "", "let a = 1;");
        let root = root_manifest("{\"alpha\":\"^1\"}");
        let resolved = resolve(&root, &registry, "1.0.0", &[]).unwrap();
        let lock = lockfile_from(&resolved);
        assert_eq!(lock.version, 1);
        assert_eq!(lock.packages.len(), 1);
        verify_lockfile(&lock, &resolved).unwrap();

        // Tampered entry source -> checksum mismatch.
        write_package(&registry, "alpha", "1.0.0", "", "let a = 999;");
        let resolved = resolve(&root, &registry, "1.0.0", &[]).unwrap();
        let error = verify_lockfile(&lock, &resolved).unwrap_err();
        assert!(
            error.contains("alpha") && error.contains("checksum"),
            "{error}"
        );

        // Locked package absent from the resolved set.
        let error = verify_lockfile(&lock, &[]).unwrap_err();
        assert!(error.contains("alpha"), "{error}");
        let _ = std::fs::remove_dir_all(&registry);
    }

    #[test]
    fn scan_registry_rejects_invalid_manifest() {
        let registry = temp_registry("scan");
        let dir = registry.join("broken").join("1.0.0");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(MANIFEST_FILE), "{\"name\":\"broken\"}").unwrap();
        let error = scan_registry(&registry).unwrap_err();
        assert!(error.contains("broken"), "{error}");
        let _ = std::fs::remove_dir_all(&registry);
    }
}
