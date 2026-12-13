//! Stable error taxonomy across domains (Phase A write-all).
//!
//! Roadmap: RM-1851 (stable error taxonomy for scene, script,
//! rig, render, web and production failures), RM-1900
//! (documented verification scope). Plan 3: every domain x
//! D10; H01 x D10 in this slice.
//!
//! The session crate already has a flat code registry
//! (`error_codes.rs`); this module is the cross-domain layer
//! above it: each code belongs to exactly one domain, carries
//! retryability and an owner, and codes are append-only —
//! renaming or reusing a code is a breaking change the
//! validation below rejects in-table.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorDomain {
    Scene,
    Script,
    Rig,
    Render,
    Web,
    Production,
    Security,
}

impl ErrorDomain {
    pub const ALL: [ErrorDomain; 7] = [
        ErrorDomain::Scene,
        ErrorDomain::Script,
        ErrorDomain::Rig,
        ErrorDomain::Render,
        ErrorDomain::Web,
        ErrorDomain::Production,
        ErrorDomain::Security,
    ];

    pub fn prefix(self) -> &'static str {
        match self {
            ErrorDomain::Scene => "scene",
            ErrorDomain::Script => "script",
            ErrorDomain::Rig => "rig",
            ErrorDomain::Render => "render",
            ErrorDomain::Web => "web",
            ErrorDomain::Production => "production",
            ErrorDomain::Security => "security",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Retryability {
    /// Same request may succeed unchanged (transient state).
    Retryable,
    /// Caller must change the request or the project.
    FixInput,
    /// Operator must change configuration/grants.
    FixConfig,
    /// Never retry automatically (approval, denial).
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaxonomyEntry {
    /// Stable code: `<domain>.<snake_case_name>`.
    pub code: &'static str,
    pub domain: ErrorDomain,
    pub retryability: Retryability,
    /// Owning subsystem, for routing bug reports.
    pub owner: &'static str,
    pub meaning: &'static str,
}

const fn entry(
    code: &'static str,
    domain: ErrorDomain,
    retryability: Retryability,
    owner: &'static str,
    meaning: &'static str,
) -> TaxonomyEntry {
    TaxonomyEntry {
        code,
        domain,
        retryability,
        owner,
        meaning,
    }
}

/// The taxonomy table. Append-only: add rows, never rename or
/// repurpose an existing code (RM-1851 stability promise).
pub const TAXONOMY: &[TaxonomyEntry] = &[
    entry(
        "scene.invalid_structure",
        ErrorDomain::Scene,
        Retryability::FixInput,
        "rm-core",
        "Scene graph structure is invalid (cycle, dangling parent, duplicate id).",
    ),
    entry(
        "scene.missing_asset",
        ErrorDomain::Scene,
        Retryability::FixInput,
        "rm-core",
        "A referenced asset is missing or hash-mismatched.",
    ),
    entry(
        "scene.unsupported_version",
        ErrorDomain::Scene,
        Retryability::FixConfig,
        "rm-core",
        "Project schema is newer than this build supports.",
    ),
    entry(
        "script.parse_error",
        ErrorDomain::Script,
        Retryability::FixInput,
        "rm-script",
        "RMScript source does not parse; span is in details.",
    ),
    entry(
        "script.runtime_error",
        ErrorDomain::Script,
        Retryability::FixInput,
        "rm-script",
        "RMScript failed at runtime (type, name, arity).",
    ),
    entry(
        "script.budget_exhausted",
        ErrorDomain::Script,
        Retryability::Never,
        "rm-script",
        "Script exceeded instruction/allocation/time budget.",
    ),
    entry(
        "rig.invalid_hierarchy",
        ErrorDomain::Rig,
        Retryability::FixInput,
        "rm-core",
        "Bone hierarchy or skin weights are invalid.",
    ),
    entry(
        "rig.ik_unreachable",
        ErrorDomain::Rig,
        Retryability::FixInput,
        "rm-core",
        "IK target cannot be reached within joint limits.",
    ),
    entry(
        "render.device_lost",
        ErrorDomain::Render,
        Retryability::Retryable,
        "rm-render",
        "GPU device lost; retry may land on a fresh device.",
    ),
    entry(
        "render.unsupported_combination",
        ErrorDomain::Render,
        Retryability::FixInput,
        "rm-render",
        "Requested material/effect combination is unsupported.",
    ),
    entry(
        "render.budget_exceeded",
        ErrorDomain::Render,
        Retryability::FixConfig,
        "rm-render",
        "Frame working set exceeds the memory budget.",
    ),
    entry(
        "web.load_failed",
        ErrorDomain::Web,
        Retryability::Retryable,
        "rm-web",
        "Web runtime failed to load project or assets.",
    ),
    entry(
        "web.tier_unavailable",
        ErrorDomain::Web,
        Retryability::FixConfig,
        "rm-web",
        "Requested WebGPU/WebGL2 tier is unavailable; fallback named in details.",
    ),
    entry(
        "production.encode_failed",
        ErrorDomain::Production,
        Retryability::Retryable,
        "rm-encoding",
        "Encoder failed; partial output is discarded.",
    ),
    entry(
        "production.qa_failed",
        ErrorDomain::Production,
        Retryability::FixInput,
        "rm-encoding",
        "Output verification (loudness, captions, streams) failed.",
    ),
    entry(
        "security.capability_denied",
        ErrorDomain::Security,
        Retryability::Never,
        "rm-session",
        "The required capability was not granted.",
    ),
    entry(
        "security.approval_required",
        ErrorDomain::Security,
        Retryability::Never,
        "rm-session",
        "A human approval gate must pass first.",
    ),
    entry(
        "security.path_escape",
        ErrorDomain::Security,
        Retryability::Never,
        "rm-session",
        "Path escapes the workspace root or allowlist.",
    ),
    entry(
        "security.secret_detected",
        ErrorDomain::Security,
        Retryability::FixInput,
        "rm-session",
        "Secret-shaped content was found where it must not be stored.",
    ),
    entry(
        "security.rate_limited",
        ErrorDomain::Security,
        Retryability::Retryable,
        "rm-session",
        "Rate or request-size limit exceeded; retry-after in details.",
    ),
];

pub fn lookup(code: &str) -> Option<&'static TaxonomyEntry> {
    TAXONOMY.iter().find(|entry| entry.code == code)
}

pub fn by_domain(domain: ErrorDomain) -> Vec<&'static TaxonomyEntry> {
    TAXONOMY
        .iter()
        .filter(|entry| entry.domain == domain)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaxonomyProblem {
    DuplicateCode(&'static str),
    /// Code does not start with its domain prefix.
    PrefixMismatch(&'static str),
    /// Code is not `<prefix>.<snake_case>`.
    MalformedCode(&'static str),
    EmptyMeaning(&'static str),
    /// A roadmap domain with no codes at all.
    DomainUncovered(ErrorDomain),
}

/// Table self-check, run in tests (and, in the fix phase, CI):
/// the taxonomy cannot silently rot.
pub fn validate_taxonomy(table: &[TaxonomyEntry]) -> Vec<TaxonomyProblem> {
    let mut problems = Vec::new();
    for (index, entry) in table.iter().enumerate() {
        if table[..index].iter().any(|prior| prior.code == entry.code) {
            problems.push(TaxonomyProblem::DuplicateCode(entry.code));
        }
        let prefix = format!("{}.", entry.domain.prefix());
        if !entry.code.starts_with(&prefix) {
            problems.push(TaxonomyProblem::PrefixMismatch(entry.code));
        } else {
            let name = &entry.code[prefix.len()..];
            let snake = !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_' || byte.is_ascii_digit());
            if !snake {
                problems.push(TaxonomyProblem::MalformedCode(entry.code));
            }
        }
        if entry.meaning.trim().is_empty() {
            problems.push(TaxonomyProblem::EmptyMeaning(entry.code));
        }
    }
    for domain in ErrorDomain::ALL {
        if !table.iter().any(|entry| entry.domain == domain) {
            problems.push(TaxonomyProblem::DomainUncovered(domain));
        }
    }
    problems
}

/// Map a legacy flat session code onto the taxonomy where one
/// exists. `None` means "not yet classified" — an honest gap
/// the fix phase closes code by code, not a silent default.
pub fn classify_legacy(code: &str) -> Option<&'static str> {
    Some(match code {
        "capability_denied" => "security.capability_denied",
        "approval_required" => "security.approval_required",
        "export_failed" => "production.encode_failed",
        "asset_error" => "scene.missing_asset",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taxonomy_table_is_valid_and_covers_all_domains() {
        assert_eq!(validate_taxonomy(TAXONOMY), Vec::new());
        for domain in ErrorDomain::ALL {
            assert!(!by_domain(domain).is_empty(), "{domain:?} uncovered");
        }
    }

    #[test]
    fn lookup_and_legacy_mapping() {
        let entry = lookup("security.capability_denied").unwrap();
        assert_eq!(entry.retryability, Retryability::Never);
        assert_eq!(entry.owner, "rm-session");
        assert_eq!(
            classify_legacy("capability_denied"),
            Some("security.capability_denied")
        );
        assert_eq!(classify_legacy("some_unclassified_code"), None);
        assert!(lookup("security.nope").is_none());
    }

    #[test]
    fn validation_catches_rot() {
        let bad = [
            entry(
                "scene.ok",
                ErrorDomain::Scene,
                Retryability::FixInput,
                "x",
                "fine",
            ),
            entry(
                "scene.ok",
                ErrorDomain::Scene,
                Retryability::FixInput,
                "x",
                "dup",
            ),
            entry(
                "rig.wrong",
                ErrorDomain::Scene,
                Retryability::FixInput,
                "x",
                "prefix",
            ),
        ];
        let problems = validate_taxonomy(&bad);
        assert!(problems.contains(&TaxonomyProblem::DuplicateCode("scene.ok")));
        assert!(problems.contains(&TaxonomyProblem::PrefixMismatch("rig.wrong")));
        assert!(problems.contains(&TaxonomyProblem::DomainUncovered(ErrorDomain::Web)));
    }
}
