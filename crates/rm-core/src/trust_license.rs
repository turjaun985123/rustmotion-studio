//! Trust pack (Plan 3 domain H, H11 licensing/business):
//! license-expression model and a **local-first entitlement**
//! model. No payment, no hosted activation, no phone-home:
//! an entitlement is plain data evaluated offline against a
//! caller-supplied day number. The MIT core is never gated —
//! `validate` rejects any entitlement that tries to gate a
//! core feature, and `feature_allowed` returns `true` for
//! core features with no entitlement at all. That invariant
//! is the business-model boundary from
//! `docs/mega/product-licensing.md`, encoded.
//!
//! Complement, not duplicate: product slice wrote licensing
//! *docs* (RM-9526); plugin slice modelled per-package
//! license metadata (RM-9343). This module is the evaluable
//! policy those docs describe. Not legal advice; the
//! classification table is a conservative engineering aid.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Features that ship in the MIT core and must never be
/// entitlement-gated, in any tier, ever.
pub const CORE_FEATURES: &[&str] = &[
    "render",
    "edit",
    "rmscript",
    "export",
    "local-plugins",
    "templates",
    "web-runtime",
];

pub fn is_core_feature(feature: &str) -> bool {
    CORE_FEATURES.contains(&feature)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LicenseClass {
    Permissive,
    WeakCopyleft,
    StrongCopyleft,
    Proprietary,
    Unknown,
}

/// Conservative classification of common SPDX identifiers.
/// Anything unrecognised is `Unknown`, never assumed safe.
pub fn classify(spdx_id: &str) -> LicenseClass {
    match spdx_id {
        "MIT" | "Apache-2.0" | "BSD-2-Clause" | "BSD-3-Clause" | "ISC" | "Zlib"
        | "Unicode-DFS-2016" | "CC0-1.0" | "Unlicense" | "BSL-1.0" => {
            LicenseClass::Permissive
        }
        "MPL-2.0" | "LGPL-2.1-only" | "LGPL-3.0-only" | "EPL-2.0" | "OFL-1.1" => {
            LicenseClass::WeakCopyleft
        }
        "GPL-2.0-only" | "GPL-3.0-only" | "AGPL-3.0-only" | "CC-BY-SA-4.0" => {
            LicenseClass::StrongCopyleft
        }
        "LicenseRef-Proprietary" | "LicenseRef-Commercial" => LicenseClass::Proprietary,
        _ => LicenseClass::Unknown,
    }
}

/// Parsed SPDX-style expression: identifiers, `AND`, `OR`,
/// parentheses. `WITH` exceptions are deliberately not
/// supported yet — they parse as an error, not a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LicenseExpr {
    License(String),
    And(Box<LicenseExpr>, Box<LicenseExpr>),
    Or(Box<LicenseExpr>, Box<LicenseExpr>),
}

pub fn parse_license_expr(text: &str) -> Result<LicenseExpr, String> {
    let tokens = tokenize(text)?;
    let mut pos = 0usize;
    let expr = parse_or(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(format!("trailing tokens in license expression: {text}"));
    }
    Ok(expr)
}

fn tokenize(text: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch == '(' || ch == ')' {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            tokens.push(ch.to_string());
        } else if ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
        } else if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '.' | '+' | ':') {
            current.push(ch);
        } else {
            return Err(format!("invalid character '{ch}' in license expression"));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    if tokens.is_empty() {
        return Err("empty license expression".to_string());
    }
    Ok(tokens)
}

fn parse_or(tokens: &[String], pos: &mut usize) -> Result<LicenseExpr, String> {
    let mut lhs = parse_and(tokens, pos)?;
    while tokens.get(*pos).map(String::as_str) == Some("OR") {
        *pos += 1;
        let rhs = parse_and(tokens, pos)?;
        lhs = LicenseExpr::Or(Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_and(tokens: &[String], pos: &mut usize) -> Result<LicenseExpr, String> {
    let mut lhs = parse_atom(tokens, pos)?;
    while tokens.get(*pos).map(String::as_str) == Some("AND") {
        *pos += 1;
        let rhs = parse_atom(tokens, pos)?;
        lhs = LicenseExpr::And(Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_atom(tokens: &[String], pos: &mut usize) -> Result<LicenseExpr, String> {
    match tokens.get(*pos).map(String::as_str) {
        Some("(") => {
            *pos += 1;
            let inner = parse_or(tokens, pos)?;
            if tokens.get(*pos).map(String::as_str) != Some(")") {
                return Err("unbalanced parenthesis in license expression".to_string());
            }
            *pos += 1;
            Ok(inner)
        }
        Some("AND") | Some("OR") | Some(")") | None => {
            Err("expected license identifier".to_string())
        }
        Some("WITH") => Err("WITH exceptions are not supported yet".to_string()),
        Some(id) => {
            *pos += 1;
            Ok(LicenseExpr::License(id.to_string()))
        }
    }
}

impl LicenseExpr {
    pub fn licenses(&self) -> BTreeSet<String> {
        match self {
            LicenseExpr::License(id) => BTreeSet::from([id.clone()]),
            LicenseExpr::And(a, b) | LicenseExpr::Or(a, b) => {
                let mut set = a.licenses();
                set.extend(b.licenses());
                set
            }
        }
    }

    /// Is this expression satisfiable using only `allowed`
    /// licenses? `OR` needs one side, `AND` needs both.
    pub fn satisfied_by(&self, allowed: &BTreeSet<String>) -> bool {
        match self {
            LicenseExpr::License(id) => allowed.contains(id),
            LicenseExpr::And(a, b) => a.satisfied_by(allowed) && b.satisfied_by(allowed),
            LicenseExpr::Or(a, b) => a.satisfied_by(allowed) || b.satisfied_by(allowed),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Obligation {
    Attribution,
    IncludeLicenseText,
    MarkChanges,
    SourceDisclosure,
    SameLicense,
}

/// Conservative obligation union over every license named in
/// the expression. For `OR` this over-states (you may pick
/// one side) — deliberately: a checklist that over-asks is
/// safer than one that silently drops a duty.
pub fn obligations(expr: &LicenseExpr) -> BTreeSet<Obligation> {
    let mut set = BTreeSet::new();
    for id in expr.licenses() {
        match classify(&id) {
            LicenseClass::Permissive => {
                set.insert(Obligation::Attribution);
                set.insert(Obligation::IncludeLicenseText);
            }
            LicenseClass::WeakCopyleft => {
                set.insert(Obligation::Attribution);
                set.insert(Obligation::IncludeLicenseText);
                set.insert(Obligation::MarkChanges);
                set.insert(Obligation::SourceDisclosure);
            }
            LicenseClass::StrongCopyleft => {
                set.insert(Obligation::Attribution);
                set.insert(Obligation::IncludeLicenseText);
                set.insert(Obligation::MarkChanges);
                set.insert(Obligation::SourceDisclosure);
                set.insert(Obligation::SameLicense);
            }
            LicenseClass::Proprietary | LicenseClass::Unknown => {}
        }
    }
    set
}

/// Blockers for redistributing something under `expr`.
/// Empty vec = no blocker found by this model (not a legal
/// clearance). Unknown/proprietary always block: the engine
/// cannot clear rights it cannot name.
pub fn redistribution_blockers(
    expr: &LicenseExpr,
    commercial: bool,
    source_available: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    for id in expr.licenses() {
        match classify(&id) {
            LicenseClass::Unknown => {
                blockers.push(format!("unknown license '{id}': rights not established"))
            }
            LicenseClass::Proprietary => blockers.push(format!(
                "proprietary license '{id}': redistribution needs a separate grant"
            )),
            LicenseClass::StrongCopyleft if !source_available => blockers.push(format!(
                "strong copyleft '{id}' requires corresponding source availability"
            )),
            _ => {}
        }
    }
    let _ = commercial; // permissive/copyleft classes here allow commercial use
    blockers
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tier {
    /// MIT core only; no entitlement record needed.
    Community,
    /// Paid support / convenience services around the core.
    /// Modelled only — no payment or hosting exists.
    Supporter,
    Team,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entitlement {
    pub id: String,
    pub holder: String,
    pub tier: Tier,
    /// Non-core features/services granted (e.g. "priority-support").
    pub features: BTreeSet<String>,
    pub seats: u32,
    /// Days since epoch, caller-supplied for determinism.
    pub issued_day: i64,
    pub expires_day: Option<i64>,
    /// Offline grace after expiry; work never stops abruptly.
    pub grace_days: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntitlementStatus {
    Active,
    Grace { days_left: i64 },
    Expired,
    NotYetIssued,
}

impl Entitlement {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("entitlement id must not be empty".to_string());
        }
        if self.holder.trim().is_empty() {
            return Err("entitlement holder must not be empty".to_string());
        }
        if self.seats == 0 {
            return Err("entitlement must grant at least one seat".to_string());
        }
        if let Some(expires) = self.expires_day {
            if expires < self.issued_day {
                return Err("entitlement expires before it was issued".to_string());
            }
        }
        for feature in &self.features {
            if is_core_feature(feature) {
                return Err(format!(
                    "core feature '{feature}' must never be entitlement-gated"
                ));
            }
        }
        Ok(())
    }

    pub fn status(&self, now_day: i64) -> EntitlementStatus {
        if now_day < self.issued_day {
            return EntitlementStatus::NotYetIssued;
        }
        match self.expires_day {
            None => EntitlementStatus::Active,
            Some(expires) if now_day <= expires => EntitlementStatus::Active,
            Some(expires) => {
                let grace_end = expires + i64::from(self.grace_days);
                if now_day <= grace_end {
                    EntitlementStatus::Grace {
                        days_left: grace_end - now_day,
                    }
                } else {
                    EntitlementStatus::Expired
                }
            }
        }
    }

    pub fn seats_ok(&self, active_seats: u32) -> bool {
        active_seats <= self.seats
    }
}

/// The one gate every feature check goes through. Core
/// features are allowed with no entitlement, an expired
/// entitlement, anything — the MIT core cannot be switched
/// off by a licensing state.
pub fn feature_allowed(
    entitlement: Option<&Entitlement>,
    feature: &str,
    now_day: i64,
) -> bool {
    if is_core_feature(feature) {
        return true;
    }
    match entitlement {
        None => false,
        Some(ent) => {
            matches!(
                ent.status(now_day),
                EntitlementStatus::Active | EntitlementStatus::Grace { .. }
            ) && ent.features.contains(feature)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttributionEntry {
    pub component: String,
    pub license_expr: String,
    pub copyright: String,
}

pub fn validate_attribution(entries: &[AttributionEntry]) -> Vec<String> {
    let mut problems = Vec::new();
    for entry in entries {
        if entry.component.trim().is_empty() {
            problems.push("attribution entry with empty component".to_string());
        }
        if entry.copyright.trim().is_empty() {
            problems.push(format!("{}: missing copyright line", entry.component));
        }
        if let Err(err) = parse_license_expr(&entry.license_expr) {
            problems.push(format!("{}: {err}", entry.component));
        }
    }
    problems
}

/// Deterministic credits file: sorted by component, stable
/// across runs (D11 determinism for the attribution artifact).
pub fn render_attribution(entries: &[AttributionEntry]) -> String {
    let mut sorted: Vec<&AttributionEntry> = entries.iter().collect();
    sorted.sort_by(|a, b| a.component.cmp(&b.component));
    let mut out = String::from("Third-party components\n======================\n");
    for entry in sorted {
        out.push_str(&format!(
            "\n{} ({})\n{}\n",
            entry.component, entry.license_expr, entry.copyright
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entitlement() -> Entitlement {
        Entitlement {
            id: "ent-1".into(),
            holder: "Example Studio".into(),
            tier: Tier::Team,
            features: BTreeSet::from(["priority-support".to_string()]),
            seats: 5,
            issued_day: 100,
            expires_day: Some(465),
            grace_days: 30,
        }
    }

    #[test]
    fn parses_and_or_precedence_and_parens() {
        let expr = parse_license_expr("MIT OR Apache-2.0 AND OFL-1.1").unwrap();
        assert_eq!(expr.licenses().len(), 3);
        // AND binds tighter: MIT alone satisfies.
        assert!(expr.satisfied_by(&BTreeSet::from(["MIT".to_string()])));
        let grouped = parse_license_expr("(MIT OR Apache-2.0) AND OFL-1.1").unwrap();
        assert!(!grouped.satisfied_by(&BTreeSet::from(["MIT".to_string()])));
        assert!(grouped.satisfied_by(&BTreeSet::from([
            "MIT".to_string(),
            "OFL-1.1".to_string()
        ])));
    }

    #[test]
    fn rejects_malformed_expressions() {
        assert!(parse_license_expr("").is_err());
        assert!(parse_license_expr("MIT AND").is_err());
        assert!(parse_license_expr("(MIT").is_err());
        assert!(parse_license_expr("Apache-2.0 WITH LLVM-exception").is_err());
        assert!(parse_license_expr("MIT; rm").is_err());
    }

    #[test]
    fn unknown_and_proprietary_block_redistribution() {
        let unknown = parse_license_expr("LicenseRef-Mystery").unwrap();
        assert_eq!(redistribution_blockers(&unknown, true, true).len(), 1);
        let mit = parse_license_expr("MIT").unwrap();
        assert!(redistribution_blockers(&mit, true, false).is_empty());
        let gpl = parse_license_expr("GPL-3.0-only").unwrap();
        assert_eq!(redistribution_blockers(&gpl, false, false).len(), 1);
        assert!(redistribution_blockers(&gpl, false, true).is_empty());
    }

    #[test]
    fn obligations_cover_copyleft_duties() {
        let expr = parse_license_expr("MIT AND MPL-2.0").unwrap();
        let obs = obligations(&expr);
        assert!(obs.contains(&Obligation::Attribution));
        assert!(obs.contains(&Obligation::SourceDisclosure));
        assert!(!obs.contains(&Obligation::SameLicense));
    }

    #[test]
    fn core_features_are_never_gated() {
        for core in CORE_FEATURES {
            assert!(feature_allowed(None, core, 999_999));
        }
        let mut bad = entitlement();
        bad.features.insert("render".to_string());
        assert!(bad.validate().is_err());
    }

    #[test]
    fn entitlement_lifecycle_with_grace() {
        let ent = entitlement();
        assert!(ent.validate().is_ok());
        assert_eq!(ent.status(99), EntitlementStatus::NotYetIssued);
        assert_eq!(ent.status(465), EntitlementStatus::Active);
        assert_eq!(ent.status(470), EntitlementStatus::Grace { days_left: 25 });
        assert_eq!(ent.status(496), EntitlementStatus::Expired);
        assert!(feature_allowed(Some(&ent), "priority-support", 470));
        assert!(!feature_allowed(Some(&ent), "priority-support", 496));
        assert!(!feature_allowed(Some(&ent), "hosted-render", 200));
        assert!(ent.seats_ok(5));
        assert!(!ent.seats_ok(6));
    }

    #[test]
    fn attribution_is_sorted_and_validated() {
        let entries = vec![
            AttributionEntry {
                component: "zeta".into(),
                license_expr: "MIT".into(),
                copyright: "Copyright Z".into(),
            },
            AttributionEntry {
                component: "alpha".into(),
                license_expr: "OFL-1.1".into(),
                copyright: "".into(),
            },
        ];
        assert_eq!(validate_attribution(&entries).len(), 1);
        let rendered = render_attribution(&entries);
        assert!(rendered.find("alpha").unwrap() < rendered.find("zeta").unwrap());
    }
}
