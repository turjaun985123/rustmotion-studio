//! Plan 3 domain D20 (RM-5951..6000) — character validation pack.
//!
//! Pure logic: aggregate character preflight over data summaries
//! (skeleton, skinning, facial, clips, retarget, sim budgets)
//! into one report with severities and a pass/fail gate. Inputs
//! are plain summaries so any subsystem can feed it; the checks
//! here are the production rules, not re-implementations of each
//! subsystem's own validation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    /// Suggested fix, when known. Empty = no automated guidance.
    pub fix_hint: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterSummary {
    pub name: String,
    pub bone_count: usize,
    pub max_bone_depth: usize,
    pub roles_present: Vec<String>,
    pub vertex_count: usize,
    pub max_influences: usize,
    pub unweighted_vertices: usize,
    pub facial_channels: Vec<String>,
    pub clip_names: Vec<String>,
    pub clip_max_joint_angle_deg: f32,
    pub retarget_unmapped_roles: Vec<String>,
    pub foot_slide_m_s: f32,
    pub cloth_particles: usize,
    pub hair_strands: usize,
    pub particle_budget: usize,
    pub has_lods: bool,
    pub bind_height_m: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreflightReport {
    pub character: String,
    pub findings: Vec<PreflightFinding>,
    pub errors: usize,
    pub warnings: usize,
    pub passed: bool,
}

pub const REQUIRED_ROLES: &[&str] = &[
    "hips",
    "spine",
    "chest",
    "neck",
    "head",
    "upper_arm_l",
    "upper_arm_r",
    "forearm_l",
    "forearm_r",
    "hand_l",
    "hand_r",
    "thigh_l",
    "thigh_r",
    "shin_l",
    "shin_r",
    "foot_l",
    "foot_r",
];

pub const CORE_FACIAL: &[&str] = &["jaw_open", "eye_blink_l", "eye_blink_r"];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PreflightBudgets {
    pub max_bones: usize,
    pub max_depth: usize,
    pub max_influences: usize,
    pub max_cloth_particles: usize,
    pub max_hair_strands: usize,
    pub max_foot_slide_m_s: f32,
}

impl Default for PreflightBudgets {
    fn default() -> Self {
        Self {
            max_bones: 256,
            max_depth: 32,
            max_influences: 4,
            max_cloth_particles: 20_000,
            max_hair_strands: 2_000,
            max_foot_slide_m_s: 0.15,
        }
    }
}

fn finding(severity: Severity, code: &str, message: String, fix_hint: &str) -> PreflightFinding {
    PreflightFinding {
        severity,
        code: code.to_string(),
        message,
        fix_hint: fix_hint.to_string(),
    }
}

/// Run the full character preflight. Deterministic finding order:
/// skeleton, skinning, facial, clips, retarget, sim, scale.
pub fn preflight_character(
    summary: &CharacterSummary,
    budgets: &PreflightBudgets,
) -> PreflightReport {
    let mut findings = Vec::new();

    // Skeleton.
    if summary.bone_count == 0 {
        findings.push(finding(
            Severity::Error,
            "CHAR_NO_BONES",
            "character has no bones".into(),
            "run auto-rig or import a rigged asset",
        ));
    }
    if summary.bone_count > budgets.max_bones {
        findings.push(finding(
            Severity::Warning,
            "CHAR_BONE_BUDGET",
            format!(
                "{} bones exceeds budget {}",
                summary.bone_count, budgets.max_bones
            ),
            "build a rig LOD or remove helper bones",
        ));
    }
    if summary.max_bone_depth > budgets.max_depth {
        findings.push(finding(
            Severity::Warning,
            "CHAR_BONE_DEPTH",
            format!(
                "bone depth {} exceeds {}",
                summary.max_bone_depth, budgets.max_depth
            ),
            "flatten helper chains",
        ));
    }
    for role in REQUIRED_ROLES {
        if !summary.roles_present.iter().any(|r| r == role) {
            findings.push(finding(
                Severity::Error,
                "CHAR_MISSING_ROLE",
                format!("required role '{role}' is not mapped"),
                "map the bone role in the rig inspector",
            ));
        }
    }

    // Skinning.
    if summary.unweighted_vertices > 0 {
        findings.push(finding(
            Severity::Error,
            "CHAR_UNWEIGHTED_VERTICES",
            format!(
                "{} vertices have no bone weights",
                summary.unweighted_vertices
            ),
            "seed weights from auto-rig or paint them",
        ));
    }
    if summary.max_influences > budgets.max_influences {
        findings.push(finding(
            Severity::Warning,
            "CHAR_INFLUENCE_BUDGET",
            format!(
                "max {} influences exceeds budget {}",
                summary.max_influences, budgets.max_influences
            ),
            "prune influences to top-k and renormalize",
        ));
    }

    // Facial.
    for channel in CORE_FACIAL {
        if !summary.facial_channels.iter().any(|c| c == channel) {
            findings.push(finding(
                Severity::Warning,
                "CHAR_MISSING_FACIAL",
                format!("core facial channel '{channel}' missing; lip-sync/blink will be limited"),
                "add the channel or accept reduced facial range",
            ));
        }
    }

    // Clips.
    if summary.clip_names.is_empty() {
        findings.push(finding(
            Severity::Warning,
            "CHAR_NO_CLIPS",
            "character has no animation clips".into(),
            "retarget a locomotion set or author an idle",
        ));
    }
    if summary.clip_max_joint_angle_deg > 175.0 {
        findings.push(finding(
            Severity::Warning,
            "CHAR_JOINT_HYPEREXTENSION",
            format!(
                "a clip bends a joint to {:.0} degrees",
                summary.clip_max_joint_angle_deg
            ),
            "check joint limits on knees/elbows",
        ));
    }
    if summary.foot_slide_m_s > budgets.max_foot_slide_m_s {
        findings.push(finding(
            Severity::Warning,
            "CHAR_FOOT_SLIDE",
            format!(
                "foot slide {:.2} m/s exceeds {:.2}",
                summary.foot_slide_m_s, budgets.max_foot_slide_m_s
            ),
            "match playback rate to ground speed or enable foot planting",
        ));
    }

    // Retarget.
    for role in &summary.retarget_unmapped_roles {
        findings.push(finding(
            Severity::Warning,
            "CHAR_RETARGET_UNMAPPED",
            format!("source role '{role}' has no target bone; its motion is dropped"),
            "add the bone or accept the loss explicitly",
        ));
    }

    // Simulation budgets.
    if summary.cloth_particles > budgets.max_cloth_particles {
        findings.push(finding(
            Severity::Warning,
            "CHAR_CLOTH_BUDGET",
            format!(
                "{} cloth particles exceeds budget {}",
                summary.cloth_particles, budgets.max_cloth_particles
            ),
            "lower cloth resolution or use a lower tier",
        ));
    }
    if summary.hair_strands > budgets.max_hair_strands {
        findings.push(finding(
            Severity::Warning,
            "CHAR_HAIR_BUDGET",
            format!(
                "{} hair strands exceeds budget {}",
                summary.hair_strands, budgets.max_hair_strands
            ),
            "use guide strands with interpolation",
        ));
    }

    // Scale sanity (metres): catches centimetre-unit imports.
    if summary.bind_height_m > 0.0 && !(0.3..=3.0).contains(&summary.bind_height_m) {
        findings.push(finding(
            Severity::Error,
            "CHAR_SCALE_SUSPECT",
            format!(
                "bind height {:.2} m is outside humanoid range 0.3..3.0",
                summary.bind_height_m
            ),
            "check import units (cm vs m) and rescale",
        ));
    }
    if !summary.has_lods && summary.vertex_count > 100_000 {
        findings.push(finding(
            Severity::Info,
            "CHAR_NO_LODS",
            format!("{} vertices with no LODs", summary.vertex_count),
            "generate LODs for crowd/distance use",
        ));
    }

    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .count();
    PreflightReport {
        character: summary.name.clone(),
        passed: errors == 0,
        findings,
        errors,
        warnings,
    }
}

impl PreflightReport {
    /// Human/agent-readable rendering, one finding per line.
    pub fn render(&self) -> String {
        let mut out = format!(
            "character '{}': {} ({} errors, {} warnings)\n",
            self.character,
            if self.passed { "PASS" } else { "FAIL" },
            self.errors,
            self.warnings
        );
        for f in &self.findings {
            let level = match f.severity {
                Severity::Info => "info",
                Severity::Warning => "warn",
                Severity::Error => "error",
            };
            out.push_str(&format!("[{level}] {}: {}", f.code, f.message));
            if !f.fix_hint.is_empty() {
                out.push_str(&format!(" — fix: {}", f.fix_hint));
            }
            out.push('\n');
        }
        out
    }
}

/// Batch preflight with an aggregate gate (all must pass).
pub fn preflight_batch(
    summaries: &[CharacterSummary],
    budgets: &PreflightBudgets,
) -> (Vec<PreflightReport>, bool) {
    let reports: Vec<PreflightReport> = summaries
        .iter()
        .map(|s| preflight_character(s, budgets))
        .collect();
    let all_passed = reports.iter().all(|r| r.passed);
    (reports, all_passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good_character() -> CharacterSummary {
        CharacterSummary {
            name: "hero".into(),
            bone_count: 65,
            max_bone_depth: 8,
            roles_present: REQUIRED_ROLES.iter().map(|r| r.to_string()).collect(),
            vertex_count: 24_000,
            max_influences: 4,
            unweighted_vertices: 0,
            facial_channels: CORE_FACIAL.iter().map(|c| c.to_string()).collect(),
            clip_names: vec!["idle".into(), "walk".into()],
            clip_max_joint_angle_deg: 150.0,
            retarget_unmapped_roles: Vec::new(),
            foot_slide_m_s: 0.03,
            cloth_particles: 2_000,
            hair_strands: 400,
            particle_budget: 10_000,
            has_lods: true,
            bind_height_m: 1.72,
        }
    }

    #[test]
    fn good_character_passes_clean() {
        let report = preflight_character(&good_character(), &PreflightBudgets::default());
        assert!(report.passed);
        assert_eq!(report.errors, 0);
        assert_eq!(report.warnings, 0);
        assert!(report.render().contains("PASS"));
    }

    #[test]
    fn broken_character_fails_with_guidance() {
        let mut summary = good_character();
        summary.roles_present.retain(|r| r != "head");
        summary.unweighted_vertices = 120;
        summary.bind_height_m = 172.0; // centimetres!
        summary.foot_slide_m_s = 0.6;
        let report = preflight_character(&summary, &PreflightBudgets::default());
        assert!(!report.passed);
        assert_eq!(report.errors, 3);
        let codes: Vec<&str> = report.findings.iter().map(|f| f.code.as_str()).collect();
        assert!(codes.contains(&"CHAR_MISSING_ROLE"));
        assert!(codes.contains(&"CHAR_UNWEIGHTED_VERTICES"));
        assert!(codes.contains(&"CHAR_SCALE_SUSPECT"));
        assert!(codes.contains(&"CHAR_FOOT_SLIDE"));
        assert!(report.findings.iter().all(|f| !f.fix_hint.is_empty()));
    }

    #[test]
    fn batch_gate() {
        let mut bad = good_character();
        bad.name = "bad".into();
        bad.bone_count = 0;
        bad.roles_present.clear();
        let (reports, all_passed) =
            preflight_batch(&[good_character(), bad], &PreflightBudgets::default());
        assert_eq!(reports.len(), 2);
        assert!(!all_passed);
        assert!(reports[0].passed && !reports[1].passed);
    }
}
