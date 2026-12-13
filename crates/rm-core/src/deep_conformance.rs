//! Phase D deepening — conformance dispatcher: runs the
//! canonical input of the dimension engine for any
//! (workstream, dimension) pair and returns its verdict.
//! This is the per-cell evidence mechanism for the claimed
//! list in `docs/mega/d-deep-cells.md`: every deep-claimed
//! cell's engine passes here, and no prior-claimed or
//! excluded cell is in the claimed set (see `deep_catalog`).

use crate::deep_catalog::{
    canonical_record, deep_claimed, verdict, DeepVerdict, Workstream, TARGET_DIMENSIONS,
};
use crate::deep_extend::{
    canonical_asset, canonical_compat, canonical_deprecation, canonical_interop, canonical_plugin,
    canonical_privacy, check_asset, check_compat, check_deprecation, check_interop, check_plugin,
    check_privacy,
};
use crate::deep_harden::{
    canonical_approval, canonical_backup, canonical_cache, canonical_concurrency, canonical_cost,
    canonical_distributed, canonical_fallback, canonical_native, canonical_telemetry,
    canonical_tiers, check_approval, check_backup, check_cache, check_concurrency, check_cost,
    check_distributed, check_fallback, check_native, check_quality_tiers, check_telemetry,
};
use crate::deep_runtime::{
    canonical_a11y, canonical_audit, canonical_capability, canonical_collab, canonical_determinism,
    canonical_memory, canonical_migration, canonical_perf, canonical_spans, canonical_undo,
    check_a11y, check_audit, check_capability, check_collab, check_determinism, check_memory,
    check_migration, check_observability, check_perf, check_undo,
};
use crate::deep_schema::{
    canonical_errors, canonical_graph, canonical_outcome, canonical_schema, check_error_taxonomy,
    check_identity, check_outcome, check_preflight, check_schema,
};

/// Run the canonical conformance input for one cell.
/// Non-target dimensions return a failing verdict naming the
/// reason instead of panicking.
pub fn conformance_verdict(ws: &Workstream, dimension: u8) -> DeepVerdict {
    match dimension {
        1 => check_outcome(ws, &canonical_outcome(ws)),
        2 => check_schema(ws, &canonical_schema(ws)),
        3 => check_identity(ws, &canonical_graph(ws)),
        9 => check_preflight(ws, &canonical_schema(ws), &canonical_record(ws)),
        10 => check_error_taxonomy(ws, &canonical_errors(ws)),
        11 => check_determinism(ws, &canonical_determinism(ws)),
        12 => check_perf(ws, &canonical_perf(ws)),
        13 => check_memory(ws, &canonical_memory(ws)),
        14 => check_capability(ws, &canonical_capability(ws)),
        15 => check_audit(ws, &canonical_audit(ws)),
        16 => check_observability(ws, &canonical_spans(ws)),
        17 => check_a11y(ws, &canonical_a11y(ws)),
        18 => check_undo(ws, &canonical_undo(ws)),
        19 => {
            let (base, ours, theirs) = canonical_collab(ws);
            check_collab(ws, &base, &ours, &theirs)
        }
        20 => check_migration(ws, &canonical_migration(ws)),
        31 => check_native(ws, &canonical_native(ws)),
        32 => check_distributed(ws, &canonical_distributed(ws)),
        33 => {
            let (spec, cache) = canonical_cache(ws);
            check_cache(ws, &spec, &cache)
        }
        34 => check_fallback(ws, &canonical_fallback(ws)),
        35 => check_quality_tiers(ws, &canonical_tiers(ws)),
        36 => check_telemetry(ws, &canonical_telemetry(ws)),
        37 => check_cost(ws, &canonical_cost(ws)),
        38 => check_approval(ws, &canonical_approval(ws)),
        39 => check_backup(ws, &canonical_backup(ws)),
        40 => check_concurrency(ws, &canonical_concurrency(ws)),
        41 => check_plugin(ws, &canonical_plugin(ws)),
        42 => check_interop(ws, &canonical_interop(ws)),
        43 => check_asset(ws, &canonical_asset(ws)),
        44 => check_privacy(ws, &canonical_privacy(ws)),
        45 => check_compat(ws, &canonical_compat(ws)),
        46 => check_deprecation(ws, &canonical_deprecation(ws)),
        _ => verdict(
            ws,
            dimension,
            vec!["not_a_deep_target_dimension".to_string()],
        ),
    }
}

/// True iff the cell is deep-claimed and its engine passes
/// canonical conformance. The integrator's ledger promotion
/// must additionally require wiring + CI green.
pub fn cell_evidenced(ws: &Workstream, dimension: u8) -> bool {
    deep_claimed(ws, dimension) && conformance_verdict(ws, dimension).ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_catalog::{deep_claimed_cells, WORKSTREAMS};

    #[test]
    fn every_deep_claimed_cell_passes_conformance() {
        let cells = deep_claimed_cells();
        assert_eq!(cells.len(), 4085);
        for (ws, dim) in cells {
            let v = conformance_verdict(ws, dim);
            assert!(
                v.ok,
                "{} x D{dim:02} RM-{}: {:?}",
                ws.code(),
                v.cell,
                v.issues
            );
            assert_eq!(v.cell, ws.cell(dim));
            assert!(cell_evidenced(ws, dim));
        }
    }

    #[test]
    fn engines_pass_even_where_prior_claimed() {
        // Engines are generic; prior-claimed cells simply are
        // not re-claimed. Conformance still passes for them,
        // which keeps the exclusion purely a counting rule.
        for ws in WORKSTREAMS.iter() {
            for dim in TARGET_DIMENSIONS {
                assert!(conformance_verdict(ws, dim).ok, "{} x D{dim:02}", ws.code());
            }
        }
        assert!(!conformance_verdict(&WORKSTREAMS[0], 4).ok);
        assert!(!cell_evidenced(&WORKSTREAMS[0], 4));
    }
}
