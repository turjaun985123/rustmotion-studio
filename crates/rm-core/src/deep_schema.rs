//! Phase D deepening — Define-phase engines: D01 outcome/scope,
//! D02 schema, D03 identity/references, D09 validation/preflight,
//! D10 error taxonomy. Generic over all 160 workstreams via
//! `deep_catalog`; domain record rules are layered in D09.
//! Pure logic, injected data only, no I/O or clock.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::deep_catalog::{
    canonical_record, validate_domain_record, verdict, DeepRecord, DeepVerdict, Workstream,
};

// ---- D01: user outcome and scope ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutcomeSpec {
    pub outcome: String,
    pub target_user: String,
    pub non_goals: Vec<String>,
    pub success_metric: String,
}

pub fn check_outcome(ws: &Workstream, spec: &OutcomeSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if spec.outcome.trim().len() < 20 {
        issues.push("outcome_too_vague".to_string());
    }
    if spec.target_user.trim().is_empty() {
        issues.push("missing_target_user".to_string());
    }
    if spec.non_goals.is_empty() || spec.non_goals.iter().any(|g| g.trim().is_empty()) {
        issues.push("missing_non_goals".to_string());
    }
    if spec.success_metric.trim().is_empty() {
        issues.push("missing_success_metric".to_string());
    }
    // Outcome must name the workstream it scopes, so a copied
    // spec cannot silently claim another cell.
    if !spec.outcome.contains(ws.name) && !spec.outcome.contains(&ws.code()) {
        issues.push("outcome_not_scoped_to_workstream".to_string());
    }
    verdict(ws, 1, issues)
}

pub fn canonical_outcome(ws: &Workstream) -> OutcomeSpec {
    OutcomeSpec {
        outcome: format!("{} works end to end for a production user", ws.name),
        target_user: "studio operator".to_string(),
        non_goals: vec!["no hosted service".to_string()],
        success_metric: "acceptance fixture passes".to_string(),
    }
}

// ---- D02: domain model and schema ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldKind {
    Text,
    Int,
    Float,
    Bool,
    Enum,
    Ref,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaField {
    pub name: String,
    pub kind: FieldKind,
    pub required: bool,
    /// Inclusive integer bounds for Int fields.
    pub min: Option<i64>,
    pub max: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSpec {
    pub version: u32,
    pub fields: Vec<SchemaField>,
    pub invariants: Vec<String>,
}

pub fn check_schema(ws: &Workstream, schema: &SchemaSpec) -> DeepVerdict {
    let mut issues = Vec::new();
    if schema.version == 0 {
        issues.push("unversioned_schema".to_string());
    }
    if schema.fields.is_empty() {
        issues.push("empty_schema".to_string());
    }
    let mut seen = BTreeSet::new();
    for f in &schema.fields {
        if f.name.is_empty()
            || !f
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            issues.push(format!("bad_field_name:{}", f.name));
        }
        if !seen.insert(f.name.clone()) {
            issues.push(format!("duplicate_field:{}", f.name));
        }
        if let (Some(min), Some(max)) = (f.min, f.max) {
            if min > max {
                issues.push(format!("inverted_bounds:{}", f.name));
            }
        }
        if f.kind != FieldKind::Int && (f.min.is_some() || f.max.is_some()) {
            issues.push(format!("bounds_on_non_int:{}", f.name));
        }
    }
    if !schema.fields.iter().any(|f| f.required) {
        issues.push("no_required_field".to_string());
    }
    if schema.invariants.is_empty() {
        issues.push("no_invariants".to_string());
    }
    verdict(ws, 2, issues)
}

pub fn canonical_schema(ws: &Workstream) -> SchemaSpec {
    let rec = canonical_record(ws);
    let mut fields: Vec<SchemaField> = rec
        .fields
        .keys()
        .map(|k| SchemaField {
            name: k.clone(),
            kind: FieldKind::Text,
            required: true,
            min: None,
            max: None,
        })
        .collect();
    fields.extend(rec.metrics.keys().map(|k| SchemaField {
        name: k.clone(),
        kind: FieldKind::Int,
        required: true,
        min: Some(0),
        max: Some(i64::MAX / 2),
    }));
    SchemaSpec {
        version: 1,
        fields,
        invariants: vec![format!("{} record passes domain validator", ws.code())],
    }
}

/// Validate a record against a schema (structural layer of D09,
/// also the D02 round-trip guard): unknown fields are reported,
/// never silently dropped.
pub fn validate_against_schema(schema: &SchemaSpec, rec: &DeepRecord) -> Vec<String> {
    let mut issues = Vec::new();
    let known: BTreeSet<&str> = schema.fields.iter().map(|f| f.name.as_str()).collect();
    for f in &schema.fields {
        let present = rec.fields.contains_key(&f.name) || rec.metrics.contains_key(&f.name);
        if f.required && !present {
            issues.push(format!("missing_required:{}", f.name));
        }
        if f.kind == FieldKind::Int {
            if let Some(v) = rec.metric(&f.name) {
                if f.min.is_some_and(|min| v < min) || f.max.is_some_and(|max| v > max) {
                    issues.push(format!("out_of_bounds:{}", f.name));
                }
            } else if rec.fields.contains_key(&f.name) {
                issues.push(format!("wrong_kind:{}", f.name));
            }
        }
    }
    for k in rec.fields.keys().chain(rec.metrics.keys()) {
        if !known.contains(k.as_str()) {
            issues.push(format!("unknown_field:{k}"));
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

// ---- D03: stable identity and references ----

/// Stable id law: `<domain-letter><ws>-<slug>` or a caller id
/// matching `[a-z0-9][a-z0-9_-]{2,63}`; never a path, never
/// whitespace, never a reserved namespace.
pub fn valid_stable_id(id: &str) -> bool {
    if id.len() < 3 || id.len() > 64 {
        return false;
    }
    if id.contains('/') || id.contains('\\') || id.contains("..") {
        return false;
    }
    let first = id.chars().next().unwrap_or(' ');
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return false;
    }
    !matches!(
        id.split('-').next().unwrap_or(""),
        "core" | "system" | "builtin" | "rustmotion" | "rm"
    )
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceGraph {
    /// node id -> ids it references.
    pub edges: BTreeMap<String, Vec<String>>,
}

pub fn check_identity(ws: &Workstream, graph: &ReferenceGraph) -> DeepVerdict {
    let mut issues = Vec::new();
    if graph.edges.is_empty() {
        issues.push("empty_graph".to_string());
    }
    for (node, refs) in &graph.edges {
        if !valid_stable_id(node) {
            issues.push(format!("bad_id:{node}"));
        }
        let mut seen = BTreeSet::new();
        for r in refs {
            if !valid_stable_id(r) {
                issues.push(format!("bad_ref:{r}"));
            }
            if r == node {
                issues.push(format!("self_reference:{node}"));
            }
            if !graph.edges.contains_key(r) {
                issues.push(format!("dangling_reference:{r}"));
            }
            if !seen.insert(r.clone()) {
                issues.push(format!("duplicate_reference:{r}"));
            }
        }
    }
    // Cycle check (iterative DFS, deterministic order).
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Visiting,
        Done,
    }
    let mut marks: BTreeMap<String, Mark> = BTreeMap::new();
    for start in graph.edges.keys() {
        if marks.contains_key(start) {
            continue;
        }
        let mut stack: Vec<(String, usize)> = vec![(start.clone(), 0)];
        marks.insert(start.clone(), Mark::Visiting);
        while let Some((node, idx)) = stack.last().cloned() {
            let refs = graph.edges.get(&node).cloned().unwrap_or_default();
            if idx < refs.len() {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
                let next = refs[idx].clone();
                match marks.get(&next) {
                    Some(Mark::Visiting) => {
                        issues.push(format!("reference_cycle:{next}"));
                    }
                    Some(Mark::Done) => {}
                    None => {
                        if graph.edges.contains_key(&next) {
                            marks.insert(next.clone(), Mark::Visiting);
                            stack.push((next, 0));
                        }
                    }
                }
            } else {
                marks.insert(node, Mark::Done);
                stack.pop();
            }
        }
    }
    verdict(ws, 3, issues)
}

pub fn canonical_graph(ws: &Workstream) -> ReferenceGraph {
    let root = format!("{}-root", ws.code().to_lowercase());
    let child = format!("{}-child", ws.code().to_lowercase());
    let mut edges = BTreeMap::new();
    edges.insert(root, vec![child.clone()]);
    edges.insert(child, Vec::new());
    ReferenceGraph { edges }
}

// ---- D09: validation and preflight ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    Warning,
    Error,
    Blocker,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub code: String,
    pub severity: Severity,
    pub hint: String,
}

/// Full preflight: structural (schema) + semantic (domain
/// validator) + production (blockers must carry hints).
/// Returns findings sorted by (severity desc, code).
pub fn preflight(ws: &Workstream, schema: &SchemaSpec, rec: &DeepRecord) -> Vec<PreflightFinding> {
    let mut findings: Vec<PreflightFinding> = validate_against_schema(schema, rec)
        .into_iter()
        .map(|code| PreflightFinding {
            severity: Severity::Error,
            hint: format!("fix {code} before production"),
            code,
        })
        .collect();
    findings.extend(
        validate_domain_record(ws, rec)
            .into_iter()
            .map(|code| PreflightFinding {
                severity: Severity::Blocker,
                hint: format!("domain rule {code} must pass"),
                code,
            }),
    );
    findings.sort_by(|a, b| b.severity.cmp(&a.severity).then(a.code.cmp(&b.code)));
    findings.dedup_by(|a, b| a.code == b.code && a.severity == b.severity);
    findings
}

pub fn check_preflight(ws: &Workstream, schema: &SchemaSpec, rec: &DeepRecord) -> DeepVerdict {
    let issues: Vec<String> = preflight(ws, schema, rec)
        .into_iter()
        .filter(|f| f.severity != Severity::Warning)
        .map(|f| f.code)
        .collect();
    verdict(ws, 9, issues)
}

// ---- D10: error taxonomy ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSpec {
    /// Stable machine code: `<prefix>_<snake_case>`.
    pub code: String,
    pub hint: String,
    pub retryable: bool,
    pub owner: String,
}

pub fn check_error_taxonomy(ws: &Workstream, errors: &[ErrorSpec]) -> DeepVerdict {
    let mut issues = Vec::new();
    if errors.is_empty() {
        issues.push("empty_taxonomy".to_string());
    }
    let prefix = format!("{}_", ws.code().to_lowercase());
    let mut seen = BTreeSet::new();
    for e in errors {
        if !e.code.starts_with(&prefix)
            || !e
                .code
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            issues.push(format!("unstable_code:{}", e.code));
        }
        if !seen.insert(e.code.clone()) {
            issues.push(format!("duplicate_code:{}", e.code));
        }
        if e.hint.trim().is_empty() {
            issues.push(format!("missing_hint:{}", e.code));
        }
        if e.owner.trim().is_empty() {
            issues.push(format!("missing_owner:{}", e.code));
        }
        // Retryable errors must say so in the hint, so callers
        // do not guess.
        if e.retryable && !e.hint.to_lowercase().contains("retry") {
            issues.push(format!("retryable_without_guidance:{}", e.code));
        }
    }
    verdict(ws, 10, issues)
}

pub fn canonical_errors(ws: &Workstream) -> Vec<ErrorSpec> {
    let p = ws.code().to_lowercase();
    vec![
        ErrorSpec {
            code: format!("{p}_invalid_input"),
            hint: "fix the named field and retry".to_string(),
            retryable: true,
            owner: ws.code(),
        },
        ErrorSpec {
            code: format!("{p}_budget_exceeded"),
            hint: "lower quality tier or raise the approved cap".to_string(),
            retryable: false,
            owner: ws.code(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_catalog::WORKSTREAMS;

    #[test]
    fn canonical_inputs_pass_for_all_workstreams() {
        for ws in WORKSTREAMS.iter() {
            assert!(
                check_outcome(ws, &canonical_outcome(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(check_schema(ws, &canonical_schema(ws)).ok, "{}", ws.code());
            assert!(check_identity(ws, &canonical_graph(ws)).ok, "{}", ws.code());
            assert!(
                check_preflight(ws, &canonical_schema(ws), &canonical_record(ws)).ok,
                "{}",
                ws.code()
            );
            assert!(
                check_error_taxonomy(ws, &canonical_errors(ws)).ok,
                "{}",
                ws.code()
            );
        }
    }

    #[test]
    fn negative_cases_are_rejected() {
        let ws = &WORKSTREAMS[0];
        let mut spec = canonical_outcome(ws);
        spec.non_goals.clear();
        assert!(!check_outcome(ws, &spec).ok);
        let mut schema = canonical_schema(ws);
        schema.fields.push(schema.fields[0].clone());
        assert!(!check_schema(ws, &schema).ok);
        let mut graph = canonical_graph(ws);
        let root = graph.edges.keys().next().unwrap().clone();
        graph
            .edges
            .get_mut(&root)
            .unwrap()
            .push("missing-node".into());
        assert!(!check_identity(ws, &graph).ok);
        // Cycle: child -> root (BTreeMap order is child, root).
        let mut graph = canonical_graph(ws);
        let keys: Vec<String> = graph.edges.keys().cloned().collect();
        graph.edges.get_mut(&keys[0]).unwrap().push(keys[1].clone());
        assert!(check_identity(ws, &graph)
            .issues
            .iter()
            .any(|i| i.starts_with("reference_cycle")));
        let mut rec = canonical_record(ws);
        rec.fields.insert("surprise".into(), "x".into());
        assert!(!check_preflight(ws, &canonical_schema(ws), &rec).ok);
        let mut errors = canonical_errors(ws);
        errors[0].code = "Bad Code!".into();
        assert!(!check_error_taxonomy(ws, &errors).ok);
        assert!(!valid_stable_id("../etc/passwd"));
        assert!(!valid_stable_id("core-thing"));
        assert!(valid_stable_id("a01-root"));
    }
}
