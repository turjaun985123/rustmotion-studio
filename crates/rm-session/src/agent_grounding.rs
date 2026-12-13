//! Agentic Studio pack (Plan 3, domain A): visual grounding,
//! scene inspection/reasoning, rig/animation reasoning.
//!
//! Covers A06 (visual grounding and reference analysis,
//! RM-2251..RM-2300), A07 (scene inspection and reasoning,
//! RM-2301..RM-2350) and A08 (rig and animation reasoning,
//! RM-2351..RM-2400) at the pure-logic layer. Phase A
//! write-all: not yet wired into `lib.rs`; Phase B adds the
//! `mod` line and runs CI. Self-contained (std + serde).
//!
//! Outcome (D01): reference images and renders become
//! measurable constraints with tolerances, and agents inspect
//! hierarchy/materials/cameras/skeletons/weights through plain
//! data queries before editing — reasoning over numbers, not
//! vibes. Non-goals: image processing or ML inference; callers
//! supply measurements, this layer judges them (D11).
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const AGENT_GROUNDING_SCHEMA_VERSION: u32 = 1;

// ----------------------------------------------------------------
// A06: reference constraints
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    /// Subject occupies this fraction of frame width/area.
    SubjectCoverage,
    /// Horizon height as fraction of frame height (0=top).
    HorizonHeight,
    /// Mean luminance 0..=1.
    MeanLuminance,
    /// Dominant hue degrees 0..360 (circular comparison).
    DominantHue,
    /// Camera focal length, mm.
    FocalLengthMm,
    /// Subject headroom fraction.
    Headroom,
    /// Count of visible characters.
    CharacterCount,
}

impl ConstraintKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            ConstraintKind::SubjectCoverage => "subject_coverage",
            ConstraintKind::HorizonHeight => "horizon_height",
            ConstraintKind::MeanLuminance => "mean_luminance",
            ConstraintKind::DominantHue => "dominant_hue",
            ConstraintKind::FocalLengthMm => "focal_length_mm",
            ConstraintKind::Headroom => "headroom",
            ConstraintKind::CharacterCount => "character_count",
        }
    }

    fn is_circular(&self) -> bool {
        matches!(self, ConstraintKind::DominantHue)
    }
}

/// One measurable visual constraint from a reference (D02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenceConstraint {
    pub kind: ConstraintKind,
    pub target: f64,
    /// Absolute tolerance; must be finite and >= 0.
    pub tolerance: f64,
    /// Where the constraint came from (D15 provenance), e.g.
    /// "reference:board-03" or "intent:golden-hour".
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConstraintVerdict {
    pub kind: ConstraintKind,
    pub target: f64,
    pub measured: f64,
    pub delta: f64,
    pub within_tolerance: bool,
    pub source: String,
}

/// Judge measurements against reference constraints. Missing
/// or non-finite measurements fail closed (reported as not
/// within tolerance with NaN-free delta), never pass silently
/// (D09). Hue deltas wrap around 360.
pub fn evaluate_constraints(
    constraints: &[ReferenceConstraint],
    measurements: &[(ConstraintKind, f64)],
) -> Vec<ConstraintVerdict> {
    constraints
        .iter()
        .map(|constraint| {
            let measured = measurements
                .iter()
                .find(|(kind, _)| *kind == constraint.kind)
                .map(|(_, value)| *value);
            match measured {
                Some(value) if value.is_finite() && constraint.target.is_finite() => {
                    let raw = (value - constraint.target).abs();
                    let delta = if constraint.kind.is_circular() {
                        let wrapped = raw % 360.0;
                        wrapped.min(360.0 - wrapped)
                    } else {
                        raw
                    };
                    ConstraintVerdict {
                        kind: constraint.kind,
                        target: constraint.target,
                        measured: value,
                        delta,
                        within_tolerance: constraint.tolerance.is_finite()
                            && constraint.tolerance >= 0.0
                            && delta <= constraint.tolerance,
                        source: constraint.source.clone(),
                    }
                }
                _ => ConstraintVerdict {
                    kind: constraint.kind,
                    target: constraint.target,
                    measured: 0.0,
                    delta: f64::INFINITY,
                    within_tolerance: false,
                    source: constraint.source.clone(),
                },
            }
        })
        .collect()
}

/// Fraction of constraints satisfied, 0..=1. Empty set = 1.0
/// (nothing demanded), documented rather than surprising.
pub fn constraint_score(verdicts: &[ConstraintVerdict]) -> f64 {
    if verdicts.is_empty() {
        return 1.0;
    }
    let passed = verdicts.iter().filter(|v| v.within_tolerance).count();
    passed as f64 / verdicts.len() as f64
}

// ----------------------------------------------------------------
// A07: scene inspection and reasoning
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneNodeKind {
    Group,
    Mesh,
    Camera,
    Light,
    Character,
    Prop,
    Audio,
    Other,
}

/// Plain-data scene node snapshot an agent reasons over (D02).
/// Uids are stable references (D03); parents reference uids.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneNodeInfo {
    pub uid: String,
    pub name: String,
    pub kind: SceneNodeKind,
    pub parent_uid: Option<String>,
    pub visible: bool,
    pub material_id: Option<String>,
    /// Uids this node depends on beyond parenting (constraints,
    /// look-at targets, attachment sockets).
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneReasoningError {
    DuplicateUid(String),
    UnknownParent { uid: String, parent: String },
    UnknownDependency { uid: String, dependency: String },
    Cycle(Vec<String>),
    UnknownUid(String),
}

impl SceneReasoningError {
    pub fn code(&self) -> &'static str {
        match self {
            SceneReasoningError::DuplicateUid(_) => "agent.duplicate_uid",
            SceneReasoningError::UnknownParent { .. } => "agent.unknown_parent",
            SceneReasoningError::UnknownDependency { .. } => "agent.unknown_dependency",
            SceneReasoningError::Cycle(_) => "agent.scene_cycle",
            SceneReasoningError::UnknownUid(_) => "agent.unknown_uid",
        }
    }
}

impl std::fmt::Display for SceneReasoningError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.code())
    }
}

impl std::error::Error for SceneReasoningError {}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SceneSummary {
    pub total_nodes: usize,
    pub cameras: usize,
    pub lights: usize,
    pub characters: usize,
    pub hidden_nodes: usize,
    pub max_depth: usize,
    pub roots: Vec<String>,
}

/// Validate and summarize a scene snapshot (A07 core, D09).
pub fn summarize_scene(nodes: &[SceneNodeInfo]) -> Result<SceneSummary, SceneReasoningError> {
    for (i, node) in nodes.iter().enumerate() {
        if nodes[..i].iter().any(|n| n.uid == node.uid) {
            return Err(SceneReasoningError::DuplicateUid(node.uid.clone()));
        }
        if let Some(parent) = &node.parent_uid {
            if !nodes.iter().any(|n| &n.uid == parent) {
                return Err(SceneReasoningError::UnknownParent {
                    uid: node.uid.clone(),
                    parent: parent.clone(),
                });
            }
        }
        for dep in &node.depends_on {
            if !nodes.iter().any(|n| &n.uid == dep) {
                return Err(SceneReasoningError::UnknownDependency {
                    uid: node.uid.clone(),
                    dependency: dep.clone(),
                });
            }
        }
    }
    let mut summary = SceneSummary {
        total_nodes: nodes.len(),
        ..SceneSummary::default()
    };
    for node in nodes {
        match node.kind {
            SceneNodeKind::Camera => summary.cameras += 1,
            SceneNodeKind::Light => summary.lights += 1,
            SceneNodeKind::Character => summary.characters += 1,
            _ => {}
        }
        if !node.visible {
            summary.hidden_nodes += 1;
        }
        if node.parent_uid.is_none() {
            summary.roots.push(node.uid.clone());
        }
        summary.max_depth = summary.max_depth.max(depth_of(nodes, &node.uid)?);
    }
    summary.roots.sort();
    Ok(summary)
}

/// Depth of a node (root = 0), cycle-safe (D24).
pub fn depth_of(nodes: &[SceneNodeInfo], uid: &str) -> Result<usize, SceneReasoningError> {
    let mut depth = 0usize;
    let mut current = uid.to_string();
    let mut visited: Vec<String> = Vec::new();
    loop {
        if visited.contains(&current) {
            visited.push(current);
            return Err(SceneReasoningError::Cycle(visited));
        }
        visited.push(current.clone());
        let node = nodes
            .iter()
            .find(|n| n.uid == current)
            .ok_or_else(|| SceneReasoningError::UnknownUid(current.clone()))?;
        match &node.parent_uid {
            Some(parent) => {
                depth += 1;
                if depth > nodes.len() {
                    return Err(SceneReasoningError::Cycle(visited));
                }
                current = parent.clone();
            }
            None => return Ok(depth),
        }
    }
}

/// All descendants of a node (excluding itself), sorted by uid
/// for deterministic output (D11).
pub fn descendants(nodes: &[SceneNodeInfo], uid: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut frontier: Vec<String> = vec![uid.to_string()];
    while let Some(parent) = frontier.pop() {
        for node in nodes {
            if node.parent_uid.as_deref() == Some(parent.as_str())
                && !found.contains(&node.uid)
            {
                found.push(node.uid.clone());
                frontier.push(node.uid.clone());
            }
        }
    }
    found.sort();
    found
}

/// Everything that would be affected by editing/removing a
/// node: descendants plus nodes that depend on it (directly or
/// through their own descendants). This is the blast-radius
/// query an agent must run before a destructive edit (A07/A12).
pub fn blast_radius(nodes: &[SceneNodeInfo], uid: &str) -> Vec<String> {
    let mut affected: Vec<String> = descendants(nodes, uid);
    let mut frontier: Vec<String> = vec![uid.to_string()];
    frontier.extend(affected.iter().cloned());
    while let Some(target) = frontier.pop() {
        for node in nodes {
            if node.depends_on.contains(&target)
                && node.uid != uid
                && !affected.contains(&node.uid)
            {
                affected.push(node.uid.clone());
                frontier.push(node.uid.clone());
                for child in descendants(nodes, &node.uid) {
                    if !affected.contains(&child) {
                        affected.push(child.clone());
                        frontier.push(child);
                    }
                }
            }
        }
    }
    affected.sort();
    affected
}

/// Nodes sharing a material — editing the material affects all
/// of them (A07 reasoning fixture).
pub fn material_users(nodes: &[SceneNodeInfo], material_id: &str) -> Vec<String> {
    let mut users: Vec<String> = nodes
        .iter()
        .filter(|n| n.material_id.as_deref() == Some(material_id))
        .map(|n| n.uid.clone())
        .collect();
    users.sort();
    users
}

// ----------------------------------------------------------------
// A08: rig and animation reasoning
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoneInfo {
    pub name: String,
    pub parent: Option<String>,
    pub length: f64,
    /// Joint angle limits in degrees (min, max), if limited.
    pub limit_degrees: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RigIssue {
    pub code: String,
    pub bone: String,
    pub message: String,
}

/// Inspect a skeleton before editing (A08, D09): duplicate
/// names, unknown parents, non-positive/non-finite lengths,
/// inverted limits, cycles, missing root.
pub fn inspect_rig(bones: &[BoneInfo]) -> Vec<RigIssue> {
    let mut issues = Vec::new();
    if bones.is_empty() {
        issues.push(RigIssue {
            code: "agent.empty_rig".to_string(),
            bone: String::new(),
            message: "rig has no bones".to_string(),
        });
        return issues;
    }
    if !bones.iter().any(|b| b.parent.is_none()) {
        issues.push(RigIssue {
            code: "agent.rig_no_root".to_string(),
            bone: String::new(),
            message: "rig has no root bone".to_string(),
        });
    }
    for (i, bone) in bones.iter().enumerate() {
        if bones[..i].iter().any(|b| b.name == bone.name) {
            issues.push(RigIssue {
                code: "agent.duplicate_bone".to_string(),
                bone: bone.name.clone(),
                message: format!("duplicate bone '{}'", bone.name),
            });
        }
        if let Some(parent) = &bone.parent {
            if !bones.iter().any(|b| &b.name == parent) {
                issues.push(RigIssue {
                    code: "agent.unknown_bone_parent".to_string(),
                    bone: bone.name.clone(),
                    message: format!("parent '{parent}' does not exist"),
                });
            }
            if parent == &bone.name {
                issues.push(RigIssue {
                    code: "agent.bone_self_parent".to_string(),
                    bone: bone.name.clone(),
                    message: "bone is its own parent".to_string(),
                });
            }
        }
        if !bone.length.is_finite() || bone.length <= 0.0 {
            issues.push(RigIssue {
                code: "agent.invalid_bone_length".to_string(),
                bone: bone.name.clone(),
                message: format!("bone length {} is not positive", bone.length),
            });
        }
        if let Some((min, max)) = bone.limit_degrees {
            if !min.is_finite() || !max.is_finite() || min > max {
                issues.push(RigIssue {
                    code: "agent.inverted_joint_limit".to_string(),
                    bone: bone.name.clone(),
                    message: format!("joint limit ({min}, {max}) is inverted"),
                });
            }
        }
    }
    issues
}

/// Total reach of a bone chain (sum of lengths), following
/// parent links from `tip` to the root. `None` on unknown
/// bone or cycle.
pub fn chain_reach(bones: &[BoneInfo], tip: &str) -> Option<f64> {
    let mut total = 0.0;
    let mut current = tip.to_string();
    let mut visited: Vec<String> = Vec::new();
    loop {
        if visited.contains(&current) {
            return None;
        }
        visited.push(current.clone());
        let bone = bones.iter().find(|b| b.name == current)?;
        if !bone.length.is_finite() {
            return None;
        }
        total += bone.length;
        match &bone.parent {
            Some(parent) => current = parent.clone(),
            None => return Some(total),
        }
    }
}

/// Can an IK chain plausibly reach a target at `distance`?
/// Reachable when distance <= total chain length (and >= 0).
/// Deliberately conservative: joint limits can only shrink
/// the reachable set, so `false` is certain, `true` means
/// "worth attempting" (documented, D26).
pub fn ik_reachable(bones: &[BoneInfo], tip: &str, distance: f64) -> bool {
    if !distance.is_finite() || distance < 0.0 {
        return false;
    }
    chain_reach(bones, tip)
        .map(|reach| distance <= reach + 1e-9)
        .unwrap_or(false)
}

/// Validate skin weights for one vertex: non-negative, finite,
/// sum to 1 within tolerance, at most `max_influences` bones.
pub fn validate_weights(weights: &[(String, f64)], max_influences: usize) -> Vec<RigIssue> {
    let mut issues = Vec::new();
    let issue = |code: &str, message: String| RigIssue {
        code: code.to_string(),
        bone: String::new(),
        message,
    };
    if weights.is_empty() {
        issues.push(issue("agent.no_weights", "vertex has no bone weights".to_string()));
        return issues;
    }
    if weights.len() > max_influences.max(1) {
        issues.push(issue(
            "agent.too_many_influences",
            format!("{} influences, limit {}", weights.len(), max_influences),
        ));
    }
    let mut sum = 0.0;
    for (bone, weight) in weights {
        if !weight.is_finite() || *weight < 0.0 {
            issues.push(RigIssue {
                code: "agent.invalid_weight".to_string(),
                bone: bone.clone(),
                message: format!("weight {weight} for '{bone}' is invalid"),
            });
        } else {
            sum += weight;
        }
    }
    if (sum - 1.0).abs() > 1e-4 {
        issues.push(issue(
            "agent.weights_not_normalized",
            format!("weights sum to {sum:.4}, expected 1.0"),
        ));
    }
    issues
}

/// Pose validation: joint angles against limits. Returns one
/// issue per violated or unknown joint (A08 pose fixtures).
pub fn validate_pose(bones: &[BoneInfo], angles_degrees: &[(String, f64)]) -> Vec<RigIssue> {
    let mut issues = Vec::new();
    for (name, angle) in angles_degrees {
        match bones.iter().find(|b| &b.name == name) {
            None => issues.push(RigIssue {
                code: "agent.unknown_joint".to_string(),
                bone: name.clone(),
                message: format!("joint '{name}' is not in the rig"),
            }),
            Some(bone) => {
                if !angle.is_finite() {
                    issues.push(RigIssue {
                        code: "agent.invalid_joint_angle".to_string(),
                        bone: name.clone(),
                        message: "joint angle is not finite".to_string(),
                    });
                } else if let Some((min, max)) = bone.limit_degrees {
                    if *angle < min || *angle > max {
                        issues.push(RigIssue {
                            code: "agent.joint_limit_exceeded".to_string(),
                            bone: name.clone(),
                            message: format!("angle {angle} outside [{min}, {max}]"),
                        });
                    }
                }
            }
        }
    }
    issues
}

/// Retarget feasibility: fraction of source bones present in
/// the target rig, plus the missing names (A08). 1.0 = full
/// mapping; below 0.5 the retarget will visibly break.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetargetReport {
    pub coverage: f64,
    pub mapped: Vec<String>,
    pub missing: Vec<String>,
}

pub fn retarget_report(source: &[BoneInfo], target: &[BoneInfo]) -> RetargetReport {
    let mut mapped = Vec::new();
    let mut missing = Vec::new();
    for bone in source {
        if target.iter().any(|t| t.name == bone.name) {
            mapped.push(bone.name.clone());
        } else {
            missing.push(bone.name.clone());
        }
    }
    mapped.sort();
    missing.sort();
    let coverage = if source.is_empty() {
        0.0
    } else {
        mapped.len() as f64 / source.len() as f64
    };
    RetargetReport {
        coverage,
        mapped,
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(uid: &str, kind: SceneNodeKind, parent: Option<&str>) -> SceneNodeInfo {
        SceneNodeInfo {
            uid: uid.to_string(),
            name: uid.to_string(),
            kind,
            parent_uid: parent.map(|p| p.to_string()),
            visible: true,
            material_id: None,
            depends_on: Vec::new(),
        }
    }

    fn scene() -> Vec<SceneNodeInfo> {
        let mut fox = node("fox", SceneNodeKind::Character, Some("root"));
        fox.material_id = Some("fur".to_string());
        let mut tail = node("tail", SceneNodeKind::Mesh, Some("fox"));
        tail.material_id = Some("fur".to_string());
        let mut cam = node("cam", SceneNodeKind::Camera, Some("root"));
        cam.depends_on = vec!["fox".to_string()];
        vec![
            node("root", SceneNodeKind::Group, None),
            fox,
            tail,
            cam,
            node("sun", SceneNodeKind::Light, Some("root")),
        ]
    }

    #[test]
    fn constraints_judged_with_hue_wrap() {
        let constraints = vec![
            ReferenceConstraint {
                kind: ConstraintKind::SubjectCoverage,
                target: 0.4,
                tolerance: 0.05,
                source: "ref".to_string(),
            },
            ReferenceConstraint {
                kind: ConstraintKind::DominantHue,
                target: 355.0,
                tolerance: 10.0,
                source: "ref".to_string(),
            },
            ReferenceConstraint {
                kind: ConstraintKind::MeanLuminance,
                target: 0.5,
                tolerance: 0.1,
                source: "ref".to_string(),
            },
        ];
        let verdicts = evaluate_constraints(
            &constraints,
            &[
                (ConstraintKind::SubjectCoverage, 0.44),
                (ConstraintKind::DominantHue, 4.0),
            ],
        );
        assert!(verdicts[0].within_tolerance);
        assert!(verdicts[1].within_tolerance); // 355 -> 4 wraps to 9
        assert!(!verdicts[2].within_tolerance); // missing fails closed
        assert!((constraint_score(&verdicts) - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn scene_summary_and_queries() {
        let nodes = scene();
        let summary = summarize_scene(&nodes).unwrap();
        assert_eq!(summary.total_nodes, 5);
        assert_eq!(summary.cameras, 1);
        assert_eq!(summary.lights, 1);
        assert_eq!(summary.max_depth, 2);
        assert_eq!(descendants(&nodes, "fox"), vec!["tail".to_string()]);
        // Editing fox affects tail (child) and cam (depends_on).
        assert_eq!(
            blast_radius(&nodes, "fox"),
            vec!["cam".to_string(), "tail".to_string()]
        );
        assert_eq!(material_users(&nodes, "fur").len(), 2);
    }

    #[test]
    fn scene_validation_errors() {
        let dup = vec![
            node("a", SceneNodeKind::Group, None),
            node("a", SceneNodeKind::Group, None),
        ];
        assert!(matches!(
            summarize_scene(&dup),
            Err(SceneReasoningError::DuplicateUid(_))
        ));
        let orphan = vec![node("a", SceneNodeKind::Mesh, Some("ghost"))];
        assert!(matches!(
            summarize_scene(&orphan),
            Err(SceneReasoningError::UnknownParent { .. })
        ));
        let cycle = vec![
            node("a", SceneNodeKind::Group, Some("b")),
            node("b", SceneNodeKind::Group, Some("a")),
        ];
        assert!(matches!(
            summarize_scene(&cycle),
            Err(SceneReasoningError::Cycle(_))
        ));
    }

    fn rig() -> Vec<BoneInfo> {
        vec![
            BoneInfo {
                name: "hips".to_string(),
                parent: None,
                length: 0.2,
                limit_degrees: None,
            },
            BoneInfo {
                name: "spine".to_string(),
                parent: Some("hips".to_string()),
                length: 0.3,
                limit_degrees: Some((-30.0, 30.0)),
            },
            BoneInfo {
                name: "arm".to_string(),
                parent: Some("spine".to_string()),
                length: 0.5,
                limit_degrees: Some((-170.0, 170.0)),
            },
        ]
    }

    #[test]
    fn rig_inspection_and_reach() {
        assert!(inspect_rig(&rig()).is_empty());
        assert_eq!(chain_reach(&rig(), "arm"), Some(1.0));
        assert!(ik_reachable(&rig(), "arm", 0.9));
        assert!(!ik_reachable(&rig(), "arm", 1.5));
        assert!(!ik_reachable(&rig(), "ghost", 0.1));
        let mut bad = rig();
        bad[1].length = -1.0;
        bad[2].limit_degrees = Some((10.0, -10.0));
        let codes: Vec<String> = inspect_rig(&bad).iter().map(|i| i.code.clone()).collect();
        assert!(codes.contains(&"agent.invalid_bone_length".to_string()));
        assert!(codes.contains(&"agent.inverted_joint_limit".to_string()));
    }

    #[test]
    fn weights_and_pose_validation() {
        let good = vec![("arm".to_string(), 0.7), ("spine".to_string(), 0.3)];
        assert!(validate_weights(&good, 4).is_empty());
        let bad = vec![("arm".to_string(), 0.7)];
        assert!(validate_weights(&bad, 4)
            .iter()
            .any(|i| i.code == "agent.weights_not_normalized"));
        assert!(validate_pose(&rig(), &[("spine".to_string(), 10.0)]).is_empty());
        let issues = validate_pose(
            &rig(),
            &[("spine".to_string(), 90.0), ("wing".to_string(), 0.0)],
        );
        assert_eq!(issues.len(), 2);
    }

    #[test]
    fn retarget_coverage() {
        let target = vec![rig()[0].clone(), rig()[1].clone()];
        let report = retarget_report(&rig(), &target);
        assert!((report.coverage - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(report.missing, vec!["arm".to_string()]);
    }
}
