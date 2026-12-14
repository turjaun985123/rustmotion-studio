//! Domain B (RMScript, RM-3001..4000) registry: the reachable
//! central surface over the Phase H per-workstream proofs
//! (`proof_b_*`) and the write-all remaining-cell fixtures
//! (`write_b_*`) wired in the fix phase. Audit and counting
//! decisions live in `docs/mega/fix-b-audit.md`; this module
//! only exposes the executed reports and the exact cell
//! partition, so the wired code is genuinely reachable from
//! the crate API instead of existing only inside tests. It
//! invents no new surface: no CLI verb, session command, MCP
//! tool, web, distributed, telemetry, DCC or release claim is
//! made here.

use serde::Serialize;

/// One registry row: workstream identity plus the digests and
/// check counts of its executed proof and write fixtures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DomainBRow {
    pub workstream: &'static str,
    pub title: &'static str,
    /// First RM id of the workstream (dimension Dxx = base+xx-1).
    pub base: u32,
    /// Envelope cells the Phase H fixture claims to replace.
    pub proof_claimed: usize,
    /// Dimension-tagged checks the proof fixture executed.
    pub proof_checks: usize,
    pub proof_digest: String,
    /// Remaining cells the write-all fixture wrote.
    pub write_written: usize,
    /// Dimension-tagged checks the write fixture executed
    /// (written cells plus the D50 strengthening tag).
    pub write_checks: usize,
    pub write_digest: String,
}

/// The exact Domain B partition of the 1,000 RM-3001..4000
/// cells. `prior_counted` is implied by the two catalogs
/// (368) and cross-checked against `PROGRAM_STATUS.md` in
/// `docs/mega/fix-b-audit.md`; D50 stays open for every
/// workstream until a named owner exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DomainBPartition {
    pub prior_counted: usize,
    pub proof_claimed: usize,
    pub write_written: usize,
    pub d50_open: usize,
    pub total: usize,
}

/// Run every proof and write fixture and return one row per
/// workstream, B01..B20 in order.
pub fn domain_b_rows() -> Result<Vec<DomainBRow>, String> {
    let proofs = crate::proof_b_catalog::all_reports()?;
    let writes = crate::write_b_catalog::validate()?;
    if proofs.len() != 20 || writes.len() != 20 {
        return Err(format!(
            "expected 20+20 reports, got {}+{}",
            proofs.len(),
            writes.len()
        ));
    }
    let mut rows = Vec::with_capacity(20);
    for (index, (proof, write)) in proofs.iter().zip(writes.iter()).enumerate() {
        let proof_row = &crate::proof_b_catalog::ROWS[index];
        let write_row = &crate::write_b_catalog::ROWS[index];
        if proof.workstream != write.workstream
            || proof.workstream != proof_row.workstream
            || write.workstream != write_row.workstream
        {
            return Err(format!(
                "report order mismatch at {index}: {} vs {}",
                proof.workstream, write.workstream
            ));
        }
        rows.push(DomainBRow {
            workstream: proof_row.workstream,
            title: proof_row.title,
            base: proof_row.base,
            proof_claimed: proof_row.replaced.len(),
            proof_checks: proof.checks.len(),
            proof_digest: proof.digest.clone(),
            write_written: write_row.remaining.len(),
            write_checks: write.checks.len(),
            write_digest: format!("{:016x}", write.digest),
        });
    }
    Ok(rows)
}

/// Compute the partition from the two catalogs, requiring the
/// claimed and written RM sets to be disjoint and inside
/// RM-3001..4000. D50 (one cell per workstream) is in neither
/// set and stays open.
pub fn domain_b_partition() -> Result<DomainBPartition, String> {
    let mut claimed: Vec<u32> = Vec::new();
    for row in crate::proof_b_catalog::ROWS {
        claimed.extend(row.replaced_rm_ids());
    }
    let mut written: Vec<u32> = Vec::new();
    for row in crate::write_b_catalog::ROWS {
        written.extend(row.rm_ids());
    }
    for id in claimed.iter().chain(written.iter()) {
        if !(3001..=4000).contains(id) {
            return Err(format!("RM-{id} outside domain B"));
        }
    }
    let mut all = claimed.clone();
    all.extend(written.iter().copied());
    all.sort_unstable();
    let before = all.len();
    all.dedup();
    if all.len() != before {
        return Err("proof/write RM sets overlap".to_string());
    }
    let d50_open = crate::proof_b_catalog::ROWS.len();
    let prior_counted = 1000usize
        .checked_sub(claimed.len() + written.len() + d50_open)
        .ok_or("catalogs claim more than the 1,000 domain B cells")?;
    Ok(DomainBPartition {
        prior_counted,
        proof_claimed: claimed.len(),
        write_written: written.len(),
        d50_open,
        total: prior_counted + claimed.len() + written.len() + d50_open,
    })
}

/// Mechanical validation of the whole domain: both catalog
/// validators plus the partition disjointness check. Returns
/// every problem found; empty means fixtures, catalogs, docs
/// and partition agree exactly. This validates execution and
/// bookkeeping only — which cells count is the audit's call.
pub fn validate_domain_b() -> Vec<String> {
    let mut problems = crate::proof_b_catalog::validate();
    if let Err(error) = crate::write_b_catalog::validate() {
        problems.push(format!("write catalog: {error}"));
    }
    match domain_b_partition() {
        Ok(partition) => {
            if partition.total != 1000 {
                problems.push(format!("partition total {} != 1000", partition.total));
            }
        }
        Err(error) => problems.push(format!("partition: {error}")),
    }
    match domain_b_rows() {
        Ok(rows) => {
            if rows.len() != 20 {
                problems.push(format!("registry rows {} != 20", rows.len()));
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
    fn partition_is_exact_and_disjoint() {
        let partition = domain_b_partition().unwrap();
        assert_eq!(partition.prior_counted, 368);
        assert_eq!(partition.proof_claimed, 282);
        assert_eq!(partition.write_written, 330);
        assert_eq!(partition.d50_open, 20);
        assert_eq!(partition.total, 1000);
    }

    #[test]
    fn registry_rows_execute_every_fixture() {
        let rows = domain_b_rows().unwrap();
        assert_eq!(rows.len(), 20);
        assert_eq!(rows[0].workstream, "B01");
        assert_eq!(rows[19].workstream, "B20");
        assert_eq!(rows.iter().map(|row| row.proof_claimed).sum::<usize>(), 282);
        assert_eq!(rows.iter().map(|row| row.write_written).sum::<usize>(), 330);
        // Write checks include one D50 strengthening tag each.
        assert_eq!(rows.iter().map(|row| row.write_checks).sum::<usize>(), 350);
    }

    #[test]
    fn whole_domain_validates() {
        let problems = validate_domain_b();
        assert!(problems.is_empty(), "{problems:?}");
    }
}
