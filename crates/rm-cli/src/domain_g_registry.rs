//! Domain G fix-phase registry (Production/Cloud
//! RM-8001..9000). Enforces the true partition in CI and
//! executes the counted plan artifacts for all 20
//! workstreams; invents no surface. See
//! `docs/mega/fix-g-audit.md` for the adjudication.
//!
//! Partition: prior counted 193 (Phase B: pipeline 119 +
//! production 74, the `claimed` dims in the two write_g
//! catalogs) + w-g written 807 (rm-distributed 531 +
//! rm-encoding 276) = 1,000 distinct cells. The h-gh
//! bind4 G slice (22 cells) sits inside prior-claimed or
//! w-g-written cells — a subset to adjudicate, not an
//! addition; per Phase F/G precedent its live adoption
//! counts as execution instances, not dimension cells.
//! Plan 2 WS16/WS17 whole items are separate from the
//! 1,000 (Phase G counted 17 WS16-20 items likewise).
//!
//! Newly countable G cells: D01 x20 (distinct authored
//! outcome/non-goal/user per workstream, the dimension's
//! exact proof text; Phase E D01 precedent) + D34 x19
//! (distinct authored named loss per workstream with a
//! scale plan; Domain C/D D34 precedent; G07 D34 was
//! prior-counted). D35 counts zero: tiers are arithmetic
//! over one budget constant with duplicated budgets, not
//! distinct authored per-workstream plans (Domain F
//! precedent).

use std::collections::BTreeSet;

use rm_distributed::write_g_catalog as dist_catalog;
use rm_distributed::write_g_harden as dist_harden;
use rm_distributed::write_g_surfaces as dist_surfaces;
use rm_distributed::write_g_ws16::{WS16_COUNTED_PRIOR, WS16_ITEMS};
use rm_distributed::write_g_ws17::WS17_ITEMS;
use rm_encoding::write_g_catalog as enc_catalog;
use rm_encoding::write_g_harden as enc_harden;
use rm_encoding::write_g_surfaces as enc_surfaces;

/// h-gh bind4 G-slice cell evidences (docs/mega/
/// h-gh-cells.md), H cells excluded for Domain H.
pub const BIND4_G_CELLS: &[u32] = &[
    8260, 8266, 8268, 8270, 8271, 8289, 8310, 8314, 8316, 8321, 8329, 8368, 8371, 8389, 8668, 8671,
    8689, 8721, 8910, 8916, 8921, 8929,
];

/// WS16 whole items newly countable after bind4 live
/// adoption + host-check exercise (row-by-row in the
/// audit). RM-1753/RM-1765 stay partial; WS17 counts 0.
pub const WS16_NEWLY_COUNTED: &[u32] = &[1751, 1756, 1774, 1800];

/// Exact newly countable G cells: D01 for all 20
/// workstreams + D34 where not prior-counted (all but
/// G07/RM-8334).
pub fn newly_counted_cells() -> Vec<u32> {
    let mut cells = Vec::new();
    for p in dist_catalog::PROFILES {
        cells.push(dist_catalog::cell_id(p, 1));
        if !dist_catalog::is_claimed(p, 34) {
            cells.push(dist_catalog::cell_id(p, 34));
        }
    }
    for p in enc_catalog::PROFILES {
        cells.push(enc_catalog::cell_id(p, 1));
        if !enc_catalog::is_claimed(p, 34) {
            cells.push(enc_catalog::cell_id(p, 34));
        }
    }
    cells.sort_unstable();
    cells
}

/// Audit the partition and execute the counted artifacts:
/// both catalogs validate, claimed+remaining are disjoint
/// and cover 1,000 cells, bind4 G cells are a subset of
/// the 1,000, D01 outcome specs and D34 low-resource
/// plans execute for all 20 workstreams with distinct
/// outcomes/losses, and the WS16/WS17 item lists are
/// disjoint from prior-counted items.
pub fn audit_domain_g_partition() -> Vec<String> {
    let mut issues = Vec::new();
    if dist_catalog::validate_catalog() != Ok(531) {
        issues.push("rm-distributed write_g catalog != 531 remaining".to_string());
    }
    if enc_catalog::validate_catalog() != Ok(276) {
        issues.push("rm-encoding write_g catalog != 276 remaining".to_string());
    }
    let mut all: BTreeSet<u32> = BTreeSet::new();
    let mut claimed = 0usize;
    for p in dist_catalog::PROFILES {
        claimed += p.claimed.len();
        for dim in 1..=50u8 {
            all.insert(dist_catalog::cell_id(p, dim));
        }
    }
    for p in enc_catalog::PROFILES {
        claimed += p.claimed.len();
        for dim in 1..=50u8 {
            all.insert(enc_catalog::cell_id(p, dim));
        }
    }
    if claimed != 193 {
        issues.push(format!("prior claimed {claimed} != 193"));
    }
    if all.len() != 1000 || all.iter().any(|id| !(8001..=9000).contains(id)) {
        issues.push(format!("partition cells {} != 1000 in range", all.len()));
    }
    for cell in BIND4_G_CELLS {
        if !all.contains(cell) {
            issues.push(format!("bind4 cell RM-{cell} outside partition"));
        }
    }
    // D01 + D34 execution over all 20 workstreams.
    let mut outcomes: BTreeSet<&str> = BTreeSet::new();
    let mut losses: BTreeSet<&str> = BTreeSet::new();
    for p in dist_catalog::PROFILES {
        match dist_surfaces::outcome_spec(p) {
            Ok(spec) => {
                outcomes.insert(spec.outcome);
            }
            Err(e) => issues.push(format!("{} D01: {}", p.code, e.code())),
        }
        let plan = dist_harden::low_resource_plan(p);
        losses.insert(plan.loss);
        if plan.scale_percent != 50 || plan.memory_mb == 0 || plan.budget_ms == 0 {
            issues.push(format!("{} D34 plan degenerate", p.code));
        }
    }
    for p in enc_catalog::PROFILES {
        match enc_surfaces::outcome_spec(p) {
            Ok(spec) => {
                outcomes.insert(spec.outcome);
            }
            Err(e) => issues.push(format!("{} D01: {}", p.code, e.code())),
        }
        let plan = enc_harden::low_resource_plan(p);
        losses.insert(plan.loss);
        if plan.scale_percent != 50 || plan.memory_mb == 0 || plan.budget_ms == 0 {
            issues.push(format!("{} D34 plan degenerate", p.code));
        }
    }
    if outcomes.len() != 20 {
        issues.push(format!("D01 outcomes {} != 20 distinct", outcomes.len()));
    }
    if losses.len() != 20 {
        issues.push(format!("D34 losses {} != 20 distinct", losses.len()));
    }
    let newly = newly_counted_cells();
    if newly.len() != 39 || newly.iter().collect::<BTreeSet<_>>().len() != 39 {
        issues.push(format!("newly countable {} != 39 unique", newly.len()));
    }
    // WS16/WS17 whole items: disjoint from prior counted.
    if WS16_ITEMS.len() != 46 || WS17_ITEMS.len() != 50 {
        issues.push("WS16/WS17 item list length drift".to_string());
    }
    for item in WS16_NEWLY_COUNTED {
        if WS16_COUNTED_PRIOR.contains(item) {
            issues.push(format!("RM-{item} already counted in Phase G"));
        }
        if !WS16_ITEMS.iter().any(|entry| entry.id == *item) {
            issues.push(format!("RM-{item} not in WS16 written items"));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_is_exact() {
        assert_eq!(audit_domain_g_partition(), Vec::<String>::new());
        assert_eq!(newly_counted_cells().len(), 39);
        assert_eq!(BIND4_G_CELLS.len(), 22);
        assert_eq!(WS16_NEWLY_COUNTED.len(), 4);
    }
}
