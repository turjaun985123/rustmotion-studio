//! Agentic Studio pack (Plan 3, domain A): skill routing,
//! discovery and skill packaging.
//!
//! Covers workstreams A01 (agent skill routing and discovery,
//! RM-2001..RM-2050) and A20 (agent marketplace and skill
//! packaging, RM-2951..RM-3000) at the pure-logic layer.
//!
//! Phase A write-all: this module is intentionally not yet wired
//! into `lib.rs`. Phase B adds `mod agent_routing;` (and the
//! sibling `agent_*` modules) and runs CI. The module is
//! self-contained: std + serde only, no `crate::` references, no
//! I/O, no wall clock, no randomness. Routing is a pure function
//! of (query, catalog, granted capabilities), so identical inputs
//! always produce identical, ordered output (D11 determinism).
//!
//! Outcome (D01): an agent given a production request selects
//! the right RustMotion workflow/skill deterministically, can
//! explain why (matched terms, score, blockers), and never
//! selects a skill whose required capability was not granted.
//! Non-goals: executing skills, fetching packages over a network,
//! or verifying cryptographic signatures (only the manifest
//! shape/checksum format is validated here; signature
//! verification belongs to the trust domain).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// Schema version of the skill descriptor / package manifest
/// model (D02 domain model, D20 versioning anchor).
pub const AGENT_SKILL_SCHEMA_VERSION: u32 = 1;

/// Capability a skill may require. Mirrors the session layer's
/// read/write/export scopes without depending on them, so this
/// module stays standalone until Phase B wiring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillCapability {
    None,
    Read,
    Write,
    Export,
}

impl SkillCapability {
    pub const fn as_str(&self) -> &'static str {
        match self {
            SkillCapability::None => "none",
            SkillCapability::Read => "read",
            SkillCapability::Write => "write",
            SkillCapability::Export => "export",
        }
    }

    /// True when `granted` covers `self` (export > write > read).
    pub fn is_covered_by(&self, granted: SkillCapability) -> bool {
        granted >= *self
    }
}

/// Risk class of running a skill; feeds the approval policy in
/// `agent_approval` (kept as data here, policy lives there).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillRisk {
    ReadOnly,
    ReversibleEdit,
    Destructive,
    External,
    Publish,
}

impl SkillRisk {
    pub const fn as_str(&self) -> &'static str {
        match self {
            SkillRisk::ReadOnly => "read_only",
            SkillRisk::ReversibleEdit => "reversible_edit",
            SkillRisk::Destructive => "destructive",
            SkillRisk::External => "external",
            SkillRisk::Publish => "publish",
        }
    }
}

/// Semantic version (D03 stable identity, D20 migration).
/// Only `MAJOR.MINOR.PATCH` numeric cores are accepted; pre-
/// release/build suffixes are rejected rather than guessed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SkillVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SkillVersion {
    pub fn parse(text: &str) -> Option<SkillVersion> {
        let mut parts = text.trim().split('.');
        let major = parse_version_part(parts.next()?)?;
        let minor = parse_version_part(parts.next()?)?;
        let patch = parse_version_part(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some(SkillVersion {
            major,
            minor,
            patch,
        })
    }

    /// Compatible when majors match and `self` is at least the
    /// required minimum. Major 0 is treated strictly: minor
    /// must also match (pre-1.0 breaking-change convention).
    pub fn satisfies(&self, minimum: SkillVersion) -> bool {
        if self.major != minimum.major {
            return false;
        }
        if self.major == 0 && self.minor != minimum.minor {
            return false;
        }
        *self >= minimum
    }
}

fn parse_version_part(part: &str) -> Option<u32> {
    if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if part.len() > 1 && part.starts_with('0') {
        return None;
    }
    part.parse::<u32>().ok()
}

impl std::fmt::Display for SkillVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// One routable skill in the catalog (D02). `id` is the stable
/// reference (D03): lowercase slug, validated by
/// [`validate_skill_id`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillDescriptor {
    pub id: String,
    pub version: SkillVersion,
    pub title: String,
    pub keywords: Vec<String>,
    pub required_capability: SkillCapability,
    pub risk: SkillRisk,
    /// Workstream tags this skill serves, e.g. `["A03", "A18"]`.
    pub workstreams: Vec<String>,
}

/// Stable error taxonomy for this module (D10). Codes are
/// machine-readable and never reused for a different meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoutingError {
    InvalidSkillId,
    InvalidVersion,
    DuplicateSkillId,
    EmptyCatalog,
    NoSkillMatched,
    CapabilityNotGranted,
    InvalidManifest,
    ChecksumMalformed,
    LicenseNotAllowed,
    UnsignedPackage,
}

impl RoutingError {
    pub const fn code(&self) -> &'static str {
        match self {
            RoutingError::InvalidSkillId => "agent.invalid_skill_id",
            RoutingError::InvalidVersion => "agent.invalid_version",
            RoutingError::DuplicateSkillId => "agent.duplicate_skill_id",
            RoutingError::EmptyCatalog => "agent.empty_catalog",
            RoutingError::NoSkillMatched => "agent.no_skill_matched",
            RoutingError::CapabilityNotGranted => "agent.capability_not_granted",
            RoutingError::InvalidManifest => "agent.invalid_manifest",
            RoutingError::ChecksumMalformed => "agent.checksum_malformed",
            RoutingError::LicenseNotAllowed => "agent.license_not_allowed",
            RoutingError::UnsignedPackage => "agent.unsigned_package",
        }
    }

    pub const fn retryable(&self) -> bool {
        // Routing failures are deterministic: retrying the same
        // inputs cannot succeed. Fix the input instead.
        false
    }
}

impl std::fmt::Display for RoutingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for RoutingError {}

/// Skill ids: 3..=64 chars, `[a-z0-9-]`, no leading/trailing or
/// doubled hyphen (D03, D09 validation).
pub fn validate_skill_id(id: &str) -> Result<(), RoutingError> {
    let ok_len = (3..=64).contains(&id.len());
    let ok_chars = id
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let ok_edges = !id.starts_with('-') && !id.ends_with('-') && !id.contains("--");
    if ok_len && ok_chars && ok_edges {
        Ok(())
    } else {
        Err(RoutingError::InvalidSkillId)
    }
}

/// Validate a whole catalog: ids well-formed and unique,
/// keywords non-empty after trimming (D09 preflight).
pub fn validate_catalog(catalog: &[SkillDescriptor]) -> Result<(), RoutingError> {
    if catalog.is_empty() {
        return Err(RoutingError::EmptyCatalog);
    }
    let mut seen: Vec<&str> = Vec::with_capacity(catalog.len());
    for skill in catalog {
        validate_skill_id(&skill.id)?;
        if skill.title.trim().is_empty() || skill.keywords.iter().all(|k| k.trim().is_empty()) {
            return Err(RoutingError::InvalidManifest);
        }
        if seen.contains(&skill.id.as_str()) {
            return Err(RoutingError::DuplicateSkillId);
        }
        seen.push(&skill.id);
    }
    Ok(())
}

/// Split free text into lowercase alphanumeric tokens. Unicode
/// letters are kept so Bangla queries tokenize instead of
/// vanishing (D17 localization-adjacent behaviour).
pub fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            current.extend(ch.to_lowercase());
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// One scored routing candidate with its explanation (D15
/// provenance of the decision, D16 observability).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteCandidate {
    pub skill_id: String,
    pub score: u32,
    pub matched_terms: Vec<String>,
    /// Why this candidate cannot run right now, if anything.
    pub blocker: Option<RoutingError>,
}

/// Routing result: ranked candidates, best first. Blocked
/// candidates stay visible (with `blocker`) instead of being
/// silently dropped, so a human can grant the missing scope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteDecision {
    pub query_tokens: Vec<String>,
    pub candidates: Vec<RouteCandidate>,
}

impl RouteDecision {
    /// First candidate that is allowed to run.
    pub fn selected(&self) -> Option<&RouteCandidate> {
        self.candidates.iter().find(|c| c.blocker.is_none())
    }
}

/// Route a request to skills. Scoring: exact keyword token
/// match = 2, keyword phrase contained in the query = 3,
/// workstream tag mentioned in the query = 1. Ties break by
/// skill id ascending, so output order is fully deterministic
/// regardless of catalog order (D11).
pub fn route(
    query: &str,
    catalog: &[SkillDescriptor],
    granted: SkillCapability,
) -> Result<RouteDecision, RoutingError> {
    validate_catalog(catalog)?;
    let query_tokens = tokenize(query);
    let query_lower = query.to_lowercase();
    let mut candidates: Vec<RouteCandidate> = Vec::new();
    for skill in catalog {
        let mut score: u32 = 0;
        let mut matched: Vec<String> = Vec::new();
        for keyword in &skill.keywords {
            let kw = keyword.trim().to_lowercase();
            if kw.is_empty() {
                continue;
            }
            if kw.contains(' ') {
                if query_lower.contains(&kw) {
                    score = score.saturating_add(3);
                    matched.push(kw);
                }
            } else if query_tokens.iter().any(|t| t == &kw) {
                score = score.saturating_add(2);
                matched.push(kw);
            }
        }
        for tag in &skill.workstreams {
            if query_tokens.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                score = score.saturating_add(1);
                matched.push(tag.to_lowercase());
            }
        }
        if score == 0 {
            continue;
        }
        matched.sort();
        matched.dedup();
        let blocker = if skill.required_capability.is_covered_by(granted) {
            None
        } else {
            Some(RoutingError::CapabilityNotGranted)
        };
        candidates.push(RouteCandidate {
            skill_id: skill.id.clone(),
            score,
            matched_terms: matched,
            blocker,
        });
    }
    if candidates.is_empty() {
        return Err(RoutingError::NoSkillMatched);
    }
    candidates.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.skill_id.cmp(&b.skill_id))
    });
    Ok(RouteDecision {
        query_tokens,
        candidates,
    })
}

/// Discovery filter (A01): skills serving a workstream and/or
/// runnable under a capability ceiling, in id order.
pub fn discover<'a>(
    catalog: &'a [SkillDescriptor],
    workstream: Option<&str>,
    max_capability: SkillCapability,
) -> Vec<&'a SkillDescriptor> {
    let mut found: Vec<&SkillDescriptor> = catalog
        .iter()
        .filter(|s| s.required_capability <= max_capability)
        .filter(|s| match workstream {
            Some(tag) => s.workstreams.iter().any(|w| w.eq_ignore_ascii_case(tag)),
            None => true,
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// Installable skill package manifest (A20, D02/D08 shape).
/// `checksum_sha256` is the hex digest of the package payload;
/// `signature` presence is required but cryptographic
/// verification is out of scope for this pure layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillPackageManifest {
    pub schema_version: u32,
    pub id: String,
    pub version: SkillVersion,
    pub license_spdx: String,
    pub checksum_sha256: String,
    pub signature: Option<String>,
    pub entrypoint: String,
    pub required_capability: SkillCapability,
}

/// Licenses allowed for installable skills by default (D14
/// security/trust boundary, A17 license awareness overlap).
pub const ALLOWED_SKILL_LICENSES: [&str; 6] = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "CC0-1.0",
];

/// Validate a package manifest before install (D09). Rejects
/// unknown schema versions, malformed checksums, disallowed
/// licenses, unsigned packages, and entrypoints that escape the
/// package directory.
pub fn validate_package(manifest: &SkillPackageManifest) -> Result<(), RoutingError> {
    if manifest.schema_version != AGENT_SKILL_SCHEMA_VERSION {
        return Err(RoutingError::InvalidManifest);
    }
    validate_skill_id(&manifest.id)?;
    if !ALLOWED_SKILL_LICENSES.contains(&manifest.license_spdx.as_str()) {
        return Err(RoutingError::LicenseNotAllowed);
    }
    let checksum = &manifest.checksum_sha256;
    if checksum.len() != 64 || !checksum.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(RoutingError::ChecksumMalformed);
    }
    match &manifest.signature {
        Some(sig) if !sig.trim().is_empty() => {}
        _ => return Err(RoutingError::UnsignedPackage),
    }
    let entry = manifest.entrypoint.trim();
    if entry.is_empty()
        || entry.starts_with('/')
        || entry.starts_with('\\')
        || entry.split(['/', '\\']).any(|part| part == "..")
    {
        return Err(RoutingError::InvalidManifest);
    }
    Ok(())
}

/// Built-in catalog for the studio's own agent workflows.
/// Used by routing fixtures and as the A01 template/preset
/// starting point (D28).
pub fn builtin_catalog() -> Vec<SkillDescriptor> {
    let v = SkillVersion {
        major: 1,
        minor: 0,
        patch: 0,
    };
    let mk = |id: &str,
              title: &str,
              keywords: &[&str],
              cap: SkillCapability,
              risk: SkillRisk,
              ws: &[&str]| SkillDescriptor {
        id: id.to_string(),
        version: v,
        title: title.to_string(),
        keywords: keywords.iter().map(|k| k.to_string()).collect(),
        required_capability: cap,
        risk,
        workstreams: ws.iter().map(|w| w.to_string()).collect(),
    };
    vec![
        mk(
            "scene-director",
            "Scene direction and layout",
            &["scene", "camera", "layout", "blocking", "shot"],
            SkillCapability::Write,
            SkillRisk::ReversibleEdit,
            &["A02", "A03", "A07"],
        ),
        mk(
            "rig-animator",
            "Rigging and animation",
            &["rig", "bone", "animation", "keyframe", "pose", "walk cycle"],
            SkillCapability::Write,
            SkillRisk::ReversibleEdit,
            &["A08"],
        ),
        mk(
            "script-author",
            "RMScript generation and repair",
            &["rmscript", "script", "compile", "debug"],
            SkillCapability::Write,
            SkillRisk::ReversibleEdit,
            &["A04", "A05"],
        ),
        mk(
            "preview-critic",
            "Preview critique and QA",
            &["preview", "critique", "review", "qa", "regression"],
            SkillCapability::Read,
            SkillRisk::ReadOnly,
            &["A09", "A16"],
        ),
        mk(
            "render-producer",
            "Render and delivery",
            &["render", "export", "mp4", "delivery", "publish"],
            SkillCapability::Export,
            SkillRisk::Publish,
            &["A18"],
        ),
        mk(
            "asset-scout",
            "Asset research and licensing",
            &["asset", "license", "texture", "model", "provenance"],
            SkillCapability::Read,
            SkillRisk::External,
            &["A17"],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parse_and_satisfies() {
        assert_eq!(
            SkillVersion::parse("1.2.3"),
            Some(SkillVersion {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
        assert_eq!(SkillVersion::parse("01.2.3"), None);
        assert_eq!(SkillVersion::parse("1.2"), None);
        assert_eq!(SkillVersion::parse("1.2.3-beta"), None);
        assert_eq!(SkillVersion::parse(""), None);
        let v = SkillVersion::parse("1.4.0").unwrap();
        assert!(v.satisfies(SkillVersion::parse("1.2.0").unwrap()));
        assert!(!v.satisfies(SkillVersion::parse("2.0.0").unwrap()));
        let pre = SkillVersion::parse("0.3.1").unwrap();
        assert!(!pre.satisfies(SkillVersion::parse("0.2.0").unwrap()));
        assert!(pre.satisfies(SkillVersion::parse("0.3.0").unwrap()));
    }

    #[test]
    fn skill_id_rules() {
        assert!(validate_skill_id("scene-director").is_ok());
        assert!(validate_skill_id("ab").is_err());
        assert!(validate_skill_id("-scene").is_err());
        assert!(validate_skill_id("scene--director").is_err());
        assert!(validate_skill_id("Scene_Director").is_err());
        assert!(validate_skill_id(&"a".repeat(65)).is_err());
    }

    #[test]
    fn tokenize_keeps_bangla() {
        let tokens = tokenize("Render the scene, please! 16:9");
        assert_eq!(tokens, vec!["render", "the", "scene", "please", "16", "9"]);
        // Bangla letters tokenize instead of vanishing (exact
        // segmentation of combining marks is not asserted).
        assert!(!tokenize("দৃশ্য").is_empty());
    }

    #[test]
    fn routing_picks_best_and_explains() {
        let catalog = builtin_catalog();
        let decision = route(
            "fix the walk cycle pose on this rig",
            &catalog,
            SkillCapability::Write,
        )
        .unwrap();
        let selected = decision.selected().unwrap();
        assert_eq!(selected.skill_id, "rig-animator");
        assert!(selected.matched_terms.contains(&"walk cycle".to_string()));
        assert!(selected.score >= 5);
    }

    #[test]
    fn routing_blocks_ungranted_capability_but_shows_it() {
        let catalog = builtin_catalog();
        let decision = route("render and export mp4", &catalog, SkillCapability::Read).unwrap();
        assert!(decision.selected().is_none());
        assert_eq!(
            decision.candidates[0].blocker,
            Some(RoutingError::CapabilityNotGranted)
        );
    }

    #[test]
    fn routing_is_catalog_order_independent() {
        let mut catalog = builtin_catalog();
        let a = route("scene camera shot", &catalog, SkillCapability::Export).unwrap();
        catalog.reverse();
        let b = route("scene camera shot", &catalog, SkillCapability::Export).unwrap();
        assert_eq!(a.candidates, b.candidates);
    }

    #[test]
    fn routing_no_match_and_bad_catalog() {
        let catalog = builtin_catalog();
        assert_eq!(
            route("quantum spreadsheet", &catalog, SkillCapability::Export),
            Err(RoutingError::NoSkillMatched)
        );
        assert_eq!(
            route("scene", &[], SkillCapability::Export),
            Err(RoutingError::EmptyCatalog)
        );
        let mut dup = builtin_catalog();
        dup.push(dup[0].clone());
        assert_eq!(validate_catalog(&dup), Err(RoutingError::DuplicateSkillId));
    }

    #[test]
    fn discover_filters() {
        let catalog = builtin_catalog();
        let read_only = discover(&catalog, None, SkillCapability::Read);
        assert_eq!(read_only.len(), 2);
        let a09 = discover(&catalog, Some("a09"), SkillCapability::Export);
        assert_eq!(a09.len(), 1);
        assert_eq!(a09[0].id, "preview-critic");
    }

    fn good_manifest() -> SkillPackageManifest {
        SkillPackageManifest {
            schema_version: AGENT_SKILL_SCHEMA_VERSION,
            id: "scene-director".to_string(),
            version: SkillVersion {
                major: 1,
                minor: 0,
                patch: 0,
            },
            license_spdx: "MIT".to_string(),
            checksum_sha256: "a".repeat(64),
            signature: Some("sig".to_string()),
            entrypoint: "skills/scene.md".to_string(),
            required_capability: SkillCapability::Write,
        }
    }

    #[test]
    fn package_validation() {
        assert!(validate_package(&good_manifest()).is_ok());
        let mut m = good_manifest();
        m.license_spdx = "GPL-3.0-only".to_string();
        assert_eq!(validate_package(&m), Err(RoutingError::LicenseNotAllowed));
        let mut m = good_manifest();
        m.checksum_sha256 = "xyz".to_string();
        assert_eq!(validate_package(&m), Err(RoutingError::ChecksumMalformed));
        let mut m = good_manifest();
        m.signature = None;
        assert_eq!(validate_package(&m), Err(RoutingError::UnsignedPackage));
        let mut m = good_manifest();
        m.entrypoint = "../escape.md".to_string();
        assert_eq!(validate_package(&m), Err(RoutingError::InvalidManifest));
        let mut m = good_manifest();
        m.schema_version = 99;
        assert_eq!(validate_package(&m), Err(RoutingError::InvalidManifest));
    }
}
