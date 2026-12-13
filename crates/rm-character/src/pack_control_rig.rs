//! Plan 3 domain D03 (RM-5101..5150) — rig builder & control rigs.
//!
//! Pure logic: animator-facing controls bound to bones, FK/IK
//! switch blending, space switching, picker shapes as data, and
//! composable templates (biped / quadruped / chain). No DCC needed
//! to build or inspect a control rig.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlKind {
    Fk,
    IkTarget,
    PoleVector,
    Root,
    Cog, // centre of gravity
    Twist,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickerShape {
    Circle,
    Square,
    Diamond,
    Arrow,
    Cross,
    Sphere,
    Box,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackControl {
    pub id: String,
    pub label: String,
    pub kind: ControlKind,
    /// Bone role this control drives (role, not index: survives
    /// skeleton reordering).
    pub drives_role: String,
    pub shape: PickerShape,
    /// RGB 0..1 picker colour; side convention L blue / R red /
    /// centre yellow is provided by `side_colour`.
    pub colour: [f32; 3],
    pub size: f32,
    pub locked_channels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IkChainBinding {
    pub id: String,
    pub root_role: String,
    pub mid_role: String,
    pub end_role: String,
    pub target_control: String,
    pub pole_control: String,
    /// 0 = pure FK, 1 = pure IK.
    pub ik_blend: f32,
    pub stretch: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PackControlRig {
    pub name: String,
    pub controls: Vec<PackControl>,
    pub ik_chains: Vec<IkChainBinding>,
    /// Named attribute defaults (e.g. "ik_blend_arm_l" -> 1.0).
    pub attributes: BTreeMap<String, f32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlRigIssue {
    DuplicateControl { id: String },
    UnknownTargetControl { chain: String, control: String },
    UnknownPoleControl { chain: String, control: String },
    BlendOutOfRange { chain: String },
    BadSize { control: String },
    EmptyDrivesRole { control: String },
}

impl ControlRigIssue {
    pub fn code(&self) -> &'static str {
        match self {
            ControlRigIssue::DuplicateControl { .. } => "CTRL_DUPLICATE",
            ControlRigIssue::UnknownTargetControl { .. } => "CTRL_UNKNOWN_TARGET",
            ControlRigIssue::UnknownPoleControl { .. } => "CTRL_UNKNOWN_POLE",
            ControlRigIssue::BlendOutOfRange { .. } => "CTRL_BLEND_RANGE",
            ControlRigIssue::BadSize { .. } => "CTRL_BAD_SIZE",
            ControlRigIssue::EmptyDrivesRole { .. } => "CTRL_EMPTY_ROLE",
        }
    }
}

impl PackControlRig {
    pub fn validate(&self) -> Vec<ControlRigIssue> {
        let mut issues = Vec::new();
        let mut seen: Vec<&str> = Vec::new();
        for control in &self.controls {
            if seen.contains(&control.id.as_str()) {
                issues.push(ControlRigIssue::DuplicateControl {
                    id: control.id.clone(),
                });
            }
            seen.push(control.id.as_str());
            if !(control.size > 0.0) || !control.size.is_finite() {
                issues.push(ControlRigIssue::BadSize {
                    control: control.id.clone(),
                });
            }
            if control.drives_role.is_empty() && control.kind != ControlKind::Custom {
                issues.push(ControlRigIssue::EmptyDrivesRole {
                    control: control.id.clone(),
                });
            }
        }
        for chain in &self.ik_chains {
            if !seen.contains(&chain.target_control.as_str()) {
                issues.push(ControlRigIssue::UnknownTargetControl {
                    chain: chain.id.clone(),
                    control: chain.target_control.clone(),
                });
            }
            if !seen.contains(&chain.pole_control.as_str()) {
                issues.push(ControlRigIssue::UnknownPoleControl {
                    chain: chain.id.clone(),
                    control: chain.pole_control.clone(),
                });
            }
            if !(0.0..=1.0).contains(&chain.ik_blend) {
                issues.push(ControlRigIssue::BlendOutOfRange {
                    chain: chain.id.clone(),
                });
            }
        }
        issues
    }

    pub fn control(&self, id: &str) -> Option<&PackControl> {
        self.controls.iter().find(|c| c.id == id)
    }

    /// Merge another rig fragment (composition): later fragment
    /// wins on duplicate control IDs, chains append, attributes
    /// override. Returns the IDs that were replaced.
    pub fn compose(&mut self, other: PackControlRig) -> Vec<String> {
        let mut replaced = Vec::new();
        for control in other.controls {
            if let Some(slot) = self.controls.iter_mut().find(|c| c.id == control.id) {
                replaced.push(control.id.clone());
                *slot = control;
            } else {
                self.controls.push(control);
            }
        }
        self.ik_chains.extend(other.ik_chains);
        for (k, v) in other.attributes {
            self.attributes.insert(k, v);
        }
        replaced
    }
}

/// Side colour convention: left blue, right red, centre yellow.
pub fn side_colour(id: &str) -> [f32; 3] {
    if id.ends_with("_l") || id.ends_with(".L") {
        [0.2, 0.4, 1.0]
    } else if id.ends_with("_r") || id.ends_with(".R") {
        [1.0, 0.25, 0.2]
    } else {
        [1.0, 0.85, 0.2]
    }
}

/// FK/IK switch: blend two poses (per-bone local quaternions and
/// translations) by the chain's ik_blend. Poses are parallel arrays
/// keyed by bone index; mismatched lengths blend the common prefix
/// and keep the FK tail (documented, never panics).
pub fn blend_fk_ik(
    fk_rot: &[[f32; 4]],
    ik_rot: &[[f32; 4]],
    fk_pos: &[[f32; 3]],
    ik_pos: &[[f32; 3]],
    blend: f32,
) -> (Vec<[f32; 4]>, Vec<[f32; 3]>) {
    let t = blend.clamp(0.0, 1.0);
    let rot: Vec<[f32; 4]> = fk_rot
        .iter()
        .enumerate()
        .map(|(i, f)| match ik_rot.get(i) {
            Some(k) => slerp(*f, *k, t),
            None => *f,
        })
        .collect();
    let pos: Vec<[f32; 3]> = fk_pos
        .iter()
        .enumerate()
        .map(|(i, f)| match ik_pos.get(i) {
            Some(k) => [
                f[0] + (k[0] - f[0]) * t,
                f[1] + (k[1] - f[1]) * t,
                f[2] + (k[2] - f[2]) * t,
            ],
            None => *f,
        })
        .collect();
    (rot, pos)
}

/// Snap-match for FK/IK switching: given the current FK end-effector
/// world position, the IK target value that produces no pop is that
/// same position (identity in world space). Provided as a named
/// operation so editor/agent surfaces share the semantics.
pub fn ik_snap_target(fk_end_world: [f32; 3]) -> [f32; 3] {
    fk_end_world
}

/// Space switching: express a world transform in a parent space
/// (translation + rotation only) and back. Used when a hand control
/// switches between world / chest / head space without popping.
pub fn world_to_space(world_pos: [f32; 3], space_pos: [f32; 3], space_rot: [f32; 4]) -> [f32; 3] {
    let d = [
        world_pos[0] - space_pos[0],
        world_pos[1] - space_pos[1],
        world_pos[2] - space_pos[2],
    ];
    quat_rotate(quat_conj(quat_normalize(space_rot)), d)
}

pub fn space_to_world(local_pos: [f32; 3], space_pos: [f32; 3], space_rot: [f32; 4]) -> [f32; 3] {
    let r = quat_rotate(quat_normalize(space_rot), local_pos);
    [
        r[0] + space_pos[0],
        r[1] + space_pos[1],
        r[2] + space_pos[2],
    ]
}

fn control(id: &str, kind: ControlKind, role: &str, shape: PickerShape) -> PackControl {
    PackControl {
        id: id.to_string(),
        label: id.replace('_', " "),
        kind,
        drives_role: role.to_string(),
        shape,
        colour: side_colour(id),
        size: 0.12,
        locked_channels: Vec::new(),
    }
}

/// Biped template matching `pack_skeleton::humanoid_template` roles.
pub fn biped_control_rig() -> PackControlRig {
    let mut rig = PackControlRig {
        name: "biped".to_string(),
        ..Default::default()
    };
    rig.controls.push(control(
        "root",
        ControlKind::Root,
        "hips",
        PickerShape::Cross,
    ));
    rig.controls.push(control(
        "cog",
        ControlKind::Cog,
        "hips",
        PickerShape::Circle,
    ));
    for role in ["spine", "chest", "neck", "head"] {
        rig.controls.push(control(
            &format!("fk_{role}"),
            ControlKind::Fk,
            role,
            PickerShape::Circle,
        ));
    }
    for side in ["l", "r"] {
        for part in [
            "clavicle",
            "upper_arm",
            "forearm",
            "hand",
            "thigh",
            "shin",
            "foot",
            "toe",
        ] {
            let role = format!("{part}_{side}");
            rig.controls.push(control(
                &format!("fk_{role}"),
                ControlKind::Fk,
                &role,
                PickerShape::Circle,
            ));
        }
        rig.controls.push(control(
            &format!("ik_hand_{side}"),
            ControlKind::IkTarget,
            &format!("hand_{side}"),
            PickerShape::Box,
        ));
        rig.controls.push(control(
            &format!("pole_elbow_{side}"),
            ControlKind::PoleVector,
            &format!("forearm_{side}"),
            PickerShape::Diamond,
        ));
        rig.controls.push(control(
            &format!("ik_foot_{side}"),
            ControlKind::IkTarget,
            &format!("foot_{side}"),
            PickerShape::Box,
        ));
        rig.controls.push(control(
            &format!("pole_knee_{side}"),
            ControlKind::PoleVector,
            &format!("shin_{side}"),
            PickerShape::Diamond,
        ));
        rig.ik_chains.push(IkChainBinding {
            id: format!("arm_{side}"),
            root_role: format!("upper_arm_{side}"),
            mid_role: format!("forearm_{side}"),
            end_role: format!("hand_{side}"),
            target_control: format!("ik_hand_{side}"),
            pole_control: format!("pole_elbow_{side}"),
            ik_blend: 1.0,
            stretch: false,
        });
        rig.ik_chains.push(IkChainBinding {
            id: format!("leg_{side}"),
            root_role: format!("thigh_{side}"),
            mid_role: format!("shin_{side}"),
            end_role: format!("foot_{side}"),
            target_control: format!("ik_foot_{side}"),
            pole_control: format!("pole_knee_{side}"),
            ik_blend: 1.0,
            stretch: false,
        });
        rig.attributes.insert(format!("ik_blend_arm_{side}"), 1.0);
        rig.attributes.insert(format!("ik_blend_leg_{side}"), 1.0);
    }
    rig
}

/// Quadruped fragment: spine chain + four legs + tail chain.
pub fn quadruped_control_rig() -> PackControlRig {
    let mut rig = PackControlRig {
        name: "quadruped".to_string(),
        ..Default::default()
    };
    rig.controls.push(control(
        "root",
        ControlKind::Root,
        "hips",
        PickerShape::Cross,
    ));
    for role in ["spine", "chest", "neck", "head"] {
        rig.controls.push(control(
            &format!("fk_{role}"),
            ControlKind::Fk,
            role,
            PickerShape::Circle,
        ));
    }
    for leg in ["front_l", "front_r", "back_l", "back_r"] {
        rig.controls.push(control(
            &format!("ik_paw_{leg}"),
            ControlKind::IkTarget,
            &format!("paw_{leg}"),
            PickerShape::Box,
        ));
        rig.controls.push(control(
            &format!("pole_{leg}"),
            ControlKind::PoleVector,
            &format!("lower_leg_{leg}"),
            PickerShape::Diamond,
        ));
        rig.ik_chains.push(IkChainBinding {
            id: format!("leg_{leg}"),
            root_role: format!("upper_leg_{leg}"),
            mid_role: format!("lower_leg_{leg}"),
            end_role: format!("paw_{leg}"),
            target_control: format!("ik_paw_{leg}"),
            pole_control: format!("pole_{leg}"),
            ik_blend: 1.0,
            stretch: false,
        });
    }
    for i in 0..4 {
        let role = format!("tail_{i}");
        rig.controls.push(control(
            &format!("fk_{role}"),
            ControlKind::Fk,
            &role,
            PickerShape::Circle,
        ));
    }
    rig
}

/// Generic FK chain fragment (tail, tentacle, rope, spine extra).
pub fn chain_control_rig(prefix: &str, segments: usize) -> PackControlRig {
    let mut rig = PackControlRig {
        name: format!("chain_{prefix}"),
        ..Default::default()
    };
    for i in 0..segments {
        let role = format!("{prefix}_{i}");
        rig.controls.push(control(
            &format!("fk_{role}"),
            ControlKind::Fk,
            &role,
            PickerShape::Circle,
        ));
    }
    rig
}

// --- math helpers ---

pub fn quat_conj(q: [f32; 4]) -> [f32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len < 1e-8 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    }
}
pub fn quat_rotate(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let cx = y * v[2] - z * v[1] + w * v[0];
    let cy = z * v[0] - x * v[2] + w * v[1];
    let cz = x * v[1] - y * v[0] + w * v[2];
    [
        v[0] + 2.0 * (y * cz - z * cy),
        v[1] + 2.0 * (z * cx - x * cz),
        v[2] + 2.0 * (x * cy - y * cx),
    ]
}
pub fn slerp(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let a = quat_normalize(a);
    let mut b = quat_normalize(b);
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.0 {
        b = [-b[0], -b[1], -b[2], -b[3]];
        dot = -dot;
    }
    if dot > 0.9995 {
        return quat_normalize([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]);
    }
    let theta = dot.clamp(-1.0, 1.0).acos();
    let sin_theta = theta.sin();
    let wa = ((1.0 - t) * theta).sin() / sin_theta;
    let wb = (t * theta).sin() / sin_theta;
    [
        a[0] * wa + b[0] * wb,
        a[1] * wa + b[1] * wb,
        a[2] * wa + b[2] * wb,
        a[3] * wa + b[3] * wb,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biped_template_validates() {
        let rig = biped_control_rig();
        assert_eq!(rig.validate(), Vec::new());
        assert_eq!(rig.ik_chains.len(), 4);
        assert!(rig.control("ik_hand_l").is_some());
        assert_eq!(side_colour("ik_hand_l"), [0.2, 0.4, 1.0]);
        assert_eq!(side_colour("ik_hand_r"), [1.0, 0.25, 0.2]);
    }

    #[test]
    fn quadruped_and_chain_compose() {
        let mut rig = quadruped_control_rig();
        assert_eq!(rig.validate(), Vec::new());
        let replaced = rig.compose(chain_control_rig("tail", 4));
        // tail FK controls already exist in quadruped fragment.
        assert_eq!(replaced.len(), 4);
        assert_eq!(rig.validate(), Vec::new());
    }

    #[test]
    fn fk_ik_blend_endpoints_and_midpoint() {
        let fk = vec![[0.0, 0.0, 0.0, 1.0]];
        let ik = vec![[0.0, 0.0, 1.0, 0.0]];
        let (r0, _) = blend_fk_ik(&fk, &ik, &[[0.0; 3]], &[[2.0, 0.0, 0.0]], 0.0);
        assert_eq!(r0[0], fk[0]);
        let (r1, p1) = blend_fk_ik(&fk, &ik, &[[0.0; 3]], &[[2.0, 0.0, 0.0]], 1.0);
        assert!((r1[0][2].abs() - 1.0).abs() < 1e-6);
        assert_eq!(p1[0], [2.0, 0.0, 0.0]);
        let (_, pm) = blend_fk_ik(&fk, &ik, &[[0.0; 3]], &[[2.0, 0.0, 0.0]], 0.5);
        assert_eq!(pm[0], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn space_switch_round_trip_no_pop() {
        let space_pos = [1.0, 2.0, 0.0];
        let space_rot = [
            0.0,
            0.0,
            std::f32::consts::FRAC_1_SQRT_2,
            std::f32::consts::FRAC_1_SQRT_2,
        ];
        let world = [3.0, 2.0, 0.5];
        let local = world_to_space(world, space_pos, space_rot);
        let back = space_to_world(local, space_pos, space_rot);
        for i in 0..3 {
            assert!((back[i] - world[i]).abs() < 1e-5);
        }
        assert_eq!(ik_snap_target(world), world);
    }

    #[test]
    fn validation_catches_unknown_chain_controls() {
        let mut rig = biped_control_rig();
        rig.ik_chains[0].target_control = "nope".to_string();
        rig.ik_chains[0].ik_blend = 2.0;
        let codes: Vec<&str> = rig.validate().iter().map(|i| i.code()).collect();
        assert!(codes.contains(&"CTRL_UNKNOWN_TARGET"));
        assert!(codes.contains(&"CTRL_BLEND_RANGE"));
    }
}
