//! Domain C (3D/Render, RM-4001..5000) registry: the reachable
//! central surface over the write-all remaining-cell pack
//! (`rm_core::write_c_*`, `write_c_runtime`, `write_c_domain`)
//! and the Phase H C+D proof slice (`proof_cdef_cd`) wired in
//! the fix phase. Audit and counting decisions live in
//! `docs/mega/fix-c-audit.md`; this module only exposes the
//! executed partition, per-workstream fallback/quality plans
//! and producer provenance/tutorial reports, so the wired code
//! is genuinely reachable from the crate API instead of
//! existing only inside tests. It invents no new surface: no
//! CLI verb, session command, MCP tool, web, distributed,
//! telemetry, DCC or release claim is made here. The D slice
//! of `proof_cdef_cd` and the E+F enforcement slice merged
//! with it stay wired but uncounted pending their audits.

use serde::Serialize;

use crate::evidence3_cd_golden::produce_cd3_render_side_rows;
use crate::proof_cdef_cd::{
    audit_cdef_cd, producer_provenance, run_cd_tutorial, verify_producer_provenance,
};
use crate::write_c_runtime::{
    write_c_fallback, write_c_quality_monotonic, write_c_tier_budget_ms, WriteCQuality,
};

/// One registry row per C workstream: identity, the exact
/// remaining-cell count from the write-c catalog, its
/// low-resource fallback plan, its Final-tier budget, and the
/// Phase H producer provenance hash + tutorial outcome for
/// that workstream's real golden producer row.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DomainCRow {
    pub workstream: &'static str,
    pub name: &'static str,
    /// First RM id of the workstream (dimension Dxx = base+xx-1).
    pub base: u32,
    /// Cells the write-all pack wrote for this workstream.
    pub write_written: usize,
    /// Blocked-human cells among them (D50, hardware D12,
    /// table-only D23).
    pub blocked_human: usize,
    pub fallback_tier: &'static str,
    pub fallback_losses: Vec<&'static str>,
    pub final_tier_budget_ms: f64,
    /// Producer id of the real golden row (Phase H slice).
    pub producer_id: String,
    /// Provenance chain hash binding that row (D15).
    pub provenance_hash: String,
    /// Executed tutorial steps, all passing (D27 machinery;
    /// counting is the audit's call).
    pub tutorial_steps: usize,
    pub tutorial_ok: bool,
}

/// The exact Domain C partition of the 1,000 RM-4001..5000
/// cells: prior-counted 264 + Phase H claimed 60 + write-all
/// written 676 (of which 30 blocked-human).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DomainCPartition {
    pub prior_counted: usize,
    pub phase_h_claimed: usize,
    pub write_written: usize,
    pub blocked_human: usize,
    pub total: usize,
}

pub fn domain_c_partition() -> DomainCPartition {
    let a = rm_core::write_c_catalog::write_c_accounting();
    DomainCPartition {
        prior_counted: a.counted,
        phase_h_claimed: a.h_pending,
        write_written: a.remaining,
        blocked_human: a.blocked_human,
        total: a.counted + a.h_pending + a.remaining,
    }
}

/// Run the per-workstream surfaces and return one row per
/// workstream, C01..C20 in order.
pub fn domain_c_rows() -> Result<Vec<DomainCRow>, String> {
    let rows = produce_cd3_render_side_rows();
    let chain = producer_provenance(&rows);
    let problems = verify_producer_provenance(&chain, &rows);
    if !problems.is_empty() {
        return Err(format!("provenance broken: {}", problems.join("; ")));
    }
    let mut out = Vec::with_capacity(20);
    for (index, ws) in rm_core::write_c_catalog::WRITE_C_WS.iter().enumerate() {
        let fallback =
            write_c_fallback(ws.code).ok_or_else(|| format!("no fallback plan for {}", ws.code))?;
        let record = chain
            .iter()
            .find(|r| r.ws == ws.code)
            .ok_or_else(|| format!("no producer row for {}", ws.code))?;
        let tutorial = run_cd_tutorial(ws.code)?;
        let remaining = rm_core::write_c_catalog::write_c_remaining_dims(index);
        let blocked = remaining
            .iter()
            .filter(|d| {
                rm_core::write_c_catalog::write_c_blocked(index, **d)
                    != rm_core::write_c_catalog::WriteCBlocked::None
            })
            .count();
        out.push(DomainCRow {
            workstream: ws.code,
            name: ws.name,
            base: 4001 + (index as u32) * 50,
            write_written: remaining.len(),
            blocked_human: blocked,
            fallback_tier: fallback.tier,
            fallback_losses: fallback.losses,
            final_tier_budget_ms: write_c_tier_budget_ms(ws.code, WriteCQuality::Final)
                .ok_or_else(|| format!("no tier budget for {}", ws.code))?,
            producer_id: record.id.clone(),
            provenance_hash: record.hash.clone(),
            tutorial_steps: tutorial.steps.len(),
            tutorial_ok: tutorial.all_ok(),
        });
    }
    Ok(out)
}

/// Mechanical validation of the whole domain: catalog
/// self-check, exact partition, Phase H audit, quality-tier
/// monotonicity and every registry row executing. Returns
/// every problem found; empty means the wired code, catalog
/// and partition agree. This validates execution and
/// bookkeeping only — which cells count is the audit's call.
pub fn validate_domain_c() -> Vec<String> {
    let mut problems = rm_core::write_c_catalog::write_c_validate_catalog();
    let partition = domain_c_partition();
    if partition.total != 1000
        || partition.prior_counted != 264
        || partition.phase_h_claimed != 60
        || partition.write_written != 676
        || partition.blocked_human != 30
    {
        problems.push(format!("partition drifted: {partition:?}"));
    }
    problems.extend(audit_cdef_cd());
    if !write_c_quality_monotonic() {
        problems.push("quality tiers are not monotonic".to_string());
    }
    match domain_c_rows() {
        Ok(rows) => {
            if rows.len() != 20 {
                problems.push(format!("registry rows {} != 20", rows.len()));
            }
            if rows.iter().map(|r| r.write_written).sum::<usize>() != 676 {
                problems.push("registry written sum != 676".to_string());
            }
            if rows
                .iter()
                .any(|r| !r.tutorial_ok || r.fallback_losses.is_empty())
            {
                problems.push("a registry row failed its tutorial/fallback".to_string());
            }
        }
        Err(error) => problems.push(format!("registry: {error}")),
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_is_exact() {
        let p = domain_c_partition();
        assert_eq!(p.prior_counted, 264);
        assert_eq!(p.phase_h_claimed, 60);
        assert_eq!(p.write_written, 676);
        assert_eq!(p.blocked_human, 30);
        assert_eq!(p.total, 1000);
    }

    #[test]
    fn registry_rows_execute_every_workstream() {
        let rows = domain_c_rows().unwrap();
        assert_eq!(rows.len(), 20);
        assert_eq!(rows[0].workstream, "C01");
        assert_eq!(rows[19].workstream, "C20");
        assert_eq!(rows.iter().map(|r| r.write_written).sum::<usize>(), 676);
        assert_eq!(rows.iter().map(|r| r.blocked_human).sum::<usize>(), 30);
        assert!(rows.iter().all(|r| r.tutorial_ok));
        // Provenance hashes are per-workstream distinct.
        let mut hashes: Vec<&str> = rows.iter().map(|r| r.provenance_hash.as_str()).collect();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), 20);
    }

    #[test]
    fn whole_domain_validates() {
        let problems = validate_domain_c();
        assert!(problems.is_empty(), "{problems:?}");
    }
}
