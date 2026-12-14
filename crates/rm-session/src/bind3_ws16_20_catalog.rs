//! Phase G catalog: Plan 2 WS16–WS20 whole-item status
//! (RM-1751..RM-2000), item by item.
//!
//! Phases B–F counted Plan 3 dimension cells and
//! surface/execution instances, and every phase left
//! "Plan 2 WS16–20 whole items RM-1751..2000 (still
//! partial)" counted as zero. This catalog is the
//! whole-item closure push's accounting: every one of
//! the 250 items classified against the evidence in
//! main at `0503e37` (ledger 2,615/10,000), so the
//! integrator can promote what is genuinely done and
//! see exactly what blocks the rest.
//!
//! Status vocabulary, deliberately conservative:
//!
//! - `R` ready-candidate: the whole item text is met by
//!   wired, CI-tested code/docs already in main. Still
//!   **not closed** — promotion is the integrator's
//!   ledger edit after re-checking the evidence row in
//!   `docs/mega/g-gh-evidence.md`.
//! - `P` partial: real wired or model evidence exists,
//!   a named gap remains (host, transport, measurement,
//!   wiring, or prose).
//! - `M` model/docs: pure-logic model or written docs
//!   only; no host executes it.
//! - `B` blocked: needs a human decision, external
//!   service/hosting, signing keys, or real hardware
//!   (Vega 7 / real devices / screen reader).
//!
//! Counts at this classification: 17 ready-candidates,
//! 102 partial, 115 model/docs, 16 blocked. Zero items
//! are closed by this module and zero ledger movement
//! is claimed; the tests below pin the catalog's shape
//! (250 items, contiguous ranges, known status codes,
//! per-workstream tallies matching the evidence doc) so
//! the classification cannot silently drift from the
//! prose table the integrator adjudicates.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WholeItemStatus {
    ReadyCandidate,
    Partial,
    ModelDocs,
    Blocked,
}

impl WholeItemStatus {
    pub fn code(self) -> char {
        match self {
            Self::ReadyCandidate => 'R',
            Self::Partial => 'P',
            Self::ModelDocs => 'M',
            Self::Blocked => 'B',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ReadyCandidate => "ready-candidate",
            Self::Partial => "partial",
            Self::ModelDocs => "model/docs",
            Self::Blocked => "blocked",
        }
    }

    fn from_code(code: char) -> Option<Self> {
        match code {
            'R' => Some(Self::ReadyCandidate),
            'P' => Some(Self::Partial),
            'M' => Some(Self::ModelDocs),
            'B' => Some(Self::Blocked),
            _ => None,
        }
    }
}

/// One workstream's 50 statuses, in item order.
/// `base` is the first RM id; item `base + i` has
/// status `statuses[i]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkstreamCatalog {
    pub workstream: &'static str,
    pub title: &'static str,
    pub base: u32,
    pub statuses: &'static str,
    /// Cell map the evidence rows were judged from.
    pub cell_map: &'static str,
}

pub const WS16_20_CATALOG: &[WorkstreamCatalog] = &[
    WorkstreamCatalog {
        workstream: "WS16",
        title: "Pipeline, Distributed Rendering & Collaboration",
        base: 1751,
        statuses: "PPPRPPMMMMMPMRPPMMPPPMPPPMMPMPPPPMPMMMPMMRMPRMPMMP",
        cell_map: "docs/mega/pipeline-cells.md",
    },
    WorkstreamCatalog {
        workstream: "WS17",
        title: "Performance, GPU, Memory & Scale",
        base: 1801,
        statuses: "PPMMPPPPMMMPPMMPMPMMMMMBMMPPMMMPMMMPMMMMPMPBMBPMMB",
        cell_map: "docs/mega/perf-cells.md",
    },
    WorkstreamCatalog {
        workstream: "WS18",
        title: "Verification, Security & Governance",
        base: 1851,
        statuses: "PPPPMMRRPPPMPPPPPPRPBPMPPPMPMMMPMMRMPMPMMMMMRPPMMP",
        cell_map: "docs/mega/security-cells.md",
    },
    WorkstreamCatalog {
        workstream: "WS19",
        title: "Plugins, Extensions & Ecosystem",
        base: 1901,
        statuses: "PRRPPMBPPMPPPBMPMPMMMPPPMMMMPPMMBMMMBMPPMPPMMBMBMR",
        cell_map: "docs/mega/plugin-cells.md",
    },
    WorkstreamCatalog {
        workstream: "WS20",
        title: "Productization, Documentation & Community",
        base: 1951,
        statuses: "MPPPPRPPPPPPPPPPPMMMMMMMRMBBMMMBPRRMRMPMMMMBBMMMMM",
        cell_map: "docs/mega/product-cells.md",
    },
];

/// Status of one item, or `None` outside RM-1751..2000.
pub fn status_of(item: u32) -> Option<WholeItemStatus> {
    let entry = WS16_20_CATALOG
        .iter()
        .find(|entry| (entry.base..entry.base + 50).contains(&item))?;
    let code = entry.statuses.chars().nth((item - entry.base) as usize)?;
    WholeItemStatus::from_code(code)
}

/// Items with a given status, in id order. The
/// integrator's promotion list is
/// `items_with(ReadyCandidate)` — after re-checking
/// each evidence row, not on this catalog's say-so.
pub fn items_with(status: WholeItemStatus) -> Vec<u32> {
    let mut items = Vec::new();
    for entry in WS16_20_CATALOG {
        for (index, code) in entry.statuses.chars().enumerate() {
            if WholeItemStatus::from_code(code) == Some(status) {
                items.push(entry.base + index as u32);
            }
        }
    }
    items
}

/// Per-workstream tallies keyed by status code.
pub fn tallies() -> BTreeMap<&'static str, BTreeMap<char, usize>> {
    let mut all = BTreeMap::new();
    for entry in WS16_20_CATALOG {
        let mut counts: BTreeMap<char, usize> = BTreeMap::new();
        for code in entry.statuses.chars() {
            *counts.entry(code).or_insert(0) += 1;
        }
        all.insert(entry.workstream, counts);
    }
    all
}

/// Shape validation the integrator runs in CI: five
/// workstreams, 50 known codes each, contiguous
/// RM-1751..2000 coverage with no gaps or overlaps.
pub fn validate_catalog() -> Vec<String> {
    let mut problems = Vec::new();
    if WS16_20_CATALOG.len() != 5 {
        problems.push(format!(
            "catalog has {} workstreams, expected 5",
            WS16_20_CATALOG.len()
        ));
    }
    let mut expected_base = 1751u32;
    for entry in WS16_20_CATALOG {
        if entry.base != expected_base {
            problems.push(format!(
                "{} base {} != expected {expected_base}",
                entry.workstream, entry.base
            ));
        }
        expected_base += 50;
        if entry.statuses.chars().count() != 50 {
            problems.push(format!(
                "{} has {} statuses, expected 50",
                entry.workstream,
                entry.statuses.chars().count()
            ));
        }
        for code in entry.statuses.chars() {
            if WholeItemStatus::from_code(code).is_none() {
                problems.push(format!(
                    "{} has unknown status code '{code}'",
                    entry.workstream
                ));
            }
        }
    }
    if expected_base != 2001 {
        problems.push(format!("catalog ends at {expected_base}, expected 2001"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_250_items_contiguously() {
        assert!(validate_catalog().is_empty());
        for item in 1751..=2000 {
            assert!(status_of(item).is_some(), "RM-{item} missing");
        }
        assert!(status_of(1750).is_none());
        assert!(status_of(2001).is_none());
    }

    #[test]
    fn tallies_match_evidence_doc() {
        // Pinned against docs/mega/g-gh-evidence.md.
        // Changing a classification means changing both.
        let tallies = tallies();
        let expected: [(&str, usize, usize, usize, usize); 5] = [
            // (workstream, R, P, M, B)
            ("WS16", 4, 24, 22, 0),
            ("WS17", 0, 17, 29, 4),
            ("WS18", 5, 25, 19, 1),
            ("WS19", 3, 19, 22, 6),
            ("WS20", 5, 17, 23, 5),
        ];
        for (workstream, r, p, m, b) in expected {
            let counts = &tallies[workstream];
            assert_eq!(counts.get(&'R').copied().unwrap_or(0), r, "{workstream} R");
            assert_eq!(counts.get(&'P').copied().unwrap_or(0), p, "{workstream} P");
            assert_eq!(counts.get(&'M').copied().unwrap_or(0), m, "{workstream} M");
            assert_eq!(counts.get(&'B').copied().unwrap_or(0), b, "{workstream} B");
        }
        assert_eq!(items_with(WholeItemStatus::ReadyCandidate).len(), 17);
        assert_eq!(items_with(WholeItemStatus::Partial).len(), 102);
        assert_eq!(items_with(WholeItemStatus::ModelDocs).len(), 115);
        assert_eq!(items_with(WholeItemStatus::Blocked).len(), 16);
    }

    #[test]
    fn ready_candidates_are_the_named_seventeen() {
        assert_eq!(
            items_with(WholeItemStatus::ReadyCandidate),
            vec![
                1754, 1764, 1792, 1795, // WS16 leases, cancel, review pkg, tests
                1857, 1858, 1869, 1885,
                1895, // WS18 rig/anim tests, audit, redact, disclosure
                1902, 1903, 1950, // WS19 manifest, capabilities, invariants
                1956, 1975, 1984, 1985,
                1987, // WS20 examples, changelog, CoC, disclosure, templates
            ]
        );
    }

    #[test]
    fn blocked_items_need_human_external_or_hardware() {
        // Every blocked item's blocker is named in the
        // evidence doc; this pins the list so a new
        // blocked item cannot appear without prose.
        assert_eq!(
            items_with(WholeItemStatus::Blocked),
            vec![
                1824, 1844, 1846, 1850, // mobile/device/Vega/baselines
                1871, // signing keys
                1907, 1914, 1933, 1937, 1946, 1948, // marketplace/Blender/governance
                1977, 1978, 1982, 1994, 1995, // distribution/signing/community/a11y/RTL
            ]
        );
    }
}
