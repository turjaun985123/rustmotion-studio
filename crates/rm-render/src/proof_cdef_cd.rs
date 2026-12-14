//! Phase H writer 3: C+D D15/D20/D27 per-workstream proof
//! plus table-only D23 judging models
//! (docs/mega/h-cdef-cells.md).
//!
//! Phase G counted C+D D15/D20 zero as manifest-generic and
//! D27 zero as generic produce/record/judge steps, and the
//! 8 table-only D23 cells zero because a recorded table
//! hash is not an image/frame verdict. This module answers
//! each objection on the real producer rows
//! (`produce_cd3_render_side_rows`, 31 render-side
//! workstreams; the 9 rm-animation rig workstreams are
//! outside this writer's paths and stay unclaimed here):
//!
//! - D15: provenance is chained per producer row -- each
//!   record binds ws, producer id, the row's actual golden
//!   hash, canonical length and table-only flag to the
//!   previous record; tamper/reorder/substitution of any
//!   single row breaks verification naming the index.
//! - D20: migration is per producer record. A legacy
//!   schema-0 line migrates only if its hash matches the
//!   real produced row (migration cannot invent or repair
//!   a hash); canonical length is recovered from the row
//!   and flagged as recovered. Future schemas rejected.
//! - D27: the tutorial for a workstream executes its own
//!   producer row end to end (produce, record, serialize,
//!   parse, judge Match, tamper -> Drift, provenance,
//!   legacy migration) and reports measured step outcomes
//!   naming that workstream's producer id and hash.
//! - Table D23: a judging model, not a claim. A table-only
//!   cell becomes countable only when the table hash still
//!   matches AND a human/hardware image verdict approves
//!   the exact table hash judged, with a distinct image
//!   hash and a `hardware:` environment label. Software
//!   environments, missing reviewers and stale approvals
//!   (table drifted since approval) are Invalid/Pending,
//!   never countable.
//!
//! New file only: integrator adds `pub mod proof_cdef_cd;`.
//! 0 cells closed by this branch alone; claimed pending
//! wiring + green CI: D15 x31 + D20 x30 (D01 D20 counted
//! in Phase B) + D27 x31 = 92 cells. Table D23 x8 stays
//! unclaimed until human/hardware verdicts exist.

use crate::evidence2_cd_render::{cd2_fnv, Cd2GoldenRow};
use crate::evidence3_cd_golden::{
    cd3_cell_number, cd3_manifest_to_text, cd3_render_side_ws, judge_cd3_manifest,
    parse_cd3_manifest, produce_cd3_render_side_rows, record_cd3_manifest, Cd3GoldenVerdict,
    CD3_CI_ENVIRONMENT,
};

/// The 8 table-only D23 workstreams (image/frame verdict
/// still human/hardware). Kept in sync by test against the
/// recorded manifest's `table_only` flags.
pub const TABLE_ONLY_WS: &[&str] = &[
    "C07", "C12", "C13", "C14", "C17", "C18", "C19", "C20",
];

fn table_only(ws: &str) -> bool {
    TABLE_ONLY_WS.contains(&ws)
}

// ---- D15: per-producer provenance chain ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProducerProvenance {
    pub index: usize,
    pub ws: String,
    pub id: String,
    pub row_hash: u64,
    pub canonical_len: usize,
    pub table_only: bool,
    pub prev_hash: String,
    pub hash: String,
}

fn provenance_hash(
    prev: &str,
    index: usize,
    ws: &str,
    id: &str,
    row_hash: u64,
    canonical_len: usize,
    table_only: bool,
) -> String {
    format!(
        "{:016x}",
        cd2_fnv(&format!(
            "{prev}|{index}|{ws}|{id}|{row_hash:016x}|{canonical_len}|{}",
            u8::from(table_only)
        ))
    )
}

/// Chain provenance over the actual produced rows, in
/// producer order. Each record is distinct because the
/// row hash/id/length it binds are that workstream's own.
pub fn producer_provenance(rows: &[Cd2GoldenRow]) -> Vec<ProducerProvenance> {
    let mut out = Vec::with_capacity(rows.len());
    let mut prev = "genesis".to_string();
    for (index, row) in rows.iter().enumerate() {
        let flag = table_only(row.ws);
        let hash = provenance_hash(
            &prev,
            index,
            row.ws,
            row.id,
            row.hash,
            row.canonical.len(),
            flag,
        );
        out.push(ProducerProvenance {
            index,
            ws: row.ws.to_string(),
            id: row.id.to_string(),
            row_hash: row.hash,
            canonical_len: row.canonical.len(),
            table_only: flag,
            prev_hash: prev.clone(),
            hash: hash.clone(),
        });
        prev = hash;
    }
    out
}

/// Verify a provenance chain against freshly produced rows:
/// substitution of any row, tampering or reordering is
/// reported by index. Empty return = intact.
pub fn verify_producer_provenance(
    chain: &[ProducerProvenance],
    rows: &[Cd2GoldenRow],
) -> Vec<String> {
    let mut problems = Vec::new();
    if chain.len() != rows.len() {
        problems.push(format!(
            "chain length {} != produced rows {}",
            chain.len(),
            rows.len()
        ));
    }
    let mut prev = "genesis".to_string();
    for (index, record) in chain.iter().enumerate() {
        if record.index != index {
            problems.push(format!("record {index} index {} (reordered?)", record.index));
        }
        if record.prev_hash != prev {
            problems.push(format!("record {index} prev_hash broken"));
        }
        let expected = provenance_hash(
            &record.prev_hash,
            record.index,
            &record.ws,
            &record.id,
            record.row_hash,
            record.canonical_len,
            record.table_only,
        );
        if record.hash != expected {
            problems.push(format!("record {index} hash mismatch (tampered?)"));
        }
        if let Some(row) = rows.get(index) {
            if record.ws != row.ws
                || record.id != row.id
                || record.row_hash != row.hash
                || record.canonical_len != row.canonical.len()
            {
                problems.push(format!(
                    "record {index} does not bind produced row {}",
                    row.id
                ));
            }
        }
        prev = record.hash.clone();
    }
    problems.sort();
    problems
}

// ---- D20: per-producer record migration ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigratedRecord {
    pub ws: String,
    pub id: String,
    pub hash: u64,
    pub canonical_len: usize,
    /// True when schema-0 stored no length and it was
    /// recovered from the real produced row.
    pub recovered_len: bool,
    pub table_only: bool,
    pub from_schema: u32,
    pub to_schema: u32,
}

/// Migrate one producer record to schema 1. Schema 0
/// (`ws id hash`) migrates only when the stated hash is
/// the real row's hash; schema 1 passes through checked;
/// anything newer is rejected, never guessed.
pub fn migrate_producer_record(
    schema: u32,
    ws: &str,
    id: &str,
    stated_hash: u64,
    rows: &[Cd2GoldenRow],
) -> Result<MigratedRecord, String> {
    if schema > 1 {
        return Err(format!("unsupported record schema {schema}"));
    }
    let row = rows
        .iter()
        .find(|r| r.ws == ws && r.id == id)
        .ok_or_else(|| format!("no produced row for {ws} {id}"))?;
    if stated_hash != row.hash {
        return Err(format!(
            "{id} stated hash {stated_hash:016x} != produced {:016x}; \
             migration cannot repair a hash",
            row.hash
        ));
    }
    Ok(MigratedRecord {
        ws: ws.to_string(),
        id: id.to_string(),
        hash: row.hash,
        canonical_len: row.canonical.len(),
        recovered_len: schema == 0,
        table_only: table_only(ws),
        from_schema: schema,
        to_schema: 1,
    })
}

/// Migrate a whole legacy schema-0 manifest text record by
/// record against fresh rows, then judge the upgraded
/// schema-1 manifest. Returns migrated count or problems.
pub fn migrate_legacy_manifest(
    legacy_text: &str,
    rows: &[Cd2GoldenRow],
    git_commit: &str,
) -> Result<usize, Vec<String>> {
    let legacy = parse_cd3_manifest(legacy_text)?;
    if legacy.schema_version != 0 {
        return Err(vec![format!(
            "expected legacy schema 0, got {}",
            legacy.schema_version
        )]);
    }
    let mut problems = Vec::new();
    for record in &legacy.records {
        if let Err(e) =
            migrate_producer_record(0, &record.ws, &record.id, record.hash, rows)
        {
            problems.push(e);
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let upgraded = record_cd3_manifest(rows, git_commit, CD3_CI_ENVIRONMENT)?;
    let text = cd3_manifest_to_text(&upgraded);
    let parsed = parse_cd3_manifest(&text)?;
    match judge_cd3_manifest(&parsed, rows) {
        Cd3GoldenVerdict::Match => Ok(legacy.records.len()),
        other => Err(vec![format!("upgraded manifest judged {other:?}")]),
    }
}

// ---- Table-only D23 judging model (unclaimed) ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageVerdict {
    /// No human/hardware verdict yet: the honest default.
    Pending,
    Approved {
        reviewer: String,
        /// Hash of the judged image/frame, distinct from
        /// the table hash.
        image_hash: String,
        /// Must start with `hardware:` (e.g.
        /// `hardware:vega7-radv`); software labels invalid.
        environment: String,
        /// Table hash this approval was given against; a
        /// later table drift makes the approval stale.
        judged_table_hash: u64,
    },
    Rejected {
        reviewer: String,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableJudgement {
    pub ws: String,
    pub id: String,
    pub table_match: bool,
    /// "pending" | "approved" | "rejected" | "invalid"
    pub image_state: &'static str,
    pub problems: Vec<String>,
    /// True only on table match + valid approval. This
    /// module never fabricates an approval, so in CI every
    /// real case is `countable == false`.
    pub countable: bool,
}

/// Judge one table-only case: fresh row vs recorded table
/// hash, plus the human/hardware image verdict model.
pub fn judge_table_golden(
    ws: &str,
    recorded_table_hash: u64,
    fresh: Option<&Cd2GoldenRow>,
    verdict: &ImageVerdict,
) -> TableJudgement {
    let mut problems = Vec::new();
    if !table_only(ws) {
        problems.push(format!("{ws} is not a table-only D23 workstream"));
    }
    let (id, table_match) = match fresh {
        Some(row) => (row.id.to_string(), row.hash == recorded_table_hash),
        None => {
            problems.push(format!("{ws} producer row missing"));
            (String::new(), false)
        }
    };
    if fresh.is_some() && !table_match {
        problems.push(format!("{ws} table hash drifted from recorded"));
    }
    let image_state = match verdict {
        ImageVerdict::Pending => "pending",
        ImageVerdict::Rejected { reviewer, reason } => {
            if reviewer.trim().is_empty() || reason.trim().len() < 10 {
                problems.push("rejection needs reviewer and reason".to_string());
                "invalid"
            } else {
                "rejected"
            }
        }
        ImageVerdict::Approved {
            reviewer,
            image_hash,
            environment,
            judged_table_hash,
        } => {
            let mut valid = true;
            if reviewer.trim().is_empty() {
                problems.push("approval needs a named reviewer".to_string());
                valid = false;
            }
            let hex16 = image_hash.len() == 16
                && image_hash.chars().all(|c| c.is_ascii_hexdigit());
            if !hex16 {
                problems.push("image_hash must be 16 hex chars".to_string());
                valid = false;
            } else if u64::from_str_radix(image_hash, 16).ok() == Some(recorded_table_hash) {
                problems.push("image_hash equals table hash: not an image".to_string());
                valid = false;
            }
            if !environment.starts_with("hardware:") {
                problems.push(format!(
                    "environment {environment:?} is not a hardware: label; \
                     software verdicts cannot close table D23"
                ));
                valid = false;
            }
            if *judged_table_hash != recorded_table_hash {
                problems.push(
                    "approval is stale: judged a different table hash".to_string(),
                );
                valid = false;
            }
            if valid {
                "approved"
            } else {
                "invalid"
            }
        }
    };
    let countable = problems.is_empty() && table_match && image_state == "approved";
    TableJudgement {
        ws: ws.to_string(),
        id,
        table_match,
        image_state,
        problems,
        countable,
    }
}

/// All 8 table-only cases judged with the honest default
/// verdict (Pending): table matches, nothing countable.
pub fn judge_all_table_pending(rows: &[Cd2GoldenRow]) -> Vec<TableJudgement> {
    TABLE_ONLY_WS
        .iter()
        .map(|ws| {
            let row = rows.iter().find(|r| r.ws == *ws);
            let recorded = row.map(|r| r.hash).unwrap_or(0);
            judge_table_golden(ws, recorded, row, &ImageVerdict::Pending)
        })
        .collect()
}

// ---- D27: executed tutorial per workstream ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CdTutorialReport {
    pub ws: String,
    pub producer_id: String,
    pub steps: Vec<(String, bool, String)>,
}

impl CdTutorialReport {
    pub fn all_ok(&self) -> bool {
        self.steps.iter().all(|(_, ok, _)| *ok)
    }
}

/// Execute the new-user walkthrough for one workstream
/// against its real producer row. Every step runs code and
/// names this workstream's producer; a table-only
/// workstream additionally shows its D23 case staying
/// pending/countable=false.
pub fn run_cd_tutorial(ws: &str) -> Result<CdTutorialReport, String> {
    let rows = produce_cd3_render_side_rows();
    let row = rows
        .iter()
        .find(|r| r.ws == ws)
        .ok_or_else(|| format!("no render-side producer for {ws}"))?
        .clone();
    let mut steps: Vec<(String, bool, String)> = Vec::new();
    steps.push((
        format!("produce the {ws} golden row"),
        row.hash == cd2_fnv(&row.canonical) && !row.canonical.is_empty(),
        format!("{} hash={:016x} len={}", row.id, row.hash, row.canonical.len()),
    ));
    let manifest = record_cd3_manifest(
        std::slice::from_ref(&row),
        "0123456789abcdef",
        CD3_CI_ENVIRONMENT,
    )
    .map_err(|e| e.join("; "))?;
    let text = cd3_manifest_to_text(&manifest);
    let parsed = parse_cd3_manifest(&text).map_err(|e| e.join("; "))?;
    steps.push((
        "record, serialize and re-parse the manifest".to_string(),
        parsed == manifest
            && manifest.records[0].canonical_len == row.canonical.len(),
        "hash+length stored, canonical string never stored".to_string(),
    ));
    steps.push((
        "judge fresh production against the recording".to_string(),
        judge_cd3_manifest(&parsed, std::slice::from_ref(&row))
            == Cd3GoldenVerdict::Match,
        "Match".to_string(),
    ));
    let mut tampered = parsed.clone();
    tampered.records[0].hash ^= 1;
    steps.push((
        "tamper one hash and watch the judge drift".to_string(),
        matches!(
            judge_cd3_manifest(&tampered, std::slice::from_ref(&row)),
            Cd3GoldenVerdict::Drift { .. }
        ),
        "Drift naming the producer".to_string(),
    ));
    let chain = producer_provenance(&rows);
    steps.push((
        "verify D15 provenance over all producer rows".to_string(),
        verify_producer_provenance(&chain, &rows).is_empty(),
        format!("{} records chained", chain.len()),
    ));
    let migrated = migrate_producer_record(0, ws, row.id, row.hash, &rows)?;
    steps.push((
        "migrate the legacy schema-0 record".to_string(),
        migrated.recovered_len && migrated.canonical_len == row.canonical.len(),
        format!("len recovered from row: {}", migrated.canonical_len),
    ));
    if table_only(ws) {
        let judgement =
            judge_table_golden(ws, row.hash, Some(&row), &ImageVerdict::Pending);
        steps.push((
            "table D23 stays pending without hardware verdict".to_string(),
            judgement.table_match && !judgement.countable,
            format!("image={} countable=false", judgement.image_state),
        ));
    }
    Ok(CdTutorialReport {
        ws: ws.to_string(),
        producer_id: row.id.to_string(),
        steps,
    })
}

// ---- Claim accounting ----

/// Claimed-after-wiring cells from this module: D15 x31,
/// D20 x30 (D01 excluded, Phase B), D27 x31 = 92.
/// Table D23 x8 is modelled above and NOT claimed.
pub fn claimed_cdef_cd_cells() -> Vec<(String, u32, u32)> {
    let mut out = Vec::new();
    for ws in cd3_render_side_ws() {
        for dim in [15u32, 20, 27] {
            if ws == "D01" && dim == 20 {
                continue;
            }
            out.push((
                ws.to_string(),
                dim,
                cd3_cell_number(ws, dim).expect("cell number"),
            ));
        }
    }
    out
}

pub fn audit_cdef_cd() -> Vec<String> {
    let mut problems = Vec::new();
    let rows = produce_cd3_render_side_rows();
    if rows.len() != 31 {
        problems.push(format!("producer rows {} != 31", rows.len()));
    }
    let manifest =
        match record_cd3_manifest(&rows, "0123456789abcdef", CD3_CI_ENVIRONMENT) {
            Ok(m) => m,
            Err(e) => return e,
        };
    let flagged: Vec<&str> = manifest
        .records
        .iter()
        .filter(|r| r.table_only)
        .map(|r| r.ws.as_str())
        .collect();
    if flagged.len() != TABLE_ONLY_WS.len()
        || !TABLE_ONLY_WS.iter().all(|ws| flagged.contains(ws))
    {
        problems.push(format!("table-only flags {flagged:?} != model list"));
    }
    problems.extend(verify_producer_provenance(
        &producer_provenance(&rows),
        &rows,
    ));
    for judgement in judge_all_table_pending(&rows) {
        if !judgement.table_match || judgement.countable {
            problems.push(format!(
                "{} table judgement wrong: {judgement:?}",
                judgement.ws
            ));
        }
    }
    let cells = claimed_cdef_cd_cells();
    if cells.len() != 92 {
        problems.push(format!("claimed cells {} != 92", cells.len()));
    }
    let mut numbers: Vec<u32> = cells.iter().map(|(_, _, c)| *c).collect();
    numbers.sort_unstable();
    numbers.dedup();
    if numbers.len() != 92 {
        problems.push("claimed cells are not unique".to_string());
    }
    problems.sort();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_clean_and_claims_92() {
        assert_eq!(audit_cdef_cd(), Vec::<String>::new());
        let cells = claimed_cdef_cd_cells();
        assert_eq!(cells.iter().filter(|(_, d, _)| *d == 15).count(), 31);
        assert_eq!(cells.iter().filter(|(_, d, _)| *d == 20).count(), 30);
        assert_eq!(cells.iter().filter(|(_, d, _)| *d == 27).count(), 31);
        assert!(!cells.iter().any(|(ws, d, _)| ws == "D01" && *d == 20));
        assert!(!cells.iter().any(|(_, d, _)| *d == 23));
    }

    #[test]
    fn provenance_binds_each_row_and_detects_substitution() {
        let rows = produce_cd3_render_side_rows();
        let chain = producer_provenance(&rows);
        assert_eq!(chain.len(), 31);
        assert!(verify_producer_provenance(&chain, &rows).is_empty());
        // Distinct per workstream: no two records share a hash.
        let mut hashes: Vec<&str> = chain.iter().map(|r| r.hash.as_str()).collect();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), 31);
        let mut substituted = rows.clone();
        substituted[3].hash ^= 1;
        assert!(!verify_producer_provenance(&chain, &substituted).is_empty());
        let mut swapped = chain.clone();
        swapped.swap(0, 1);
        assert!(!verify_producer_provenance(&swapped, &rows).is_empty());
    }

    #[test]
    fn migration_per_record_and_legacy_manifest() {
        let rows = produce_cd3_render_side_rows();
        for row in &rows {
            let migrated =
                migrate_producer_record(0, row.ws, row.id, row.hash, &rows).unwrap();
            assert!(migrated.recovered_len);
            assert_eq!(migrated.canonical_len, row.canonical.len());
            assert_eq!(migrated.table_only, TABLE_ONLY_WS.contains(&row.ws));
            assert!(migrate_producer_record(0, row.ws, row.id, row.hash ^ 1, &rows)
                .is_err());
            assert!(migrate_producer_record(2, row.ws, row.id, row.hash, &rows).is_err());
        }
        let mut legacy = String::from(
            "# cd-golden-manifest schema=0 commit=0123456789abcdef env=legacy-ci\n",
        );
        for row in &rows {
            legacy.push_str(&format!("{} {} {:016x}\n", row.ws, row.id, row.hash));
        }
        assert_eq!(
            migrate_legacy_manifest(&legacy, &rows, "0123456789abcdef"),
            Ok(31)
        );
        let forged = legacy.replacen(&format!("{:016x}", rows[0].hash), "0000000000000001", 1);
        assert!(migrate_legacy_manifest(&forged, &rows, "0123456789abcdef").is_err());
    }

    #[test]
    fn table_judging_model_never_counts_without_hardware_approval() {
        let rows = produce_cd3_render_side_rows();
        let pending = judge_all_table_pending(&rows);
        assert_eq!(pending.len(), 8);
        assert!(pending
            .iter()
            .all(|j| j.table_match && j.image_state == "pending" && !j.countable));
        let row = rows.iter().find(|r| r.ws == "C07").unwrap();
        let software = ImageVerdict::Approved {
            reviewer: "reviewer".to_string(),
            image_hash: "0123456789abcdef".to_string(),
            environment: CD3_CI_ENVIRONMENT.to_string(),
            judged_table_hash: row.hash,
        };
        let judged = judge_table_golden("C07", row.hash, Some(row), &software);
        assert_eq!(judged.image_state, "invalid");
        assert!(!judged.countable);
        // A well-formed hardware approval is countable in the
        // model; no such verdict exists in CI, so nothing is
        // claimed. Stale approval (drifted table) is invalid.
        let hardware = ImageVerdict::Approved {
            reviewer: "reviewer".to_string(),
            image_hash: "0123456789abcdef".to_string(),
            environment: "hardware:vega7-radv".to_string(),
            judged_table_hash: row.hash,
        };
        assert!(judge_table_golden("C07", row.hash, Some(row), &hardware).countable);
        let stale = judge_table_golden("C07", row.hash ^ 1, Some(row), &hardware);
        assert!(!stale.countable && !stale.table_match);
        // Non-table workstream cannot use this path.
        let c01 = rows.iter().find(|r| r.ws == "C01").unwrap();
        assert!(!judge_table_golden("C01", c01.hash, Some(c01), &hardware).countable);
    }

    #[test]
    fn tutorial_executed_for_all_31() {
        for ws in cd3_render_side_ws() {
            let report = run_cd_tutorial(ws).unwrap();
            assert!(report.all_ok(), "{ws}: {:?}", report.steps);
            let expected = if TABLE_ONLY_WS.contains(&ws) { 7 } else { 6 };
            assert_eq!(report.steps.len(), expected, "{ws}");
            assert!(!report.producer_id.is_empty());
        }
        assert!(run_cd_tutorial("D05").is_err()); // rig side, not here
        assert!(run_cd_tutorial("Z99").is_err());
    }
}
