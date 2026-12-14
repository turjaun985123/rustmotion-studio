//! H08 Partner integrations + H09 Community/governance +
//! H14 Migration services: partner contract matrix,
//! contribution/moderation/roadmap process models, and
//! reversible migration planning with loss reporting.
//! Complements `trust_governance` (proposal/vote/cert
//! shapes) with the operational registers those need, and
//! writes the WS19 partner-guideline / WS20 community
//! remainders as evaluable policy. No partner, forum or
//! migration pilot is claimed to exist.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

// ---------- H08: partner matrix ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartnerKind {
    Dcc,
    Web,
    Cloud,
    Agent,
    AssetProvider,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartnerStatus {
    Proposed,
    ContractDraft,
    Certified,
    Suspended,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Partner {
    pub id: String,
    pub kind: PartnerKind,
    pub status: PartnerStatus,
    pub contract_major: u32,
    pub capabilities: Vec<String>,
    pub conformance_passed: Option<bool>,
    pub marks_approved: bool,
    pub support_owner: Option<String>,
}

pub fn partner_problems(p: &Partner, current_contract_major: u32) -> Vec<String> {
    let mut out = Vec::new();
    if p.id.trim().is_empty() || p.capabilities.is_empty() {
        out.push("partner missing id or capabilities".into());
    }
    if p.status == PartnerStatus::Certified {
        if p.conformance_passed != Some(true) {
            out.push(format!("{}: certified without conformance pass", p.id));
        }
        if p.contract_major != current_contract_major {
            out.push(format!("{}: certified on stale contract major", p.id));
        }
        if p.support_owner.is_none() {
            out.push(format!("{}: certified without a support owner", p.id));
        }
    }
    if p.marks_approved && p.status != PartnerStatus::Certified {
        out.push(format!(
            "{}: compatibility marks used before certification",
            p.id
        ));
    }
    out
}

pub fn partner_matrix_problems(partners: &[Partner], current_contract_major: u32) -> Vec<String> {
    let mut out = Vec::new();
    let mut ids = BTreeSet::new();
    for p in partners {
        if !ids.insert(p.id.clone()) {
            out.push(format!("duplicate partner {}", p.id));
        }
        out.extend(partner_problems(p, current_contract_major));
    }
    out
}

// ---------- H09: governance operations ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ContributionArea {
    Engine,
    Renderer,
    Editor,
    Docs,
    Plugins,
    Templates,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContributionGuide {
    pub area: ContributionArea,
    pub setup: String,
    pub test_command: String,
    pub review_path: String,
    pub codeowners: Vec<String>,
}

pub fn guide_problems(g: &ContributionGuide) -> Vec<String> {
    let mut p = Vec::new();
    if g.setup.trim().is_empty() || g.test_command.trim().is_empty() {
        p.push(format!("{:?} guide missing setup or test command", g.area));
    }
    if g.codeowners.is_empty() {
        p.push(format!("{:?} guide has no code owners", g.area));
    }
    if g.review_path.trim().is_empty() {
        p.push(format!("{:?} guide has no review path", g.area));
    }
    p
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoadmapLabel {
    Now,
    Next,
    Later,
    NonGoal,
    BlockedHuman,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoadmapEntry {
    pub id: String,
    pub title: String,
    pub label: RoadmapLabel,
    pub owner: Option<String>,
    pub evidence: Option<String>,
    pub proof_artifact: Option<String>,
}

/// Executable roadmap rule (RM-2000): an entry labelled
/// Now/Next needs owner, evidence and proof artifact
/// before anyone may call it complete.
pub fn roadmap_problems(entries: &[RoadmapEntry]) -> Vec<String> {
    let mut p = Vec::new();
    for e in entries {
        if matches!(e.label, RoadmapLabel::Now | RoadmapLabel::Next) {
            if e.owner.is_none() {
                p.push(format!("{}: roadmap entry without owner", e.id));
            }
            if e.evidence.is_none() || e.proof_artifact.is_none() {
                p.push(format!(
                    "{}: roadmap entry without evidence/proof artifact",
                    e.id
                ));
            }
        }
        if e.label == RoadmapLabel::NonGoal && e.evidence.is_none() {
            p.push(format!("{}: non-goal without a recorded reason", e.id));
        }
    }
    p
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerationCase {
    pub id: String,
    pub reported_day: u32,
    pub actioned_day: Option<u32>,
    pub action: Option<String>,
    pub appeal_path_offered: bool,
}

pub fn moderation_problems(cases: &[ModerationCase], today: u32, target_days: u32) -> Vec<String> {
    let mut p = Vec::new();
    for c in cases {
        if c.actioned_day.is_none() && today.saturating_sub(c.reported_day) > target_days {
            p.push(format!("{}: moderation case unactioned past target", c.id));
        }
        if c.actioned_day.is_some() && c.action.is_none() {
            p.push(format!("{}: actioned without recording the action", c.id));
        }
        if c.actioned_day.is_some() && !c.appeal_path_offered {
            p.push(format!("{}: no appeal path offered", c.id));
        }
    }
    p
}

// ---------- H14: migration planning ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceTool {
    ThreeJs,
    Blender,
    Unity,
    Unreal,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MigrationLoss {
    pub feature: String,
    /// 0.0 (none) .. 1.0 (feature absent after migration).
    pub severity: f64,
    pub workaround: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MigrationPlan {
    pub source: SourceTool,
    pub scenes: usize,
    pub losses: Vec<MigrationLoss>,
    pub reversible: bool,
    pub comparison_render: Option<String>,
    pub generated_rmscript: bool,
}

pub fn migration_problems(plan: &MigrationPlan) -> Vec<String> {
    let mut p = Vec::new();
    if plan.scenes == 0 {
        p.push("migration plan covers no scenes".into());
    }
    if !plan.reversible {
        p.push("migration is not reversible; originals must be preserved".into());
    }
    if plan.comparison_render.is_none() {
        p.push("no before/after comparison render planned".into());
    }
    for loss in &plan.losses {
        if !(0.0..=1.0).contains(&loss.severity) {
            p.push(format!("{}: loss severity out of range", loss.feature));
        }
        if loss.severity > 0.5 && loss.workaround.is_none() {
            p.push(format!("{}: major loss without a workaround", loss.feature));
        }
        if loss.feature.trim().is_empty() {
            p.push("unnamed migration loss".into());
        }
    }
    p
}

/// Fidelity score in [0,1]: 1 minus mean loss severity.
/// An empty loss list scores 1 only when a comparison
/// render backs the claim; otherwise it is unproven.
pub fn migration_fidelity(plan: &MigrationPlan) -> Option<f64> {
    if plan.comparison_render.is_none() {
        return None;
    }
    if plan.losses.is_empty() {
        return Some(1.0);
    }
    let mean = plan.losses.iter().map(|l| l.severity).sum::<f64>() / plan.losses.len() as f64;
    Some((1.0 - mean).clamp(0.0, 1.0))
}

// ---------- Skill packaging/evals (RM-1989/1990) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillPackage {
    pub name: String,
    pub version: String,
    pub min_engine: String,
    pub install_check: bool,
    pub eval_scenarios: Vec<String>,
    pub evals_passed: Option<usize>,
}

pub fn skill_problems(s: &SkillPackage) -> Vec<String> {
    let mut p = Vec::new();
    if s.name.trim().is_empty() || s.version.trim().is_empty() || s.min_engine.trim().is_empty() {
        p.push("skill package missing name/version/min-engine".into());
    }
    if !s.install_check {
        p.push("skill has no install/version check".into());
    }
    for area in ["3d", "rigging", "render", "failure"] {
        if !s.eval_scenarios.iter().any(|e| e.contains(area)) {
            p.push(format!("skill evals missing {area} scenario"));
        }
    }
    match s.evals_passed {
        Some(n) if n < s.eval_scenarios.len() => p.push("skill evals not all passing".into()),
        None => p.push("skill evals not run".into()),
        _ => {}
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certified_partner_needs_conformance_and_owner() {
        let p = Partner {
            id: "dcc-x".into(),
            kind: PartnerKind::Dcc,
            status: PartnerStatus::Certified,
            contract_major: 1,
            capabilities: vec!["import".into()],
            conformance_passed: None,
            marks_approved: true,
            support_owner: None,
        };
        assert_eq!(partner_problems(&p, 2).len(), 3);
    }

    #[test]
    fn roadmap_now_needs_owner_evidence_proof() {
        let e = RoadmapEntry {
            id: "RM-1".into(),
            title: "x".into(),
            label: RoadmapLabel::Now,
            owner: None,
            evidence: None,
            proof_artifact: None,
        };
        assert_eq!(roadmap_problems(&[e]).len(), 2);
    }

    #[test]
    fn migration_fidelity_needs_comparison() {
        let mut plan = MigrationPlan {
            source: SourceTool::ThreeJs,
            scenes: 3,
            losses: vec![MigrationLoss {
                feature: "custom shader".into(),
                severity: 0.8,
                workaround: None,
            }],
            reversible: true,
            comparison_render: None,
            generated_rmscript: true,
        };
        assert!(migration_fidelity(&plan).is_none());
        assert!(!migration_problems(&plan).is_empty());
        plan.comparison_render = Some("compare.png".into());
        plan.losses[0].workaround = Some("material graph".into());
        assert!(migration_problems(&plan).is_empty());
        assert!((migration_fidelity(&plan).unwrap() - 0.2).abs() < 1e-9);
    }

    #[test]
    fn skill_and_moderation_rules() {
        let s = SkillPackage {
            name: "rustmotion-control".into(),
            version: "1".into(),
            min_engine: "0.2".into(),
            install_check: true,
            eval_scenarios: vec!["3d scene".into()],
            evals_passed: None,
        };
        assert!(skill_problems(&s).len() >= 3);
        let c = ModerationCase {
            id: "m1".into(),
            reported_day: 0,
            actioned_day: Some(1),
            action: None,
            appeal_path_offered: false,
        };
        assert_eq!(moderation_problems(&[c], 2, 3).len(), 2);
    }
}
