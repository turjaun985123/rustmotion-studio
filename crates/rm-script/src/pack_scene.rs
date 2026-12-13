//! Phase A pack: scene / animation / rig / asset script API
//! builders. Plan 3 domain B: B04 Scene API (RM-3151..3200),
//! B05 Animation API (RM-3201..3250), B06 Rigging API
//! (RM-3251..3300), B07 Asset API (RM-3301..3350).
//!
//! Pure builders that validate eagerly and emit typed edit
//! records (name + ordered fields) the host can serialize to
//! the existing Edit JSON. Stable IDs are validated here so an
//! invalid scene fails in the script, not mid-batch (D03/D09).
//! No host access, no filesystem: asset references are
//! capability-checked descriptors, never paths scripts can read.

use std::collections::BTreeMap;

// ----------------------------------------------------------------
// shared: typed edit record + id validation
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Str(String),
    Num(f64),
    Bool(bool),
    List(Vec<FieldValue>),
    Record(Vec<(String, FieldValue)>),
}

impl FieldValue {
    pub fn s(v: &str) -> FieldValue {
        FieldValue::Str(v.to_string())
    }
    /// Minimal JSON rendering (escaping included) so fixtures
    /// can golden-compare without a serde dependency here.
    pub fn to_json(&self) -> String {
        match self {
            FieldValue::Str(s) => format!("\"{}\"", escape_json(s)),
            FieldValue::Num(n) => {
                if *n == n.trunc() && n.abs() < 1e15 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n}")
                }
            }
            FieldValue::Bool(b) => b.to_string(),
            FieldValue::List(items) => {
                let parts: Vec<String> = items.iter().map(|i| i.to_json()).collect();
                format!("[{}]", parts.join(","))
            }
            FieldValue::Record(fields) => {
                let parts: Vec<String> = fields
                    .iter()
                    .map(|(k, v)| format!("\"{}\":{}", escape_json(k), v.to_json()))
                    .collect();
                format!("{{{}}}", parts.join(","))
            }
        }
    }
}

pub fn escape_json(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// One typed edit, in call order, ready for host serialization.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRecord {
    pub kind: String,
    pub fields: Vec<(String, FieldValue)>,
}

impl EditRecord {
    pub fn new(kind: &str) -> EditRecord {
        EditRecord {
            kind: kind.to_string(),
            fields: Vec::new(),
        }
    }
    pub fn field(mut self, key: &str, value: FieldValue) -> EditRecord {
        self.fields.push((key.to_string(), value));
        self
    }
    pub fn get(&self, key: &str) -> Option<&FieldValue> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn to_json(&self) -> String {
        let mut fields = vec![("type".to_string(), FieldValue::s(&self.kind))];
        fields.extend(self.fields.iter().cloned());
        FieldValue::Record(fields).to_json()
    }
}

/// Stable id rule shared by scenes/nodes/clips/bones/assets:
/// 1..=64 chars, alphanumeric start, then alnum/`-`/`_`/`.`.
/// Unicode letters allowed (Bangla scene ids are fine).
pub fn validate_id(id: &str) -> Result<(), String> {
    let n = id.chars().count();
    if n == 0 || n > 64 {
        return Err(format!("id '{id}' must be 1..=64 chars"));
    }
    let mut chars = id.chars();
    let first = chars.next().unwrap_or(' ');
    if !first.is_alphanumeric() {
        return Err(format!("id '{id}' must start alphanumeric"));
    }
    // Combining marks (e.g. Bangla virama/matra in দৃশ্য) are not
    // alphanumeric in Unicode but are part of the written id.
    let is_mark = |c: char| matches!(c, '\u{0300}'..='\u{036f}' | '\u{0981}'..='\u{09cd}' | '\u{09d7}' | '\u{09e2}'..='\u{09e3}' | '\u{09fe}' | '\u{200c}'..='\u{200d}');
    if !chars.all(|c| c.is_alphanumeric() || is_mark(c) || matches!(c, '-' | '_' | '.')) {
        return Err(format!("id '{id}' has invalid characters"));
    }
    Ok(())
}

fn finite(name: &str, v: f64) -> Result<f64, String> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(format!("{name} must be finite, got {v}"))
    }
}

fn vec3_field(v: [f64; 3]) -> Result<FieldValue, String> {
    for c in v {
        finite("vec3 component", c)?;
    }
    Ok(FieldValue::Record(vec![
        ("x".into(), FieldValue::Num(v[0])),
        ("y".into(), FieldValue::Num(v[1])),
        ("z".into(), FieldValue::Num(v[2])),
    ]))
}

// ----------------------------------------------------------------
// B04: scene builder
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Group,
    Mesh,
    Camera,
    Light,
    Character,
    Prop,
    Text,
    Audio,
}

impl NodeKind {
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Group => "group",
            NodeKind::Mesh => "mesh",
            NodeKind::Camera => "camera",
            NodeKind::Light => "light",
            NodeKind::Character => "character",
            NodeKind::Prop => "prop",
            NodeKind::Text => "text",
            NodeKind::Audio => "audio",
        }
    }
    pub fn from_name(name: &str) -> Option<NodeKind> {
        Some(match name {
            "group" => NodeKind::Group,
            "mesh" => NodeKind::Mesh,
            "camera" => NodeKind::Camera,
            "light" => NodeKind::Light,
            "character" => NodeKind::Character,
            "prop" => NodeKind::Prop,
            "text" => NodeKind::Text,
            "audio" => NodeKind::Audio,
            _ => return None,
        })
    }
}

/// Accumulates validated edits; duplicate ids and dangling
/// parents are caught at build time, before any host batch.
#[derive(Debug, Default)]
pub struct SceneBuilder {
    edits: Vec<EditRecord>,
    node_ids: Vec<String>,
    scene_ids: Vec<String>,
}

impl SceneBuilder {
    pub fn new() -> SceneBuilder {
        Self::default()
    }
    pub fn edits(&self) -> &[EditRecord] {
        &self.edits
    }
    pub fn into_edits(self) -> Vec<EditRecord> {
        self.edits
    }
    pub fn has_node(&self, id: &str) -> bool {
        self.node_ids.iter().any(|n| n == id)
    }

    pub fn add_scene(&mut self, id: &str, duration_frames: u32) -> Result<(), String> {
        validate_id(id)?;
        if duration_frames == 0 {
            return Err("scene duration_frames must be >= 1".into());
        }
        if self.scene_ids.iter().any(|s| s == id) {
            return Err(format!("duplicate scene id '{id}'"));
        }
        self.scene_ids.push(id.to_string());
        self.edits.push(
            EditRecord::new("addScene")
                .field("id", FieldValue::s(id))
                .field("duration_frames", FieldValue::Num(duration_frames as f64)),
        );
        Ok(())
    }

    pub fn add_node(
        &mut self,
        id: &str,
        kind: NodeKind,
        parent: Option<&str>,
        position: [f64; 3],
    ) -> Result<(), String> {
        validate_id(id)?;
        if self.has_node(id) {
            return Err(format!("duplicate node id '{id}'"));
        }
        if let Some(p) = parent {
            if !self.has_node(p) && !self.scene_ids.iter().any(|s| s == p) {
                return Err(format!("parent '{p}' not built yet (dangling)"));
            }
        }
        let mut edit = EditRecord::new("addNode")
            .field("id", FieldValue::s(id))
            .field("kind", FieldValue::s(kind.name()))
            .field("position", vec3_field(position)?);
        if let Some(p) = parent {
            edit = edit.field("parent", FieldValue::s(p));
        }
        self.node_ids.push(id.to_string());
        self.edits.push(edit);
        Ok(())
    }

    pub fn move_node(&mut self, id: &str, position: [f64; 3]) -> Result<(), String> {
        if !self.has_node(id) {
            return Err(format!("unknown node '{id}'"));
        }
        self.edits.push(
            EditRecord::new("setNodeTransform")
                .field("uid", FieldValue::s(id))
                .field("position", vec3_field(position)?),
        );
        Ok(())
    }

    pub fn tag_node(&mut self, id: &str, tag: &str) -> Result<(), String> {
        if !self.has_node(id) {
            return Err(format!("unknown node '{id}'"));
        }
        validate_id(tag)?;
        self.edits.push(
            EditRecord::new("tagNode")
                .field("uid", FieldValue::s(id))
                .field("tag", FieldValue::s(tag)),
        );
        Ok(())
    }

    pub fn add_dialogue(
        &mut self,
        scene: &str,
        character: &str,
        text: &str,
        start_frame: u32,
        duration_frames: u32,
    ) -> Result<(), String> {
        if !self.scene_ids.iter().any(|s| s == scene) {
            return Err(format!("unknown scene '{scene}'"));
        }
        if text.trim().is_empty() {
            return Err("dialogue text must not be empty".into());
        }
        if duration_frames == 0 {
            return Err("dialogue duration_frames must be >= 1".into());
        }
        self.edits.push(
            EditRecord::new("addDialogue")
                .field("scene", FieldValue::s(scene))
                .field("character", FieldValue::s(character))
                .field("text", FieldValue::s(text))
                .field("start_frame", FieldValue::Num(start_frame as f64))
                .field("duration_frames", FieldValue::Num(duration_frames as f64)),
        );
        Ok(())
    }

    pub fn set_transition(
        &mut self,
        after_scene: &str,
        kind: &str,
        duration_frames: u32,
    ) -> Result<(), String> {
        if !self.scene_ids.iter().any(|s| s == after_scene) {
            return Err(format!("unknown scene '{after_scene}'"));
        }
        if !matches!(kind, "cut" | "fade" | "dissolve" | "wipe") {
            return Err(format!("unknown transition kind '{kind}'"));
        }
        self.edits.push(
            EditRecord::new("setTransition")
                .field("after", FieldValue::s(after_scene))
                .field("kind", FieldValue::s(kind))
                .field("duration_frames", FieldValue::Num(duration_frames as f64)),
        );
        Ok(())
    }

    /// Deterministic digest of the edit list (FNV-1a over JSON),
    /// for golden fixtures / pose-hash style comparisons.
    pub fn digest(&self) -> String {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for edit in &self.edits {
            for b in edit.to_json().bytes() {
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        format!("{hash:016x}")
    }
}

// ----------------------------------------------------------------
// B05: animation API (clips, curves, events, state machines)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Linear,
    Smooth,
    Bezier,
}

impl Interpolation {
    pub fn name(self) -> &'static str {
        match self {
            Interpolation::Step => "step",
            Interpolation::Linear => "linear",
            Interpolation::Smooth => "smooth",
            Interpolation::Bezier => "bezier",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Keyframe {
    pub frame: u32,
    pub value: f64,
    pub interp: Interpolation,
}

/// A scalar animation curve. Keys sorted, duplicate frames
/// rejected; sampling is pure and deterministic.
#[derive(Debug, Clone, Default)]
pub struct Curve {
    keys: Vec<Keyframe>,
}

impl Curve {
    pub fn new() -> Curve {
        Self::default()
    }
    pub fn add_key(&mut self, frame: u32, value: f64, interp: Interpolation) -> Result<(), String> {
        finite("keyframe value", value)?;
        if self.keys.iter().any(|k| k.frame == frame) {
            return Err(format!("duplicate keyframe at frame {frame}"));
        }
        self.keys.push(Keyframe {
            frame,
            value,
            interp,
        });
        self.keys.sort_by_key(|k| k.frame);
        Ok(())
    }
    pub fn keys(&self) -> &[Keyframe] {
        &self.keys
    }
    /// Sample at a fractional frame; holds end values outside.
    pub fn sample(&self, frame: f64) -> Option<f64> {
        let first = self.keys.first()?;
        let last = self.keys.last()?;
        if frame <= first.frame as f64 {
            return Some(first.value);
        }
        if frame >= last.frame as f64 {
            return Some(last.value);
        }
        let idx = self.keys.partition_point(|k| (k.frame as f64) <= frame);
        let (a, b) = (&self.keys[idx - 1], &self.keys[idx]);
        let t = (frame - a.frame as f64) / (b.frame - a.frame) as f64;
        Some(match a.interp {
            Interpolation::Step => a.value,
            Interpolation::Linear | Interpolation::Bezier => a.value + (b.value - a.value) * t,
            Interpolation::Smooth => {
                let s = t * t * (3.0 - 2.0 * t);
                a.value + (b.value - a.value) * s
            }
        })
    }
    /// Retiming: scale all key frames by a factor (rounded,
    /// collisions reported instead of silently merging).
    pub fn retime(&self, factor: f64) -> Result<Curve, String> {
        if factor <= 0.0 || !factor.is_finite() {
            return Err("retime factor must be positive".into());
        }
        let mut out = Curve::new();
        for k in &self.keys {
            let frame = (k.frame as f64 * factor).round() as u32;
            out.add_key(frame, k.value, k.interp)?;
        }
        Ok(out)
    }
    pub fn to_edit(&self, target: &str, property: &str) -> Result<EditRecord, String> {
        validate_id(target)?;
        if self.keys.is_empty() {
            return Err("cannot emit an empty curve".into());
        }
        let keys: Vec<FieldValue> = self
            .keys
            .iter()
            .map(|k| {
                FieldValue::Record(vec![
                    ("frame".into(), FieldValue::Num(k.frame as f64)),
                    ("value".into(), FieldValue::Num(k.value)),
                    ("interp".into(), FieldValue::s(k.interp.name())),
                ])
            })
            .collect();
        Ok(EditRecord::new("setCurve")
            .field("target", FieldValue::s(target))
            .field("property", FieldValue::s(property))
            .field("keys", FieldValue::List(keys)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipSpec {
    pub id: String,
    pub duration_frames: u32,
    pub looping: bool,
}

impl ClipSpec {
    pub fn new(id: &str, duration_frames: u32, looping: bool) -> Result<ClipSpec, String> {
        validate_id(id)?;
        if duration_frames == 0 {
            return Err("clip duration_frames must be >= 1".into());
        }
        Ok(ClipSpec {
            id: id.to_string(),
            duration_frames,
            looping,
        })
    }
    /// Local frame for a global frame; looping wraps, one-shot
    /// clamps and reports finished via `None` past the end.
    pub fn local_frame(&self, frame: u32) -> Option<u32> {
        if self.looping {
            Some(frame % self.duration_frames)
        } else if frame < self.duration_frames {
            Some(frame)
        } else {
            None
        }
    }
}

/// Animation event marker on a timeline (stable order by frame,
/// then insertion sequence — B10 ordering law in miniature).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimEvent {
    pub frame: u32,
    pub seq: u64,
    pub name: String,
}

#[derive(Debug, Default)]
pub struct EventTrack {
    events: Vec<AnimEvent>,
    next_seq: u64,
}

impl EventTrack {
    pub fn new() -> EventTrack {
        Self::default()
    }
    pub fn add(&mut self, frame: u32, name: &str) -> Result<(), String> {
        validate_id(name)?;
        self.events.push(AnimEvent {
            frame,
            seq: self.next_seq,
            name: name.to_string(),
        });
        self.next_seq += 1;
        self.events.sort_by_key(|e| (e.frame, e.seq));
        Ok(())
    }
    /// Events in [from, to) in stable order.
    pub fn between(&self, from: u32, to: u32) -> Vec<&AnimEvent> {
        self.events
            .iter()
            .filter(|e| e.frame >= from && e.frame < to)
            .collect()
    }
}

/// Deterministic animation state machine: named states, guarded
/// transitions evaluated in declaration order, no hidden loops
/// (one transition per tick, documented).
#[derive(Debug, Clone)]
pub struct StateMachine {
    pub initial: String,
    states: Vec<String>,
    transitions: Vec<(String, String, String)>, // from, guard, to
}

impl StateMachine {
    pub fn new(initial: &str) -> Result<StateMachine, String> {
        validate_id(initial)?;
        Ok(StateMachine {
            initial: initial.to_string(),
            states: vec![initial.to_string()],
            transitions: Vec::new(),
        })
    }
    pub fn add_state(&mut self, name: &str) -> Result<(), String> {
        validate_id(name)?;
        if self.states.iter().any(|s| s == name) {
            return Err(format!("duplicate state '{name}'"));
        }
        self.states.push(name.to_string());
        Ok(())
    }
    pub fn add_transition(&mut self, from: &str, guard: &str, to: &str) -> Result<(), String> {
        for s in [from, to] {
            if !self.states.iter().any(|x| x == s) {
                return Err(format!("unknown state '{s}'"));
            }
        }
        self.transitions
            .push((from.into(), guard.into(), to.into()));
        Ok(())
    }
    /// One tick: first transition whose guard is true wins.
    pub fn tick(&self, current: &str, guards: &BTreeMap<String, bool>) -> String {
        for (from, guard, to) in &self.transitions {
            if from == current && guards.get(guard).copied().unwrap_or(false) {
                return to.clone();
            }
        }
        current.to_string()
    }
    pub fn unreachable_states(&self) -> Vec<String> {
        self.states
            .iter()
            .filter(|s| *s != &self.initial && !self.transitions.iter().any(|(_, _, to)| to == *s))
            .cloned()
            .collect()
    }
}

// ----------------------------------------------------------------
// B06: rigging API (bones, poses, constraints, IK targets)
// ----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BoneSpec {
    pub name: String,
    pub parent: Option<String>,
    pub length: f64,
    pub limit_deg: Option<(f64, f64)>,
}

#[derive(Debug, Default)]
pub struct RigBuilder {
    bones: Vec<BoneSpec>,
}

impl RigBuilder {
    pub fn new() -> RigBuilder {
        Self::default()
    }
    pub fn add_bone(
        &mut self,
        name: &str,
        parent: Option<&str>,
        length: f64,
    ) -> Result<(), String> {
        validate_id(name)?;
        if length <= 0.0 || !length.is_finite() {
            return Err(format!("bone '{name}' length must be positive"));
        }
        if self.bones.iter().any(|b| b.name == name) {
            return Err(format!("duplicate bone '{name}'"));
        }
        if let Some(p) = parent {
            if !self.bones.iter().any(|b| b.name == p) {
                return Err(format!("parent bone '{p}' not added yet"));
            }
        }
        self.bones.push(BoneSpec {
            name: name.to_string(),
            parent: parent.map(|p| p.to_string()),
            length,
            limit_deg: None,
        });
        Ok(())
    }
    pub fn set_limit(&mut self, name: &str, min_deg: f64, max_deg: f64) -> Result<(), String> {
        if min_deg > max_deg {
            return Err("bone limit min > max".into());
        }
        let bone = self
            .bones
            .iter_mut()
            .find(|b| b.name == name)
            .ok_or_else(|| format!("unknown bone '{name}'"))?;
        bone.limit_deg = Some((min_deg, max_deg));
        Ok(())
    }
    pub fn bones(&self) -> &[BoneSpec] {
        &self.bones
    }
    /// Chain from root to `name` (inclusive), for IK/FK tooling.
    pub fn chain_to(&self, name: &str) -> Option<Vec<String>> {
        let mut chain = Vec::new();
        let mut cur = name.to_string();
        loop {
            let bone = self.bones.iter().find(|b| b.name == cur)?;
            chain.push(bone.name.clone());
            match &bone.parent {
                Some(p) => cur = p.clone(),
                None => break,
            }
        }
        chain.reverse();
        Some(chain)
    }
    pub fn total_chain_length(&self, name: &str) -> Option<f64> {
        let chain = self.chain_to(name)?;
        Some(
            chain
                .iter()
                .filter_map(|n| self.bones.iter().find(|b| &b.name == n))
                .map(|b| b.length)
                .sum(),
        )
    }
}

/// A pose: bone -> rotation degrees, validated against limits.
#[derive(Debug, Clone, Default)]
pub struct Pose {
    pub rotations: BTreeMap<String, f64>,
}

impl Pose {
    pub fn set(&mut self, bone: &str, deg: f64) -> Result<(), String> {
        finite("pose rotation", deg)?;
        self.rotations.insert(bone.to_string(), deg);
        Ok(())
    }
    pub fn validate(&self, rig: &RigBuilder) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, deg) in &self.rotations {
            match rig.bones().iter().find(|b| &b.name == name) {
                None => problems.push(format!("pose names unknown bone '{name}'")),
                Some(bone) => {
                    if let Some((lo, hi)) = bone.limit_deg {
                        if *deg < lo || *deg > hi {
                            problems
                                .push(format!("bone '{name}' at {deg}deg outside [{lo}, {hi}]"));
                        }
                    }
                }
            }
        }
        problems
    }
    /// Blend two poses (missing bones read as 0deg rest).
    pub fn blend(a: &Pose, b: &Pose, t: f64) -> Pose {
        let mut out = Pose::default();
        let t = t.clamp(0.0, 1.0);
        for name in a.rotations.keys().chain(b.rotations.keys()) {
            if out.rotations.contains_key(name) {
                continue;
            }
            let va = a.rotations.get(name).copied().unwrap_or(0.0);
            let vb = b.rotations.get(name).copied().unwrap_or(0.0);
            out.rotations.insert(name.clone(), va + (vb - va) * t);
        }
        out
    }
}

/// Two-bone IK reachability + elbow angle (law of cosines).
/// Returns None when the target is beyond reach (script gets a
/// clean error instead of a NaN pose).
pub fn two_bone_ik(l1: f64, l2: f64, distance: f64) -> Option<(f64, f64)> {
    if l1 <= 0.0 || l2 <= 0.0 || distance < 0.0 {
        return None;
    }
    if distance > l1 + l2 || distance < (l1 - l2).abs() {
        return None;
    }
    let cos_elbow = ((l1 * l1 + l2 * l2 - distance * distance) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
    let elbow_deg = cos_elbow.acos() * 180.0 / std::f64::consts::PI;
    let cos_shoulder = if distance < f64::EPSILON {
        1.0
    } else {
        ((l1 * l1 + distance * distance - l2 * l2) / (2.0 * l1 * distance)).clamp(-1.0, 1.0)
    };
    let shoulder_deg = cos_shoulder.acos() * 180.0 / std::f64::consts::PI;
    Some((shoulder_deg, elbow_deg))
}

/// Skin-weight validation: per-vertex weights sum to 1, at most
/// `max_influences`, no negative/NaN weights.
pub fn validate_skin_weights(
    vertices: &[Vec<(String, f64)>],
    max_influences: usize,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, weights) in vertices.iter().enumerate() {
        if weights.len() > max_influences {
            problems.push(format!(
                "vertex {i}: {} influences > {max_influences}",
                weights.len()
            ));
        }
        let mut sum = 0.0;
        for (bone, w) in weights {
            if !w.is_finite() || *w < 0.0 {
                problems.push(format!("vertex {i}: bad weight {w} for '{bone}'"));
            }
            sum += w;
        }
        if (sum - 1.0).abs() > 1e-4 {
            problems.push(format!("vertex {i}: weights sum to {sum}, not 1"));
        }
    }
    problems
}

// ----------------------------------------------------------------
// B07: asset API descriptors (capability-scoped references)
// ----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Model,
    Texture,
    Audio,
    Font,
    Script,
    Data,
}

impl AssetKind {
    pub fn name(self) -> &'static str {
        match self {
            AssetKind::Model => "model",
            AssetKind::Texture => "texture",
            AssetKind::Audio => "audio",
            AssetKind::Font => "font",
            AssetKind::Script => "script",
            AssetKind::Data => "data",
        }
    }
    pub fn from_extension(ext: &str) -> Option<AssetKind> {
        Some(match ext.to_ascii_lowercase().as_str() {
            "glb" | "gltf" | "obj" => AssetKind::Model,
            "png" | "jpg" | "jpeg" | "webp" | "ktx2" => AssetKind::Texture,
            "wav" | "mp3" | "ogg" | "flac" => AssetKind::Audio,
            "ttf" | "otf" | "woff2" => AssetKind::Font,
            "rms" => AssetKind::Script,
            "json" | "csv" | "txt" => AssetKind::Data,
            _ => return None,
        })
    }
}

/// A script-visible asset reference. The script names an asset
/// the host provided; it never sees a filesystem path. Hash is
/// the host's content hash, checked at package time (B13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRef {
    pub id: String,
    pub kind: AssetKind,
    pub content_hash: String,
    pub license: String,
}

impl AssetRef {
    pub fn new(
        id: &str,
        kind: AssetKind,
        content_hash: &str,
        license: &str,
    ) -> Result<AssetRef, String> {
        validate_id(id)?;
        if content_hash.len() < 8 || !content_hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("asset '{id}' needs a hex content hash"));
        }
        if license.trim().is_empty() {
            return Err(format!("asset '{id}' needs a license note"));
        }
        // Path traversal can never enter through an id.
        if id.contains('/') || id.contains('\\') || id.contains("..") {
            return Err(format!("asset id '{id}' looks like a path"));
        }
        Ok(AssetRef {
            id: id.to_string(),
            kind,
            content_hash: content_hash.to_ascii_lowercase(),
            license: license.to_string(),
        })
    }
    pub fn to_edit(&self) -> EditRecord {
        EditRecord::new("referenceAsset")
            .field("id", FieldValue::s(&self.id))
            .field("kind", FieldValue::s(self.kind.name()))
            .field("hash", FieldValue::s(&self.content_hash))
            .field("license", FieldValue::s(&self.license))
    }
}

/// Preflight a set of asset refs: duplicates, hash collisions
/// with different ids, missing kinds a scene requires.
pub fn asset_preflight(assets: &[AssetRef], required_kinds: &[AssetKind]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, a) in assets.iter().enumerate() {
        for b in &assets[i + 1..] {
            if a.id == b.id {
                problems.push(format!("duplicate asset id '{}'", a.id));
            }
            if a.content_hash == b.content_hash && a.id != b.id {
                problems.push(format!(
                    "assets '{}' and '{}' share content hash (dedupe?)",
                    a.id, b.id
                ));
            }
        }
    }
    for kind in required_kinds {
        if !assets.iter().any(|a| a.kind == *kind) {
            problems.push(format!("missing required {} asset", kind.name()));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_validation() {
        assert!(validate_id("fox-1").is_ok());
        assert!(validate_id("দৃশ্য-১").is_ok());
        assert!(validate_id("").is_err());
        assert!(validate_id("-fox").is_err());
        assert!(validate_id("a/b").is_err());
        assert!(validate_id(&"x".repeat(65)).is_err());
    }

    #[test]
    fn scene_builder_catches_duplicates_and_dangling() {
        let mut b = SceneBuilder::new();
        b.add_scene("forest", 90).unwrap();
        assert!(b.add_scene("forest", 10).is_err());
        assert!(b.add_scene("empty", 0).is_err());
        b.add_node("set", NodeKind::Group, Some("forest"), [0.0, 0.0, 0.0])
            .unwrap();
        b.add_node("tower", NodeKind::Mesh, Some("set"), [0.0, 1.0, 0.0])
            .unwrap();
        assert!(b.add_node("tower", NodeKind::Mesh, None, [0.0; 3]).is_err());
        assert!(b
            .add_node("orphan", NodeKind::Mesh, Some("nope"), [0.0; 3])
            .is_err());
        assert!(b.move_node("ghost", [0.0; 3]).is_err());
        b.add_dialogue("forest", "fox", "ক্ষমা করো…", 10, 60).unwrap();
        assert!(b.add_dialogue("forest", "fox", "  ", 0, 10).is_err());
        b.set_transition("forest", "fade", 15).unwrap();
        assert!(b.set_transition("forest", "explode", 15).is_err());
        assert_eq!(b.edits().len(), 5);
        assert!(b.edits()[0].to_json().contains("\"type\":\"addScene\""));
        // digest deterministic + sensitive
        let d1 = b.digest();
        assert_eq!(d1, b.digest());
        b.tag_node("tower", "prop").unwrap();
        assert_ne!(d1, b.digest());
    }

    #[test]
    fn json_escaping() {
        let v = FieldValue::s("a\"b\\c\nশিয়াল");
        assert_eq!(v.to_json(), "\"a\\\"b\\\\c\\nশিয়াল\"");
        assert_eq!(FieldValue::Num(3.0).to_json(), "3");
        assert_eq!(FieldValue::Num(3.5).to_json(), "3.5");
    }

    #[test]
    fn curve_sampling_and_retime() {
        let mut c = Curve::new();
        c.add_key(0, 0.0, Interpolation::Linear).unwrap();
        c.add_key(10, 10.0, Interpolation::Step).unwrap();
        c.add_key(20, 20.0, Interpolation::Linear).unwrap();
        assert!(c.add_key(10, 5.0, Interpolation::Linear).is_err());
        assert_eq!(c.sample(-5.0), Some(0.0));
        assert_eq!(c.sample(5.0), Some(5.0));
        assert_eq!(c.sample(15.0), Some(10.0)); // step holds
        assert_eq!(c.sample(99.0), Some(20.0));
        assert_eq!(Curve::new().sample(0.0), None);
        let slow = c.retime(2.0).unwrap();
        assert_eq!(slow.keys()[1].frame, 20);
        assert!(c.retime(0.0).is_err());
        let edit = c.to_edit("fox", "position.x").unwrap();
        assert_eq!(edit.kind, "setCurve");
    }

    #[test]
    fn clip_and_event_ordering() {
        let loop_clip = ClipSpec::new("walk", 24, true).unwrap();
        assert_eq!(loop_clip.local_frame(25), Some(1));
        let once = ClipSpec::new("jump", 24, false).unwrap();
        assert_eq!(once.local_frame(24), None);
        assert!(ClipSpec::new("bad", 0, false).is_err());
        let mut track = EventTrack::new();
        track.add(10, "step").unwrap();
        track.add(0, "start").unwrap();
        track.add(10, "land").unwrap();
        let names: Vec<&str> = track
            .between(0, 20)
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(names, vec!["start", "step", "land"]);
    }

    #[test]
    fn state_machine_ticks_deterministically() {
        let mut sm = StateMachine::new("idle").unwrap();
        sm.add_state("walk").unwrap();
        sm.add_state("run").unwrap();
        sm.add_state("orphan").unwrap();
        sm.add_transition("idle", "moving", "walk").unwrap();
        sm.add_transition("walk", "fast", "run").unwrap();
        assert!(sm.add_transition("idle", "x", "nope").is_err());
        let mut guards = BTreeMap::new();
        guards.insert("moving".to_string(), true);
        assert_eq!(sm.tick("idle", &guards), "walk");
        assert_eq!(sm.tick("walk", &guards), "walk");
        assert_eq!(sm.unreachable_states(), vec!["orphan".to_string()]);
    }

    #[test]
    fn rig_pose_and_ik() {
        let mut rig = RigBuilder::new();
        rig.add_bone("hips", None, 0.2).unwrap();
        rig.add_bone("spine", Some("hips"), 0.3).unwrap();
        rig.add_bone("head", Some("spine"), 0.25).unwrap();
        assert!(rig.add_bone("arm", Some("nope"), 0.3).is_err());
        assert!(rig.add_bone("bad", None, 0.0).is_err());
        rig.set_limit("head", -60.0, 60.0).unwrap();
        assert_eq!(rig.chain_to("head").unwrap(), vec!["hips", "spine", "head"]);
        assert!((rig.total_chain_length("head").unwrap() - 0.75).abs() < 1e-9);
        let mut pose = Pose::default();
        pose.set("head", 90.0).unwrap();
        pose.set("ghost", 0.0).unwrap();
        assert_eq!(pose.validate(&rig).len(), 2);
        let mut a = Pose::default();
        a.set("head", 0.0).unwrap();
        let mut b = Pose::default();
        b.set("head", 60.0).unwrap();
        assert_eq!(Pose::blend(&a, &b, 0.5).rotations["head"], 30.0);
        let (shoulder, elbow) = two_bone_ik(1.0, 1.0, 1.0).unwrap();
        assert!((elbow - 60.0).abs() < 1e-9);
        assert!((shoulder - 60.0).abs() < 1e-9);
        assert!(two_bone_ik(1.0, 1.0, 3.0).is_none());
    }

    #[test]
    fn skin_weights_and_assets() {
        let good = vec![vec![("hips".into(), 0.5), ("spine".into(), 0.5)]];
        assert!(validate_skin_weights(&good, 4).is_empty());
        let bad = vec![vec![("hips".into(), 0.5)]];
        assert_eq!(validate_skin_weights(&bad, 4).len(), 1);
        let asset = AssetRef::new("fox-model", AssetKind::Model, "ABCDEF0123", "CC0").unwrap();
        assert_eq!(asset.content_hash, "abcdef0123");
        assert!(AssetRef::new("fox", AssetKind::Model, "xyz", "CC0").is_err());
        assert!(AssetRef::new("fox", AssetKind::Model, "abcdef0123", " ").is_err());
        assert_eq!(AssetKind::from_extension("GLB"), Some(AssetKind::Model));
        assert_eq!(AssetKind::from_extension("exe"), None);
        let problems = asset_preflight(&[asset], &[AssetKind::Audio]);
        assert_eq!(problems.len(), 1);
    }
}
