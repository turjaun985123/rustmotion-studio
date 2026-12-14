//! Phase H writer 1 (domain A): shared mechanics for the
//! per-workstream real proofs in `proof_a_01_05` ..
//! `proof_a_16_20`.
//!
//! This file deliberately contains no workstream evidence of
//! its own. It only provides the serde export/import, digest,
//! backup/restore, proof-manifest and timed-budget mechanics
//! that each workstream test drives with its own real
//! `agent_*` fixture, its own validator and its own pinned
//! verdict fields. The Phase G audit counted the generic
//! seeded envelope as zero; nothing here seeds a model with a
//! workstream id/title/host string, and no cell is claimed on
//! the strength of this file alone (see
//! `docs/mega/h-a-evidence.md`).

use std::time::Instant;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

use crate::agent_safety::fnv1a64;

/// Export a real workstream value as canonical JSON text.
/// Struct field order is fixed by serde derive, so re-export
/// of an imported value is byte-identical when nothing was
/// lost in the round trip (the D08 loss check each caller
/// performs on its own type).
pub fn export_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("agent types always serialize")
}

/// Import previously exported JSON. Malformed or
/// shape-mismatched text is an error, never a guessed value.
pub fn import_json<T: DeserializeOwned>(text: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(text)
}

/// Digest of an exported workstream value, using the real
/// provenance hash from `agent_safety`.
pub fn export_digest(exported: &str) -> u64 {
    fnv1a64(exported.as_bytes(), 0)
}

/// A checksummed backup of one real workstream value: the
/// export plus its digest. Restore refuses a corrupted
/// backup before any import is attempted; callers then
/// re-validate the restored value with the workstream's own
/// validator (D39).
#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub exported: String,
    pub digest: u64,
}

pub fn backup<T: Serialize>(value: &T) -> Backup {
    let exported = export_json(value);
    let digest = export_digest(&exported);
    Backup { exported, digest }
}

pub fn restore<T: DeserializeOwned>(backup: &Backup) -> Result<T, String> {
    if export_digest(&backup.exported) != backup.digest {
        return Err("backup checksum mismatch: refusing corrupted restore".to_string());
    }
    import_json(&backup.exported).map_err(|e| format!("backup import failed: {e}"))
}

/// Proof artifact (D49) for one workstream run: the digest of
/// the real exported fixture plus the caller-supplied verdict
/// fields taken from the actual `agent_*` outputs. Tampering
/// with the export after the manifest is built is detectable
/// by recomputing the digest.
pub fn proof_manifest(workstream: &str, exported: &str, verdict: Value) -> Value {
    json!({
        "workstream": workstream,
        "export_digest": format!("{:#018x}", export_digest(exported)),
        "export_bytes": exported.len(),
        "verdict": verdict,
    })
}

pub fn manifest_matches(manifest: &Value, exported: &str) -> bool {
    manifest["export_digest"].as_str()
        == Some(format!("{:#018x}", export_digest(exported)).as_str())
        && manifest["export_bytes"].as_u64() == Some(exported.len() as u64)
}

/// Run `work` and assert it finishes inside a generous
/// wall-clock budget (D12). Budgets are set orders of
/// magnitude above the expected cost of these pure-logic
/// functions so CI noise cannot flake them, while still
/// catching an accidental quadratic/exponential blow-up on
/// the scaled real input each caller builds. Returns the
/// work's value so callers assert the result is unchanged
/// under scale.
pub fn within_budget<T>(label: &str, budget_ms: u128, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = work();
    let elapsed = start.elapsed().as_millis();
    assert!(
        elapsed <= budget_ms,
        "{label}: {elapsed}ms exceeded {budget_ms}ms budget"
    );
    value
}
