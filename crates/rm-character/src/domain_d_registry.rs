//! Domain D (Rig/Anim/Sim, RM-5001..6000) registry: the
//! reachable central surface over the write-all
//! remaining-cell pack (`write_d_*` in rm-character,
//! rm-animation and rm-core) wired in the fix phase. Audit
//! and counting decisions live in `docs/mega/fix-d-audit.md`;
//! this module only exposes the executed partition and each
//! workstream's low-resource fallback plan (D34) and
//! quality-tier settings (D35), so the wired code is
//! genuinely reachable from the crate API instead of
//! existing only inside tests. It invents no new surface:
//! no CLI verb, session command, MCP tool, web, distributed,
//! telemetry, DCC or release claim is made here, and no
//! fallback/tier plan is enforced in any runtime path yet.
//!
//! The registry lives in rm-character because it is the one
//! crate that already depends on both rm-core and
//! rm-animation; the Phase H D slice (`proof_cdef_cd` in
//! rm-render) cannot be reached from here without a cycle
//! and stays exposed through rm-render.

use serde::Serialize;

use crate::{
    write_d_d01_skeleton as d01, write_d_d02_skinning as d02, write_d_d03_control_rig as d03,
    write_d_d04_autorig as d04, write_d_d06_retarget as d06, write_d_d07_facial as d07,
};
use rm_animation::{
    write_d_d05_ik as d05, write_d_d08_viseme as d08, write_d_d09_locomotion as d09,
    write_d_d10_state as d10, write_d_d11_timeline as d11, write_d_d12_curves as d12,
    write_d_d13_procedural as d13, write_d_d14_crowd as d14, write_d_d19_compression as d19,
};
use rm_core::{
    write_d_d15_rigid as d15, write_d_d16_cloth as d16, write_d_d17_particles as d17,
    write_d_d18_sim_cache as d18, write_d_d20_validation as d20,
};

/// One registry row per D workstream: identity, the exact
/// remaining-cell dimensions the write-all pack wrote, its
/// executed low-resource fallback plan at 100 units against
/// a 25-unit budget, and its quality-tier settings.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DomainDRow {
    pub workstream: &'static str,
    /// First RM id of the workstream (dimension Dxx = base+xx-1).
    pub base: u32,
    /// Dimensions written by the write-all pack, ascending.
    pub remaining_dimensions: &'static [u32],
    /// D34 fallback scale at 100 units / 25-unit budget.
    pub fallback_scale: f64,
    /// D34 named losses, authored per workstream.
    pub fallback_losses: Vec<String>,
    /// D35 tier parameter name, authored per workstream.
    pub tier_param: &'static str,
    /// D35 (tier name, value, budget multiplier) in
    /// preview/review/final/archival order.
    pub quality_tiers: Vec<(&'static str, &'static str, u32)>,
}

/// The exact Domain D partition of the 1,000 RM-5001..6000
/// cells: prior-counted 301 + write-all written 699 (of
/// which D50 x20 is blocked-human). The Phase H D slice
/// claimed 32 cells (D15 x11, D20 x10, D27 x11 for the 11
/// render-side workstreams); every one of those RM ids is
/// inside the 699 written cells, so it adds no cell to the
/// partition and is never double-counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DomainDPartition {
    pub prior_counted: usize,
    pub write_written: usize,
    pub blocked_human: usize,
    /// Phase H D-slice claimed cells, all inside
    /// `write_written` (deduplicated, not additive).
    pub phase_h_claimed_inside_written: usize,
    pub total: usize,
}

macro_rules! row {
    ($m:ident) => {{
        let plan = $m::low_resource_plan(100, 25);
        DomainDRow {
            workstream: $m::WORKSTREAM,
            base: $m::CELL_BASE,
            remaining_dimensions: $m::REMAINING_DIMENSIONS,
            fallback_scale: plan.scale,
            fallback_losses: plan.losses,
            tier_param: $m::QUALITY_TIERS[0].param,
            quality_tiers: $m::QUALITY_TIERS
                .iter()
                .map(|tier| (tier.name, tier.value, tier.budget_multiplier))
                .collect(),
        }
    }};
}

/// Run the per-workstream D34/D35 surfaces and return one
/// row per workstream, D01..D20 in order.
pub fn domain_d_rows() -> Vec<DomainDRow> {
    vec![
        row!(d01),
        row!(d02),
        row!(d03),
        row!(d04),
        row!(d05),
        row!(d06),
        row!(d07),
        row!(d08),
        row!(d09),
        row!(d10),
        row!(d11),
        row!(d12),
        row!(d13),
        row!(d14),
        row!(d15),
        row!(d16),
        row!(d17),
        row!(d18),
        row!(d19),
        row!(d20),
    ]
}

pub fn domain_d_partition() -> DomainDPartition {
    let written: usize = domain_d_rows()
        .iter()
        .map(|row| row.remaining_dimensions.len())
        .sum();
    DomainDPartition {
        prior_counted: 1000 - written,
        write_written: written,
        blocked_human: 20,
        phase_h_claimed_inside_written: 32,
        total: 1000,
    }
}

/// Validate the partition and the D34/D35 plan invariants
/// the audit counts on: 20 workstreams, bases stepping by
/// 50 from RM-5001, remaining dimensions unique and in
/// 1..=50 with D50 blocked-human in every row, 699 written
/// cells in total, non-empty per-workstream fallback losses
/// distinct across workstreams with scale 0.25 at the
/// sampled budget, and four quality tiers in
/// preview/review/final/archival order with
/// non-decreasing budget multipliers (archival above
/// preview) and a tier parameter
/// distinct across workstreams. Empty return = valid.
pub fn validate_domain_d() -> Vec<String> {
    let rows = domain_d_rows();
    let mut problems = Vec::new();
    if rows.len() != 20 {
        problems.push(format!("rows {} != 20", rows.len()));
    }
    let mut written = 0usize;
    let mut loss_sets: Vec<String> = Vec::new();
    let mut tier_params: Vec<&str> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let expected_ws = format!("D{:02}", index + 1);
        if row.workstream != expected_ws {
            problems.push(format!(
                "row {index} is {}, not {expected_ws}",
                row.workstream
            ));
        }
        if row.base != 5001 + (index as u32) * 50 {
            problems.push(format!("{} base {} wrong", row.workstream, row.base));
        }
        let mut dims = row.remaining_dimensions.to_vec();
        dims.sort_unstable();
        dims.dedup();
        if dims.len() != row.remaining_dimensions.len()
            || dims.iter().any(|dim| !(1..=50).contains(dim))
        {
            problems.push(format!("{} remaining dimensions invalid", row.workstream));
        }
        if !dims.contains(&50) {
            problems.push(format!("{} missing blocked-human D50", row.workstream));
        }
        written += row.remaining_dimensions.len();
        if row.fallback_losses.is_empty()
            || row
                .fallback_losses
                .iter()
                .any(|loss| loss.trim().is_empty())
        {
            problems.push(format!("{} fallback losses empty", row.workstream));
        }
        if (row.fallback_scale - 0.25).abs() > 1e-9 {
            problems.push(format!(
                "{} fallback scale {} != 0.25",
                row.workstream, row.fallback_scale
            ));
        }
        loss_sets.push(row.fallback_losses.join("|"));
        tier_params.push(row.tier_param);
        let names: Vec<&str> = row.quality_tiers.iter().map(|(name, _, _)| *name).collect();
        if names != ["preview", "review", "final", "archival"] {
            problems.push(format!("{} tier names {names:?}", row.workstream));
        }
        if row
            .quality_tiers
            .windows(2)
            .any(|pair| pair[1].2 < pair[0].2)
            || row.quality_tiers.last().map(|tier| tier.2)
                <= row.quality_tiers.first().map(|tier| tier.2)
        {
            problems.push(format!("{} tier multipliers not monotonic", row.workstream));
        }
        if row
            .quality_tiers
            .iter()
            .any(|(_, value, _)| value.trim().is_empty())
        {
            problems.push(format!("{} tier value empty", row.workstream));
        }
    }
    if written != 699 {
        problems.push(format!("written cells {written} != 699"));
    }
    loss_sets.sort();
    loss_sets.dedup();
    if loss_sets.len() != 20 {
        problems.push("fallback loss sets are not distinct per workstream".to_string());
    }
    tier_params.sort_unstable();
    tier_params.dedup();
    if tier_params.len() != 20 {
        problems.push("tier params are not distinct per workstream".to_string());
    }
    problems.sort();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_and_plans_validate() {
        assert_eq!(validate_domain_d(), Vec::<String>::new());
        let partition = domain_d_partition();
        assert_eq!(partition.prior_counted, 301);
        assert_eq!(partition.write_written, 699);
        assert_eq!(partition.blocked_human, 20);
        assert_eq!(partition.phase_h_claimed_inside_written, 32);
        assert_eq!(partition.total, 1000);
    }

    #[test]
    fn d34_d35_remaining_counts_match_audit() {
        let rows = domain_d_rows();
        let d34: Vec<&str> = rows
            .iter()
            .filter(|row| row.remaining_dimensions.contains(&34))
            .map(|row| row.workstream)
            .collect();
        let d35: Vec<&str> = rows
            .iter()
            .filter(|row| row.remaining_dimensions.contains(&35))
            .map(|row| row.workstream)
            .collect();
        // D14 D34 and D14/D16 D35 were prior-counted, so the
        // write-all pack did not rewrite those cells.
        assert_eq!(d34.len(), 19);
        assert!(!d34.contains(&"D14"));
        assert_eq!(d35.len(), 18);
        assert!(!d35.contains(&"D14") && !d35.contains(&"D16"));
        for row in &rows {
            assert_eq!(row.quality_tiers.len(), 4, "{}", row.workstream);
            assert!(!row.fallback_losses.is_empty(), "{}", row.workstream);
        }
    }
}
