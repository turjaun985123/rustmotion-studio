//! Domain A (Agentic Studio, RM-2001..3000) registry: the
//! reachable central surface over the Phase H proofs
//! (`proof_a_*`) and the write-only remaining-dimension
//! engines (`write_a_*`) wired in the fix phase. Audit and
//! counting decisions live in `docs/mega/fix-a-audit.md`;
//! this module only exposes the profiles, the real
//! workstream subjects derived from the `agent_*` types,
//! and the Phase H partition validator, so the wired code
//! is genuinely reachable from the crate API instead of
//! existing only inside per-cell tests. It invents no new
//! surface: no CLI verb, web, distributed, telemetry, DCC
//! or release claim is made here.

use serde::Serialize;

use crate::proof_a_validate::{validate_proof_a, PROOF_A};
use crate::write_a_common::{Profile, Subject};
use crate::{write_a_01_05, write_a_06_10, write_a_11_15, write_a_16_20};

/// All 20 domain-A workstream profiles, A01..A20 in order.
pub fn domain_a_profiles() -> [&'static Profile; 20] {
    [
        &write_a_01_05::A01_PROFILE,
        &write_a_01_05::A02_PROFILE,
        &write_a_01_05::A03_PROFILE,
        &write_a_01_05::A04_PROFILE,
        &write_a_01_05::A05_PROFILE,
        &write_a_06_10::A06_PROFILE,
        &write_a_06_10::A07_PROFILE,
        &write_a_06_10::A08_PROFILE,
        &write_a_06_10::A09_PROFILE,
        &write_a_06_10::A10_PROFILE,
        &write_a_11_15::A11_PROFILE,
        &write_a_11_15::A12_PROFILE,
        &write_a_11_15::A13_PROFILE,
        &write_a_11_15::A14_PROFILE,
        &write_a_11_15::A15_PROFILE,
        &write_a_16_20::A16_PROFILE,
        &write_a_16_20::A17_PROFILE,
        &write_a_16_20::A18_PROFILE,
        &write_a_16_20::A19_PROFILE,
        &write_a_16_20::A20_PROFILE,
    ]
}

/// The real subject for each workstream, built by the
/// `write_a_*` subject builders from that workstream's
/// actual `agent_*` types and validators.
pub fn domain_a_subjects() -> Vec<Subject> {
    vec![
        write_a_01_05::a01_subject(),
        write_a_01_05::a02_subject(),
        write_a_01_05::a03_subject(),
        write_a_01_05::a04_subject(),
        write_a_01_05::a05_subject(),
        write_a_06_10::a06_subject(),
        write_a_06_10::a07_subject(),
        write_a_06_10::a08_subject(),
        write_a_06_10::a09_subject(),
        write_a_06_10::a10_subject(),
        write_a_11_15::a11_subject(),
        write_a_11_15::a12_subject(),
        write_a_11_15::a13_subject(),
        write_a_11_15::a14_subject(),
        write_a_11_15::a15_subject(),
        write_a_16_20::a16_subject(),
        write_a_16_20::a17_subject(),
        write_a_16_20::a18_subject(),
        write_a_16_20::a19_subject(),
        write_a_16_20::a20_subject(),
    ]
}

/// One registry row: workstream identity plus the digest
/// and size of its real subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DomainARow {
    pub workstream: &'static str,
    pub title: &'static str,
    pub artifact: &'static str,
    pub subject_items: usize,
    pub subject_digest: u64,
    pub prior_counted_dims: usize,
    pub proof_claimed_dims: usize,
    pub proof_missing_dims: usize,
}

/// Registry rows for A01..A20, joining each profile/subject
/// with its Phase H partition entry.
pub fn domain_a_rows() -> Vec<DomainARow> {
    let profiles = domain_a_profiles();
    let subjects = domain_a_subjects();
    profiles
        .iter()
        .zip(subjects.iter())
        .zip(PROOF_A.iter())
        .map(|((profile, subject), entry)| DomainARow {
            workstream: profile.workstream,
            title: profile.title,
            artifact: profile.artifact,
            subject_items: subject.items.len(),
            subject_digest: subject.subject_digest(),
            prior_counted_dims: entry.prior_dims.len(),
            proof_claimed_dims: entry.claimed_dims.len(),
            proof_missing_dims: entry.missing_dims.len(),
        })
        .collect()
}

/// Issues from the Phase H partition validator (empty when
/// prior + claimed + missing partition the slice exactly
/// and every claimed cell has a proof marker and doc row).
pub fn domain_a_proof_issues() -> Vec<String> {
    validate_proof_a()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_covers_all_twenty_workstreams() {
        let rows = domain_a_rows();
        assert_eq!(rows.len(), 20);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.workstream, format!("A{:02}", i + 1));
            assert!(row.subject_items > 0, "{} subject empty", row.workstream);
            assert_eq!(
                row.prior_counted_dims + row.proof_claimed_dims + row.proof_missing_dims,
                40,
                "{} partition must cover the 40-dim slice",
                row.workstream
            );
        }
        let prior: usize = rows.iter().map(|r| r.prior_counted_dims).sum();
        let claimed: usize = rows.iter().map(|r| r.proof_claimed_dims).sum();
        let missing: usize = rows.iter().map(|r| r.proof_missing_dims).sum();
        assert_eq!((prior, claimed, missing), (252, 220, 328));
        assert!(
            domain_a_proof_issues().is_empty(),
            "proof issues: {:?}",
            domain_a_proof_issues()
        );
    }

    #[test]
    fn registry_subjects_are_deterministic() {
        let first: Vec<u64> = domain_a_rows().iter().map(|r| r.subject_digest).collect();
        let second: Vec<u64> = domain_a_rows().iter().map(|r| r.subject_digest).collect();
        assert_eq!(first, second);
    }
}
