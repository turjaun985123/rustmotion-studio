//! Phase A pack: sandbox/capabilities/budgets, package manager
//! model, language evolution/compatibility.
//! Plan 3 domain B: B12 Sandbox and capabilities
//! (RM-3551..3600), B13 Package manager (RM-3601..3650),
//! B20 Language evolution and compatibility (RM-3951..4000).
//!
//! Pure policy logic extending the existing `Capabilities` /
//! `Limits` / package module: finer-grained grants, budget
//! accounting with honest exhaustion errors, semver ranges,
//! lockfile diffing, signature-record shape, and the
//! deprecation/migration discipline. No filesystem, no network,
//! no crypto verification here — hashes/signatures are records
//! the host verifies (Phase B), never trusted blindly.

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// B12: capabilities + budgets
// ----------------------------------------------------------------

/// Fine-grained capability. Coarse host grants (read/write/
/// query/export in lib.rs) map onto sets of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    ImportModule,
    QueryState,
    QueryScene,
    QueryTimeline,
    WriteScene,
    WriteTimeline,
    ExportRender,
    ExportFile,
    Network,
    FilesystemRead,
    FilesystemWrite,
    Process,
    Environment,
}

impl Capability {
    pub fn name(self) -> &'static str {
        match self {
            Capability::ImportModule => "import",
            Capability::QueryState => "query.state",
            Capability::QueryScene => "query.scene",
            Capability::QueryTimeline => "query.timeline",
            Capability::WriteScene => "write.scene",
            Capability::WriteTimeline => "write.timeline",
            Capability::ExportRender => "export.render",
            Capability::ExportFile => "export.file",
            Capability::Network => "network",
            Capability::FilesystemRead => "fs.read",
            Capability::FilesystemWrite => "fs.write",
            Capability::Process => "process",
            Capability::Environment => "env",
        }
    }
    pub fn from_name(name: &str) -> Option<Capability> {
        [
            Capability::ImportModule,
            Capability::QueryState,
            Capability::QueryScene,
            Capability::QueryTimeline,
            Capability::WriteScene,
            Capability::WriteTimeline,
            Capability::ExportRender,
            Capability::ExportFile,
            Capability::Network,
            Capability::FilesystemRead,
            Capability::FilesystemWrite,
            Capability::Process,
            Capability::Environment,
        ]
        .into_iter()
        .find(|c| c.name() == name)
    }
    /// Capabilities RMScript never grants, by construction:
    /// scripts have no ambient authority at all. A manifest
    /// asking for these is rejected, not silently dropped.
    pub fn is_forbidden(self) -> bool {
        matches!(
            self,
            Capability::Network
                | Capability::FilesystemRead
                | Capability::FilesystemWrite
                | Capability::Process
                | Capability::Environment
        )
    }
}

/// A grant set; only ever narrowed by intersection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrantSet {
    granted: Vec<Capability>,
}

impl GrantSet {
    pub fn new(caps: &[Capability]) -> Result<GrantSet, String> {
        let mut granted: Vec<Capability> = Vec::new();
        for cap in caps {
            if cap.is_forbidden() {
                return Err(format!(
                    "capability {} can never be granted to a script",
                    cap.name()
                ));
            }
            if !granted.contains(cap) {
                granted.push(*cap);
            }
        }
        granted.sort();
        Ok(GrantSet { granted })
    }
    pub fn none() -> GrantSet {
        GrantSet::default()
    }
    /// The Wave 7 default posture, fine-grained.
    pub fn default_script() -> GrantSet {
        GrantSet::new(&[
            Capability::ImportModule,
            Capability::QueryState,
            Capability::QueryScene,
            Capability::QueryTimeline,
            Capability::WriteScene,
            Capability::WriteTimeline,
        ])
        .expect("defaults are grantable")
    }
    pub fn allows(&self, cap: Capability) -> bool {
        self.granted.contains(&cap)
    }
    pub fn require(&self, cap: Capability) -> Result<(), String> {
        if self.allows(cap) {
            Ok(())
        } else {
            Err(format!("capability {} not granted", cap.name()))
        }
    }
    pub fn intersect(&self, other: &GrantSet) -> GrantSet {
        GrantSet {
            granted: self
                .granted
                .iter()
                .copied()
                .filter(|c| other.allows(*c))
                .collect(),
        }
    }
    /// Missing capabilities from a requirement list (for a
    /// precise denial message, not a vague failure).
    pub fn missing(&self, required: &[Capability]) -> Vec<Capability> {
        required
            .iter()
            .copied()
            .filter(|c| !self.allows(*c))
            .collect()
    }
    pub fn names(&self) -> Vec<&'static str> {
        self.granted.iter().map(|c| c.name()).collect()
    }
    pub fn from_names(names: &[&str]) -> Result<GrantSet, String> {
        let mut caps = Vec::new();
        for name in names {
            let cap = Capability::from_name(name)
                .ok_or_else(|| format!("unknown capability '{name}'"))?;
            caps.push(cap);
        }
        GrantSet::new(&caps)
    }
}

/// Resource budget accounting. Every charge is checked before
/// it is applied; exhaustion is an error naming the budget,
/// never a panic or silent clamp (resource-governance law).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Budget {
    pub max_steps: u64,
    pub max_heap_bytes: u64,
    pub max_edits: u64,
    pub max_logs: u64,
    pub max_string_bytes: u64,
    pub max_list_len: u64,
    pub max_call_depth: u64,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget {
            max_steps: 1_000_000,
            max_heap_bytes: 64 * 1024 * 1024,
            max_edits: 10_000,
            max_logs: 1_000,
            max_string_bytes: 1_048_576,
            max_list_len: 100_000,
            max_call_depth: 64,
        }
    }
}

impl Budget {
    /// A script may only tighten host budgets (minimum wins).
    pub fn tighten(&self, other: &Budget) -> Budget {
        Budget {
            max_steps: self.max_steps.min(other.max_steps),
            max_heap_bytes: self.max_heap_bytes.min(other.max_heap_bytes),
            max_edits: self.max_edits.min(other.max_edits),
            max_logs: self.max_logs.min(other.max_logs),
            max_string_bytes: self.max_string_bytes.min(other.max_string_bytes),
            max_list_len: self.max_list_len.min(other.max_list_len),
            max_call_depth: self.max_call_depth.min(other.max_call_depth),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.max_steps == 0 {
            return Err("budget max_steps must be >= 1".into());
        }
        if self.max_call_depth == 0 {
            return Err("budget max_call_depth must be >= 1".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BudgetUsage {
    pub steps: u64,
    pub heap_bytes: u64,
    pub edits: u64,
    pub logs: u64,
    pub peak_call_depth: u64,
}

#[derive(Debug, Clone)]
pub struct BudgetTracker {
    budget: Budget,
    usage: BudgetUsage,
    depth: u64,
}

impl BudgetTracker {
    pub fn new(budget: Budget) -> BudgetTracker {
        BudgetTracker {
            budget,
            usage: BudgetUsage::default(),
            depth: 0,
        }
    }
    pub fn usage(&self) -> &BudgetUsage {
        &self.usage
    }
    fn charge(used: &mut u64, amount: u64, max: u64, what: &str) -> Result<(), String> {
        let next = used.saturating_add(amount);
        if next > max {
            return Err(format!("budget exceeded: {what} {next} > {max}"));
        }
        *used = next;
        Ok(())
    }
    pub fn charge_steps(&mut self, n: u64) -> Result<(), String> {
        Self::charge(&mut self.usage.steps, n, self.budget.max_steps, "steps")
    }
    pub fn charge_heap(&mut self, bytes: u64) -> Result<(), String> {
        Self::charge(
            &mut self.usage.heap_bytes,
            bytes,
            self.budget.max_heap_bytes,
            "heap_bytes",
        )
    }
    pub fn charge_edit(&mut self) -> Result<(), String> {
        Self::charge(&mut self.usage.edits, 1, self.budget.max_edits, "edits")
    }
    pub fn charge_log(&mut self) -> Result<(), String> {
        Self::charge(&mut self.usage.logs, 1, self.budget.max_logs, "logs")
    }
    pub fn check_string(&self, len: usize) -> Result<(), String> {
        if len as u64 > self.budget.max_string_bytes {
            Err(format!(
                "budget exceeded: string {len} > {} bytes",
                self.budget.max_string_bytes
            ))
        } else {
            Ok(())
        }
    }
    pub fn check_list(&self, len: usize) -> Result<(), String> {
        if len as u64 > self.budget.max_list_len {
            Err(format!(
                "budget exceeded: list {len} > {} items",
                self.budget.max_list_len
            ))
        } else {
            Ok(())
        }
    }
    pub fn enter_call(&mut self) -> Result<(), String> {
        if self.depth + 1 > self.budget.max_call_depth {
            return Err(format!(
                "budget exceeded: call depth {} > {}",
                self.depth + 1,
                self.budget.max_call_depth
            ));
        }
        self.depth += 1;
        self.usage.peak_call_depth = self.usage.peak_call_depth.max(self.depth);
        Ok(())
    }
    pub fn exit_call(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
    /// Fraction of each budget consumed, for profiler/reporting.
    pub fn fractions(&self) -> Vec<(&'static str, f64)> {
        let frac = |used: u64, max: u64| {
            if max == 0 {
                0.0
            } else {
                used as f64 / max as f64
            }
        };
        vec![
            ("steps", frac(self.usage.steps, self.budget.max_steps)),
            (
                "heap_bytes",
                frac(self.usage.heap_bytes, self.budget.max_heap_bytes),
            ),
            ("edits", frac(self.usage.edits, self.budget.max_edits)),
            ("logs", frac(self.usage.logs, self.budget.max_logs)),
        ]
    }
}

// ----------------------------------------------------------------
// B13: packages (semver, ranges, lockfile diff, signatures)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl SemVer {
    pub fn parse(text: &str) -> Option<SemVer> {
        let text = text.trim().strip_prefix('v').unwrap_or(text.trim());
        // pre-release/build metadata rejected in the strict core;
        // Phase B decides the policy, fixtures pin this behavior
        if text.contains('-') || text.contains('+') {
            return None;
        }
        let parts: Vec<&str> = text.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        Some(SemVer {
            major: parts[0].parse().ok()?,
            minor: parts[1].parse().ok()?,
            patch: parts[2].parse().ok()?,
        })
    }
    pub fn display(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
    /// Breaking-change boundary: major for >=1.0, minor for 0.x.
    pub fn is_compatible_upgrade(&self, to: SemVer) -> bool {
        if to < *self {
            return false;
        }
        if self.major >= 1 {
            to.major == self.major
        } else {
            to.major == 0 && to.minor == self.minor
        }
    }
}

/// Version requirement: exact, caret, tilde, >=, wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionReq {
    Exact(SemVer),
    Caret(SemVer),
    Tilde(SemVer),
    AtLeast(SemVer),
    Any,
}

impl VersionReq {
    pub fn parse(text: &str) -> Option<VersionReq> {
        let text = text.trim();
        if text == "*" || text.is_empty() {
            return Some(VersionReq::Any);
        }
        if let Some(rest) = text.strip_prefix('^') {
            return SemVer::parse(rest).map(VersionReq::Caret);
        }
        if let Some(rest) = text.strip_prefix('~') {
            return SemVer::parse(rest).map(VersionReq::Tilde);
        }
        if let Some(rest) = text.strip_prefix(">=") {
            return SemVer::parse(rest).map(VersionReq::AtLeast);
        }
        if let Some(rest) = text.strip_prefix('=') {
            return SemVer::parse(rest).map(VersionReq::Exact);
        }
        SemVer::parse(text).map(VersionReq::Exact)
    }
    pub fn matches(&self, v: SemVer) -> bool {
        match self {
            VersionReq::Any => true,
            VersionReq::Exact(want) => v == *want,
            VersionReq::AtLeast(min) => v >= *min,
            VersionReq::Tilde(base) => v >= *base && v.major == base.major && v.minor == base.minor,
            VersionReq::Caret(base) => v >= *base && base.is_compatible_upgrade(v),
        }
    }
    pub fn display(&self) -> String {
        match self {
            VersionReq::Any => "*".into(),
            VersionReq::Exact(v) => format!("={}", v.display()),
            VersionReq::Caret(v) => format!("^{}", v.display()),
            VersionReq::Tilde(v) => format!("~{}", v.display()),
            VersionReq::AtLeast(v) => format!(">={}", v.display()),
        }
    }
}

/// Pick the highest available version satisfying a requirement
/// (deterministic; ties impossible in a version set).
pub fn select_version(req: &VersionReq, available: &[SemVer]) -> Option<SemVer> {
    available.iter().copied().filter(|v| req.matches(*v)).max()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedEntry {
    pub name: String,
    pub version: SemVer,
    pub checksum: String,
    pub capabilities: Vec<String>,
}

/// Lockfile as data (existing package.rs owns file IO).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockModel {
    pub entries: Vec<LockedEntry>,
}

impl LockModel {
    pub fn sorted(mut self) -> LockModel {
        self.entries.sort_by(|a, b| a.name.cmp(&b.name));
        self
    }
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for e in &self.entries {
            if seen.contains(&e.name.as_str()) {
                problems.push(format!("duplicate locked package '{}'", e.name));
            }
            seen.push(&e.name);
            if e.checksum.len() < 16 || !e.checksum.chars().all(|c| c.is_ascii_hexdigit()) {
                problems.push(format!("package '{}' has a malformed checksum", e.name));
            }
            for cap in &e.capabilities {
                match Capability::from_name(cap) {
                    None => problems.push(format!(
                        "package '{}' declares unknown capability '{cap}'",
                        e.name
                    )),
                    Some(c) if c.is_forbidden() => problems.push(format!(
                        "package '{}' declares forbidden capability '{cap}'",
                        e.name
                    )),
                    _ => {}
                }
            }
        }
        problems
    }
    /// Capability union a lockfile needs from the host.
    pub fn required_capabilities(&self) -> Result<GrantSet, String> {
        let mut names: Vec<&str> = Vec::new();
        for e in &self.entries {
            for c in &e.capabilities {
                if !names.contains(&c.as_str()) {
                    names.push(c.as_str());
                }
            }
        }
        GrantSet::from_names(&names)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockChange {
    Added(String, SemVer),
    Removed(String, SemVer),
    Upgraded(String, SemVer, SemVer),
    Downgraded(String, SemVer, SemVer),
    ChecksumChanged(String),
}

/// Semantic lockfile diff for review/audit (D15/D19).
pub fn diff_locks(old: &LockModel, new: &LockModel) -> Vec<LockChange> {
    let old_map: BTreeMap<&str, &LockedEntry> =
        old.entries.iter().map(|e| (e.name.as_str(), e)).collect();
    let new_map: BTreeMap<&str, &LockedEntry> =
        new.entries.iter().map(|e| (e.name.as_str(), e)).collect();
    let mut out = Vec::new();
    for (name, entry) in &new_map {
        match old_map.get(name) {
            None => out.push(LockChange::Added(name.to_string(), entry.version)),
            Some(prev) => {
                if entry.version > prev.version {
                    out.push(LockChange::Upgraded(
                        name.to_string(),
                        prev.version,
                        entry.version,
                    ));
                } else if entry.version < prev.version {
                    out.push(LockChange::Downgraded(
                        name.to_string(),
                        prev.version,
                        entry.version,
                    ));
                } else if entry.checksum != prev.checksum {
                    // same version, different bytes: supply-chain alarm
                    out.push(LockChange::ChecksumChanged(name.to_string()));
                }
            }
        }
    }
    for (name, entry) in &old_map {
        if !new_map.contains_key(name) {
            out.push(LockChange::Removed(name.to_string(), entry.version));
        }
    }
    out
}

/// Signature record shape. Verification is host crypto (Phase
/// B); this validates the record is well-formed and binds it
/// to name+version+checksum so a signature cannot be replayed
/// onto different bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureRecord {
    pub package: String,
    pub version: SemVer,
    pub checksum: String,
    pub signer: String,
    pub signature_hex: String,
}

impl SignatureRecord {
    pub fn validate(&self) -> Result<(), String> {
        if self.signer.trim().is_empty() {
            return Err("signature needs a signer identity".into());
        }
        if self.signature_hex.len() < 32
            || !self.signature_hex.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Err("signature must be hex, >= 32 chars".into());
        }
        Ok(())
    }
    pub fn binds(&self, entry: &LockedEntry) -> bool {
        self.package == entry.name
            && self.version == entry.version
            && self.checksum.eq_ignore_ascii_case(&entry.checksum)
    }
    /// Canonical string the host signs/verifies.
    pub fn canonical_payload(&self) -> String {
        format!(
            "{}@{}:{}",
            self.package,
            self.version.display(),
            self.checksum.to_ascii_lowercase()
        )
    }
}

// ----------------------------------------------------------------
// B20: evolution / compatibility / deprecation
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// Old scripts run unchanged.
    Compatible,
    /// Old scripts run with deprecation warnings.
    DeprecatedButWorking,
    /// Old scripts must migrate; migration path required.
    Breaking,
}

/// One language/stdlib change record; breaking changes without
/// a migration note are rejected by `validate_change`.
#[derive(Debug, Clone)]
pub struct LanguageChange {
    pub id: String,
    pub version: SemVer,
    pub summary: String,
    pub compatibility: Compatibility,
    pub migration: Option<String>,
}

pub fn validate_change(change: &LanguageChange) -> Result<(), String> {
    if change.summary.trim().is_empty() {
        return Err(format!("change {} needs a summary", change.id));
    }
    if change.compatibility == Compatibility::Breaking {
        match &change.migration {
            Some(m) if !m.trim().is_empty() => {}
            _ => {
                return Err(format!(
                    "breaking change {} needs a migration note",
                    change.id
                ))
            }
        }
        if change.version.minor == 0 && change.version.patch == 0 {
            // major bump expected; 0.x handled by caller policy
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Deprecation {
    pub name: String,
    pub since: SemVer,
    pub remove_in: SemVer,
    pub replacement: Option<String>,
}

impl Deprecation {
    pub fn validate(&self) -> Result<(), String> {
        if self.remove_in <= self.since {
            return Err(format!(
                "deprecation '{}': remove_in must be after since",
                self.name
            ));
        }
        Ok(())
    }
    pub fn status_at(&self, version: SemVer) -> &'static str {
        if version < self.since {
            "active"
        } else if version < self.remove_in {
            "deprecated"
        } else {
            "removed"
        }
    }
    pub fn warning(&self) -> String {
        match &self.replacement {
            Some(r) => format!(
                "'{}' is deprecated since {}, removed in {}; use '{}'",
                self.name,
                self.since.display(),
                self.remove_in.display(),
                r
            ),
            None => format!(
                "'{}' is deprecated since {}, removed in {}",
                self.name,
                self.since.display(),
                self.remove_in.display()
            ),
        }
    }
}

/// Multi-version compatibility matrix cell: does a script
/// written for `script_version` run on `runtime_version`?
pub fn script_runs_on(script: SemVer, runtime: SemVer) -> Compatibility {
    if script.major != runtime.major {
        return Compatibility::Breaking;
    }
    if script > runtime {
        // script uses newer features than the runtime has
        return Compatibility::Breaking;
    }
    Compatibility::Compatible
}

/// Edition gate: features available per language edition, so a
/// script header can pin semantics (`// @edition: 1`).
pub fn edition_features(edition: u32) -> Option<Vec<&'static str>> {
    match edition {
        1 => Some(vec![
            "let",
            "fn",
            "records",
            "lists",
            "duration",
            "angle",
            "optional-chain",
            "capabilities-header",
        ]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(major: u64, minor: u64, patch: u64) -> SemVer {
        SemVer {
            major,
            minor,
            patch,
        }
    }

    #[test]
    fn forbidden_capabilities_never_granted() {
        assert!(GrantSet::new(&[Capability::Network]).is_err());
        assert!(GrantSet::new(&[Capability::Process]).is_err());
        assert!(GrantSet::from_names(&["fs.read"]).is_err());
        assert!(GrantSet::from_names(&["teleport"]).is_err());
        let grants = GrantSet::default_script();
        assert!(grants.allows(Capability::WriteScene));
        assert!(!grants.allows(Capability::ExportFile));
        assert!(grants.require(Capability::ExportFile).is_err());
        let narrowed = grants.intersect(&GrantSet::new(&[Capability::QueryScene]).unwrap());
        assert_eq!(narrowed.names(), vec!["query.scene"]);
        assert_eq!(
            grants.missing(&[Capability::WriteScene, Capability::ExportRender]),
            vec![Capability::ExportRender]
        );
    }

    #[test]
    fn budget_accounting_is_checked_not_clamped() {
        let budget = Budget {
            max_steps: 10,
            max_edits: 2,
            max_call_depth: 2,
            ..Budget::default()
        };
        let mut tracker = BudgetTracker::new(budget);
        tracker.charge_steps(10).unwrap();
        assert!(tracker.charge_steps(1).is_err());
        // failed charge did not partially apply
        assert_eq!(tracker.usage().steps, 10);
        tracker.charge_edit().unwrap();
        tracker.charge_edit().unwrap();
        assert!(tracker.charge_edit().is_err());
        tracker.enter_call().unwrap();
        tracker.enter_call().unwrap();
        assert!(tracker.enter_call().is_err());
        tracker.exit_call();
        tracker.enter_call().unwrap();
        assert_eq!(tracker.usage().peak_call_depth, 2);
        assert!(tracker.check_string(usize::MAX).is_err());
        let tightened = Budget::default().tighten(&Budget {
            max_steps: 5,
            ..Budget::default()
        });
        assert_eq!(tightened.max_steps, 5);
    }

    #[test]
    fn semver_and_requirements() {
        assert_eq!(SemVer::parse("1.2.3"), Some(v(1, 2, 3)));
        assert_eq!(SemVer::parse("v1.2.3"), Some(v(1, 2, 3)));
        assert_eq!(SemVer::parse("1.2"), None);
        assert_eq!(SemVer::parse("1.2.3-beta"), None);
        assert!(VersionReq::parse("^1.2.3").unwrap().matches(v(1, 9, 0)));
        assert!(!VersionReq::parse("^1.2.3").unwrap().matches(v(2, 0, 0)));
        assert!(VersionReq::parse("^0.2.3").unwrap().matches(v(0, 2, 9)));
        assert!(!VersionReq::parse("^0.2.3").unwrap().matches(v(0, 3, 0)));
        assert!(VersionReq::parse("~1.2.3").unwrap().matches(v(1, 2, 9)));
        assert!(!VersionReq::parse("~1.2.3").unwrap().matches(v(1, 3, 0)));
        assert!(VersionReq::parse(">=1.0.0").unwrap().matches(v(3, 0, 0)));
        assert!(VersionReq::parse("*").unwrap().matches(v(9, 9, 9)));
        let picked = select_version(
            &VersionReq::parse("^1.0.0").unwrap(),
            &[v(1, 0, 0), v(1, 4, 0), v(2, 0, 0)],
        );
        assert_eq!(picked, Some(v(1, 4, 0)));
    }

    fn entry(name: &str, version: SemVer, checksum: &str) -> LockedEntry {
        LockedEntry {
            name: name.into(),
            version,
            checksum: checksum.into(),
            capabilities: vec!["query.scene".into()],
        }
    }

    #[test]
    fn lockfile_validation_and_diff() {
        let old = LockModel {
            entries: vec![
                entry("easing", v(1, 0, 0), "aaaaaaaaaaaaaaaa"),
                entry("noise", v(1, 0, 0), "bbbbbbbbbbbbbbbb"),
                entry("gone", v(0, 1, 0), "cccccccccccccccc"),
            ],
        };
        assert!(old.validate().is_empty());
        let new = LockModel {
            entries: vec![
                entry("easing", v(1, 1, 0), "dddddddddddddddd"),
                entry("noise", v(1, 0, 0), "eeeeeeeeeeeeeeee"),
                entry("fresh", v(0, 1, 0), "ffffffffffffffff"),
            ],
        };
        let diff = diff_locks(&old, &new);
        assert!(diff.contains(&LockChange::Upgraded(
            "easing".into(),
            v(1, 0, 0),
            v(1, 1, 0)
        )));
        assert!(diff.contains(&LockChange::ChecksumChanged("noise".into())));
        assert!(diff.contains(&LockChange::Removed("gone".into(), v(0, 1, 0))));
        assert!(diff.contains(&LockChange::Added("fresh".into(), v(0, 1, 0))));
        let bad = LockModel {
            entries: vec![LockedEntry {
                name: "evil".into(),
                version: v(1, 0, 0),
                checksum: "short".into(),
                capabilities: vec!["network".into()],
            }],
        };
        assert_eq!(bad.validate().len(), 2);
        assert!(bad.required_capabilities().is_err());
        assert!(old.required_capabilities().is_ok());
    }

    #[test]
    fn signature_binding() {
        let sig = SignatureRecord {
            package: "easing".into(),
            version: v(1, 0, 0),
            checksum: "AAAAAAAAAAAAAAAA".into(),
            signer: "npc-automators".into(),
            signature_hex: "ab".repeat(32),
        };
        assert!(sig.validate().is_ok());
        assert!(sig.binds(&entry("easing", v(1, 0, 0), "aaaaaaaaaaaaaaaa")));
        assert!(!sig.binds(&entry("easing", v(1, 0, 1), "aaaaaaaaaaaaaaaa")));
        assert_eq!(sig.canonical_payload(), "easing@1.0.0:aaaaaaaaaaaaaaaa");
    }

    #[test]
    fn evolution_discipline() {
        let breaking = LanguageChange {
            id: "RMS-BRK-1".into(),
            version: v(2, 0, 0),
            summary: "rename add_scene".into(),
            compatibility: Compatibility::Breaking,
            migration: None,
        };
        assert!(validate_change(&breaking).is_err());
        let ok = LanguageChange {
            migration: Some("run rms migrate --to 2".into()),
            ..breaking
        };
        assert!(validate_change(&ok).is_ok());
        let dep = Deprecation {
            name: "old_ease".into(),
            since: v(1, 2, 0),
            remove_in: v(2, 0, 0),
            replacement: Some("ease".into()),
        };
        assert!(dep.validate().is_ok());
        assert_eq!(dep.status_at(v(1, 1, 0)), "active");
        assert_eq!(dep.status_at(v(1, 5, 0)), "deprecated");
        assert_eq!(dep.status_at(v(2, 0, 0)), "removed");
        assert!(dep.warning().contains("use 'ease'"));
        assert_eq!(
            script_runs_on(v(1, 0, 0), v(1, 5, 0)),
            Compatibility::Compatible
        );
        assert_eq!(
            script_runs_on(v(1, 5, 0), v(1, 0, 0)),
            Compatibility::Breaking
        );
        assert_eq!(
            script_runs_on(v(1, 0, 0), v(2, 0, 0)),
            Compatibility::Breaking
        );
        assert!(edition_features(1).is_some());
        assert!(edition_features(99).is_none());
    }
}
