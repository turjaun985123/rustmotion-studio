//! Phase G writer 3: Rust mirror of D06/D17/D30 cell-grade
//! wiring evidence (`editor/src/evidence3EfCells.ts`).
//! Phase F counted 40 joint mounted instances, not 120
//! cells; this module separates the proof per dimension
//! (mount evidence, accessibility evidence, web-tier matrix)
//! so the integrator can adjudicate cell by cell. Promoting
//! the 120 cells replaces the 40 instances: net +80, never
//! +120 on top. New file only: integrator adds `pub mod`.
//! Note: the Rust catalog rows carry no BN label/keyboard
//! fields, so D17 label/keyboard proof lives in the TS
//! mirror; Rust proves role/dir/motion/matrix separation.

use crate::evidence2_ef_catalog::{cell_for, row_for, ROWS};
use crate::evidence2_ef_surface::{resolve_surface, Env, Host, Mount};

pub const CELL_GRADE_DIMENSIONS: &[&str] = &["D06", "D17", "D30"];
pub const ALLOWED_ROLES: &[&str] = &[
    "region",
    "tree",
    "form",
    "grid",
    "log",
    "listbox",
    "list",
    "dialog",
    "table",
    "status",
    "progressbar",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierMatrix {
    pub ws: &'static str,
    pub total: usize,
    pub panel: usize,
    pub readonly: usize,
    pub blocked: usize,
    pub codes: Vec<&'static str>,
    pub tauri_panel: usize,
}

/// D30 environment matrix: 3 hosts x 4 tiers x session x XR
/// = 48 environments, language fixed to EN (D17 owns lang).
pub fn tier_matrix(ws: &str) -> Option<TierMatrix> {
    let row = row_for(ws)?;
    let (mut panel, mut readonly, mut blocked, mut tauri_panel) = (0, 0, 0, 0);
    let mut codes: Vec<&'static str> = Vec::new();
    for host in [Host::Tauri, Host::Browser, Host::Embed] {
        for tier in ["webgpu", "webgl2", "canvas2d", "none"] {
            for session in [false, true] {
                for xr_supported in [false, true] {
                    let plan = resolve_surface(
                        ws,
                        &Env {
                            host,
                            lang: "en",
                            reduced_motion: false,
                            session,
                            tier,
                            xr_supported,
                        },
                    );
                    match plan.mount {
                        Mount::Panel => {
                            panel += 1;
                            if host == Host::Tauri {
                                tauri_panel += 1;
                            }
                        }
                        Mount::Readonly => readonly += 1,
                        Mount::Blocked => blocked += 1,
                    }
                    if let Some(code) = plan.code.filter(|c| !codes.contains(c)) {
                        codes.push(code);
                    }
                }
            }
        }
    }
    codes.sort_unstable();
    Some(TierMatrix {
        ws: row.id,
        total: panel + readonly + blocked,
        panel,
        readonly,
        blocked,
        codes,
        tauri_panel,
    })
}

/// FNV-1a hash over proof parts, same family as Phase F.
pub fn evidence_hash(parts: &[&str]) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in parts.join("|").bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEvidence {
    pub ws: &'static str,
    pub dim: &'static str,
    pub cell: u32,
    pub proof: Vec<String>,
    pub hash: String,
}

fn record(ws: &'static str, dim: &'static str, proof: Vec<String>) -> CellEvidence {
    let cell = cell_for(ws, dim).unwrap_or(0);
    let cell_text = cell.to_string();
    let mut parts: Vec<&str> = vec![ws, dim, &cell_text];
    parts.extend(proof.iter().map(String::as_str));
    let hash = evidence_hash(&parts);
    CellEvidence {
        ws,
        dim,
        cell,
        proof,
        hash,
    }
}

/// One cell-grade record; proof fields differ per dimension.
pub fn cell_evidence(ws: &str, dim: &str) -> Option<CellEvidence> {
    let row = row_for(ws)?;
    let matrix = tier_matrix(ws)?;
    let proof = match dim {
        "D06" => vec![
            format!("panel={}", row.panel),
            format!("subject={}", row.subject),
            format!("editable={}", row.editable),
            format!(
                "matrix panel={} readonly={} blocked={} of {}",
                matrix.panel, matrix.readonly, matrix.blocked, matrix.total
            ),
            format!("tauri panel={}/16", matrix.tauri_panel),
            format!("refs={}", row.refs.join(",")),
        ],
        "D17" => {
            let en = resolve_surface(ws, &env("en", false));
            let ar = resolve_surface(ws, &env("ar-EG", false));
            let still = resolve_surface(ws, &env("en", true));
            vec![
                format!("role={}", row.role),
                format!("title={}", row.title),
                format!(
                    "dir en={} ar={} rtl_mirrored={}",
                    en.dir, ar.dir, ar.rtl_mirrored
                ),
                format!(
                    "motion_ms default={} reduced={}",
                    en.motion_ms, still.motion_ms
                ),
                "bn label/keyboard proof in TS mirror".to_string(),
            ]
        }
        "D30" => vec![
            format!("fallback={}", row.web_fallback),
            format!(
                "matrix panel={} readonly={} blocked={} of {}",
                matrix.panel, matrix.readonly, matrix.blocked, matrix.total
            ),
            format!(
                "codes={}",
                if matrix.codes.is_empty() {
                    "none".to_string()
                } else {
                    matrix.codes.join(",")
                }
            ),
            format!("editable={}", row.editable),
        ],
        _ => return None,
    };
    Some(record(row.id, dim_static(dim)?, proof))
}

fn dim_static(dim: &str) -> Option<&'static str> {
    CELL_GRADE_DIMENSIONS.iter().copied().find(|d| *d == dim)
}

fn env(lang: &'static str, reduced_motion: bool) -> Env<'static> {
    Env {
        host: Host::Tauri,
        lang,
        reduced_motion,
        session: true,
        tier: "webgl2",
        xr_supported: false,
    }
}

/// All 120 cell-grade records, catalog order.
pub fn all_cell_evidence() -> Vec<CellEvidence> {
    let mut out = Vec::with_capacity(120);
    for row in ROWS {
        for dim in CELL_GRADE_DIMENSIONS {
            if let Some(evidence) = cell_evidence(row.id, dim) {
                out.push(evidence);
            }
        }
    }
    out
}

/// Audit the 120 records; empty means cell-grade clean.
pub fn audit_cell_evidence(records: &[CellEvidence]) -> Vec<String> {
    let mut issues = Vec::new();
    if records.len() != 120 {
        issues.push(format!("expected 120 cell records, got {}", records.len()));
    }
    for dim in CELL_GRADE_DIMENSIONS {
        let n = records.iter().filter(|r| r.dim == *dim).count();
        if n != 40 {
            issues.push(format!("{dim} expected 40 records, got {n}"));
        }
    }
    let mut cells: Vec<u32> = records.iter().map(|r| r.cell).collect();
    cells.sort_unstable();
    cells.dedup();
    if cells.len() != records.len() {
        issues.push("duplicate cell numbers".to_string());
    }
    for record in records {
        let Some(row) = row_for(record.ws) else {
            issues.push(format!("{} {} unknown workstream", record.ws, record.dim));
            continue;
        };
        if Some(record.cell) != cell_for(record.ws, record.dim) {
            issues.push(format!("{} {} cell math mismatch", record.ws, record.dim));
        }
        if record.proof.len() < 4 {
            issues.push(format!("{} {} thin proof", record.ws, record.dim));
        }
        if record.dim == "D06" && !row.panel.ends_with(".tsx") {
            issues.push(format!("{} D06 panel is not a component", record.ws));
        }
        if record.dim == "D17" && !ALLOWED_ROLES.contains(&row.role) {
            issues.push(format!("{} D17 role not in allowlist", record.ws));
        }
        if record.dim == "D30" && row.web_fallback.trim().is_empty() {
            issues.push(format!("{} D30 missing web fallback", record.ws));
        }
    }
    for row in ROWS {
        let proofs: Vec<String> = CELL_GRADE_DIMENSIONS
            .iter()
            .filter_map(|dim| {
                records
                    .iter()
                    .find(|r| r.ws == row.id && r.dim == *dim)
                    .map(|r| r.proof.join("|"))
            })
            .collect();
        let mut unique = proofs;
        unique.sort();
        unique.dedup();
        if unique.len() != 3 {
            issues.push(format!("{} D06/D17/D30 proof not separated", row.id));
        }
    }
    issues.sort();
    issues
}

/// Ledger math: promoting 120 cells replaces the 40 joint
/// Phase F instances, so the net gain is +80.
pub fn promotion_math() -> (usize, usize, usize) {
    (40, 120, 80)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_counts_match_resolver_rules() {
        let e01 = tier_matrix("E01").expect("E01");
        assert_eq!((e01.panel, e01.readonly, e01.blocked), (22, 24, 2));
        assert_eq!(e01.tauri_panel, 16);
        let e10 = tier_matrix("E10").expect("E10");
        assert_eq!((e10.panel, e10.readonly, e10.blocked), (40, 0, 8));
        let f16 = tier_matrix("F16").expect("F16");
        assert_eq!((f16.panel, f16.readonly, f16.blocked), (24, 4, 20));
        assert!(f16.codes.contains(&"EF2_XR_UNSUPPORTED"));
        assert!(tier_matrix("X99").is_none());
        for row in ROWS {
            let m = tier_matrix(row.id).expect("matrix");
            assert_eq!(m.total, 48);
            assert_eq!(m.tauri_panel, 16);
        }
    }

    #[test]
    fn cell_grade_records_audit_clean() {
        let records = all_cell_evidence();
        assert_eq!(records.len(), 120);
        assert_eq!(audit_cell_evidence(&records), Vec::<String>::new());
        assert_eq!(cell_evidence("E01", "D06").expect("cell").cell, 6006);
        assert_eq!(cell_evidence("F20", "D30").expect("cell").cell, 7980);
        assert!(cell_evidence("E01", "D99").is_none());
        assert_eq!(promotion_math(), (40, 120, 80));
    }
}
