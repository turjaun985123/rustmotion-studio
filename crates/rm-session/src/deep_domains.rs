//! Phase D deepening — per-domain session gates: before a
//! deep operation mutates session state, the domain's own
//! rules judge it. Each domain A-H has distinct required
//! fields and bounds (mirroring `rm-core::deep_catalog`
//! domain validators, restated session-side so this crate
//! wires independently), plus the cross-cutting gates for
//! approval (D38), privacy (D44), accessibility (D17) and
//! capability (D14) where the domain demands them.
//!
//! Pure logic over injected records; no I/O or clock.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::deep_session::cell_id;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateRecord {
    pub fields: BTreeMap<String, String>,
    pub metrics: BTreeMap<String, i64>,
}

impl GateRecord {
    pub fn field(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }
    pub fn metric(&self, key: &str) -> Option<i64> {
        self.metrics.get(key).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateVerdict {
    pub domain: char,
    pub workstream: u8,
    pub dimension: u8,
    pub cell: u32,
    pub allowed: bool,
    pub issues: Vec<String>,
}

fn require(rec: &GateRecord, key: &str, issues: &mut Vec<String>) {
    match rec.field(key) {
        Some(v) if !v.trim().is_empty() => {}
        _ => issues.push(format!("missing_field:{key}")),
    }
}

fn metric_range(rec: &GateRecord, key: &str, min: i64, max: i64, issues: &mut Vec<String>) {
    match rec.metric(key) {
        Some(v) if (min..=max).contains(&v) => {}
        Some(_) => issues.push(format!("metric_out_of_range:{key}")),
        None => issues.push(format!("missing_metric:{key}")),
    }
}

/// Domain gate for one (domain, workstream, dimension)
/// operation. `dimension` selects cross-cutting checks on
/// top of the domain's standing rules.
pub fn domain_gate(domain: char, workstream: u8, dimension: u8, rec: &GateRecord) -> GateVerdict {
    let cell = cell_id(domain, workstream, dimension).unwrap_or(0);
    let mut issues = Vec::new();
    if cell == 0 {
        issues.push("invalid_cell".to_string());
    }
    match domain {
        'A' => {
            require(rec, "actor", &mut issues);
            require(rec, "intent", &mut issues);
            metric_range(rec, "autonomy_level", 0, 3, &mut issues);
            if rec.metric("autonomy_level").unwrap_or(0) >= 2
                && rec.field("approval_class").unwrap_or("none") == "none"
            {
                issues.push("autonomy_without_approval".to_string());
            }
        }
        'B' => {
            require(rec, "source_hash", &mut issues);
            require(rec, "capability_set", &mut issues);
            let caps = rec.field("capability_set").unwrap_or("");
            if caps
                .split(',')
                .any(|c| matches!(c, "network" | "process" | "env"))
            {
                issues.push("forbidden_capability".to_string());
            }
            metric_range(rec, "instruction_budget", 1, 10_000_000, &mut issues);
        }
        'C' => {
            require(rec, "color_space", &mut issues);
            require(rec, "quality_tier", &mut issues);
            metric_range(rec, "triangles", 0, 50_000_000, &mut issues);
            if rec.field("quality_tier") == Some("final") && rec.metric("samples").unwrap_or(0) < 4
            {
                issues.push("final_tier_undersampled".to_string());
            }
        }
        'D' => {
            require(rec, "rig_id", &mut issues);
            metric_range(rec, "bone_count", 1, 1024, &mut issues);
            metric_range(rec, "max_influences", 1, 4, &mut issues);
        }
        'E' => {
            require(rec, "panel_id", &mut issues);
            require(rec, "focus_label", &mut issues);
            metric_range(rec, "contrast_x100", 450, 2100, &mut issues);
        }
        'F' => {
            require(rec, "tier", &mut issues);
            require(rec, "fallback", &mut issues);
            if rec.field("tier") == Some("webgpu") && rec.field("fallback") == Some("none") {
                issues.push("webgpu_without_fallback".to_string());
            }
            metric_range(rec, "wasm_bytes", 0, 16 << 20, &mut issues);
        }
        'G' => {
            require(rec, "job_id", &mut issues);
            require(rec, "artifact_hash", &mut issues);
            metric_range(rec, "cost_cents", 0, 10_000, &mut issues);
            metric_range(rec, "retries", 0, 5, &mut issues);
        }
        'H' => {
            require(rec, "policy_id", &mut issues);
            require(rec, "license", &mut issues);
            if rec.field("license") == Some("unknown") {
                issues.push("unknown_license".to_string());
            }
            metric_range(rec, "retention_days", 0, 2555, &mut issues);
        }
        _ => issues.push("unknown_domain".to_string()),
    }
    // Cross-cutting dimension gates.
    match dimension {
        14 => {
            if rec.field("capability").is_none() && domain != 'B' {
                issues.push("missing_capability_declaration".to_string());
            }
        }
        17 => {
            metric_range(rec, "contrast_x100", 450, 2100, &mut issues);
            require(rec, "label_bn", &mut issues);
        }
        38 => {
            require(rec, "approver", &mut issues);
            if rec.field("approver") == rec.field("actor") && rec.field("actor").is_some() {
                issues.push("self_approval".to_string());
            }
        }
        44 => {
            for f in ["scene_content", "script_source", "prompt_text"] {
                if rec.fields.contains_key(f) {
                    issues.push(format!("never_collect:{f}"));
                }
            }
            if rec.field("consent") != Some("yes") {
                issues.push("collection_without_consent".to_string());
            }
        }
        _ => {}
    }
    issues.sort();
    issues.dedup();
    GateVerdict {
        domain,
        workstream,
        dimension,
        cell,
        allowed: issues.is_empty(),
        issues,
    }
}

/// Canonical gate-passing record per domain (dimension-neutral;
/// cross-cutting fields included so D14/D17/D38/D44 also pass).
pub fn canonical_gate_record(domain: char) -> GateRecord {
    let mut rec = GateRecord::default();
    fn f(rec: &mut GateRecord, k: &str, v: &str) {
        rec.fields.insert(k.to_string(), v.to_string());
    }
    f(&mut rec, "capability", "write");
    f(&mut rec, "label_bn", "কাজ");
    f(&mut rec, "approver", "human");
    f(&mut rec, "consent", "yes");
    match domain {
        'A' => {
            f(&mut rec, "actor", "agent");
            f(&mut rec, "intent", "render preview");
            f(&mut rec, "approval_class", "expensive");
            rec.metrics.insert("autonomy_level".into(), 2);
        }
        'B' => {
            f(&mut rec, "source_hash", "abc123");
            f(&mut rec, "capability_set", "scene,asset");
            rec.metrics.insert("instruction_budget".into(), 100_000);
        }
        'C' => {
            f(&mut rec, "color_space", "srgb");
            f(&mut rec, "quality_tier", "review");
            rec.metrics.insert("triangles".into(), 100_000);
            rec.metrics.insert("samples".into(), 4);
        }
        'D' => {
            f(&mut rec, "rig_id", "rig-1");
            rec.metrics.insert("bone_count".into(), 64);
            rec.metrics.insert("max_influences".into(), 4);
        }
        'E' => {
            f(&mut rec, "panel_id", "inspector");
            f(&mut rec, "focus_label", "Inspector");
        }
        'F' => {
            f(&mut rec, "tier", "webgpu");
            f(&mut rec, "fallback", "webgl2");
            rec.metrics.insert("wasm_bytes".into(), 4 << 20);
        }
        'G' => {
            f(&mut rec, "job_id", "job-1");
            f(&mut rec, "artifact_hash", "def456");
            rec.metrics.insert("cost_cents".into(), 10);
            rec.metrics.insert("retries".into(), 1);
        }
        'H' => {
            f(&mut rec, "policy_id", "pol-1");
            f(&mut rec, "license", "MIT");
            rec.metrics.insert("retention_days".into(), 365);
        }
        _ => {}
    }
    rec.metrics.insert("contrast_x100".into(), 700);
    rec
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: [u8; 31] = [
        1, 2, 3, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 31, 32, 33, 34, 35, 36, 37, 38, 39,
        40, 41, 42, 43, 44, 45, 46,
    ];

    #[test]
    fn canonical_records_pass_all_domain_gates() {
        for domain in 'A'..='H' {
            let rec = canonical_gate_record(domain);
            for ws in 1..=20u8 {
                for dim in TARGET {
                    let v = domain_gate(domain, ws, dim, &rec);
                    assert!(v.allowed, "{domain}{ws:02} x D{dim:02}: {:?}", v.issues);
                    assert_eq!(v.cell, cell_id(domain, ws, dim).unwrap());
                }
            }
            assert!(!domain_gate(domain, 1, 9, &GateRecord::default()).allowed);
        }
    }

    #[test]
    fn domain_rules_differ() {
        // Forbidden script capability fails B, unknown license H,
        // webgpu-without-fallback F, self-approval anywhere at D38.
        let mut rec = canonical_gate_record('B');
        rec.fields
            .insert("capability_set".into(), "scene,network".into());
        assert!(!domain_gate('B', 12, 14, &rec).allowed);
        let mut rec = canonical_gate_record('H');
        rec.fields.insert("license".into(), "unknown".into());
        assert!(!domain_gate('H', 11, 43, &rec).allowed);
        let mut rec = canonical_gate_record('F');
        rec.fields.insert("fallback".into(), "none".into());
        assert!(!domain_gate('F', 2, 34, &rec).allowed);
        let mut rec = canonical_gate_record('A');
        rec.fields.insert("approver".into(), "agent".into());
        assert!(!domain_gate('A', 12, 38, &rec).allowed);
        let mut rec = canonical_gate_record('G');
        rec.fields.insert("scene_content".into(), "x".into());
        assert!(!domain_gate('G', 11, 44, &rec).allowed);
        assert!(!domain_gate('Z', 1, 9, &rec).allowed);
    }
}
