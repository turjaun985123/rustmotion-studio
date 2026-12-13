//! Append-only, hash-chained audit trail model (Phase A
//! write-all; storage wiring is the fix phase).
//!
//! Roadmap: RM-1869 (append-only audit trail for sensitive
//! commands and approvals), RM-1885 (redacted diagnostics),
//! RM-1899 (auditable evidence). Plan 3: H01 x D15, H18 x D15.
//!
//! The existing audit log (`lib.rs`) is JSON-lines with an args
//! SHA-256. This module adds the tamper-evidence layer on top:
//! each entry commits to the previous entry's hash, so deleting,
//! reordering or editing history breaks verification at the
//! first touched entry. Entries store argument *hashes* and
//! redacted summaries, never raw arguments (RM-1868).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const AUDIT_SCHEMA: u32 = 1;
/// Hash committed by the first entry (no predecessor).
pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Allowed,
    Denied,
    Approved,
    Rejected,
    Completed,
    Failed,
}

/// Which events are sensitive enough that the trail must record
/// them even when routine logging is sampled (RM-1869).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    Routine,
    Sensitive,
    Critical,
}

/// Classify an action name. Fail-safe: unknown actions that look
/// destructive/networked/paid are treated as sensitive, never
/// routine, so a new command cannot silently skip the trail.
pub fn classify(action: &str) -> Sensitivity {
    let action = action.to_ascii_lowercase();
    const CRITICAL: &[&str] = &[
        "publish",
        "paid",
        "payment",
        "delete",
        "destroy",
        "revoke",
        "grant",
        "approve",
        "final_delivery",
        "upload",
    ];
    const SENSITIVE: &[&str] = &[
        "export",
        "render",
        "write",
        "save",
        "overwrite",
        "network",
        "fetch",
        "plugin",
        "script",
        "process",
        "exec",
        "open",
        "import",
        "extract",
    ];
    if CRITICAL.iter().any(|needle| action.contains(needle)) {
        Sensitivity::Critical
    } else if SENSITIVE.iter().any(|needle| action.contains(needle)) {
        Sensitivity::Sensitive
    } else {
        Sensitivity::Routine
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub schema: u32,
    /// Monotonic sequence, starting at 0, no gaps.
    pub seq: u64,
    pub at: i64,
    pub actor: String,
    pub action: String,
    pub sensitivity: Sensitivity,
    pub outcome: AuditOutcome,
    /// SHA-256 hex of canonical arguments; raw args never stored.
    pub args_sha256: String,
    /// Short human summary; caller must pass it through the
    /// redactor (`security_redact`) before appending.
    pub summary: String,
    pub prev_hash: String,
    pub entry_hash: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Canonical hash input. Field order and separators are part of
/// the format; changing them is a schema bump.
pub fn entry_digest(entry: &AuditEntry) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"rustmotion-audit-v1\0");
    hasher.update(entry.seq.to_be_bytes());
    hasher.update(entry.at.to_be_bytes());
    for field in [
        entry.actor.as_str(),
        entry.action.as_str(),
        entry.args_sha256.as_str(),
        entry.summary.as_str(),
        entry.prev_hash.as_str(),
    ] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field.as_bytes());
    }
    hasher.update([entry.sensitivity as u8, entry.outcome as u8]);
    hex(&hasher.finalize())
}

/// In-memory builder/verifier for one trail. The fix phase backs
/// this with the existing append-only JSON-lines file: append =
/// serialize one entry per line, never rewrite earlier lines.
#[derive(Debug, Clone, Default)]
pub struct AuditTrail {
    entries: Vec<AuditEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditProblem {
    /// Sequence gap or duplicate at this index.
    Sequence {
        index: usize,
        expected: u64,
        found: u64,
    },
    /// `prev_hash` does not commit to the previous entry.
    BrokenLink {
        index: usize,
    },
    /// Stored hash does not match recomputed digest (edit).
    HashMismatch {
        index: usize,
    },
    /// Timestamps went backwards (clock or tamper signal).
    TimeRegression {
        index: usize,
    },
    UnsupportedSchema {
        index: usize,
        schema: u32,
    },
}

impl AuditTrail {
    pub fn new() -> AuditTrail {
        AuditTrail {
            entries: Vec::new(),
        }
    }

    pub fn from_entries(entries: Vec<AuditEntry>) -> AuditTrail {
        AuditTrail { entries }
    }

    pub fn entries(&self) -> &[AuditEntry] {
        &self.entries
    }

    pub fn head_hash(&self) -> &str {
        self.entries
            .last()
            .map(|entry| entry.entry_hash.as_str())
            .unwrap_or(GENESIS_HASH)
    }

    pub fn append(
        &mut self,
        at: i64,
        actor: &str,
        action: &str,
        outcome: AuditOutcome,
        canonical_args: &[u8],
        redacted_summary: &str,
    ) -> &AuditEntry {
        let mut entry = AuditEntry {
            schema: AUDIT_SCHEMA,
            seq: self.entries.len() as u64,
            at,
            actor: actor.to_string(),
            action: action.to_string(),
            sensitivity: classify(action),
            outcome,
            args_sha256: hex(&Sha256::digest(canonical_args)),
            summary: redacted_summary.to_string(),
            prev_hash: self.head_hash().to_string(),
            entry_hash: String::new(),
        };
        entry.entry_hash = entry_digest(&entry);
        self.entries.push(entry);
        self.entries.last().expect("just pushed")
    }

    /// Verify the whole chain. Returns every problem found, in
    /// order; an empty vec means the trail is intact.
    pub fn verify(&self) -> Vec<AuditProblem> {
        let mut problems = Vec::new();
        let mut prev_hash = GENESIS_HASH.to_string();
        let mut prev_at: Option<i64> = None;
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.schema != AUDIT_SCHEMA {
                problems.push(AuditProblem::UnsupportedSchema {
                    index,
                    schema: entry.schema,
                });
            }
            if entry.seq != index as u64 {
                problems.push(AuditProblem::Sequence {
                    index,
                    expected: index as u64,
                    found: entry.seq,
                });
            }
            if entry.prev_hash != prev_hash {
                problems.push(AuditProblem::BrokenLink { index });
            }
            if entry.entry_hash != entry_digest(entry) {
                problems.push(AuditProblem::HashMismatch { index });
            }
            if prev_at.is_some_and(|prev| entry.at < prev) {
                problems.push(AuditProblem::TimeRegression { index });
            }
            prev_hash = entry.entry_hash.clone();
            prev_at = Some(entry.at);
        }
        problems
    }

    pub fn is_intact(&self) -> bool {
        self.verify().is_empty()
    }

    /// Entries at or above a sensitivity floor, for evidence
    /// bundles that must not omit sensitive actions (RM-1899).
    pub fn at_least(&self, floor: Sensitivity) -> Vec<&AuditEntry> {
        self.entries
            .iter()
            .filter(|entry| (entry.sensitivity as u8) >= (floor as u8))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trail() -> AuditTrail {
        let mut trail = AuditTrail::new();
        trail.append(
            10,
            "agent",
            "project_open",
            AuditOutcome::Completed,
            b"{}",
            "opened",
        );
        trail.append(
            11,
            "agent",
            "export_mp4",
            AuditOutcome::Denied,
            b"{}",
            "no export cap",
        );
        trail.append(
            12,
            "human",
            "approve_final_delivery",
            AuditOutcome::Approved,
            b"{}",
            "ok",
        );
        trail
    }

    #[test]
    fn intact_chain_verifies_and_classifies() {
        let trail = trail();
        assert!(trail.is_intact());
        assert_eq!(trail.entries()[0].sensitivity, Sensitivity::Sensitive);
        assert_eq!(trail.entries()[2].sensitivity, Sensitivity::Critical);
        assert_eq!(trail.at_least(Sensitivity::Critical).len(), 1);
        assert_ne!(trail.head_hash(), GENESIS_HASH);
    }

    #[test]
    fn editing_history_breaks_the_chain() {
        let mut entries = trail().entries().to_vec();
        entries[1].summary = "rewritten".into();
        let problems = AuditTrail::from_entries(entries).verify();
        assert!(problems.contains(&AuditProblem::HashMismatch { index: 1 }));
    }

    #[test]
    fn deleting_an_entry_breaks_link_and_sequence() {
        let mut entries = trail().entries().to_vec();
        entries.remove(1);
        let problems = AuditTrail::from_entries(entries).verify();
        assert!(problems
            .iter()
            .any(|p| matches!(p, AuditProblem::BrokenLink { .. })));
        assert!(problems
            .iter()
            .any(|p| matches!(p, AuditProblem::Sequence { .. })));
    }

    #[test]
    fn raw_arguments_are_never_stored() {
        let mut trail = AuditTrail::new();
        let entry = trail.append(
            0,
            "agent",
            "project_open",
            AuditOutcome::Completed,
            br#"{"path":"/private/secret-place"}"#,
            "opened project",
        );
        let json = serde_json::to_string(entry).unwrap();
        assert!(!json.contains("secret-place"));
        assert_eq!(entry.args_sha256.len(), 64);
    }

    #[test]
    fn unknown_destructive_action_is_not_routine() {
        assert_eq!(classify("project_state"), Sensitivity::Routine);
        assert_eq!(classify("delete_everything"), Sensitivity::Critical);
        assert_eq!(classify("plugin_run"), Sensitivity::Sensitive);
    }
}
