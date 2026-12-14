//! Domain F fix-phase registry (Web/XR RM-7001..8000).
//! Enforces the true partition in CI; invents no surface.
//! See `docs/mega/fix-f-audit.md` for the adjudication.
//!
//! Prior counted in full for F before the fix phase: 12 dims
//! (D01/D26 Phase E, D03/D09/D10/D11/D21 Phase F,
//! D06/D17/D30/D24/D34 Phase G). w-f wrote the other 38 dims
//! x20 = 760 cells, which already contain the h-cdef F slice
//! (D13/D15/D20/D36/D44 x20 = 100, a subset, not an addition)
//! and D16. D02 was counted 28/40 across E+F in Phase E; the
//! F share is 14, the catalog-only schemas being F03
//! FallbackReport, F04 ApiInventory, F06 WebEditorSession,
//! F15 InteractionEvent, F16 XrSessionDecision and F20
//! DeploymentManifest (names with no real code symbol outside
//! the evidence catalogs). Those 14 prior-counted D02 cells
//! sit inside the w-f 760 and are never recounted.
//!
//! Partition: prior-full 240 + w-f written 760 = 1,000
//! distinct cells. Newly countable in the fix phase: the
//! h-cdef F slice after the Domain E SurfaceGate mount,
//! D13/D15/D44 x20 = 60; D20/D36 zero per Domain E precedent.

use crate::write_f_cells::{cell_id, COUNTED_DIMS, REMAINING_DIMS, WORKSTREAMS};
use std::collections::BTreeSet;

/// h-cdef dimensions claimed for F, all inside w-f's 38.
pub const H_CDEF_F: &[&str] = &["D13", "D15", "D20", "D36", "D44"];

/// h-cdef F dimensions counted after the live SurfaceGate
/// mount (Domain E); D20/D36 adjudicated zero.
pub const NEWLY_COUNTED_F: &[&str] = &["D13", "D15", "D44"];

/// D02 workstreams whose schema name was catalog-only in
/// Phase E (not counted then; w-f logic alone does not make
/// the catalog name a shipped schema type).
pub const D02_CATALOG_ONLY_F: &[&str] = &["F03", "F04", "F06", "F15", "F16", "F20"];

/// Exact newly countable RM cells (D13/D15/D44 x F01..F20).
pub fn newly_counted_cells() -> Vec<u32> {
    let mut cells = Vec::new();
    for entry in WORKSTREAMS {
        for dim in NEWLY_COUNTED_F {
            if let Some(cell) = cell_id(entry.id, dim) {
                cells.push(cell);
            }
        }
    }
    cells.sort_unstable();
    cells
}

/// Audit the partition: 12 prior-full + 38 written dims are
/// disjoint and cover D01..D50; h-cdef F is a subset of the
/// written set; all 1,000 cells are distinct and in range;
/// the D02 prior-counted share inside the written set is 14.
pub fn audit_domain_f_partition() -> Vec<String> {
    let mut issues = Vec::new();
    let mut dims: BTreeSet<&str> = BTreeSet::new();
    for dim in COUNTED_DIMS.iter().chain(REMAINING_DIMS.iter()) {
        if !dims.insert(dim) {
            issues.push(format!("{dim} in both prior-full and written sets"));
        }
    }
    if dims.len() != 50 {
        issues.push(format!("dims {} != 50", dims.len()));
    }
    for dim in H_CDEF_F {
        if !REMAINING_DIMS.contains(dim) {
            issues.push(format!("h-cdef {dim} not inside w-f written set"));
        }
        if COUNTED_DIMS.contains(dim) {
            issues.push(format!("h-cdef {dim} already prior-counted"));
        }
    }
    for dim in NEWLY_COUNTED_F {
        if !H_CDEF_F.contains(dim) {
            issues.push(format!("newly counted {dim} not an h-cdef claim"));
        }
    }
    // D30/D34 are prior-counted (Phase G): never recount.
    for dim in ["D30", "D34"] {
        if !COUNTED_DIMS.contains(&dim) || REMAINING_DIMS.contains(&dim) {
            issues.push(format!("{dim} must stay prior-counted only"));
        }
    }
    let mut cells: BTreeSet<u32> = BTreeSet::new();
    for entry in WORKSTREAMS {
        for dim in COUNTED_DIMS.iter().chain(REMAINING_DIMS.iter()) {
            match cell_id(entry.id, dim) {
                Some(cell) if (7001..=8000).contains(&cell) => {
                    cells.insert(cell);
                }
                _ => issues.push(format!("bad cell {} {dim}", entry.id)),
            }
        }
    }
    if cells.len() != 1000 {
        issues.push(format!("cells {} != 1000", cells.len()));
    }
    if WORKSTREAMS.len() - D02_CATALOG_ONLY_F.len() != 14 {
        issues.push("prior-counted D02 share inside w-f != 14".to_string());
    }
    let newly = newly_counted_cells();
    if newly.len() != 60 || newly.iter().collect::<BTreeSet<_>>().len() != 60 {
        issues.push(format!("newly countable {} != 60 unique", newly.len()));
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_is_exact() {
        assert_eq!(COUNTED_DIMS.len(), 12);
        assert_eq!(REMAINING_DIMS.len(), 38);
        assert!(
            audit_domain_f_partition().is_empty(),
            "{:?}",
            audit_domain_f_partition()
        );
    }

    #[test]
    fn newly_counted_cells_are_d13_d15_d44_only() {
        let cells = newly_counted_cells();
        assert_eq!(cells.len(), 60);
        assert_eq!(cells.first(), Some(&7013));
        assert_eq!(cells.last(), Some(&7994));
        // D20/D36 cells are never in the counted set.
        for entry in WORKSTREAMS {
            for dim in ["D20", "D36"] {
                let cell = cell_id(entry.id, dim).expect("cell");
                assert!(!cells.contains(&cell), "{cell} must stay zero");
            }
        }
    }
}
