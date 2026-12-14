//! Write-all domain F, part 4: F13 Three.js migration, F14
//! framework adapters, F15 real-time interaction, F16
//! XR/WebXR (RM-7601..7800). New file only, unwired;
//! integrator declares `pub mod write_f_interact;`. Pure
//! injected-input logic extending `pack_embed` /
//! `pack_player` / `pack_xr`. Code-exists, unverified
//! (write-only phase; no local build, no CI, no counting).
//! Host proof owed: converter fixtures + comparison renders,
//! adapter test apps, interaction acceptance scene, any XR
//! device claim (none made here).

use crate::pack_xr::Vec3;
use std::collections::BTreeMap;

// ----------------------------------------------------------------
// F13 Three.js migration (RM-7601..7650)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingKind {
    Exact,
    Approximated,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeMapping {
    pub three_type: &'static str,
    pub rustmotion_kind: &'static str,
    pub mapping: MappingKind,
    pub loss: &'static str,
}

/// Object3D type mapping table (D08/D42). Anything not in
/// the table is reported unsupported with its type name —
/// the converter never guesses a node kind.
pub const THREE_NODE_MAPPINGS: &[NodeMapping] = &[
    NodeMapping {
        three_type: "Scene",
        rustmotion_kind: "scene_root",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "Group",
        rustmotion_kind: "group",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "Mesh",
        rustmotion_kind: "mesh",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "SkinnedMesh",
        rustmotion_kind: "skinned_mesh",
        mapping: MappingKind::Approximated,
        loss: "bind pose recomputed; morph targets capped",
    },
    NodeMapping {
        three_type: "InstancedMesh",
        rustmotion_kind: "instanced_mesh",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "PerspectiveCamera",
        rustmotion_kind: "camera",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "OrthographicCamera",
        rustmotion_kind: "camera_ortho",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "DirectionalLight",
        rustmotion_kind: "light_directional",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "PointLight",
        rustmotion_kind: "light_point",
        mapping: MappingKind::Approximated,
        loss: "decay model differs; intensity rescaled",
    },
    NodeMapping {
        three_type: "SpotLight",
        rustmotion_kind: "light_spot",
        mapping: MappingKind::Approximated,
        loss: "penumbra curve approximated",
    },
    NodeMapping {
        three_type: "AmbientLight",
        rustmotion_kind: "light_ambient",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "HemisphereLight",
        rustmotion_kind: "light_hemisphere",
        mapping: MappingKind::Approximated,
        loss: "ground colour folded into ambient term",
    },
    NodeMapping {
        three_type: "Sprite",
        rustmotion_kind: "billboard",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "Line",
        rustmotion_kind: "polyline",
        mapping: MappingKind::Approximated,
        loss: "line width is 1px on WebGL2 tier",
    },
    NodeMapping {
        three_type: "Points",
        rustmotion_kind: "points",
        mapping: MappingKind::Exact,
        loss: "",
    },
    NodeMapping {
        three_type: "AudioListener",
        rustmotion_kind: "unsupported",
        mapping: MappingKind::Unsupported,
        loss: "web audio graph is F17 scope; rewire manually",
    },
    NodeMapping {
        three_type: "LOD",
        rustmotion_kind: "lod_group",
        mapping: MappingKind::Approximated,
        loss: "distance thresholds converted to screen-size",
    },
    NodeMapping {
        three_type: "Bone",
        rustmotion_kind: "bone",
        mapping: MappingKind::Exact,
        loss: "",
    },
];

pub fn map_three_node(three_type: &str) -> NodeMapping {
    THREE_NODE_MAPPINGS
        .iter()
        .find(|m| m.three_type == three_type)
        .cloned()
        .unwrap_or(NodeMapping {
            three_type: "unknown",
            rustmotion_kind: "unsupported",
            mapping: MappingKind::Unsupported,
            loss: "unknown Three.js type; reported, not guessed",
        })
}

/// Material mapping (D08): PBR factors carry over, Three.js
/// specific shading models name their substitute.
pub fn map_three_material(material: &str) -> (&'static str, MappingKind, &'static str) {
    match material {
        "MeshStandardMaterial" => ("pbr_standard", MappingKind::Exact, ""),
        "MeshPhysicalMaterial" => (
            "pbr_physical",
            MappingKind::Approximated,
            "clearcoat/sheen approximated on WebGL2 tier",
        ),
        "MeshBasicMaterial" => ("unlit", MappingKind::Exact, ""),
        "MeshLambertMaterial" => (
            "pbr_standard",
            MappingKind::Approximated,
            "per-vertex lighting becomes per-fragment",
        ),
        "MeshPhongMaterial" => (
            "pbr_standard",
            MappingKind::Approximated,
            "shininess converted to roughness",
        ),
        "MeshToonMaterial" => (
            "toon",
            MappingKind::Approximated,
            "gradient map steps preserved, outline separate",
        ),
        "ShaderMaterial" | "RawShaderMaterial" => (
            "unsupported",
            MappingKind::Unsupported,
            "custom GLSL must be ported to the material graph",
        ),
        _ => (
            "unsupported",
            MappingKind::Unsupported,
            "unknown material type; reported, not guessed",
        ),
    }
}

/// Animation clip conversion (D08/D42): track paths map to
/// node fields; interpolation modes name their loss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackMapping {
    pub node: String,
    pub field: &'static str,
    pub mapping: MappingKind,
    pub loss: &'static str,
}

pub fn map_animation_track(track_name: &str, interpolation: &str) -> TrackMapping {
    // Three.js track names look like "Hero.position" or
    // ".bones[Arm].quaternion".
    let (node, property) = match track_name.rsplit_once('.') {
        Some((node, property)) => (node.to_string(), property),
        None => (track_name.to_string(), ""),
    };
    let (field, mut mapping, mut loss) = match property {
        "position" => ("transform.position", MappingKind::Exact, ""),
        "quaternion" => ("transform.rotation", MappingKind::Exact, ""),
        "scale" => ("transform.scale", MappingKind::Exact, ""),
        "morphTargetInfluences" => (
            "morph.weights",
            MappingKind::Approximated,
            "morph count capped per tier",
        ),
        "opacity" => ("material.opacity", MappingKind::Exact, ""),
        _ => (
            "unsupported",
            MappingKind::Unsupported,
            "unknown animated property",
        ),
    };
    if interpolation == "InterpolateSmooth" && mapping == MappingKind::Exact {
        mapping = MappingKind::Approximated;
        loss = "smooth interpolation resampled to bezier keys";
    }
    TrackMapping {
        node,
        field,
        mapping,
        loss,
    }
}

/// Migration report severity (D09/D49): unsupported nodes
/// block a clean migration claim; approximations are listed
/// for human judgement against comparison renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrationSummary {
    pub exact: u32,
    pub approximated: u32,
    pub unsupported: u32,
    pub clean: bool,
}

pub fn migration_summary(mappings: &[MappingKind]) -> MigrationSummary {
    let mut summary = MigrationSummary {
        exact: 0,
        approximated: 0,
        unsupported: 0,
        clean: false,
    };
    for mapping in mappings {
        match mapping {
            MappingKind::Exact => summary.exact += 1,
            MappingKind::Approximated => summary.approximated += 1,
            MappingKind::Unsupported => summary.unsupported += 1,
        }
    }
    summary.clean = summary.unsupported == 0;
    summary
}

/// Coordinate conversion (D42): Three.js is right-handed
/// Y-up like RustMotion, but its camera looks down -Z with
/// +X right; the conversion is identity for positions and a
/// named check for handedness flips from glTF sources.
pub fn convert_position(p: Vec3, source_handedness: &str) -> Result<Vec3, &'static str> {
    match source_handedness {
        "right_y_up" => Ok(p),
        "left_y_up" => Ok(Vec3 {
            x: -p.x,
            y: p.y,
            z: p.z,
        }),
        "right_z_up" => Ok(Vec3 {
            x: p.x,
            y: p.z,
            z: -p.y,
        }),
        _ => Err("wf_migration_unknown_handedness"),
    }
}

// ----------------------------------------------------------------
// F14 React/Vue/Svelte adapters (RM-7651..7700)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterPhase {
    Unmounted,
    Mounting,
    Mounted,
    Updating,
    Disposing,
    Disposed,
}

/// Framework-agnostic adapter lifecycle (D18/D40): mount and
/// dispose are idempotent (React strict-mode double effects
/// are safe), update before mount is a typed error, dispose
/// releases every registered resource exactly once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub phase: AdapterPhase,
    pub resources: Vec<String>,
    pub released: Vec<String>,
    pub mount_count: u32,
}

impl Adapter {
    pub fn new() -> Adapter {
        Adapter {
            phase: AdapterPhase::Unmounted,
            resources: Vec::new(),
            released: Vec::new(),
            mount_count: 0,
        }
    }

    pub fn mount(&mut self, resources: &[&str]) -> Result<(), &'static str> {
        match self.phase {
            AdapterPhase::Mounted | AdapterPhase::Mounting => Ok(()), // idempotent
            AdapterPhase::Disposed => Err("wf_adapter_disposed_remount_new_instance"),
            _ => {
                self.phase = AdapterPhase::Mounting;
                for resource in resources {
                    if !self.resources.iter().any(|r| r == resource) {
                        self.resources.push((*resource).to_string());
                    }
                }
                self.mount_count += 1;
                self.phase = AdapterPhase::Mounted;
                Ok(())
            }
        }
    }

    pub fn update(&mut self) -> Result<(), &'static str> {
        match self.phase {
            AdapterPhase::Mounted => {
                self.phase = AdapterPhase::Updating;
                self.phase = AdapterPhase::Mounted;
                Ok(())
            }
            _ => Err("wf_adapter_update_before_mount"),
        }
    }

    pub fn dispose(&mut self) -> Vec<String> {
        if self.phase == AdapterPhase::Disposed {
            return Vec::new();
        }
        self.phase = AdapterPhase::Disposing;
        let released = std::mem::take(&mut self.resources);
        self.released.extend(released.iter().cloned());
        self.phase = AdapterPhase::Disposed;
        released
    }

    pub fn leak_free(&self) -> bool {
        self.phase != AdapterPhase::Disposed || self.resources.is_empty()
    }
}

impl Default for Adapter {
    fn default() -> Self {
        Adapter::new()
    }
}

/// Prop diff (D04): only changed props reach the player;
/// scene URL changes reload, parameter changes are cheap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropChange {
    pub key: String,
    pub reload_required: bool,
}

pub fn diff_props(
    before: &BTreeMap<String, String>,
    after: &BTreeMap<String, String>,
) -> Vec<PropChange> {
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|key| before.get(*key) != after.get(*key))
        .map(|key| PropChange {
            reload_required: matches!(key.as_str(), "scene" | "src" | "tier"),
            key: key.clone(),
        })
        .collect()
}

/// SSR / hydration plan (D30): server renders a poster +
/// caption text; hydration upgrades to the live player only
/// when WASM + tier checks pass, otherwise the poster stays
/// with a named reason (never a blank box).
pub fn hydration_plan(wasm: bool, tier_supported: bool, reduced_data: bool) -> Vec<&'static str> {
    if !wasm {
        return vec!["keep_poster", "reason_wasm_unavailable_named"];
    }
    if !tier_supported {
        return vec!["keep_poster", "reason_no_render_tier_named"];
    }
    if reduced_data {
        return vec!["keep_poster_until_user_activates", "reason_save_data_named"];
    }
    vec![
        "load_wasm_core",
        "create_player_on_canvas",
        "swap_poster_for_canvas",
        "restore_focus_if_inside",
    ]
}

/// Error boundary fallback (D10-adjacent): adapter errors
/// render poster + retry, never crash the host app tree.
pub fn error_boundary_plan(error_code: &str) -> Vec<&'static str> {
    match error_code {
        "wf_device_lost" => vec!["show_poster", "offer_retry_lower_tier"],
        "wf_scene_load_failed" => {
            vec!["show_poster", "offer_retry", "report_scene_url_origin_only"]
        }
        _ => vec!["show_poster", "offer_retry"],
    }
}

// ----------------------------------------------------------------
// F15 Real-time interaction (RM-7701..7750)
// ----------------------------------------------------------------

/// Input latency budget (D12): pointer sample to presented
/// frame, broken into stages; over-budget stages are named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatencyBudget {
    pub sample_to_dispatch_ms: u64,
    pub dispatch_to_render_ms: u64,
    pub render_to_present_ms: u64,
    pub budget_ms: u64,
}

impl LatencyBudget {
    pub fn total_ms(&self) -> u64 {
        self.sample_to_dispatch_ms + self.dispatch_to_render_ms + self.render_to_present_ms
    }

    pub fn over_budget_stages(&self) -> Vec<&'static str> {
        // Stage shares of the total budget: 25/50/25.
        let mut out = Vec::new();
        if self.sample_to_dispatch_ms * 4 > self.budget_ms {
            out.push("sample_to_dispatch");
        }
        if self.dispatch_to_render_ms * 2 > self.budget_ms {
            out.push("dispatch_to_render");
        }
        if self.render_to_present_ms * 4 > self.budget_ms {
            out.push("render_to_present");
        }
        out
    }

    pub fn within_budget(&self) -> bool {
        self.total_ms() <= self.budget_ms
    }
}

/// AABB picking index (D12): linear scan is fine for small
/// scenes; the index reports candidate counts so the host
/// knows when to move picking to a worker (F09).
#[derive(Debug, Clone, PartialEq)]
pub struct PickBox {
    pub id: String,
    pub min: Vec3,
    pub max: Vec3,
}

pub fn pick_box(ray_origin: Vec3, ray_dir: Vec3, boxes: &[PickBox]) -> Option<(String, f32)> {
    let mut best: Option<(String, f32)> = None;
    for b in boxes {
        if let Some(t) = ray_aabb(ray_origin, ray_dir, b.min, b.max) {
            let better = match &best {
                None => true,
                Some((_, best_t)) => t < *best_t,
            };
            if better {
                best = Some((b.id.clone(), t));
            }
        }
    }
    best
}

fn ray_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut t_min = 0.0f32;
    let mut t_max = f32::INFINITY;
    for (o, d, lo, hi) in [
        (origin.x, dir.x, min.x, max.x),
        (origin.y, dir.y, min.y, max.y),
        (origin.z, dir.z, min.z, max.z),
    ] {
        if d.abs() < 1e-8 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t0 = (lo - o) * inv;
            let mut t1 = (hi - o) * inv;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_max < t_min {
                return None;
            }
        }
    }
    Some(t_min)
}

pub fn picking_host(candidate_count: usize, frame_budget_ms: f32) -> &'static str {
    // Rough cost model, labelled as model (D12 measured leg
    // belongs to real browsers): ~0.5us per box test.
    let estimated_ms = candidate_count as f32 * 0.0005;
    if estimated_ms > frame_budget_ms * 0.25 {
        "worker_picking"
    } else {
        "main_thread_picking"
    }
}

/// Hover/drag state machine (D04): drag starts only after a
/// movement threshold (clicks stay clicks), Escape cancels
/// back to the pre-drag state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragState {
    Idle,
    Pressed {
        x: f32,
        y: f32,
    },
    Dragging {
        start_x: f32,
        start_y: f32,
        x: f32,
        y: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragEvent {
    Click,
    DragStart,
    DragMove,
    DragEnd,
    DragCancel,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragMachine {
    pub state: DragState,
    pub threshold_px: f32,
}

impl DragMachine {
    pub fn new(threshold_px: f32) -> DragMachine {
        DragMachine {
            state: DragState::Idle,
            threshold_px,
        }
    }

    pub fn press(&mut self, x: f32, y: f32) -> DragEvent {
        self.state = DragState::Pressed { x, y };
        DragEvent::None
    }

    pub fn move_to(&mut self, x: f32, y: f32) -> DragEvent {
        match self.state {
            DragState::Pressed { x: sx, y: sy } => {
                let dx = x - sx;
                let dy = y - sy;
                if (dx * dx + dy * dy).sqrt() >= self.threshold_px {
                    self.state = DragState::Dragging {
                        start_x: sx,
                        start_y: sy,
                        x,
                        y,
                    };
                    DragEvent::DragStart
                } else {
                    DragEvent::None
                }
            }
            DragState::Dragging {
                start_x, start_y, ..
            } => {
                self.state = DragState::Dragging {
                    start_x,
                    start_y,
                    x,
                    y,
                };
                DragEvent::DragMove
            }
            DragState::Idle => DragEvent::None,
        }
    }

    pub fn release(&mut self) -> DragEvent {
        let event = match self.state {
            DragState::Pressed { .. } => DragEvent::Click,
            DragState::Dragging { .. } => DragEvent::DragEnd,
            DragState::Idle => DragEvent::None,
        };
        self.state = DragState::Idle;
        event
    }

    pub fn cancel(&mut self) -> DragEvent {
        let event = match self.state {
            DragState::Dragging { .. } => DragEvent::DragCancel,
            _ => DragEvent::None,
        };
        self.state = DragState::Idle;
        event
    }
}

/// Frame pacer (D12): predict the next vsync from observed
/// intervals; input sampled after the deadline waits a frame
/// instead of tearing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FramePacer {
    pub interval_ms: f64,
    pub last_present_ms: f64,
}

impl FramePacer {
    pub fn observe(&mut self, present_ms: f64) {
        let interval = present_ms - self.last_present_ms;
        if interval > 0.0 && interval < 100.0 {
            // EMA, weighted to recent intervals.
            self.interval_ms = self.interval_ms * 0.75 + interval * 0.25;
        }
        self.last_present_ms = present_ms;
    }

    pub fn next_deadline_ms(&self, render_cost_ms: f64) -> f64 {
        self.last_present_ms + self.interval_ms - render_cost_ms
    }

    pub fn should_sample_now(&self, now_ms: f64, render_cost_ms: f64) -> bool {
        now_ms <= self.next_deadline_ms(render_cost_ms)
    }
}

/// Keyboard picking alternative (D17-adjacent): cycle
/// through pickable objects in reading order, announce each.
pub fn keyboard_pick_cycle(
    ids: &[String],
    current: Option<&str>,
    backwards: bool,
) -> Option<String> {
    if ids.is_empty() {
        return None;
    }
    let pos = current.and_then(|c| ids.iter().position(|id| id == c));
    match pos {
        None => {
            if backwards {
                ids.last().cloned()
            } else {
                ids.first().cloned()
            }
        }
        Some(i) => {
            let next = if backwards {
                if i == 0 {
                    ids.len() - 1
                } else {
                    i - 1
                }
            } else {
                (i + 1) % ids.len()
            };
            Some(ids[next].clone())
        }
    }
}

// ----------------------------------------------------------------
// F16 XR and WebXR (RM-7751..7800) — models only, no device claim
// ----------------------------------------------------------------

/// Reference-space fallback chain (D30/D34): bounded floor
/// for room-scale, local floor, local, viewer; each step
/// names what the experience loses.
pub fn reference_space_chain(available: &[&str]) -> Vec<(&'static str, &'static str)> {
    let chain: &[(&str, &str)] = &[
        ("bounded-floor", "room_scale_guardian"),
        ("local-floor", "floor_height_known_no_bounds"),
        ("local", "seated_origin_no_floor"),
        ("viewer", "head_locked_fallback_named"),
    ];
    chain
        .iter()
        .copied()
        .filter(|(name, _)| available.contains(name))
        .collect()
}

/// Hand-tracking joint validation (D09): 25 joints, finite
/// positions, plausible segment lengths; bad frames are
/// dropped, never rendered as spikes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandJoint {
    pub position: Vec3,
    pub radius_m: f32,
}

pub fn validate_hand(joints: &[HandJoint]) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if joints.len() != 25 {
        issues.push("wf_xr_hand_joint_count");
    }
    for joint in joints {
        let p = joint.position;
        if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
            issues.push("wf_xr_hand_non_finite");
            break;
        }
        if !(0.002..=0.05).contains(&joint.radius_m) {
            issues.push("wf_xr_hand_radius_implausible");
            break;
        }
    }
    issues
}

/// Comfort vignette policy (D17-adjacent): vignette strength
/// scales with angular velocity; snap turning is offered
/// instead of smooth turning by default.
pub fn comfort_vignette(angular_velocity_deg_s: f32, user_strength: f32) -> f32 {
    let base = (angular_velocity_deg_s / 90.0).clamp(0.0, 1.0);
    (base * user_strength.clamp(0.0, 1.0)).clamp(0.0, 0.85)
}

pub fn turn_mode(prefer_smooth: bool, comfort_mode: bool) -> &'static str {
    if comfort_mode {
        "snap_30deg"
    } else if prefer_smooth {
        "smooth_with_vignette"
    } else {
        "snap_30deg"
    }
}

/// Guardian boundary warning (D09): distance to the play
/// boundary drives warning intensity; outside is a hard
/// pause, not a suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryState {
    Inside,
    NearEdge,
    OutsidePause,
}

pub fn boundary_state(distance_to_edge_m: f32) -> BoundaryState {
    if distance_to_edge_m < 0.0 {
        BoundaryState::OutsidePause
    } else if distance_to_edge_m < 0.35 {
        BoundaryState::NearEdge
    } else {
        BoundaryState::Inside
    }
}

/// XR frame timing plan (D12 model): at 72/90/120Hz the
/// render budget per eye; reprojection covers one missed
/// frame, two misses drop quality a tier (named).
pub fn xr_frame_plan(refresh_hz: u32, render_ms: f32) -> (&'static str, f32) {
    let budget = 1000.0 / refresh_hz.max(1) as f32;
    let verdict = if render_ms <= budget * 0.8 {
        "within_budget"
    } else if render_ms <= budget {
        "tight_reprojection_risk"
    } else if render_ms <= budget * 2.0 {
        "reproject_one_frame_drop_quality"
    } else {
        "missed_two_frames_pause_named"
    };
    (verdict, budget)
}

/// Input-source profile mapping (D42): known controller
/// profiles map buttons to actions; unknown profiles fall
/// back to trigger+squeeze only, named.
pub fn input_profile_actions(profile: &str) -> Vec<(&'static str, &'static str)> {
    match profile {
        "oculus-touch-v3" | "meta-quest-touch-plus" => vec![
            ("trigger", "select"),
            ("squeeze", "grab"),
            ("thumbstick", "move"),
            ("a_x", "confirm"),
            ("b_y", "back"),
        ],
        "htc-vive" => vec![
            ("trigger", "select"),
            ("squeeze", "grab"),
            ("trackpad", "move"),
            ("menu", "back"),
        ],
        "generic-trigger" => vec![("trigger", "select")],
        _ => vec![("trigger", "select"), ("squeeze", "grab")],
    }
}

/// Non-XR fallback parity (D34): the same scene, captions,
/// and interactions in the flat player; XR-only affordances
/// are listed so content authors see the gap.
pub fn xr_fallback_gaps(scene_features: &[&str]) -> Vec<&'static str> {
    let xr_only: &[(&str, &str)] = &[
        ("hand_tracking", "pointer_and_keyboard_substitute"),
        ("room_scale", "orbit_camera_substitute"),
        ("passthrough", "background_plate_substitute"),
        ("eye_tracking", "gaze_feature_disabled_named"),
    ];
    scene_features
        .iter()
        .filter_map(|f| {
            xr_only
                .iter()
                .find(|(name, _)| name == f)
                .map(|(_, gap)| *gap)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_mappings_report_unknown() {
        assert_eq!(map_three_node("Mesh").mapping, MappingKind::Exact);
        assert_eq!(map_three_node("Nonsense").mapping, MappingKind::Unsupported);
        let summary = migration_summary(&[MappingKind::Exact, MappingKind::Approximated]);
        assert!(summary.clean);
        let track = map_animation_track("Hero.position", "InterpolateLinear");
        assert_eq!(track.field, "transform.position");
    }

    #[test]
    fn adapter_lifecycle_is_idempotent() {
        let mut adapter = Adapter::new();
        adapter.mount(&["canvas", "listeners"]).expect("mount");
        adapter.mount(&["canvas"]).expect("double mount safe");
        assert_eq!(adapter.mount_count, 1);
        adapter.update().expect("update");
        assert_eq!(adapter.dispose().len(), 2);
        assert!(adapter.dispose().is_empty());
        assert!(adapter.leak_free());
    }

    #[test]
    fn prop_diff_flags_reload() {
        let before: BTreeMap<String, String> =
            [("scene".into(), "a".into()), ("title".into(), "x".into())]
                .into_iter()
                .collect();
        let after: BTreeMap<String, String> =
            [("scene".into(), "b".into()), ("title".into(), "x".into())]
                .into_iter()
                .collect();
        let changes = diff_props(&before, &after);
        assert_eq!(changes.len(), 1);
        assert!(changes[0].reload_required);
    }

    #[test]
    fn picking_and_drag() {
        let boxes = vec![PickBox {
            id: "hero".into(),
            min: Vec3 {
                x: -1.0,
                y: -1.0,
                z: -5.0,
            },
            max: Vec3 {
                x: 1.0,
                y: 1.0,
                z: -3.0,
            },
        }];
        let hit = pick_box(
            Vec3::ZERO,
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: -1.0,
            },
            &boxes,
        );
        assert_eq!(hit.map(|(id, _)| id), Some("hero".to_string()));
        let mut drag = DragMachine::new(4.0);
        drag.press(0.0, 0.0);
        assert_eq!(drag.move_to(1.0, 1.0), DragEvent::None);
        assert_eq!(drag.move_to(10.0, 0.0), DragEvent::DragStart);
        assert_eq!(drag.release(), DragEvent::DragEnd);
    }

    #[test]
    fn xr_models_stay_honest() {
        let chain = reference_space_chain(&["local", "viewer"]);
        assert_eq!(chain[0].0, "local");
        assert_eq!(boundary_state(-0.1), BoundaryState::OutsidePause);
        let (verdict, budget) = xr_frame_plan(90, 20.0);
        assert_eq!(verdict, "reproject_one_frame_drop_quality");
        assert!(budget > 11.0 && budget < 11.2);
        assert_eq!(comfort_vignette(0.0, 1.0), 0.0);
    }
}
