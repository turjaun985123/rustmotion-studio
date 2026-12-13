//! Wave 16 editor-viewport commands (RM-1501..1550, Rust slice):
//! persisted view state, camera bookmarks, framing, NDC picking,
//! marquee selection, validated undoable multi-node transforms,
//! measurement, scene statistics, placement, metadata snapshots
//! + A/B comparison, agent presence, invariants/budgets.
//!
//! Architecture rule (RM-1501): the viewport consumes session
//! state and never forks the scene model. Every query answers
//! from the same deterministic node evaluation the renderer
//! uses (`Project::node_evaluation`), and every scene mutation
//! is a batch of typed bridge `Edit`s, inheriting undo/redo,
//! validation-before-commit, audit and journaling. View-only
//! state (camera, gizmo, snap, overlays, bookmarks, snapshots)
//! persists to a `.rustmotion-viewport.json` sidecar in the
//! project directory (RM-1549) — never into `project.ron`, so
//! opening a project in the editor never dirties project data.
//!
//! Coordinate conventions (RM-1542): right-handed, Y up, units
//! are project units. Orbit camera: `yaw_deg` rotates around Y
//! (0 = camera on +Z from the target, looking down -Z, positive
//! yaw moves the camera toward +X), `pitch_deg` is elevation
//! (positive = camera above the target). NDC is [-1, 1] on both
//! axes with +Y up, matching wgpu clip space. Euler deltas are
//! degrees applied X then Y then Z, as everywhere else.
//!
//! Honest limits: picking/marquee test world AABBs (the Wave 9
//! contract), not mesh triangles; statistics are labelled
//! estimates where they are estimates; performance budgets are
//! targets, not measurements (the editor owns frame timing).

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use rm_core::world::{
    vec_cross, vec_dot, vec_normalize, Aabb, EvaluatedNode, Mat4, PickOptions, Ray,
};
use rm_core::{Project, Vec3};
use rm_editor_bridge::Edit;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str_opt, arg_u64_opt, invalid, sha256_hex, unix_now, SessionManager,
    SessionResult, StructuredError,
};

pub(crate) const SIDECAR_NAME: &str = ".rustmotion-viewport.json";
const SCHEMA_VERSION: u32 = 1;

// Invariants / budgets (RM-1550). Targets, not measurements.
const MAX_OVERLAYS: usize = 32;
const MAX_BOOKMARKS: usize = 128;
const MAX_SNAPSHOTS: usize = 256;
const MAX_TRANSFORM_NODES: usize = 1024;
const OVERLAY_NODE_BUDGET: usize = 10_000;
const NODE_BUDGET: usize = 100_000;
const TRIANGLE_BUDGET: usize = 5_000_000;
const PICK_BUDGET_MS: f64 = 2.0;
const MARQUEE_BUDGET_MS: f64 = 4.0;
const FRAME_BUDGET_MS: f64 = 1.0;

const KNOWN_OVERLAYS: &[&str] = &[
    "grid",
    "axes",
    "origin",
    "safe_area",
    "aspect",
    "wireframe",
    "bones",
    "joints",
    "ik_targets",
    "skin_weights",
    "colliders",
    "contacts",
    "constraints",
    "particles",
    "lights",
    "shadows",
    "probes",
    "environment",
    "measurement",
    "selection",
    "agent_presence",
    "performance",
    "normals",
    "tangents",
    "uv",
    "depth",
    "object_id",
    "motion_vectors",
    "alpha",
    "focus",
];

const VIEWPORT_INVARIANTS: &[&str] = &[
    "viewport consumes session state; it never forks the scene model",
    "view state persists only to the .rustmotion-viewport.json sidecar, never into project.ron",
    "scene mutations are typed bridge edits applied as one undo step",
    "locked nodes (including inherited locks) are never transformed",
    "picking returns stable node UIDs; prefab hits report the authored instance UID",
    "camera distance > 0, pitch in [-90, 90] deg, fov in [1, 179] deg",
    "framing/picking/marquee math is deterministic: no wall clock, no randomness",
    "transform deltas, snap results and scale factors are finite; scale factors are positive",
    "bookmarks and snapshots are bounded (128 / 256) and name-unique",
    "statistics label estimates as estimates; budgets are targets, not measurements",
];

// ---- persisted view state ----------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct CameraState {
    #[serde(default)]
    pub target: Vec3,
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default = "default_pitch")]
    pub pitch_deg: f32,
    #[serde(default = "default_distance")]
    pub distance: f32,
    #[serde(default = "default_fov")]
    pub fov_deg: f32,
    #[serde(default = "default_ortho_half")]
    pub ortho_half_height: f32,
}

fn default_pitch() -> f32 {
    20.0
}
fn default_distance() -> f32 {
    10.0
}
fn default_fov() -> f32 {
    45.0
}
fn default_ortho_half() -> f32 {
    5.0
}

impl Default for CameraState {
    fn default() -> Self {
        CameraState {
            target: Vec3::ZERO,
            yaw_deg: 0.0,
            pitch_deg: default_pitch(),
            distance: default_distance(),
            fov_deg: default_fov(),
            ortho_half_height: default_ortho_half(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) struct SnapState {
    #[serde(default)]
    pub enabled: bool,
    /// Grid step in project units; 0 disables grid snapping.
    #[serde(default = "default_grid")]
    pub grid: f32,
    /// Angle step in degrees; 0 disables angle snapping.
    #[serde(default = "default_angle_snap")]
    pub angle_deg: f32,
    #[serde(default)]
    pub ground: bool,
    #[serde(default)]
    pub vertex: bool,
    #[serde(default)]
    pub surface: bool,
}

fn default_grid() -> f32 {
    0.5
}
fn default_angle_snap() -> f32 {
    15.0
}

impl Default for SnapState {
    fn default() -> Self {
        SnapState {
            enabled: false,
            grid: default_grid(),
            angle_deg: default_angle_snap(),
            ground: false,
            vertex: false,
            surface: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Bookmark {
    pub name: String,
    /// Shot this bookmark belongs to (RM-1532); empty = unassigned.
    #[serde(default)]
    pub shot: String,
    pub camera: CameraState,
    #[serde(default = "default_projection")]
    pub projection: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub selection: Vec<String>,
}

fn default_projection() -> String {
    "perspective".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub id: String,
    pub name: String,
    pub frame: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene: Option<usize>,
    pub camera: CameraState,
    #[serde(default = "default_projection")]
    pub projection: String,
    #[serde(default)]
    pub selection: Vec<String>,
    /// SHA-256 of the canonical metadata JSON (camera, frame,
    /// projection, selection, scene).
    pub state_hash: String,
    /// Optional caller-supplied frame statistics (e.g. a
    /// perceptual hash hex string under `phash`, numeric pass
    /// stats) for A/B comparison.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<Value>,
    pub created_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ViewportState {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub camera: CameraState,
    /// "perspective" | "orthographic"
    #[serde(default = "default_projection")]
    pub projection: String,
    /// "median" | "active" | "origin" | "cursor"
    #[serde(default = "default_pivot_mode")]
    pub pivot_mode: String,
    /// 3D cursor point (pivot_mode = "cursor").
    #[serde(default)]
    pub cursor: Vec3,
    /// "translate" | "rotate" | "scale" | "select"
    #[serde(default = "default_gizmo_mode")]
    pub gizmo_mode: String,
    /// "world" | "local" | "parent"
    #[serde(default = "default_gizmo_space")]
    pub gizmo_space: String,
    #[serde(default)]
    pub snap: SnapState,
    #[serde(default = "default_overlays")]
    pub overlays: Vec<String>,
    /// "blocking" | "animation_review" | "lighting_review" |
    /// "low" | "medium" | "high"
    #[serde(default = "default_quality")]
    pub quality: String,
    /// "#rrggbb" viewport background, or null for the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default = "default_grid_spacing")]
    pub grid_spacing: f32,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub snapshots: Vec<Snapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_bookmark: Option<String>,
}

fn default_schema() -> u32 {
    SCHEMA_VERSION
}
fn default_pivot_mode() -> String {
    "median".to_string()
}
fn default_gizmo_mode() -> String {
    "translate".to_string()
}
fn default_gizmo_space() -> String {
    "world".to_string()
}
fn default_overlays() -> Vec<String> {
    vec![
        "grid".to_string(),
        "axes".to_string(),
        "selection".to_string(),
    ]
}
fn default_quality() -> String {
    "blocking".to_string()
}
fn default_grid_spacing() -> f32 {
    1.0
}

impl Default for ViewportState {
    fn default() -> Self {
        ViewportState {
            schema_version: SCHEMA_VERSION,
            camera: CameraState::default(),
            projection: default_projection(),
            pivot_mode: default_pivot_mode(),
            cursor: Vec3::ZERO,
            gizmo_mode: default_gizmo_mode(),
            gizmo_space: default_gizmo_space(),
            snap: SnapState::default(),
            overlays: default_overlays(),
            quality: default_quality(),
            background: None,
            grid_spacing: default_grid_spacing(),
            bookmarks: Vec::new(),
            snapshots: Vec::new(),
            active_bookmark: None,
        }
    }
}

// ---- argument parsing helpers ------------------------------------------

fn to_json<T: Serialize>(value: T) -> SessionResult<Value> {
    serde_json::to_value(value).map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
}

/// Accept `[x, y, z]` or `{x, y, z}`; every component must be a
/// finite number.
fn parse_vec3(value: Option<&Value>, what: &str) -> SessionResult<Option<Vec3>> {
    let Some(value) = value else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let component = |raw: Option<&Value>, label: String| -> SessionResult<f32> {
        let n = raw
            .and_then(Value::as_f64)
            .ok_or_else(|| invalid(format!("{label} must be a number")))?;
        if !n.is_finite() {
            return Err(invalid(format!("{label} must be finite")));
        }
        Ok(n as f32)
    };
    if let Some(array) = value.as_array() {
        if array.len() != 3 {
            return Err(invalid(format!("{what} must have exactly 3 components")));
        }
        return Ok(Some(Vec3::new(
            component(array.first(), format!("{what}[0]"))?,
            component(array.get(1), format!("{what}[1]"))?,
            component(array.get(2), format!("{what}[2]"))?,
        )));
    }
    if value.is_object() {
        return Ok(Some(Vec3::new(
            component(value.get("x"), format!("{what}.x"))?,
            component(value.get("y"), format!("{what}.y"))?,
            component(value.get("z"), format!("{what}.z"))?,
        )));
    }
    Err(invalid(format!("{what} must be [x,y,z] or {{x,y,z}}")))
}

fn require_vec3(value: Option<&Value>, what: &str) -> SessionResult<Vec3> {
    parse_vec3(value, what)?.ok_or_else(|| invalid(format!("missing argument '{what}' ([x,y,z])")))
}

fn parse_f32(value: Option<&Value>, what: &str) -> SessionResult<Option<f32>> {
    let Some(value) = value else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let n = value
        .as_f64()
        .ok_or_else(|| invalid(format!("{what} must be a number")))?;
    if !n.is_finite() {
        return Err(invalid(format!("{what} must be finite")));
    }
    Ok(Some(n as f32))
}

fn string_list(args: &Value, key: &str) -> SessionResult<Vec<String>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| invalid(format!("{key} entries must be strings")))
            })
            .collect(),
        Some(_) => Err(invalid(format!("{key} must be an array of strings"))),
    }
}

fn normalize_projection(raw: &str) -> SessionResult<String> {
    match raw.to_ascii_lowercase().as_str() {
        "perspective" | "persp" => Ok("perspective".to_string()),
        "orthographic" | "ortho" => Ok("orthographic".to_string()),
        other => Err(invalid(format!(
            "unknown projection '{other}' (perspective|orthographic)"
        ))),
    }
}

fn normalize_pivot_mode(raw: &str) -> SessionResult<String> {
    match raw.to_ascii_lowercase().replace('-', "_").as_str() {
        "median" | "center" | "selection_center" | "centroid" => Ok("median".to_string()),
        "active" => Ok("active".to_string()),
        "origin" | "world_origin" => Ok("origin".to_string()),
        "cursor" | "3d_cursor" => Ok("cursor".to_string()),
        other => Err(invalid(format!(
            "unknown pivot_mode '{other}' (median|active|origin|cursor)"
        ))),
    }
}

fn normalize_space(raw: &str) -> SessionResult<String> {
    match raw.to_ascii_lowercase().as_str() {
        "world" | "local" | "parent" => Ok(raw.to_ascii_lowercase()),
        other => Err(invalid(format!(
            "unknown space '{other}' (world|local|parent)"
        ))),
    }
}

fn wrap_yaw(yaw_deg: f32) -> f32 {
    let wrapped = (yaw_deg + 180.0).rem_euclid(360.0) - 180.0;
    if wrapped == -180.0 {
        180.0
    } else {
        wrapped
    }
}

fn validate_camera(camera: &CameraState, what: &str) -> SessionResult<()> {
    if !camera.target.is_finite()
        || camera.target.x.abs() > 1e6
        || camera.target.y.abs() > 1e6
        || camera.target.z.abs() > 1e6
    {
        return Err(invalid(format!(
            "{what}.target must be finite and within 1e6"
        )));
    }
    if !camera.yaw_deg.is_finite() {
        return Err(invalid(format!("{what}.yaw_deg must be finite")));
    }
    if !(-90.0..=90.0).contains(&camera.pitch_deg) {
        return Err(invalid(format!(
            "{what}.pitch_deg {} is outside [-90, 90]",
            camera.pitch_deg
        )));
    }
    if !(camera.distance > 0.0 && camera.distance <= 1e6) {
        return Err(invalid(format!(
            "{what}.distance {} is outside (0, 1e6]",
            camera.distance
        )));
    }
    if !(1.0..=179.0).contains(&camera.fov_deg) {
        return Err(invalid(format!(
            "{what}.fov_deg {} is outside [1, 179]",
            camera.fov_deg
        )));
    }
    if !(camera.ortho_half_height > 0.0 && camera.ortho_half_height <= 1e6) {
        return Err(invalid(format!(
            "{what}.ortho_half_height {} is outside (0, 1e6]",
            camera.ortho_half_height
        )));
    }
    Ok(())
}

/// Merge a partial camera object over `camera`. Accepts
/// target/yaw_deg/pitch_deg/distance/fov_deg (alias fov)/
/// ortho_half_height, or position+target (orbit derived).
fn merge_camera(camera: &mut CameraState, value: &Value, what: &str) -> SessionResult<()> {
    let Some(object) = value.as_object() else {
        return Err(invalid(format!("{what} must be an object")));
    };
    if let Some(target) = parse_vec3(object.get("target"), &format!("{what}.target"))? {
        camera.target = target;
    }
    if let Some(position) = parse_vec3(object.get("position"), &format!("{what}.position"))? {
        let offset = position - camera.target;
        let distance = offset.length();
        if distance == 0.0 || !distance.is_finite() {
            return Err(invalid(format!(
                "{what}.position must differ from {what}.target"
            )));
        }
        camera.distance = distance;
        camera.yaw_deg = offset.x.atan2(offset.z).to_degrees();
        camera.pitch_deg = (offset.y / distance).clamp(-1.0, 1.0).asin().to_degrees();
    }
    if let Some(yaw) = parse_f32(object.get("yaw_deg"), &format!("{what}.yaw_deg"))? {
        camera.yaw_deg = yaw;
    }
    if let Some(pitch) = parse_f32(object.get("pitch_deg"), &format!("{what}.pitch_deg"))? {
        camera.pitch_deg = pitch;
    }
    if let Some(distance) = parse_f32(object.get("distance"), &format!("{what}.distance"))? {
        camera.distance = distance;
    }
    if let Some(fov) = parse_f32(
        object.get("fov_deg").or_else(|| object.get("fov")),
        &format!("{what}.fov_deg"),
    )? {
        camera.fov_deg = fov;
    }
    if let Some(half) = parse_f32(
        object.get("ortho_half_height"),
        &format!("{what}.ortho_half_height"),
    )? {
        camera.ortho_half_height = half;
    }
    camera.yaw_deg = wrap_yaw(camera.yaw_deg);
    validate_camera(camera, what)
}

fn validate_state(state: &ViewportState) -> Vec<String> {
    let mut problems = Vec::new();
    if let Err(e) = validate_camera(&state.camera, "camera") {
        problems.push(e.message);
    }
    if normalize_projection(&state.projection).is_err() {
        problems.push(format!("unknown projection '{}'", state.projection));
    }
    if normalize_pivot_mode(&state.pivot_mode).is_err() {
        problems.push(format!("unknown pivot_mode '{}'", state.pivot_mode));
    }
    if !matches!(
        state.gizmo_mode.as_str(),
        "translate" | "rotate" | "scale" | "select"
    ) {
        problems.push(format!("unknown gizmo_mode '{}'", state.gizmo_mode));
    }
    if normalize_space(&state.gizmo_space).is_err() {
        problems.push(format!("unknown gizmo_space '{}'", state.gizmo_space));
    }
    if !state.cursor.is_finite() {
        problems.push("cursor must be finite".to_string());
    }
    if !(0.0..=1e4).contains(&state.snap.grid) {
        problems.push(format!("snap.grid {} is outside [0, 1e4]", state.snap.grid));
    }
    if !(0.0..=180.0).contains(&state.snap.angle_deg) {
        problems.push(format!(
            "snap.angle_deg {} is outside [0, 180]",
            state.snap.angle_deg
        ));
    }
    if state.overlays.len() > MAX_OVERLAYS {
        problems.push(format!(
            "overlays {} exceeds the {MAX_OVERLAYS} budget",
            state.overlays.len()
        ));
    }
    for overlay in &state.overlays {
        if !KNOWN_OVERLAYS.contains(&overlay.as_str()) {
            problems.push(format!("unknown overlay '{overlay}'"));
        }
    }
    if !matches!(
        state.quality.as_str(),
        "blocking" | "animation_review" | "lighting_review" | "low" | "medium" | "high"
    ) {
        problems.push(format!("unknown quality '{}'", state.quality));
    }
    if let Some(background) = &state.background {
        let hex = background.strip_prefix('#').unwrap_or("");
        if !(hex.len() == 6 || hex.len() == 8) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            problems.push(format!(
                "background '{background}' must be #rrggbb or #rrggbbaa"
            ));
        }
    }
    if !(state.grid_spacing > 0.0 && state.grid_spacing <= 1e4) {
        problems.push(format!(
            "grid_spacing {} is outside (0, 1e4]",
            state.grid_spacing
        ));
    }
    if state.bookmarks.len() > MAX_BOOKMARKS {
        problems.push(format!(
            "bookmarks {} exceeds the {MAX_BOOKMARKS} budget",
            state.bookmarks.len()
        ));
    }
    let mut names: Vec<&str> = Vec::new();
    for bookmark in &state.bookmarks {
        if bookmark.name.trim().is_empty() || bookmark.name.len() > 128 {
            problems.push("bookmark names must be 1..=128 characters".to_string());
        }
        if names.contains(&bookmark.name.as_str()) {
            problems.push(format!("duplicate bookmark name '{}'", bookmark.name));
        }
        names.push(&bookmark.name);
        if let Err(e) = validate_camera(&bookmark.camera, "bookmark.camera") {
            problems.push(e.message);
        }
    }
    if state.snapshots.len() > MAX_SNAPSHOTS {
        problems.push(format!(
            "snapshots {} exceeds the {MAX_SNAPSHOTS} budget",
            state.snapshots.len()
        ));
    }
    problems
}

/// Merge a partial state object over `state` (viewport_state
/// set). Unknown fields are rejected so typos cannot silently
/// no-op.
fn merge_state(state: &mut ViewportState, value: &Value) -> SessionResult<()> {
    let Some(object) = value.as_object() else {
        return Err(invalid("state must be an object"));
    };
    for (key, field) in object {
        match key.as_str() {
            "camera" => merge_camera(&mut state.camera, field, "camera")?,
            // Flat camera aliases.
            "target" | "position" | "yaw_deg" | "pitch_deg" | "distance" | "fov_deg" | "fov"
            | "ortho_half_height" => {
                let mut patch = serde_json::Map::new();
                patch.insert(key.clone(), field.clone());
                merge_camera(&mut state.camera, &Value::Object(patch), "camera")?;
            }
            "projection" => {
                state.projection = normalize_projection(
                    field
                        .as_str()
                        .ok_or_else(|| invalid("projection must be a string"))?,
                )?;
            }
            "pivot_mode" => {
                state.pivot_mode = normalize_pivot_mode(
                    field
                        .as_str()
                        .ok_or_else(|| invalid("pivot_mode must be a string"))?,
                )?;
            }
            "cursor" => {
                state.cursor = require_vec3(Some(field), "cursor")?;
            }
            "gizmo_mode" => {
                let mode = field
                    .as_str()
                    .ok_or_else(|| invalid("gizmo_mode must be a string"))?
                    .to_ascii_lowercase();
                if !matches!(mode.as_str(), "translate" | "rotate" | "scale" | "select") {
                    return Err(invalid(format!(
                        "unknown gizmo_mode '{mode}' (translate|rotate|scale|select)"
                    )));
                }
                state.gizmo_mode = mode;
            }
            "gizmo_space" => {
                state.gizmo_space = normalize_space(
                    field
                        .as_str()
                        .ok_or_else(|| invalid("gizmo_space must be a string"))?,
                )?;
            }
            "snap" => {
                let snap = field
                    .as_object()
                    .ok_or_else(|| invalid("snap must be an object"))?;
                for (snap_key, snap_field) in snap {
                    match snap_key.as_str() {
                        "enabled" => {
                            state.snap.enabled = snap_field
                                .as_bool()
                                .ok_or_else(|| invalid("snap.enabled must be a boolean"))?;
                        }
                        "grid" => {
                            state.snap.grid = parse_f32(Some(snap_field), "snap.grid")?
                                .ok_or_else(|| invalid("snap.grid must be a number"))?;
                        }
                        "angle_deg" => {
                            state.snap.angle_deg =
                                parse_f32(Some(snap_field), "snap.angle_deg")?
                                    .ok_or_else(|| invalid("snap.angle_deg must be a number"))?;
                        }
                        "ground" | "vertex" | "surface" => {
                            let flag = snap_field.as_bool().ok_or_else(|| {
                                invalid(format!("snap.{snap_key} must be a boolean"))
                            })?;
                            match snap_key.as_str() {
                                "ground" => state.snap.ground = flag,
                                "vertex" => state.snap.vertex = flag,
                                _ => state.snap.surface = flag,
                            }
                        }
                        other => return Err(invalid(format!("unknown snap field '{other}'"))),
                    }
                }
            }
            "overlays" => {
                let mut overlays: Vec<String> = Vec::new();
                for overlay in string_list(value, "overlays")? {
                    let overlay = overlay.to_ascii_lowercase().replace('-', "_");
                    if !KNOWN_OVERLAYS.contains(&overlay.as_str()) {
                        return Err(invalid(format!(
                            "unknown overlay '{overlay}' (known: {})",
                            KNOWN_OVERLAYS.join(", ")
                        )));
                    }
                    if !overlays.contains(&overlay) {
                        overlays.push(overlay);
                    }
                }
                state.overlays = overlays;
            }
            "quality" => {
                let quality = field
                    .as_str()
                    .ok_or_else(|| invalid("quality must be a string"))?
                    .to_ascii_lowercase()
                    .replace('-', "_");
                if !matches!(
                    quality.as_str(),
                    "blocking" | "animation_review" | "lighting_review" | "low" | "medium" | "high"
                ) {
                    return Err(invalid(format!(
                        "unknown quality '{quality}' (blocking|animation_review|lighting_review|low|medium|high)"
                    )));
                }
                state.quality = quality;
            }
            "background" => {
                state.background = match field {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    _ => return Err(invalid("background must be a #rrggbb string or null")),
                };
            }
            "grid_spacing" => {
                state.grid_spacing = parse_f32(Some(field), "grid_spacing")?
                    .ok_or_else(|| invalid("grid_spacing must be a number"))?;
            }
            "bookmarks" => {
                state.bookmarks = serde_json::from_value(field.clone())
                    .map_err(|e| invalid(format!("invalid bookmarks: {e}")))?;
            }
            "active_bookmark" => {
                state.active_bookmark = match field {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    _ => return Err(invalid("active_bookmark must be a string or null")),
                };
            }
            // Session routing / bookkeeping keys are not state.
            "session_id" | "action" | "actor" | "scene" | "frame" => {}
            other => return Err(invalid(format!("unknown viewport state field '{other}'"))),
        }
    }
    if let Some(problem) = validate_state(state).into_iter().next() {
        return Err(invalid(problem));
    }
    Ok(())
}

// ---- camera math ---------------------------------------------------------

/// Resolved camera: orbit state plus an orthonormal basis.
/// `right` is derived from yaw alone, so the basis stays
/// well-defined at the pitch poles (top/front/side views).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cam {
    pub state: CameraState,
    pub projection: &'static str,
    pub aspect: f32,
    pub position: Vec3,
    pub forward: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Cam {
    pub fn new(state: CameraState, projection: &str, aspect: f32) -> SessionResult<Cam> {
        validate_camera(&state, "camera")?;
        if !(aspect > 0.0 && aspect.is_finite() && aspect <= 100.0) {
            return Err(invalid(format!("aspect {aspect} is outside (0, 100]")));
        }
        let projection = if normalize_projection(projection)? == "orthographic" {
            "orthographic"
        } else {
            "perspective"
        };
        let (yaw, pitch) = (state.yaw_deg.to_radians(), state.pitch_deg.to_radians());
        // Offset direction from target to camera.
        let offset = Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let position = state.target + offset.scale(state.distance);
        let forward = vec_normalize(state.target - position);
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let up = vec_cross(right, forward);
        Ok(Cam {
            state,
            projection,
            aspect,
            position,
            forward,
            right,
            up,
        })
    }

    fn tan_half_fov(&self) -> f32 {
        (self.state.fov_deg.to_radians() / 2.0).tan()
    }

    /// Ray through an NDC point (x right, y up, both [-1, 1]
    /// for points on screen; values outside are allowed and
    /// simply aim off-screen).
    pub fn ray_for_ndc(&self, ndc: [f32; 2]) -> SessionResult<Ray> {
        if !ndc[0].is_finite() || !ndc[1].is_finite() {
            return Err(invalid("ndc components must be finite"));
        }
        let (origin, direction) = if self.projection == "orthographic" {
            let half = self.state.ortho_half_height;
            (
                self.position
                    + self.right.scale(ndc[0] * half * self.aspect)
                    + self.up.scale(ndc[1] * half),
                self.forward,
            )
        } else {
            let tan = self.tan_half_fov();
            (
                self.position,
                vec_normalize(
                    self.forward
                        + self.right.scale(ndc[0] * tan * self.aspect)
                        + self.up.scale(ndc[1] * tan),
                ),
            )
        };
        Ray::new(origin, direction).map_err(|e| StructuredError::new(e.code, e.message.clone()))
    }

    /// Project a world point to NDC. `None` when the point is
    /// behind (or on) the camera plane.
    pub fn project(&self, point: Vec3) -> Option<[f32; 2]> {
        let rel = point - self.position;
        let depth = vec_dot(rel, self.forward);
        if depth <= 1e-6 {
            return None;
        }
        let (x, y) = if self.projection == "orthographic" {
            let half = self.state.ortho_half_height;
            (
                vec_dot(rel, self.right) / (half * self.aspect),
                vec_dot(rel, self.up) / half,
            )
        } else {
            let tan = self.tan_half_fov();
            (
                vec_dot(rel, self.right) / (depth * tan * self.aspect),
                vec_dot(rel, self.up) / (depth * tan),
            )
        };
        if x.is_finite() && y.is_finite() {
            Some([x, y])
        } else {
            None
        }
    }

    pub fn json(&self) -> SessionResult<Value> {
        Ok(json!({
            "target": to_json(self.state.target)?,
            "position": to_json(self.position)?,
            "yaw_deg": self.state.yaw_deg,
            "pitch_deg": self.state.pitch_deg,
            "distance": self.state.distance,
            "fov_deg": self.state.fov_deg,
            "ortho_half_height": self.state.ortho_half_height,
            "projection": self.projection,
            "aspect": self.aspect,
            "forward": to_json(self.forward)?,
            "right": to_json(self.right)?,
            "up": to_json(self.up)?,
        }))
    }
}

/// Parse the camera for a query command: `args.camera` object
/// (or flat camera fields on `args`) merged over the persisted
/// state, so an editor can send only what changed.
fn parse_cam(args: &Value, state: &ViewportState, project: &Project) -> SessionResult<Cam> {
    let mut camera = state.camera;
    let mut projection = state.projection.clone();
    let source = args.get("camera").unwrap_or(args);
    if source.is_object() {
        // Only merge when camera fields are actually present, so
        // unrelated command args never trip merge validation.
        let has_camera_field = [
            "target",
            "position",
            "yaw_deg",
            "pitch_deg",
            "distance",
            "fov_deg",
            "fov",
            "ortho_half_height",
        ]
        .iter()
        .any(|key| source.get(key).is_some());
        if has_camera_field {
            merge_camera(&mut camera, source, "camera")?;
        }
        if let Some(raw) = source.get("projection").and_then(Value::as_str) {
            projection = normalize_projection(raw)?;
        }
    } else if args.get("camera").is_some() {
        return Err(invalid("camera must be an object"));
    }
    if let Some(raw) = arg_str_opt(args, "projection") {
        projection = normalize_projection(raw)?;
    }
    let aspect = match parse_f32(
        args.get("aspect").or_else(|| source.get("aspect")),
        "aspect",
    )? {
        Some(aspect) => aspect,
        None => project.width as f32 / project.height.max(1) as f32,
    };
    Cam::new(camera, &projection, aspect)
}

fn parse_ndc(args: &Value, key: &str) -> SessionResult<[f32; 2]> {
    let value = args
        .get(key)
        .ok_or_else(|| invalid(format!("missing argument '{key}' ([x, y] in [-1, 1])")))?;
    let array = value
        .as_array()
        .ok_or_else(|| invalid(format!("{key} must be [x, y]")))?;
    if array.len() != 2 {
        return Err(invalid(format!("{key} must have exactly 2 components")));
    }
    let mut ndc = [0.0f32; 2];
    for (i, part) in array.iter().enumerate() {
        let n = part
            .as_f64()
            .ok_or_else(|| invalid(format!("{key}[{i}] must be a number")))?;
        if !n.is_finite() {
            return Err(invalid(format!("{key}[{i}] must be finite")));
        }
        ndc[i] = n as f32;
    }
    Ok(ndc)
}

/// Deterministic framing (RM-1504): distance at which the
/// bounds' bounding sphere exactly fits the smaller of the
/// vertical/horizontal half-FOV, times `margin`. Returns
/// (target, distance, ortho_half_height).
pub(crate) fn frame_bounds(
    bounds: Aabb,
    fov_deg: f32,
    aspect: f32,
    margin: f32,
) -> (Vec3, f32, f32) {
    let sphere = bounds.sphere();
    let radius = sphere.radius.max(0.25);
    let tan_v = (fov_deg.to_radians() / 2.0).tan();
    let half_v = (fov_deg.to_radians() / 2.0).sin();
    let half_h = {
        let tan_h = tan_v * aspect;
        tan_h / (1.0 + tan_h * tan_h).sqrt()
    };
    let sin_min = half_v.min(half_h).max(1e-6);
    let distance = (radius / sin_min * margin).clamp(0.05, 1e6);
    let ortho_half = (radius * margin / aspect.min(1.0)).clamp(0.01, 1e6);
    (sphere.center, distance, ortho_half)
}

fn union_bounds<'a>(nodes: impl Iterator<Item = &'a EvaluatedNode>) -> Option<Aabb> {
    let mut union: Option<Aabb> = None;
    for node in nodes {
        union = Some(match union {
            None => node.world_bounds,
            Some(acc) => acc.union(node.world_bounds),
        });
    }
    union
}

fn bounds_json(bounds: Aabb) -> SessionResult<Value> {
    Ok(json!({
        "min": to_json(bounds.min)?,
        "max": to_json(bounds.max)?,
        "center": to_json(bounds.center())?,
        "size": to_json(bounds.size())?,
        "radius": bounds.sphere().radius,
    }))
}

fn snap_scalar(value: f32, step: f32) -> f32 {
    if step > 0.0 {
        (value / step).round() * step
    } else {
        value
    }
}

fn snap_vec3(value: Vec3, step: f32) -> Vec3 {
    Vec3::new(
        snap_scalar(value.x, step),
        snap_scalar(value.y, step),
        snap_scalar(value.z, step),
    )
}

// ---- sidecar persistence -------------------------------------------------

fn sidecar_path(project_dir: &Path) -> PathBuf {
    project_dir.join(SIDECAR_NAME)
}

/// Load persisted state. Missing sidecar = defaults (a fresh
/// project has no view state yet); a corrupt sidecar is a
/// `parse_error`, never a silent reset that would lose
/// bookmarks.
fn load_state(project_dir: &Path) -> SessionResult<(ViewportState, bool)> {
    let path = sidecar_path(project_dir);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((ViewportState::default(), false));
        }
        Err(e) => {
            return Err(StructuredError::new(
                "io_error",
                format!("cannot read viewport sidecar {}: {e}", path.display()),
            ));
        }
    };
    let state: ViewportState = serde_json::from_str(&text).map_err(|e| {
        StructuredError::new(
            "parse_error",
            format!("viewport sidecar {} does not parse: {e}", path.display()),
        )
        .hint("fix or delete the sidecar; project data is unaffected")
    })?;
    if state.schema_version > SCHEMA_VERSION {
        return Err(StructuredError::new(
            "parse_error",
            format!(
                "viewport sidecar schema_version {} is newer than this build ({SCHEMA_VERSION})",
                state.schema_version
            ),
        ));
    }
    Ok((state, true))
}

/// Atomic sidecar write: temp file in the same directory +
/// rename, so a crash never leaves a torn JSON file.
fn save_state(project_dir: &Path, state: &ViewportState) -> SessionResult<PathBuf> {
    if let Some(problem) = validate_state(state).into_iter().next() {
        return Err(invalid(problem));
    }
    let path = sidecar_path(project_dir);
    let text = serde_json::to_string_pretty(state)
        .map_err(|e| StructuredError::new("serialize_failed", e.to_string()))?;
    let tmp = project_dir.join(format!("{SIDECAR_NAME}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, format!("{text}\n")).map_err(|e| {
        StructuredError::new(
            "io_error",
            format!("cannot write viewport sidecar {}: {e}", tmp.display()),
        )
    })?;
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        StructuredError::new(
            "io_error",
            format!("cannot replace viewport sidecar {}: {e}", path.display()),
        )
    })?;
    Ok(path)
}

// ---- session helpers -------------------------------------------------------

impl SessionManager {
    fn vp_project_dir(&mut self, session_id: &str) -> SessionResult<PathBuf> {
        let session = self.session_mut(session_id);
        Ok(session.editor()?.project_dir().to_path_buf())
    }

    fn vp_load(&mut self, session_id: &str) -> SessionResult<(PathBuf, ViewportState, bool)> {
        let dir = self.vp_project_dir(session_id)?;
        let (state, persisted) = load_state(&dir)?;
        Ok((dir, state, persisted))
    }

    /// Scene view for queries: (scene index when multi-scene,
    /// materialized project, frame). Mirrors `world.rs`.
    fn vp_scene_view(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<(Option<usize>, Project, u64)> {
        let session = self.session_mut(session_id);
        let playhead = session.playhead_frame;
        let project = session.editor()?.project().clone();
        let frame = arg_u64_opt(args, "frame").unwrap_or(playhead);
        if project.is_multi_scene() {
            let index = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
            if index >= project.scenes.len() {
                return Err(invalid(format!(
                    "scene index {index} out of range ({} scenes)",
                    project.scenes.len()
                )));
            }
            Ok((Some(index), project.materialize_scene(index), frame))
        } else {
            Ok((None, project, frame))
        }
    }

    fn vp_actor(args: &Value) -> Value {
        match arg_str_opt(args, "actor") {
            Some(actor) if !actor.trim().is_empty() => json!(actor),
            _ => Value::Null,
        }
    }
}

fn node_summary(node: &EvaluatedNode) -> SessionResult<Value> {
    Ok(json!({
        "uid": node.uid,
        "source_uid": node.source_uid(),
        "name": node.name,
        "kind": node.kind_str(),
        "parent_uid": node.parent_uid,
        "visible": node.visible,
        "locked": node.locked,
        "selectable": node.selectable,
        "tags": node.tags,
        "layers": node.layers,
        "world_position": to_json(node.world_position())?,
        "world_bounds": bounds_json(node.world_bounds)?,
    }))
}

fn filter_matches(node: &EvaluatedNode, args: &Value) -> bool {
    if let Some(kind) = arg_str_opt(args, "kind") {
        if node.kind_str() != kind.to_ascii_lowercase() {
            return false;
        }
    }
    if let Some(tag) = arg_str_opt(args, "tag") {
        if !node.tags.iter().any(|t| t == tag) {
            return false;
        }
    }
    if let Some(layer) = arg_str_opt(args, "layer") {
        if !node.layers.iter().any(|l| l == layer) {
            return false;
        }
    }
    true
}

fn is_container(node: &EvaluatedNode) -> bool {
    matches!(
        node.kind,
        rm_core::NodeKind::Group
            | rm_core::NodeKind::PrefabInstance { .. }
            | rm_core::NodeKind::SceneRef { .. }
    )
}

// ---- commands: state & bookmarks ------------------------------------------

impl SessionManager {
    /// viewport_state: action get (default, read) | set | reset
    /// (write). Set merges a partial `state` object (or flat
    /// fields) over the persisted state and writes the sidecar.
    pub(crate) fn cmd_viewport_state(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let action = arg_str_opt(args, "action")
            .unwrap_or("get")
            .to_ascii_lowercase();
        match action.as_str() {
            "get" => {
                self.require("read")?;
                let (dir, state, persisted) = self.vp_load(session_id)?;
                Ok(json!({
                    "state": to_json(&state)?,
                    "persisted": persisted,
                    "sidecar": sidecar_path(&dir).display().to_string(),
                }))
            }
            "set" => {
                self.require("write")?;
                let (dir, mut state, _) = self.vp_load(session_id)?;
                let patch = args.get("state").unwrap_or(args);
                merge_state(&mut state, patch)?;
                let path = save_state(&dir, &state)?;
                self.emit(
                    session_id,
                    "viewport_state_changed",
                    json!({"actor": Self::vp_actor(args)}),
                );
                Ok(json!({
                    "state": to_json(&state)?,
                    "persisted": true,
                    "sidecar": path.display().to_string(),
                }))
            }
            "reset" => {
                self.require("write")?;
                let (dir, old, _) = self.vp_load(session_id)?;
                let (bookmarks, snapshots) = if arg_bool(args, "keep_bookmarks", true) {
                    (old.bookmarks, old.snapshots)
                } else {
                    (Vec::new(), Vec::new())
                };
                let state = ViewportState {
                    bookmarks,
                    snapshots,
                    ..ViewportState::default()
                };
                let path = save_state(&dir, &state)?;
                self.emit(
                    session_id,
                    "viewport_state_changed",
                    json!({"actor": Self::vp_actor(args), "reset": true}),
                );
                Ok(json!({
                    "state": to_json(&state)?,
                    "persisted": true,
                    "sidecar": path.display().to_string(),
                }))
            }
            other => Err(invalid(format!(
                "unknown viewport_state action '{other}' (get|set|reset)"
            ))),
        }
    }

    /// viewport_bookmark: action list (read) | add | apply |
    /// delete (write). Add upserts by name; apply restores the
    /// camera (and, by default, frame + selection for shot
    /// restoration, RM-1532) into the persisted state/session.
    pub(crate) fn cmd_viewport_bookmark(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let action = arg_str_opt(args, "action")
            .unwrap_or("list")
            .to_ascii_lowercase();
        match action.as_str() {
            "list" => {
                self.require("read")?;
                let (_, state, persisted) = self.vp_load(session_id)?;
                Ok(json!({
                    "bookmarks": to_json(&state.bookmarks)?,
                    "active_bookmark": state.active_bookmark,
                    "persisted": persisted,
                }))
            }
            "add" => {
                self.require("write")?;
                let name = arg_str_opt(args, "name")
                    .filter(|n| !n.trim().is_empty() && n.len() <= 128)
                    .ok_or_else(|| invalid("bookmark name must be 1..=128 characters"))?
                    .to_string();
                let (dir, mut state, _) = self.vp_load(session_id)?;
                let mut camera = state.camera;
                if let Some(raw) = args.get("camera") {
                    merge_camera(&mut camera, raw, "camera")?;
                }
                let projection = match arg_str_opt(args, "projection") {
                    Some(raw) => normalize_projection(raw)?,
                    None => state.projection.clone(),
                };
                let session = self.session_mut(session_id);
                let playhead = session.playhead_frame;
                let selection = match string_list(args, "selection")? {
                    list if !list.is_empty() => list,
                    _ => match &session.selection {
                        Some(sel) if sel.kind == "node" => vec![sel.id.clone()],
                        _ => Vec::new(),
                    },
                };
                let bookmark = Bookmark {
                    name: name.clone(),
                    shot: arg_str_opt(args, "shot").unwrap_or("").to_string(),
                    camera,
                    projection,
                    frame: Some(arg_u64_opt(args, "frame").unwrap_or(playhead)),
                    scene: arg_u64_opt(args, "scene").map(|s| s as usize),
                    selection,
                };
                let replaced = match state.bookmarks.iter_mut().find(|b| b.name == name) {
                    Some(existing) => {
                        *existing = bookmark.clone();
                        true
                    }
                    None => {
                        if state.bookmarks.len() >= MAX_BOOKMARKS {
                            return Err(StructuredError::new(
                                "validation_failed",
                                format!("bookmark budget of {MAX_BOOKMARKS} reached"),
                            ));
                        }
                        state.bookmarks.push(bookmark.clone());
                        false
                    }
                };
                save_state(&dir, &state)?;
                self.emit(
                    session_id,
                    "viewport_bookmark_changed",
                    json!({"actor": Self::vp_actor(args), "name": name, "replaced": replaced}),
                );
                Ok(json!({
                    "bookmark": to_json(&bookmark)?,
                    "replaced": replaced,
                    "bookmarks": to_json(&state.bookmarks)?,
                }))
            }
            "apply" => {
                self.require("write")?;
                let name = arg_str_opt(args, "name")
                    .ok_or_else(|| invalid("missing string argument 'name'"))?
                    .to_string();
                let (dir, mut state, _) = self.vp_load(session_id)?;
                let bookmark = state
                    .bookmarks
                    .iter()
                    .find(|b| b.name == name)
                    .cloned()
                    .ok_or_else(|| {
                        StructuredError::new("not_found", format!("no bookmark '{name}'"))
                    })?;
                state.camera = bookmark.camera;
                state.projection = bookmark.projection.clone();
                state.active_bookmark = Some(name.clone());
                save_state(&dir, &state)?;
                let mut playhead = None;
                let mut selection = None;
                let restore_frame = if arg_bool(args, "restore_frame", true) {
                    bookmark.frame
                } else {
                    None
                };
                if let Some(frame) = restore_frame {
                    let session = self.session_mut(session_id);
                    let duration = session.editor()?.project().duration_frames;
                    if frame < duration {
                        session.playhead_frame = frame;
                        playhead = Some(frame);
                    }
                }
                let restore_selection = if arg_bool(args, "restore_selection", true) {
                    bookmark.selection.first().cloned()
                } else {
                    None
                };
                if let Some(first) = &restore_selection {
                    let session = self.session_mut(session_id);
                    let exists = session
                        .editor()
                        .map(|editor| {
                            let project = editor.project();
                            project
                                .nodes
                                .iter()
                                .any(|n| &n.uid == first || &n.name == first)
                                || project.scenes.iter().any(|scene| {
                                    scene
                                        .nodes
                                        .iter()
                                        .any(|n| &n.uid == first || &n.name == first)
                                })
                        })
                        .unwrap_or(false);
                    if exists {
                        session.selection = Some(crate::Selection {
                            kind: "node".to_string(),
                            id: first.clone(),
                        });
                        selection = Some(first.clone());
                    }
                }
                self.emit(
                    session_id,
                    "viewport_state_changed",
                    json!({"actor": Self::vp_actor(args), "bookmark": name}),
                );
                Ok(json!({
                    "bookmark": to_json(&bookmark)?,
                    "state": to_json(&state)?,
                    "playhead_frame": playhead,
                    "selection": selection,
                    "scene": bookmark.scene,
                }))
            }
            "delete" => {
                self.require("write")?;
                let name = arg_str_opt(args, "name")
                    .ok_or_else(|| invalid("missing string argument 'name'"))?
                    .to_string();
                let (dir, mut state, _) = self.vp_load(session_id)?;
                let before = state.bookmarks.len();
                state.bookmarks.retain(|b| b.name != name);
                if state.bookmarks.len() == before {
                    return Err(StructuredError::new(
                        "not_found",
                        format!("no bookmark '{name}'"),
                    ));
                }
                if state.active_bookmark.as_deref() == Some(name.as_str()) {
                    state.active_bookmark = None;
                }
                save_state(&dir, &state)?;
                self.emit(
                    session_id,
                    "viewport_bookmark_changed",
                    json!({"actor": Self::vp_actor(args), "name": name, "deleted": true}),
                );
                Ok(json!({"deleted": name, "bookmarks": to_json(&state.bookmarks)?}))
            }
            other => Err(invalid(format!(
                "unknown viewport_bookmark action '{other}' (list|add|apply|delete)"
            ))),
        }
    }

    /// viewport_frame (read; write when apply=true): frame the
    /// given uids, the session selection, or the whole scene.
    /// `preset` character|product|closeup|wide adjusts the
    /// default margin/fov (RM-1538 framing helpers).
    pub(crate) fn cmd_viewport_frame(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let apply = arg_bool(args, "apply", false);
        self.require(if apply { "write" } else { "read" })?;
        let (dir, mut state, _) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);

        let preset = arg_str_opt(args, "preset")
            .unwrap_or("")
            .to_ascii_lowercase();
        let (preset_margin, preset_fov) = match preset.as_str() {
            "" => (1.1, None),
            "character" => (1.15, Some(35.0)),
            "product" => (1.25, Some(30.0)),
            "closeup" => (1.02, Some(50.0)),
            "wide" => (1.4, Some(60.0)),
            other => {
                return Err(invalid(format!(
                    "unknown framing preset '{other}' (character|product|closeup|wide)"
                )))
            }
        };
        let margin = parse_f32(args.get("margin"), "margin")?.unwrap_or(preset_margin);
        if !(margin > 0.0 && margin <= 10.0) {
            return Err(invalid(format!("margin {margin} is outside (0, 10]")));
        }

        let requested = string_list(args, "uids")?;
        let (scope, nodes): (&str, Vec<&EvaluatedNode>) = if !requested.is_empty() {
            let mut nodes = Vec::new();
            for uid in &requested {
                let node = evaluation.get(uid).ok_or_else(|| {
                    StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
                })?;
                nodes.push(node);
            }
            ("uids", nodes)
        } else if arg_bool(args, "all", false) {
            ("all", evaluation.nodes.iter().collect())
        } else {
            let selected = {
                let session = self.session_mut(session_id);
                match &session.selection {
                    Some(sel) if sel.kind == "node" => Some(sel.id.clone()),
                    _ => None,
                }
            };
            match selected.and_then(|id| evaluation.get(&id)) {
                Some(node) => ("selection", vec![node]),
                None => ("all", evaluation.nodes.iter().collect()),
            }
        };
        if nodes.is_empty() {
            return Err(StructuredError::new(
                "validation_failed",
                "nothing to frame: the scene has no nodes",
            ));
        }
        let bounds = union_bounds(nodes.iter().copied()).expect("non-empty nodes");
        let framed_uids: Vec<String> = nodes.iter().map(|n| n.uid.clone()).collect();

        let mut cam = parse_cam(args, &state, &view)?;
        if let Some(fov) = preset_fov {
            if args.get("fov_deg").is_none()
                && args.get("camera").and_then(|c| c.get("fov_deg")).is_none()
            {
                cam.state.fov_deg = fov;
            }
        }
        let (target, distance, ortho_half) =
            frame_bounds(bounds, cam.state.fov_deg, cam.aspect, margin);
        cam.state.target = target;
        cam.state.distance = distance;
        cam.state.ortho_half_height = ortho_half;
        let cam = Cam::new(cam.state, cam.projection, cam.aspect)?;

        if apply {
            state.camera = cam.state;
            state.projection = cam.projection.to_string();
            save_state(&dir, &state)?;
            self.emit(
                session_id,
                "viewport_state_changed",
                json!({"actor": Self::vp_actor(args), "framed": scope}),
            );
        }
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "scope": scope,
            "preset": if preset.is_empty() { Value::Null } else { json!(preset) },
            "uids": framed_uids,
            "bounds": bounds_json(bounds)?,
            "margin": margin,
            "camera": cam.json()?,
            "applied": apply,
        }))
    }

    /// viewport_pick (read): NDC point -> ray -> nearest/all
    /// bounds hits with stable UIDs (RM-1510). Optional kind/
    /// tag/layer filters; `select=true` also sets the session
    /// selection to the hit's authored UID.
    pub(crate) fn cmd_viewport_pick(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, state, _) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let cam = parse_cam(args, &state, &view)?;
        let ndc = parse_ndc(args, "ndc")?;
        let ray = cam.ray_for_ndc(ndc)?;
        let options = PickOptions {
            selectable_only: arg_bool(args, "selectable_only", true),
            include_hidden: arg_bool(args, "include_hidden", false),
            max_distance: parse_f32(args.get("max_distance"), "max_distance")?
                .unwrap_or(f32::INFINITY),
        };
        if options.max_distance <= 0.0 {
            return Err(invalid("max_distance must be positive"));
        }
        let evaluation = view.node_evaluation(frame);
        let hits: Vec<Value> = evaluation
            .pick_all(ray, options)
            .into_iter()
            .filter(|hit| {
                evaluation
                    .get(&hit.uid)
                    .map(|node| filter_matches(node, args))
                    .unwrap_or(false)
            })
            .map(|hit| to_json(&hit))
            .collect::<SessionResult<Vec<_>>>()?;
        let hit = hits.first().cloned();
        let mut selection = None;
        let select_uid = if arg_bool(args, "select", false) {
            hit.as_ref()
                .and_then(|h| h.get("source_uid"))
                .and_then(Value::as_str)
                .map(str::to_string)
        } else {
            None
        };
        if let Some(source_uid) = select_uid {
            let session = self.session_mut(session_id);
            session.selection = Some(crate::Selection {
                kind: "node".to_string(),
                id: source_uid.clone(),
            });
            selection = Some(source_uid);
            self.emit(
                session_id,
                "selection_changed",
                json!({"selection": {"kind": "node", "id": selection}}),
            );
        }
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "ndc": ndc,
            "ray": {
                "origin": to_json(ray.origin)?,
                "direction": to_json(ray.direction)?,
            },
            "camera": cam.json()?,
            "hit": hit,
            "hits": hits,
            "selection": selection,
        }))
    }

    /// viewport_marquee (read): NDC rectangle -> nodes whose
    /// projected world-bounds corners/center intersect it
    /// (mode intersect|contain|center), with kind/tag/layer
    /// filters (RM-1509 filtered selection).
    pub(crate) fn cmd_viewport_marquee(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, state, _) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let cam = parse_cam(args, &state, &view)?;
        let (min, max) = parse_marquee_rect(args)?;
        let mode = arg_str_opt(args, "mode")
            .unwrap_or("intersect")
            .to_ascii_lowercase();
        if !matches!(mode.as_str(), "intersect" | "contain" | "center") {
            return Err(invalid(format!(
                "unknown marquee mode '{mode}' (intersect|contain|center)"
            )));
        }
        let selectable_only = arg_bool(args, "selectable_only", true);
        let include_hidden = arg_bool(args, "include_hidden", false);
        let include_containers = arg_bool(args, "include_containers", false);
        let inside =
            move |p: [f32; 2]| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1];
        let evaluation = view.node_evaluation(frame);
        let mut nodes = Vec::new();
        for node in &evaluation.nodes {
            if !include_containers && is_container(node) {
                continue;
            }
            if !include_hidden && !node.visible {
                continue;
            }
            if selectable_only && !node.selectable {
                continue;
            }
            if !filter_matches(node, args) {
                continue;
            }
            let corners: Vec<Option<[f32; 2]>> = node
                .world_bounds
                .corners()
                .iter()
                .map(|corner| cam.project(*corner))
                .collect();
            let center = cam.project(node.world_bounds.center());
            let matched = match mode.as_str() {
                "center" => center.map(inside).unwrap_or(false),
                "contain" => corners.iter().all(|c| c.map(inside).unwrap_or(false)),
                _ => {
                    center.map(inside).unwrap_or(false)
                        || corners.iter().any(|c| c.map(inside).unwrap_or(false))
                }
            };
            if matched {
                let mut summary = node_summary(node)?;
                summary["ndc_center"] = match center {
                    Some(center) => json!(center),
                    None => Value::Null,
                };
                nodes.push(summary);
            }
        }
        let uids: Vec<Value> = nodes.iter().map(|n| n["uid"].clone()).collect();
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "rect": {"min": min, "max": max},
            "mode": mode,
            "count": nodes.len(),
            "uids": uids,
            "nodes": nodes,
        }))
    }
}

fn parse_marquee_rect(args: &Value) -> SessionResult<([f32; 2], [f32; 2])> {
    let rect = args
        .get("rect")
        .ok_or_else(|| invalid("missing argument 'rect' ([x1,y1,x2,y2] or {min,max})"))?;
    let (a, b) = if let Some(array) = rect.as_array() {
        if array.len() != 4 {
            return Err(invalid("rect array must be [x1, y1, x2, y2]"));
        }
        let part = |i: usize| -> SessionResult<f32> {
            let n = array[i]
                .as_f64()
                .ok_or_else(|| invalid(format!("rect[{i}] must be a number")))?;
            if !n.is_finite() {
                return Err(invalid(format!("rect[{i}] must be finite")));
            }
            Ok(n as f32)
        };
        ([part(0)?, part(1)?], [part(2)?, part(3)?])
    } else if rect.is_object() {
        let corner = |key: &str| -> SessionResult<[f32; 2]> {
            let value = rect
                .get(key)
                .ok_or_else(|| invalid(format!("rect.{key} must be [x, y]")))?;
            let holder = json!({"ndc": value});
            parse_ndc(&holder, "ndc")
        };
        (corner("min")?, corner("max")?)
    } else {
        return Err(invalid("rect must be [x1,y1,x2,y2] or {min,max}"));
    };
    Ok((
        [a[0].min(b[0]), a[1].min(b[1])],
        [a[0].max(b[0]), a[1].max(b[1])],
    ))
}

// ---- command: validated undoable transform --------------------------------

fn rotation_matrix(euler_deg: Vec3) -> Mat4 {
    Mat4::rotation_z(euler_deg.z)
        .multiply(Mat4::rotation_y(euler_deg.y))
        .multiply(Mat4::rotation_x(euler_deg.x))
}

fn map_bridge_error(error: rm_editor_bridge::EditorError) -> StructuredError {
    let message = error.to_string();
    for code in [
        "world_broken_reference",
        "world_cycle",
        "world_duplicate_uid",
        "world_invalid_transform",
        "world_invalid_value",
        "world_orphan",
    ] {
        if message.contains(&format!("[{code}]")) {
            return StructuredError::new(code, message);
        }
    }
    StructuredError::from(error)
}

impl SessionManager {
    /// viewport_transform (write; read for dry_run): multi-node
    /// translate/rotate/scale (or mode=set for numeric paste,
    /// RM-1508) in world/local/parent space around a pivot,
    /// with deterministic grid/angle/ground snapping (RM-1505..
    /// 1507, RM-1535). All edits land as ONE bridge batch = one
    /// undo step; locked nodes, ancestor+descendant mixes,
    /// prefab-expanded UIDs, non-finite deltas, non-positive
    /// scale factors and shear-producing combinations are
    /// rejected before anything applies.
    ///
    /// Transforms are computed from the evaluated pose at
    /// `frame` (what the viewport shows) and written back as
    /// authored local transforms.
    pub(crate) fn cmd_viewport_transform(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let dry_run = arg_bool(args, "dry_run", false);
        self.require(if dry_run { "read" } else { "write" })?;
        let (_, state, _) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);

        let mode = arg_str_opt(args, "mode")
            .unwrap_or("translate")
            .to_ascii_lowercase();
        if !matches!(mode.as_str(), "translate" | "rotate" | "scale" | "set") {
            return Err(invalid(format!(
                "unknown transform mode '{mode}' (translate|rotate|scale|set)"
            )));
        }
        let space = normalize_space(arg_str_opt(args, "space").unwrap_or(&state.gizmo_space))?;
        let pivot_mode =
            normalize_pivot_mode(arg_str_opt(args, "pivot_mode").unwrap_or(&state.pivot_mode))?;

        // Resolve + validate the node set.
        let mut requested: Vec<String> = Vec::new();
        for uid in string_list(args, "uids")? {
            if !requested.contains(&uid) {
                requested.push(uid);
            }
        }
        if requested.is_empty() {
            return Err(invalid("uids must name at least one node"));
        }
        if requested.len() > MAX_TRANSFORM_NODES {
            return Err(StructuredError::new(
                "validation_failed",
                format!(
                    "transform of {} nodes exceeds the {MAX_TRANSFORM_NODES} budget",
                    requested.len()
                ),
            ));
        }
        let mut nodes: Vec<&EvaluatedNode> = Vec::new();
        for uid in &requested {
            let node = evaluation.get(uid).ok_or_else(|| {
                StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
            })?;
            if node.source_uid() != node.uid {
                return Err(invalid(format!(
                    "node '{}' is a prefab expansion; transform its instance '{}' instead",
                    node.uid,
                    node.source_uid()
                )));
            }
            nodes.push(node);
        }
        let locked: Vec<&str> = nodes
            .iter()
            .filter(|n| n.locked)
            .map(|n| n.uid.as_str())
            .collect();
        if !locked.is_empty() {
            return Err(StructuredError::new(
                "validation_failed",
                format!("locked nodes cannot be transformed: {}", locked.join(", ")),
            )
            .hint("unlock the nodes first (node_set_flags)"));
        }
        // Ancestor + descendant in one batch would double-apply.
        let parent_of: BTreeMap<&str, Option<&str>> = evaluation
            .nodes
            .iter()
            .map(|n| (n.uid.as_str(), n.parent_uid.as_deref()))
            .collect();
        let selected: Vec<&str> = nodes.iter().map(|n| n.uid.as_str()).collect();
        for node in &nodes {
            let mut cursor = node.parent_uid.as_deref();
            while let Some(parent) = cursor {
                if selected.contains(&parent) {
                    return Err(invalid(format!(
                        "uids contain both ancestor '{parent}' and descendant '{}'; transform the ancestor only",
                        node.uid
                    )));
                }
                cursor = parent_of.get(parent).copied().flatten();
            }
        }

        // Snap settings: args.snap merges over persisted state.
        let mut snap = state.snap;
        if let Some(raw) = args.get("snap") {
            let object = raw
                .as_object()
                .ok_or_else(|| invalid("snap must be an object"))?;
            if let Some(enabled) = object.get("enabled").and_then(Value::as_bool) {
                snap.enabled = enabled;
            } else {
                snap.enabled = true;
            }
            if let Some(grid) = parse_f32(object.get("grid"), "snap.grid")? {
                snap.grid = grid;
            }
            if let Some(angle) = parse_f32(object.get("angle_deg"), "snap.angle_deg")? {
                snap.angle_deg = angle;
            }
            if let Some(ground) = object.get("ground").and_then(Value::as_bool) {
                snap.ground = ground;
            }
        }
        if let Some(grid) = parse_f32(args.get("snap_grid"), "snap_grid")? {
            snap.grid = grid;
            snap.enabled = true;
        }
        if let Some(angle) = parse_f32(args.get("snap_angle_deg"), "snap_angle_deg")? {
            snap.angle_deg = angle;
            snap.enabled = true;
        }
        if let Some(ground) = args.get("ground_snap").and_then(Value::as_bool) {
            snap.ground = ground;
            if ground {
                snap.enabled = true;
            }
        }
        if !(0.0..=1e4).contains(&snap.grid) || !(0.0..=180.0).contains(&snap.angle_deg) {
            return Err(invalid(
                "snap.grid must be in [0, 1e4] and snap.angle_deg in [0, 180]",
            ));
        }
        let ground_y = parse_f32(args.get("ground_y"), "ground_y")?.unwrap_or(0.0);
        let ground_snap = snap.enabled && snap.ground;
        if ground_snap && (mode != "translate" || space != "world") {
            return Err(invalid(
                "ground snapping requires mode=translate and space=world",
            ));
        }

        // Pivot point in world space.
        let pivot = match pivot_mode.as_str() {
            "origin" => Vec3::ZERO,
            "cursor" => parse_vec3(args.get("cursor"), "cursor")?.unwrap_or(state.cursor),
            "active" => {
                let active = arg_str_opt(args, "active_uid")
                    .map(str::to_string)
                    .unwrap_or_else(|| requested[requested.len() - 1].clone());
                evaluation
                    .get(&active)
                    .ok_or_else(|| {
                        StructuredError::new(
                            "not_found",
                            format!("no active node '{active}' in this scene"),
                        )
                    })?
                    .world_position()
            }
            _ => {
                let mut sum = Vec3::ZERO;
                for node in &nodes {
                    sum = sum + node.world_position();
                }
                sum.scale(1.0 / nodes.len() as f32)
            }
        };
        if !pivot.is_finite() {
            return Err(invalid("pivot must be finite"));
        }

        // Delta with snapping applied deterministically.
        let mut delta = if mode == "set" {
            Vec3::ZERO
        } else {
            require_vec3(args.get("delta"), "delta")?
        };
        if snap.enabled {
            delta = match mode.as_str() {
                "translate" => snap_vec3(delta, snap.grid),
                "rotate" => snap_vec3(delta, snap.angle_deg),
                "scale" => snap_vec3(delta, snap.grid),
                _ => delta,
            };
        }
        if mode == "scale" && (delta.x <= 0.0 || delta.y <= 0.0 || delta.z <= 0.0) {
            return Err(StructuredError::new(
                "validation_failed",
                format!(
                    "scale factors must be positive, got [{}, {}, {}]",
                    delta.x, delta.y, delta.z
                ),
            ));
        }
        if ground_snap {
            let bounds = union_bounds(nodes.iter().copied()).expect("non-empty nodes");
            delta.y += ground_y - (bounds.min.y + delta.y);
        }

        // Compute every new local transform before applying any.
        let mut edits: Vec<Edit> = Vec::new();
        let mut transformed: Vec<Value> = Vec::new();
        for node in &nodes {
            let authored = view
                .nodes
                .iter()
                .find(|n| n.uid == node.uid)
                .ok_or_else(|| {
                    StructuredError::new(
                        "not_found",
                        format!("node '{}' is not authored in this scene", node.uid),
                    )
                })?;
            let before = authored.transform;
            let after = if mode == "set" {
                let raw = args
                    .get("transform")
                    .ok_or_else(|| invalid("mode=set requires a transform object"))?;
                let mut transform = before;
                if let Some(position) = parse_vec3(raw.get("position"), "transform.position")? {
                    transform.position = position;
                }
                if let Some(rotation) = parse_vec3(
                    raw.get("rotation")
                        .or_else(|| raw.get("rotation_euler_deg")),
                    "transform.rotation",
                )? {
                    transform.rotation_euler_deg = rotation;
                }
                if let Some(scale) = parse_vec3(raw.get("scale"), "transform.scale")? {
                    transform.scale = scale;
                }
                if !transform.position.is_finite()
                    || !transform.rotation_euler_deg.is_finite()
                    || !transform.scale.is_finite()
                    || transform.scale.x == 0.0
                    || transform.scale.y == 0.0
                    || transform.scale.z == 0.0
                {
                    return Err(StructuredError::new(
                        "validation_failed",
                        "transform must be finite with non-zero scale",
                    ));
                }
                transform
            } else {
                let world = node.world_matrix;
                let parent_world = node.parent_world_matrix;
                let node_euler = node.world_transform.rotation_euler_deg;
                let parent_euler = parent_world
                    .decompose(1e-4)
                    .map(|t| t.rotation_euler_deg)
                    .unwrap_or(Vec3::ZERO);
                let space_rotation = match space.as_str() {
                    "local" => rotation_matrix(node_euler),
                    "parent" => rotation_matrix(parent_euler),
                    _ => Mat4::identity(),
                };
                let new_world = if mode == "translate" {
                    let world_delta = match space.as_str() {
                        "local" => rm_core::rotate_euler_deg(delta, node_euler),
                        "parent" => rm_core::rotate_euler_deg(delta, parent_euler),
                        _ => delta,
                    };
                    Mat4::translation(world_delta).multiply(world)
                } else {
                    let delta_linear = if mode == "rotate" {
                        rotation_matrix(delta)
                    } else {
                        Mat4::scale(delta)
                    };
                    let space_inverse = space_rotation.inverse().ok_or_else(|| {
                        StructuredError::new(
                            "validation_failed",
                            "space rotation is singular; cannot transform",
                        )
                    })?;
                    let linear = space_rotation
                        .multiply(delta_linear)
                        .multiply(space_inverse);
                    Mat4::translation(pivot)
                        .multiply(linear)
                        .multiply(Mat4::translation(pivot.scale(-1.0)))
                        .multiply(world)
                };
                // World -> local, undoing the authored pivot:
                // local = parent^-1 * world, and
                // from_transform(T) = local * T(pivot).
                let parent_inverse = parent_world.inverse().ok_or_else(|| {
                    StructuredError::new(
                        "validation_failed",
                        format!("parent of '{}' has a singular world matrix", node.uid),
                    )
                })?;
                let local = parent_inverse.multiply(new_world);
                let plain = local.multiply(Mat4::translation(node.pivot));
                plain.decompose(1e-4).map_err(|e| {
                    StructuredError::new(
                        "validation_failed",
                        format!(
                            "transform of '{}' would introduce shear or singular scale: {}",
                            node.uid, e.message
                        ),
                    )
                })?
            };
            transformed.push(json!({
                "uid": node.uid,
                "name": node.name,
                "before": to_json(before)?,
                "after": to_json(after)?,
            }));
            let edit = Edit::SetNodeTransform {
                uid: node.uid.clone(),
                transform: after,
                pivot: None,
            };
            edits.push(match scene {
                Some(index) => Edit::InScene {
                    scene: index,
                    edit: Box::new(edit),
                },
                None => edit,
            });
        }

        let mut result = json!({
            "scene": scene,
            "frame": frame,
            "mode": mode,
            "space": space,
            "pivot_mode": pivot_mode,
            "pivot": to_json(pivot)?,
            "delta_applied": to_json(delta)?,
            "snap": {
                "enabled": snap.enabled,
                "grid": snap.grid,
                "angle_deg": snap.angle_deg,
                "ground": ground_snap,
                "ground_y": ground_y,
            },
            "transformed": transformed,
            "dry_run": dry_run,
        });
        if dry_run {
            return Ok(result);
        }
        let session = self.session_mut(session_id);
        session
            .editor_mut()?
            .apply_batch(&edits)
            .map_err(map_bridge_error)?;
        let state_value = self.state_json_for(session_id, false)?;
        result["dirty"] = state_value["dirty"].clone();
        result["undo_depth"] = state_value["undo_depth"].clone();
        result["can_undo"] = state_value["can_undo"].clone();
        self.emit(
            session_id,
            "state_changed",
            json!({
                "reason": "viewport_transform",
                "actor": Self::vp_actor(args),
                "uids": requested,
                "mode": mode,
            }),
        );
        Ok(result)
    }
}

// ---- commands: measure, stats, placement -----------------------------------

fn aabb_distance(a: Aabb, b: Aabb) -> f32 {
    let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
    let dy = (a.min.y - b.max.y).max(b.min.y - a.max.y).max(0.0);
    let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

impl SessionManager {
    /// viewport_measure (read, RM-1547): distance between two
    /// endpoints (node uids and/or explicit points), optional
    /// angle at the middle endpoint, and/or union bounds of a
    /// uid set. Node endpoints use bounds centers by default
    /// (`point_mode: "position"` for node origins).
    pub(crate) fn cmd_viewport_measure(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);
        let point_mode = arg_str_opt(args, "point_mode")
            .unwrap_or("bounds_center")
            .to_ascii_lowercase();
        if !matches!(point_mode.as_str(), "bounds_center" | "position") {
            return Err(invalid(format!(
                "unknown point_mode '{point_mode}' (bounds_center|position)"
            )));
        }
        let endpoint = |key: &str| -> SessionResult<Option<(Vec3, Option<String>)>> {
            if let Some(uid) = arg_str_opt(args, &format!("{key}_uid")) {
                let node = evaluation.get(uid).ok_or_else(|| {
                    StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
                })?;
                let point = if point_mode == "position" {
                    node.world_position()
                } else {
                    node.world_bounds.center()
                };
                return Ok(Some((point, Some(node.uid.clone()))));
            }
            if let Some(point) =
                parse_vec3(args.get(&format!("{key}_point")), &format!("{key}_point"))?
            {
                return Ok(Some((point, None)));
            }
            if let Some(raw) = args.get(key) {
                if let Some(uid) = raw
                    .as_str()
                    .or_else(|| raw.get("uid").and_then(Value::as_str))
                {
                    let node = evaluation.get(uid).ok_or_else(|| {
                        StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
                    })?;
                    let point = if point_mode == "position" {
                        node.world_position()
                    } else {
                        node.world_bounds.center()
                    };
                    return Ok(Some((point, Some(node.uid.clone()))));
                }
                if let Some(point) = parse_vec3(raw.get("point"), &format!("{key}.point"))? {
                    return Ok(Some((point, None)));
                }
                if let Some(point) = parse_vec3(Some(raw), key)? {
                    return Ok(Some((point, None)));
                }
            }
            Ok(None)
        };
        let a = endpoint("a")?;
        let b = endpoint("b")?;
        let c = endpoint("c")?;

        let mut result = json!({"scene": scene, "frame": frame, "point_mode": point_mode});
        let mut measured = false;
        if let (Some((pa, ua)), Some((pb, ub))) = (&a, &b) {
            let delta = *pb - *pa;
            result["a"] = json!({"uid": ua, "point": to_json(*pa)?});
            result["b"] = json!({"uid": ub, "point": to_json(*pb)?});
            result["distance"] = json!(delta.length());
            result["delta"] = to_json(delta)?;
            result["midpoint"] = to_json(pa.lerp(*pb, 0.5))?;
            if let (Some(uid_a), Some(uid_b)) = (ua, ub) {
                if let (Some(na), Some(nb)) = (evaluation.get(uid_a), evaluation.get(uid_b)) {
                    result["bounds_gap"] = json!(aabb_distance(na.world_bounds, nb.world_bounds));
                }
            }
            measured = true;
            if let Some((pc, uc)) = &c {
                let v1 = *pa - *pb;
                let v2 = *pc - *pb;
                if v1.length() == 0.0 || v2.length() == 0.0 {
                    return Err(invalid(
                        "angle endpoints must differ from the middle endpoint b",
                    ));
                }
                let cos = (vec_dot(v1, v2) / (v1.length() * v2.length())).clamp(-1.0, 1.0);
                result["c"] = json!({"uid": uc, "point": to_json(*pc)?});
                result["angle_deg"] = json!(cos.acos().to_degrees());
            }
        } else if a.is_some() || b.is_some() || c.is_some() {
            return Err(invalid(
                "measure needs both a and b endpoints (a_uid/b_uid, a_point/b_point, or a/b objects)",
            ));
        }
        let uids = string_list(args, "uids")?;
        if !uids.is_empty() {
            let mut nodes = Vec::new();
            for uid in &uids {
                nodes.push(evaluation.get(uid).ok_or_else(|| {
                    StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
                })?);
            }
            let bounds = union_bounds(nodes.iter().copied()).expect("non-empty uids");
            result["bounds"] = bounds_json(bounds)?;
            result["bounds_uids"] = json!(uids);
            result["diagonal"] = json!(bounds.size().length());
            measured = true;
        }
        if !measured {
            return Err(invalid(
                "nothing to measure: pass a/b endpoints and/or uids for bounds",
            ));
        }
        Ok(result)
    }

    /// viewport_stats (read, RM-1527): honest scene statistics
    /// from the evaluation + project data. Triangle/draw-call
    /// figures are the Wave 9 estimates and are labelled as
    /// such; texture/asset bytes are real file sizes (missing
    /// files counted, never invented).
    pub(crate) fn cmd_viewport_stats(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let dir = self.vp_project_dir(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);
        let stats = &evaluation.stats;

        let file_bytes = |paths: &[String]| -> (u64, usize) {
            let mut bytes = 0u64;
            let mut missing = 0usize;
            for path in paths {
                let relative = Path::new(path);
                let escapes = relative.is_absolute()
                    || relative
                        .components()
                        .any(|c| matches!(c, Component::ParentDir));
                if escapes {
                    missing += 1;
                    continue;
                }
                match std::fs::metadata(dir.join(relative)) {
                    Ok(meta) if meta.is_file() => bytes += meta.len(),
                    _ => missing += 1,
                }
            }
            (bytes, missing)
        };
        let texture_paths: Vec<String> = view.textures.iter().map(|t| t.path.clone()).collect();
        let (texture_bytes, textures_missing) = file_bytes(&texture_paths);
        let asset_paths: Vec<String> = view.assets.iter().map(|a| a.path.clone()).collect();
        let (asset_bytes, assets_missing) = file_bytes(&asset_paths);

        let node_lights = evaluation
            .nodes
            .iter()
            .filter(|n| n.kind_str() == "light")
            .count();
        let particle_nodes = evaluation
            .nodes
            .iter()
            .filter(|n| n.kind_str() == "particle")
            .count();
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "nodes": {
                "authored": stats.authored_nodes,
                "expanded": stats.expanded_nodes,
                "visible": stats.visible_nodes,
                "renderable": stats.renderable_nodes,
                "roots": stats.roots,
                "max_depth": stats.max_depth,
                "by_kind": stats.by_kind,
            },
            "triangles_estimate": stats.triangles_estimate,
            "draw_calls_estimate": stats.draw_calls_estimate,
            "bones": view.rigs.iter().map(|r| r.bones.len()).sum::<usize>(),
            "rigs": view.rigs.len(),
            "textures": {
                "count": view.textures.len(),
                "bytes": texture_bytes,
                "missing": textures_missing,
            },
            "assets": {
                "count": view.assets.len(),
                "bytes": asset_bytes,
                "missing": assets_missing,
            },
            "particles": {
                "estimated": view.simulation.estimated_particles(),
                "emitters": view.simulation.emitters.len(),
                "particle_nodes": particle_nodes,
            },
            "lights": {
                "node_lights": node_lights,
                "directional": if view.lights.directional.is_some() { 1 } else { 0 },
                "point": view.lights.point.len(),
                "spot": view.lights.spot.len(),
                "area": view.lights.area.len(),
                "hemisphere": if view.lights.hemisphere.is_some() { 1 } else { 0 },
            },
            "objects": view.objects.len(),
            "characters": view.characters.len(),
            "materials": view.materials.len(),
            "material_instances": view.material_instances.len(),
        }))
    }

    /// viewport_placement (read, RM-1536/1537): ray from
    /// camera+NDC (or explicit origin/direction) onto the
    /// ground plane y=ground_y or a surface node's bounds,
    /// with optional grid snapping of the placement point.
    /// Returns the point an asset drop would land on; it does
    /// not place anything itself.
    pub(crate) fn cmd_viewport_placement(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, state, _) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let ray = if args.get("origin").is_some() || args.get("direction").is_some() {
            let origin = require_vec3(args.get("origin"), "origin")?;
            let direction = require_vec3(args.get("direction"), "direction")?;
            Ray::new(origin, direction)
                .map_err(|e| StructuredError::new(e.code, e.message.clone()))?
        } else {
            let cam = parse_cam(args, &state, &view)?;
            cam.ray_for_ndc(parse_ndc(args, "ndc")?)?
        };
        let ground_y = parse_f32(args.get("ground_y"), "ground_y")?.unwrap_or(0.0);
        let offset_y = parse_f32(args.get("offset_y"), "offset_y")?.unwrap_or(0.0);
        let mode = arg_str_opt(args, "mode")
            .unwrap_or("auto")
            .to_ascii_lowercase();
        if !matches!(mode.as_str(), "auto" | "ground" | "surface") {
            return Err(invalid(format!(
                "unknown placement mode '{mode}' (auto|ground|surface)"
            )));
        }
        let evaluation = view.node_evaluation(frame);

        // Surface candidate: explicit node, or nearest pick.
        struct SurfaceHit {
            distance: f32,
            point: Vec3,
            normal: Vec3,
            uid: String,
            name: String,
        }
        let mut surface_hit: Option<SurfaceHit> = None;
        if mode != "ground" {
            if let Some(uid) = arg_str_opt(args, "surface_uid") {
                let node = evaluation.get(uid).ok_or_else(|| {
                    StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
                })?;
                if let Some((distance, point, normal)) = ray.intersect_aabb(node.world_bounds) {
                    surface_hit = Some(SurfaceHit {
                        distance,
                        point,
                        normal,
                        uid: node.uid.clone(),
                        name: node.name.clone(),
                    });
                }
            } else {
                let options = PickOptions {
                    selectable_only: arg_bool(args, "selectable_only", false),
                    include_hidden: arg_bool(args, "include_hidden", false),
                    max_distance: f32::INFINITY,
                };
                if let Some(hit) = evaluation.pick(ray, options) {
                    surface_hit = Some(SurfaceHit {
                        distance: hit.distance,
                        point: hit.point,
                        normal: hit.normal,
                        uid: hit.uid,
                        name: hit.name,
                    });
                }
            }
        }

        // Ground-plane candidate.
        let ground_hit: Option<(f32, Vec3)> = if ray.direction.y.abs() < 1e-9 {
            None
        } else {
            let t = (ground_y - ray.origin.y) / ray.direction.y;
            if t >= 0.0 {
                Some((t, ray.at(t)))
            } else {
                None
            }
        };

        let up = Vec3::new(0.0, 1.0, 0.0);
        let surface_json = |hit: &SurfaceHit| json!({"uid": hit.uid, "name": hit.name});
        let chosen = match mode.as_str() {
            "ground" => ground_hit.map(|(d, p)| (d, p, up, None)),
            "surface" => surface_hit.map(|hit| {
                let surface = Some(surface_json(&hit));
                (hit.distance, hit.point, hit.normal, surface)
            }),
            _ => match (surface_hit, ground_hit) {
                (Some(hit), Some((gd, gp))) => {
                    if hit.distance <= gd {
                        let surface = Some(surface_json(&hit));
                        Some((hit.distance, hit.point, hit.normal, surface))
                    } else {
                        Some((gd, gp, up, None))
                    }
                }
                (Some(hit), None) => {
                    let surface = Some(surface_json(&hit));
                    Some((hit.distance, hit.point, hit.normal, surface))
                }
                (None, Some((gd, gp))) => Some((gd, gp, up, None)),
                (None, None) => None,
            },
        };
        let Some((distance, mut point, normal, surface)) = chosen else {
            return Ok(json!({
                "scene": scene,
                "frame": frame,
                "hit": false,
                "reason": "ray does not reach the ground plane or a surface",
                "ray": {
                    "origin": to_json(ray.origin)?,
                    "direction": to_json(ray.direction)?,
                },
            }));
        };
        // Grid snapping: explicit snap_grid, else persisted
        // snap settings when enabled.
        let grid = match parse_f32(args.get("snap_grid"), "snap_grid")? {
            Some(grid) => grid,
            None if state.snap.enabled => state.snap.grid,
            None => 0.0,
        };
        if !(0.0..=1e4).contains(&grid) {
            return Err(invalid(format!("snap_grid {grid} is outside [0, 1e4]")));
        }
        let raw_point = point;
        if grid > 0.0 {
            point.x = snap_scalar(point.x, grid);
            point.z = snap_scalar(point.z, grid);
            if surface.is_some() && arg_bool(args, "snap_surface_y", false) {
                point.y = snap_scalar(point.y, grid);
            }
        }
        if surface.is_none() {
            point.y = ground_y;
        }
        point.y += offset_y;
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "hit": true,
            "mode": mode,
            "point": to_json(point)?,
            "raw_point": to_json(raw_point)?,
            "normal": to_json(normal)?,
            "distance": distance,
            "surface": surface,
            "ground_y": ground_y,
            "offset_y": offset_y,
            "snapped": grid > 0.0,
            "snap_grid": grid,
            "ray": {
                "origin": to_json(ray.origin)?,
                "direction": to_json(ray.direction)?,
            },
        }))
    }
}

// ---- commands: snapshots, presence, invariants ------------------------------

fn snapshot_hash(
    camera: &CameraState,
    projection: &str,
    frame: u64,
    scene: Option<usize>,
    selection: &[String],
) -> SessionResult<String> {
    let canonical = json!({
        "camera": to_json(camera)?,
        "projection": projection,
        "frame": frame,
        "scene": scene,
        "selection": selection,
    });
    Ok(sha256_hex(canonical.to_string().as_bytes()))
}

/// Hamming distance between two equal-length hex strings
/// (perceptual-hash style frame stats), in bits.
fn hamming_hex(a: &str, b: &str) -> SessionResult<u32> {
    let clean = |text: &str| text.trim().trim_start_matches("0x").to_ascii_lowercase();
    let (a, b) = (clean(a), clean(b));
    if a.len() != b.len() || a.is_empty() {
        return Err(invalid(format!(
            "hash strings must have equal non-zero length ({} vs {})",
            a.len(),
            b.len()
        )));
    }
    let mut distance = 0u32;
    for (ca, cb) in a.chars().zip(b.chars()) {
        let va = ca
            .to_digit(16)
            .ok_or_else(|| invalid(format!("hash '{a}' is not hex")))?;
        let vb = cb
            .to_digit(16)
            .ok_or_else(|| invalid(format!("hash '{b}' is not hex")))?;
        distance += (va ^ vb).count_ones();
    }
    Ok(distance)
}

impl SessionManager {
    /// viewport_snapshot: action add (default, write) | list |
    /// get (read) | delete (write). A snapshot is a metadata
    /// record (camera/frame/selection/state hash + optional
    /// caller frame stats) in the sidecar (RM-1533); it is not
    /// a rendered image.
    pub(crate) fn cmd_viewport_snapshot(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let action = arg_str_opt(args, "action")
            .unwrap_or("add")
            .to_ascii_lowercase();
        match action.as_str() {
            "list" => {
                self.require("read")?;
                let (_, state, persisted) = self.vp_load(session_id)?;
                Ok(json!({
                    "snapshots": to_json(&state.snapshots)?,
                    "persisted": persisted,
                }))
            }
            "get" => {
                self.require("read")?;
                let (_, state, _) = self.vp_load(session_id)?;
                let id = arg_str_opt(args, "id")
                    .or_else(|| arg_str_opt(args, "name"))
                    .ok_or_else(|| invalid("missing string argument 'id'"))?;
                let snapshot = state
                    .snapshots
                    .iter()
                    .find(|s| s.id == id || s.name == id)
                    .ok_or_else(|| {
                        StructuredError::new("not_found", format!("no snapshot '{id}'"))
                    })?;
                Ok(json!({"snapshot": to_json(snapshot)?}))
            }
            "add" => {
                self.require("write")?;
                let (dir, mut state, _) = self.vp_load(session_id)?;
                if state.snapshots.len() >= MAX_SNAPSHOTS {
                    return Err(StructuredError::new(
                        "validation_failed",
                        format!("snapshot budget of {MAX_SNAPSHOTS} reached"),
                    ));
                }
                let mut camera = state.camera;
                if let Some(raw) = args.get("camera") {
                    merge_camera(&mut camera, raw, "camera")?;
                }
                let projection = match arg_str_opt(args, "projection") {
                    Some(raw) => normalize_projection(raw)?,
                    None => state.projection.clone(),
                };
                let session = self.session_mut(session_id);
                let frame = arg_u64_opt(args, "frame").unwrap_or(session.playhead_frame);
                let duration = session.editor()?.project().duration_frames;
                if duration > 0 && frame >= duration {
                    return Err(StructuredError::new(
                        "validation_failed",
                        format!(
                            "snapshot frame {frame} is outside the project ({duration} frames)"
                        ),
                    ));
                }
                let selection = match string_list(args, "selection")? {
                    list if !list.is_empty() => list,
                    _ => match &session.selection {
                        Some(sel) if sel.kind == "node" => vec![sel.id.clone()],
                        _ => Vec::new(),
                    },
                };
                let scene = arg_u64_opt(args, "scene").map(|s| s as usize);
                let hash = snapshot_hash(&camera, &projection, frame, scene, &selection)?;
                let name = arg_str_opt(args, "name")
                    .filter(|n| !n.trim().is_empty() && n.len() <= 128)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("snapshot-{}", state.snapshots.len() + 1));
                let stats = match args.get("stats") {
                    Some(value) if !value.is_null() => {
                        if !value.is_object() {
                            return Err(invalid("stats must be an object"));
                        }
                        Some(value.clone())
                    }
                    _ => None,
                };
                let snapshot = Snapshot {
                    id: format!("snap-{}-{}", &hash[..8], state.snapshots.len() + 1),
                    name,
                    frame,
                    scene,
                    camera,
                    projection,
                    selection,
                    state_hash: hash,
                    stats,
                    created_unix: unix_now(),
                };
                state.snapshots.push(snapshot.clone());
                save_state(&dir, &state)?;
                self.emit(
                    session_id,
                    "viewport_snapshot_added",
                    json!({"actor": Self::vp_actor(args), "id": snapshot.id}),
                );
                Ok(json!({
                    "snapshot": to_json(&snapshot)?,
                    "snapshots": state.snapshots.len(),
                }))
            }
            "delete" => {
                self.require("write")?;
                let (dir, mut state, _) = self.vp_load(session_id)?;
                let id = arg_str_opt(args, "id")
                    .or_else(|| arg_str_opt(args, "name"))
                    .ok_or_else(|| invalid("missing string argument 'id'"))?
                    .to_string();
                let before = state.snapshots.len();
                state.snapshots.retain(|s| s.id != id && s.name != id);
                if state.snapshots.len() == before {
                    return Err(StructuredError::new(
                        "not_found",
                        format!("no snapshot '{id}'"),
                    ));
                }
                save_state(&dir, &state)?;
                Ok(json!({"deleted": id, "snapshots": state.snapshots.len()}))
            }
            other => Err(invalid(format!(
                "unknown viewport_snapshot action '{other}' (add|list|get|delete)"
            ))),
        }
    }

    /// viewport_compare (read, RM-1534): metadata A/B diff of
    /// two snapshots, plus frame-stats comparison when stats
    /// are stored on the snapshots or supplied as a_stats/
    /// b_stats (numeric field deltas and phash hamming).
    pub(crate) fn cmd_viewport_compare(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, state, _) = self.vp_load(session_id)?;
        let find = |key: &str| -> SessionResult<Snapshot> {
            let id = arg_str_opt(args, key)
                .ok_or_else(|| invalid(format!("missing string argument '{key}'")))?;
            state
                .snapshots
                .iter()
                .find(|s| s.id == id || s.name == id)
                .cloned()
                .ok_or_else(|| StructuredError::new("not_found", format!("no snapshot '{id}'")))
        };
        let a = find("a")?;
        let b = find("b")?;
        let only_a: Vec<&String> = a
            .selection
            .iter()
            .filter(|uid| !b.selection.contains(uid))
            .collect();
        let only_b: Vec<&String> = b
            .selection
            .iter()
            .filter(|uid| !a.selection.contains(uid))
            .collect();

        let stats_a = args.get("a_stats").cloned().or_else(|| a.stats.clone());
        let stats_b = args.get("b_stats").cloned().or_else(|| b.stats.clone());
        let mut stats_compare = Value::Null;
        if let (Some(sa), Some(sb)) = (&stats_a, &stats_b) {
            let mut numeric = serde_json::Map::new();
            if let (Some(oa), Some(ob)) = (sa.as_object(), sb.as_object()) {
                for (key, va) in oa {
                    if let (Some(na), Some(nb)) = (va.as_f64(), ob.get(key).and_then(Value::as_f64))
                    {
                        numeric.insert(key.clone(), json!({"a": na, "b": nb, "delta": nb - na}));
                    }
                }
            }
            let hash_of = |stats: &Value| {
                ["phash", "dhash", "hash"]
                    .iter()
                    .find_map(|key| stats.get(key).and_then(Value::as_str))
                    .map(str::to_string)
            };
            let hamming = match (hash_of(sa), hash_of(sb)) {
                (Some(ha), Some(hb)) => {
                    let bits = hamming_hex(&ha, &hb)?;
                    let total_bits = ha.trim().trim_start_matches("0x").len() as u32 * 4;
                    json!({
                        "bits": bits,
                        "total_bits": total_bits,
                        "similarity": 1.0 - bits as f64 / total_bits.max(1) as f64,
                    })
                }
                _ => Value::Null,
            };
            stats_compare = json!({"numeric": numeric, "hamming": hamming});
        }

        Ok(json!({
            "a": {"id": a.id, "name": a.name, "frame": a.frame, "state_hash": a.state_hash},
            "b": {"id": b.id, "name": b.name, "frame": b.frame, "state_hash": b.state_hash},
            "identical_metadata": a.state_hash == b.state_hash,
            "frame_delta": (b.frame as i64).saturating_sub(a.frame as i64),
            "projection": {"a": a.projection, "b": b.projection},
            "camera": {
                "target_distance": (b.camera.target - a.camera.target).length(),
                "yaw_delta_deg": wrap_yaw(b.camera.yaw_deg - a.camera.yaw_deg),
                "pitch_delta_deg": b.camera.pitch_deg - a.camera.pitch_deg,
                "distance_delta": b.camera.distance - a.camera.distance,
                "fov_delta_deg": b.camera.fov_deg - a.camera.fov_deg,
            },
            "selection": {
                "only_a": only_a,
                "only_b": only_b,
                "common": a.selection.iter().filter(|uid| b.selection.contains(uid)).count(),
            },
            "stats": stats_compare,
        }))
    }

    /// viewport_agent_presence (read, RM-1530): recent session
    /// events summarized — last activity, selection, playhead,
    /// actor when an event recorded one — plus every live
    /// session's presence. Events are the in-memory stream
    /// (last 512); the audit log remains the durable record.
    pub(crate) fn cmd_viewport_agent_presence(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        // Touch the session so presence works before project_open.
        let _ = self.session_mut(session_id);
        let limit = arg_u64_opt(args, "limit").unwrap_or(20).clamp(1, 200) as usize;
        let all_sessions = arg_bool(args, "all_sessions", false);
        let events: Vec<&crate::Event> = self
            .events
            .iter()
            .filter(|e| all_sessions || e.session_id == session_id)
            .collect();
        let recent: Vec<Value> = events
            .iter()
            .rev()
            .take(limit)
            .map(|e| {
                json!({
                    "sequence": e.sequence,
                    "session_id": e.session_id,
                    "kind": e.kind,
                    "data": e.data,
                })
            })
            .collect();
        let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
        for event in &events {
            *by_kind.entry(event.kind.as_str()).or_default() += 1;
        }
        let last_actor = events.iter().rev().find_map(|e| {
            e.data
                .get("actor")
                .and_then(Value::as_str)
                .or_else(|| e.data.get("author").and_then(Value::as_str))
                .map(str::to_string)
        });
        let last_reason = events.iter().rev().find_map(|e| {
            e.data
                .get("reason")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        let sessions: Vec<Value> = self
            .sessions
            .values()
            .map(|session| {
                json!({
                    "session_id": session.id,
                    "has_project": session.editor.is_some(),
                    "playhead_frame": session.playhead_frame,
                    "selection": session.selection,
                    "jobs": session.jobs.len(),
                })
            })
            .collect();
        let (playhead_frame, selection) = {
            let session = self.session_mut(session_id);
            (session.playhead_frame, session.selection.clone())
        };
        Ok(json!({
            "session_id": session_id,
            "actor": last_actor,
            "last_reason": last_reason,
            "playhead_frame": playhead_frame,
            "selection": selection,
            "event_counts": by_kind,
            "recent_events": recent,
            "sessions": sessions,
        }))
    }

    /// viewport_invariants (read, RM-1550): the invariant list
    /// and performance budgets, with the current persisted
    /// state and scene size validated against them.
    pub(crate) fn cmd_viewport_invariants(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, state, persisted) = self.vp_load(session_id)?;
        let (scene, view, frame) = self.vp_scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);
        let mut problems = validate_state(&state);
        let mut warnings: Vec<String> = Vec::new();
        if evaluation.stats.expanded_nodes > NODE_BUDGET {
            warnings.push(format!(
                "expanded nodes {} exceed the {NODE_BUDGET} budget",
                evaluation.stats.expanded_nodes
            ));
        }
        if evaluation.stats.renderable_nodes > OVERLAY_NODE_BUDGET {
            warnings.push(format!(
                "renderable nodes {} exceed the {OVERLAY_NODE_BUDGET} overlay-node budget; overlay rendering should cull",
                evaluation.stats.renderable_nodes
            ));
        }
        if evaluation.stats.triangles_estimate > TRIANGLE_BUDGET {
            warnings.push(format!(
                "triangle estimate {} exceeds the {TRIANGLE_BUDGET} budget",
                evaluation.stats.triangles_estimate
            ));
        }
        if let Some(active) = &state.active_bookmark {
            if !state.bookmarks.iter().any(|b| &b.name == active) {
                problems.push(format!("active_bookmark '{active}' does not exist"));
            }
        }
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "invariants": VIEWPORT_INVARIANTS,
            "budgets": {
                "max_overlays": MAX_OVERLAYS,
                "max_bookmarks": MAX_BOOKMARKS,
                "max_snapshots": MAX_SNAPSHOTS,
                "max_transform_nodes": MAX_TRANSFORM_NODES,
                "overlay_node_budget": OVERLAY_NODE_BUDGET,
                "node_budget": NODE_BUDGET,
                "triangle_budget": TRIANGLE_BUDGET,
                "pick_target_ms": PICK_BUDGET_MS,
                "marquee_target_ms": MARQUEE_BUDGET_MS,
                "frame_target_ms": FRAME_BUDGET_MS,
                "note": "time budgets are targets for the editor frame loop, not measurements",
            },
            "valid": problems.is_empty(),
            "problems": problems,
            "warnings": warnings,
            "state": {
                "persisted": persisted,
                "projection": state.projection,
                "pivot_mode": state.pivot_mode,
                "gizmo_mode": state.gizmo_mode,
                "gizmo_space": state.gizmo_space,
                "overlays": state.overlays.len(),
                "bookmarks": state.bookmarks.len(),
                "snapshots": state.snapshots.len(),
                "quality": state.quality,
            },
            "scene_size": {
                "expanded_nodes": evaluation.stats.expanded_nodes,
                "renderable_nodes": evaluation.stats.renderable_nodes,
                "triangles_estimate": evaluation.stats.triangles_estimate,
            },
        }))
    }
}

// ---- tests ------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capabilities, SessionConfig};
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Temp workspace with a copied example project, so sidecar
    /// writes never land in the repo examples.
    fn fixture() -> (PathBuf, SessionManager) {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root =
            std::env::temp_dir().join(format!("rm-session-viewport-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let mut config = SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open");
        for node in [
            json!({"name": "tower", "kind": "mesh", "position": [0.0, 1.0, 0.0],
                   "scale": [1.0, 2.0, 1.0], "tags": ["prop"]}),
            json!({"name": "crate", "kind": "mesh", "position": [3.0, 0.5, 0.0],
                   "tags": ["prop"]}),
            json!({"name": "vault", "kind": "mesh", "position": [-3.0, 0.5, 0.0],
                   "locked": true}),
        ] {
            mgr.dispatch("node_create", &node).expect("create node");
        }
        // Persist nodes so a fresh manager (read-only test,
        // bookmark roundtrip) sees the same scene.
        mgr.dispatch("project_save", &json!({})).expect("save");
        (root, mgr)
    }

    fn approx(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn framing_math_is_deterministic() {
        // 2-unit cube at origin, fov 90, square aspect:
        // radius sqrt(3), distance sqrt(3)/sin(45deg).
        let bounds = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let (target, distance, ortho) = frame_bounds(bounds, 90.0, 1.0, 1.0);
        assert_eq!(target, Vec3::ZERO);
        assert!(approx(distance as f64, 2.449_489_8, 1e-4), "{distance}");
        assert!(approx(ortho as f64, 1.732_050_8, 1e-4), "{ortho}");
        // Narrow aspect needs more distance (horizontal fit).
        let (_, narrow, _) = frame_bounds(bounds, 90.0, 0.5, 1.0);
        assert!(narrow > distance);
        // Margin scales distance linearly.
        let (_, doubled, _) = frame_bounds(bounds, 90.0, 1.0, 2.0);
        assert!(approx(doubled as f64, distance as f64 * 2.0, 1e-3));
    }

    #[test]
    fn frame_pick_and_marquee() {
        let (root, mut mgr) = fixture();
        let framed = mgr
            .dispatch(
                "viewport_frame",
                &json!({"uids": ["tower"], "fov_deg": 90.0, "aspect": 1.0, "margin": 1.0}),
            )
            .expect("frame");
        assert_eq!(framed["scope"], "uids");
        assert!(approx(
            framed["camera"]["target"]["y"].as_f64().unwrap(),
            1.0,
            1e-4
        ));
        // Bounds 1x2x1: radius sqrt(1.5), distance sqrt(3).
        assert!(
            approx(
                framed["camera"]["distance"].as_f64().unwrap(),
                1.732_050_8,
                1e-3
            ),
            "{framed}"
        );

        let camera = json!({"target": [0.0, 1.0, 0.0], "yaw_deg": 0.0, "pitch_deg": 0.0,
                            "distance": 10.0, "fov_deg": 45.0});
        let pick = mgr
            .dispatch(
                "viewport_pick",
                &json!({"camera": camera, "aspect": 1.0, "ndc": [0.0, 0.0], "select": true}),
            )
            .expect("pick");
        assert_eq!(pick["hit"]["name"], "tower", "{pick}");
        assert!(approx(pick["hit"]["distance"].as_f64().unwrap(), 9.5, 1e-3));
        assert!(pick["selection"].as_str().is_some());
        // Off-screen NDC misses everything.
        let miss = mgr
            .dispatch(
                "viewport_pick",
                &json!({"camera": camera, "aspect": 1.0, "ndc": [0.0, 0.95]}),
            )
            .expect("miss pick");
        assert!(miss["hit"].is_null(), "{miss}");
        // Orthographic pick through the center also hits.
        let ortho = mgr
            .dispatch(
                "viewport_pick",
                &json!({"camera": camera, "aspect": 1.0, "ndc": [0.0, 0.0],
                        "projection": "orthographic"}),
            )
            .expect("ortho pick");
        assert_eq!(ortho["hit"]["name"], "tower");

        // Marquee: contain mode around the tower only.
        let marquee = mgr
            .dispatch(
                "viewport_marquee",
                &json!({"camera": camera, "aspect": 1.0,
                        "rect": [-0.3, -0.3, 0.3, 0.3], "mode": "contain"}),
            )
            .expect("marquee");
        assert_eq!(marquee["count"], 1, "{marquee}");
        assert_eq!(marquee["nodes"][0]["name"], "tower");
        // Intersect mode catches a corner the center misses.
        let corner = mgr
            .dispatch(
                "viewport_marquee",
                &json!({"camera": camera, "aspect": 1.0,
                        "rect": [0.05, -0.3, 0.2, 0.3], "mode": "intersect"}),
            )
            .expect("corner marquee");
        assert_eq!(corner["count"], 1, "{corner}");
        // Tag filter excludes the untagged vault everywhere.
        let tagged = mgr
            .dispatch(
                "viewport_marquee",
                &json!({"camera": camera, "aspect": 1.0, "tag": "prop",
                        "rect": [-1.0, -1.0, 1.0, 1.0], "mode": "center"}),
            )
            .expect("tagged marquee");
        assert_eq!(tagged["count"], 2, "{tagged}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn transform_snap_undo_locked_and_spaces() {
        let (root, mut mgr) = fixture();
        let before = mgr.dispatch("project_state", &json!({})).expect("state");
        let depth_before = before["undo_depth"].as_u64().unwrap();

        // Grid-snapped multi-node translate = one undo step.
        let moved = mgr
            .dispatch(
                "viewport_transform",
                &json!({"uids": ["tower", "crate"], "mode": "translate",
                        "delta": [0.3, 0.0, 0.0], "space": "world",
                        "snap": {"grid": 0.5}}),
            )
            .expect("transform");
        assert_eq!(moved["delta_applied"]["x"], 0.5);
        assert_eq!(moved["undo_depth"].as_u64().unwrap(), depth_before + 1);
        let tower = mgr
            .dispatch("node_get", &json!({"uid": "tower"}))
            .expect("tower");
        assert_eq!(tower["node"]["world_position"]["x"], 0.5);
        mgr.dispatch("undo", &json!({})).expect("undo");
        let tower = mgr
            .dispatch("node_get", &json!({"uid": "tower"}))
            .expect("tower after undo");
        assert_eq!(tower["node"]["world_position"]["x"], 0.0);
        let crate_node = mgr
            .dispatch("node_get", &json!({"uid": "crate"}))
            .expect("crate after undo");
        assert_eq!(crate_node["node"]["world_position"]["x"], 3.0);

        // Locked nodes and zero scale are rejected pre-commit.
        let err = mgr
            .dispatch(
                "viewport_transform",
                &json!({"uids": ["vault"], "mode": "translate", "delta": [1.0, 0.0, 0.0]}),
            )
            .expect_err("locked rejected");
        assert_eq!(err.code, "validation_failed");
        let err = mgr
            .dispatch(
                "viewport_transform",
                &json!({"uids": ["crate"], "mode": "scale", "delta": [0.0, 1.0, 1.0]}),
            )
            .expect_err("zero scale rejected");
        assert_eq!(err.code, "validation_failed");

        // Rotate about the 3D cursor: crate (3,.5,0) -> (0,.5,-3).
        mgr.dispatch(
            "viewport_transform",
            &json!({"uids": ["crate"], "mode": "rotate", "delta": [0.0, 90.0, 0.0],
                    "space": "world", "pivot_mode": "cursor", "cursor": [0.0, 0.5, 0.0]}),
        )
        .expect("rotate about cursor");
        let crate_node = mgr
            .dispatch("node_get", &json!({"uid": "crate"}))
            .expect("crate rotated");
        let pos = &crate_node["node"]["world_position"];
        assert!(approx(pos["x"].as_f64().unwrap(), 0.0, 1e-4), "{pos}");
        assert!(approx(pos["z"].as_f64().unwrap(), -3.0, 1e-4), "{pos}");
        mgr.dispatch("undo", &json!({})).expect("undo rotate");

        // Local-space translate follows the node's own axes.
        mgr.dispatch(
            "node_create",
            &json!({"name": "arrow", "kind": "mesh", "position": [0.0, 5.0, 0.0],
                    "rotation": [0.0, 90.0, 0.0]}),
        )
        .expect("arrow");
        mgr.dispatch(
            "viewport_transform",
            &json!({"uids": ["arrow"], "mode": "translate", "delta": [1.0, 0.0, 0.0],
                    "space": "local"}),
        )
        .expect("local translate");
        let arrow = mgr
            .dispatch("node_get", &json!({"uid": "arrow"}))
            .expect("arrow moved");
        let pos = &arrow["node"]["world_position"];
        assert!(approx(pos["x"].as_f64().unwrap(), 0.0, 1e-4), "{pos}");
        assert!(approx(pos["z"].as_f64().unwrap(), -1.0, 1e-4), "{pos}");

        // Ground snap rests the selection bounds on y=0.
        mgr.dispatch(
            "viewport_transform",
            &json!({"uids": ["crate"], "mode": "translate", "delta": [0.0, 2.0, 0.0],
                    "space": "world", "snap": {"ground": true}, "ground_y": 0.0}),
        )
        .expect("ground snap");
        let bounds = mgr
            .dispatch("node_bounds", &json!({"uid": "crate"}))
            .expect("crate bounds");
        assert!(
            approx(
                bounds["world_bounds"]["min"]["y"].as_f64().unwrap(),
                0.0,
                1e-4
            ),
            "{bounds}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn state_bookmark_sidecar_roundtrip_not_in_ron() {
        let (root, mut mgr) = fixture();
        let ron_before = std::fs::read_to_string(root.join("fox/project.ron")).expect("ron before");
        let set = mgr
            .dispatch(
                "viewport_state",
                &json!({"action": "set", "state": {
                    "camera": {"yaw_deg": 30.0, "pitch_deg": 10.0, "distance": 8.0},
                    "projection": "orthographic",
                    "pivot_mode": "cursor",
                    "gizmo_mode": "rotate",
                    "overlays": ["grid", "safe_area"],
                    "quality": "lighting_review",
                }}),
            )
            .expect("set state");
        assert_eq!(set["state"]["camera"]["yaw_deg"], 30.0);
        assert_eq!(set["persisted"], true);
        mgr.dispatch(
            "viewport_bookmark",
            &json!({"action": "add", "name": "hero", "shot": "SH010", "actor": "agent-a"}),
        )
        .expect("bookmark add");
        assert!(root.join("fox").join(SIDECAR_NAME).is_file());
        let ron_after = std::fs::read_to_string(root.join("fox/project.ron")).expect("ron after");
        assert_eq!(
            ron_before, ron_after,
            "sidecar state must not touch project.ron"
        );
        assert!(!ron_after.contains("hero"));

        // Invalid state is rejected with a structured error.
        let err = mgr
            .dispatch(
                "viewport_state",
                &json!({"action": "set", "state": {"camera": {"fov_deg": 200.0}}}),
            )
            .expect_err("fov rejected");
        assert_eq!(err.code, "invalid_argument");
        let err = mgr
            .dispatch(
                "viewport_state",
                &json!({"action": "set", "state": {"overlays": ["bogus"]}}),
            )
            .expect_err("overlay rejected");
        assert_eq!(err.code, "invalid_argument");

        // A fresh manager on the same root sees the persisted
        // state and can apply the bookmark.
        let mut config = SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut mgr2 = SessionManager::new(config).expect("manager2");
        mgr2.dispatch("project_open", &json!({"path": "fox"}))
            .expect("reopen");
        let list = mgr2
            .dispatch("viewport_bookmark", &json!({"action": "list"}))
            .expect("bookmark list");
        assert_eq!(list["bookmarks"][0]["name"], "hero");
        assert_eq!(list["bookmarks"][0]["shot"], "SH010");
        let applied = mgr2
            .dispatch(
                "viewport_bookmark",
                &json!({"action": "apply", "name": "hero"}),
            )
            .expect("bookmark apply");
        assert_eq!(applied["state"]["camera"]["yaw_deg"], 30.0);
        assert_eq!(applied["state"]["active_bookmark"], "hero");
        let deleted = mgr2
            .dispatch(
                "viewport_bookmark",
                &json!({"action": "delete", "name": "hero"}),
            )
            .expect("bookmark delete");
        assert_eq!(deleted["bookmarks"].as_array().unwrap().len(), 0);

        // Agent presence remembers who acted.
        let presence = mgr
            .dispatch("viewport_agent_presence", &json!({}))
            .expect("presence");
        assert_eq!(presence["actor"], "agent-a", "{presence}");
        assert!(!presence["recent_events"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_placement_stats_invariants_snapshot() {
        let (root, mut mgr) = fixture();
        let measure = mgr
            .dispatch(
                "viewport_measure",
                &json!({"a_uid": "tower", "b_uid": "crate", "uids": ["tower", "crate"]}),
            )
            .expect("measure");
        // Bounds centers (0,1,0) and (3,0.5,0).
        assert!(
            approx(measure["distance"].as_f64().unwrap(), 3.041_381_3, 1e-4),
            "{measure}"
        );
        assert!(approx(
            measure["bounds"]["min"]["x"].as_f64().unwrap(),
            -0.5,
            1e-4
        ));
        assert!(approx(
            measure["bounds"]["max"]["x"].as_f64().unwrap(),
            3.5,
            1e-4
        ));
        let angle = mgr
            .dispatch(
                "viewport_measure",
                &json!({"a_point": [1.0, 0.0, 0.0], "b_point": [0.0, 0.0, 0.0],
                        "c_point": [0.0, 1.0, 0.0]}),
            )
            .expect("angle");
        assert!(approx(angle["angle_deg"].as_f64().unwrap(), 90.0, 1e-4));

        // Ground placement with grid snapping (top-down camera).
        let placement = mgr
            .dispatch(
                "viewport_placement",
                &json!({"camera": {"position": [0.0, 10.0, 0.0], "target": [0.0, 0.0, 0.0],
                                   "fov_deg": 45.0},
                        "aspect": 1.0, "ndc": [0.0724, 0.0], "mode": "ground",
                        "snap_grid": 0.5, "ground_y": 0.0}),
            )
            .expect("placement");
        assert_eq!(placement["hit"], true, "{placement}");
        assert!(approx(
            placement["raw_point"]["x"].as_f64().unwrap(),
            0.3,
            0.01
        ));
        assert_eq!(placement["point"]["x"], 0.5);
        assert_eq!(placement["point"]["y"], 0.0);
        // Surface placement lands on the tower's front face.
        let surface = mgr
            .dispatch(
                "viewport_placement",
                &json!({"camera": {"target": [0.0, 1.0, 0.0], "yaw_deg": 0.0,
                                   "pitch_deg": 0.0, "distance": 10.0},
                        "aspect": 1.0, "ndc": [0.0, 0.0], "mode": "surface"}),
            )
            .expect("surface placement");
        assert_eq!(surface["surface"]["name"], "tower", "{surface}");
        assert!(approx(surface["point"]["z"].as_f64().unwrap(), 0.5, 1e-4));
        assert_eq!(surface["normal"]["z"], 1.0);

        let stats = mgr.dispatch("viewport_stats", &json!({})).expect("stats");
        assert_eq!(stats["nodes"]["by_kind"]["mesh"], 3, "{stats}");
        assert!(stats["triangles_estimate"].as_u64().unwrap() > 0);
        assert_eq!(stats["bones"], 0);
        assert!(stats["textures"]["count"].is_number());
        assert!(stats["particles"]["estimated"].is_number());

        let invariants = mgr
            .dispatch("viewport_invariants", &json!({}))
            .expect("invariants");
        assert_eq!(invariants["valid"], true, "{invariants}");
        assert_eq!(invariants["budgets"]["max_bookmarks"], 128);
        assert!(!invariants["invariants"].as_array().unwrap().is_empty());

        // Snapshot + A/B compare with phash hamming.
        mgr.dispatch(
            "viewport_snapshot",
            &json!({"action": "add", "name": "before",
                    "stats": {"phash": "ff00", "mean_luma": 0.5}}),
        )
        .expect("snapshot a");
        mgr.dispatch(
            "viewport_snapshot",
            &json!({"action": "add", "name": "after",
                    "camera": {"yaw_deg": 45.0},
                    "stats": {"phash": "fe00", "mean_luma": 0.6}}),
        )
        .expect("snapshot b");
        let compare = mgr
            .dispatch("viewport_compare", &json!({"a": "before", "b": "after"}))
            .expect("compare");
        assert_eq!(compare["identical_metadata"], false);
        assert_eq!(compare["stats"]["hamming"]["bits"], 1, "{compare}");
        assert!(approx(
            compare["camera"]["yaw_delta_deg"].as_f64().unwrap(),
            45.0,
            1e-4
        ));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn read_only_capability_gates_writes_not_queries() {
        let root = {
            let (root, _mgr) = fixture();
            root
        };
        let mut config = SessionConfig::new(root.clone());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut mgr = SessionManager::new(config).expect("read-only manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open");
        mgr.dispatch("viewport_state", &json!({"action": "get"}))
            .expect("get allowed");
        mgr.dispatch(
            "viewport_pick",
            &json!({"ndc": [0.0, 0.0], "camera": {"target": [0.0, 1.0, 0.0],
                    "pitch_deg": 0.0, "distance": 10.0}, "aspect": 1.0}),
        )
        .expect("pick allowed");
        for (command, args) in [
            (
                "viewport_state",
                json!({"action": "set", "state": {"quality": "high"}}),
            ),
            (
                "viewport_transform",
                json!({"uids": ["tower"], "mode": "translate", "delta": [1.0, 0.0, 0.0]}),
            ),
            ("viewport_bookmark", json!({"action": "add", "name": "x"})),
            ("viewport_snapshot", json!({"action": "add", "name": "x"})),
        ] {
            let err = mgr.dispatch(command, &args).expect_err("write denied");
            assert_eq!(err.code, "capability_denied", "{command}");
        }
        // Dry-run transform is a query and stays available.
        mgr.dispatch(
            "viewport_transform",
            &json!({"uids": ["tower"], "mode": "translate", "delta": [1.0, 0.0, 0.0],
                    "dry_run": true}),
        )
        .expect("dry run allowed");
        let _ = std::fs::remove_dir_all(&root);
    }
}
