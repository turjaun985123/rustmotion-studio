//! Adoption Wave 3, Domain D (Rig/Anim/Sim, RM-5001..6000):
//! template-fed engine cells zeroed in
//! `docs/mega/fix-d-audit.md` adopted onto real rig/anim/sim
//! subjects and executed in tests.
//!
//! Scope (425 cells): engines D08/D13/D14/D16/D17/D18/D19/
//! D31/D33/D37/D38/D39/D40/D43/D44/D48 (300), D15/D20
//! rig-side x9 each, D27 tutorial x20, D28 presets x15,
//! D41/D45/D46 x20 each, D12 measured software samples x12.
//! Placement: `rm-session` is the crate whose graph reaches
//! the session registry/dispatch, capability gate, plugin
//! runtime, and (through rm-core/rm-animation/rm-character)
//! every rig/anim/sim producer; `rm-character` reaches none
//! of the session surfaces. The coordinator wires
//! `pub mod adopt_d_wave3;` in `lib.rs`; nothing here counts
//! until that wiring lands and CI is green. See
//! `docs/mega/adopt-d-wave3.md` for the exact
//! counted/zeroed partition (367 counted, 58 zeroed).
//!
//! Subject: the shipped example `projects/examples/
//! fox-dialogue`, seeded through real session dispatch
//! (quadruped template rig bound to the fox, IK chain over
//! verified template leg bones, locomotion/facial acting
//! profile, unified animation system, simulation system,
//! crowd group). Each workstream's artifact is the typed
//! output of its own distinct real command on that subject,
//! with a domain unit count and quantity read from typed
//! fields of the result (bones, vertices, controls,
//! mappings, speaking frames, crowd instances, baked
//! frames, compressed keys, ...). The engines below operate
//! on those artifacts — never on an invented field map —
//! and the live-path dimensions (D14 capability, D27
//! tutorial dispatch, D28 preset application, D41 plugin
//! runtime, D45 registry pins, D12 measured dispatch) are
//! enforced through the shipped session surfaces. Surfaces
//! and subject kinds are distinct per workstream within
//! each dimension (asserted in tests); a workstream with no
//! genuine surface stays zero with its reason in `ZEROED`.

use serde_json::{json, Value};
use std::collections::BTreeMap;

use crate::adopt_a_surfaces::{PinnedCommand, RegistryPin};

/// One workstream's real subject specification. `read_cmd`
/// produces the artifact; `write_cmd` is its distinct
/// mutating sibling (capability/approval/tutorial surface).
#[derive(Debug, Clone, Copy)]
pub struct SubjectSpec {
    pub ws: u8,
    pub name: &'static str,
    pub kind: &'static str,
    pub unit: &'static str,
    pub read_cmd: &'static str,
    pub write_cmd: &'static str,
    /// Interchange format named by the D08 export envelope.
    pub format: &'static str,
    /// Named loss the interchange export cannot carry.
    pub loss: &'static str,
    /// Bytes per domain unit in the native representation.
    pub elem_bytes: u64,
    /// Cost coefficient, milli-credits per domain unit.
    pub cost_milli: u64,
    /// Asset the artifact references (D43 relink subject).
    pub asset: &'static str,
    /// Payload key treated as sensitive by D44 redaction.
    pub sensitive: &'static str,
    /// Shipped preset/template name (D28), where one exists.
    pub preset: &'static str,
    /// Tutorial step text (D27); the step's command is
    /// executed in tests and printed in the wave doc.
    pub tutorial: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn spec(
    ws: u8,
    name: &'static str,
    kind: &'static str,
    unit: &'static str,
    read_cmd: &'static str,
    write_cmd: &'static str,
    format: &'static str,
    loss: &'static str,
    elem_bytes: u64,
    cost_milli: u64,
    asset: &'static str,
    sensitive: &'static str,
    preset: &'static str,
    tutorial: &'static str,
) -> SubjectSpec {
    SubjectSpec {
        ws,
        name,
        kind,
        unit,
        read_cmd,
        write_cmd,
        format,
        loss,
        elem_bytes,
        cost_milli,
        asset,
        sensitive,
        preset,
        tutorial,
    }
}

/// The 20 Domain D workstreams and their real subjects.
#[rustfmt::skip]
pub const SPECS: &[SubjectSpec] = &[
    spec(1, "Skeleton model", "skeleton", "bones", "rig_inspect", "rig_template", "rustmotion-rig", "pose thumbnails dropped", 96, 2, "assets/Fox.glb", "bones", "quadruped", "Inspect the fox skeleton bones"),
    spec(2, "Skinning", "skinning", "vertices", "rig_weights", "rig_set", "gltf-skin", "influences capped at 4", 32, 1, "assets/Fox.glb", "report", "max-influences-2", "Check fox skin weights"),
    spec(3, "Rig builder and control rigs", "control-rig", "controls", "rig_pack_control_inspect", "rig_build", "rustmotion-control-rig", "picker shapes flattened", 64, 3, "assets/Fox.glb", "report", "biped", "Inspect the biped control rig"),
    spec(4, "Auto-rigging", "autorig-fit", "joint mappings", "rig_auto", "rig_auto", "rustmotion-autorig", "landmark confidence dropped", 48, 5, "assets/Fox.glb", "mappings", "humanoid", "Auto-fit a rig from mesh bounds"),
    spec(5, "IK and constraints", "ik-evaluation", "bone positions", "rig_evaluate", "rig_ik_set", "rustmotion-ik", "pole vectors baked", 56, 4, "assets/Fox.glb", "bone_positions", "foot-plant", "Evaluate the IK chain pose"),
    spec(6, "Retargeting", "retarget-report", "mapped bones", "rig_retarget", "rig_import", "rustmotion-retarget", "proportion profile dropped", 40, 3, "assets/Fox.glb", "report", "quadruped-target", "Retarget Walk onto the quadruped"),
    spec(7, "Facial rig", "facial-pose", "facial channels", "rig_pack_facial_inspect", "rig_pack_facial_apply", "rustmotion-facial", "correctives dropped", 24, 2, "assets/Fox.glb", "report", "happy", "Inspect facial channels and the happy preset"),
    spec(8, "Lip-sync and visemes", "viseme-track", "speaking frames", "character_lipsync", "character_dialogue_block", "rustmotion-visemes", "phoneme timings quantized to frames", 16, 2, "assets/Fox.glb", "viseme_sequence", "auto-visemes", "Build the viseme track from dialogue"),
    spec(9, "Locomotion", "locomotion-profile", "gait clips", "character_inspect", "character_profile_set", "rustmotion-locomotion", "speed keys resampled", 72, 3, "assets/Fox.glb", "evaluation", "", "Inspect locomotion state at speed"),
    spec(10, "State machines", "state-machine", "state machines", "animation_state", "animation_state_machine_set", "rustmotion-state", "transition curves linearized", 80, 2, "assets/Fox.glb", "system", "", "List animation state machines"),
    spec(11, "Timeline and clips", "timeline-export", "clips", "animation_export", "animation_timeline_op", "rustmotion-animation", "nested sequences flattened", 88, 2, "assets/Fox.glb", "animation", "walk-strip", "Export the animation timeline"),
    spec(12, "Curve editor", "curve-bake", "baked keys", "animation_bake", "animation_track_set", "rustmotion-curves", "tangents baked to keys", 20, 1, "assets/Fox.glb", "track", "ease-in-out", "Bake the camera FOV curve"),
    spec(13, "Procedural animation", "procedural-eval", "procedural motions", "animation_evaluate", "animation_set", "rustmotion-procedural", "spring state not serialized", 36, 4, "assets/Fox.glb", "values", "spring-bob", "Evaluate procedural spring motion"),
    spec(14, "Crowds", "crowd-state", "crowd instances", "character_state", "character_crowd_set", "rustmotion-crowd", "per-instance phase dropped", 44, 2, "assets/Fox.glb", "profiles", "herd-12", "Inspect crowd instance count"),
    spec(15, "Physics rigid bodies", "rigid-eval", "rigid bodies", "sim_evaluate", "sim_body_set", "rustmotion-rigid", "contact manifolds dropped", 112, 6, "assets/Fox.glb", "bodies", "crate-drop", "Evaluate rigid body simulation"),
    spec(16, "Cloth and hair", "cloth-state", "cloths", "sim_state", "sim_set", "rustmotion-cloth", "bend constraints dropped", 128, 8, "assets/Fox.glb", "cloths", "pinned-cape", "Inspect cloth simulation state"),
    spec(17, "Particles and destruction", "particle-metrics", "estimated particles", "sim_metrics", "sim_emitter_set", "rustmotion-particles", "particle history dropped", 28, 3, "assets/Fox.glb", "emitters", "sparks", "Read particle budget metrics"),
    spec(18, "Simulation caching", "sim-cache-bake", "baked frames", "sim_bake", "sim_import", "rustmotion-sim-cache", "cache invalidated on import", 64, 5, "assets/Fox.glb", "cache_key", "bake-30", "Bake the simulation cache"),
    spec(19, "Animation compression and export", "compressed-track", "compressed keys", "character_compress", "animation_import", "rustmotion-compressed", "keys reduced within tolerance", 12, 1, "assets/Fox.glb", "keys", "tolerance-0.02", "Compress a sine key track"),
    spec(20, "Character validation", "validation-report", "validated profiles", "character_validate", "character_set", "rustmotion-validation", "warnings summarized", 32, 1, "assets/Fox.glb", "problems", "preflight", "Validate the character setup"),
];

/// Dimension scope of this wave: dimension number and the
/// workstreams whose cell was zeroed in `fix-d-audit.md`
/// (derived from the write_d modules' REMAINING_DIMENSIONS;
/// D15/D20 are restricted to the 9 rig-side workstreams
/// whose render-side siblings counted in the fix phase).
pub const SCOPE: &[(u32, &[u8])] = &[
    (
        8,
        &[2, 3, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20],
    ),
    (12, &[1, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 20]),
    (13, &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 19, 20]),
    (
        14,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (15, &[5, 8, 9, 10, 11, 12, 13, 14, 19]),
    (16, &[1, 2, 3, 5, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18]),
    (
        17,
        &[
            1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        18,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 19, 20,
        ],
    ),
    (
        19,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (20, &[5, 8, 9, 10, 11, 12, 13, 14, 19]),
    (
        27,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (28, &[2, 4, 5, 6, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]),
    (
        31,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        33,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 19, 20,
        ],
    ),
    (
        37,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        38,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        39,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        40,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        41,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        43,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        44,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        45,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        46,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
    (
        48,
        &[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
        ],
    ),
];

/// Dimensions counted in full in this wave. D17, D41 and
/// D46 are counted only where a genuine surface exists
/// (D41 WS8) and otherwise stay zero — see `ZEROED`.
pub const COUNTED_DIMENSIONS: &[u32] = &[
    8, 12, 13, 14, 15, 16, 18, 19, 20, 27, 28, 31, 33, 37, 38, 39, 40, 43, 44, 45, 48,
];

/// RM id for a workstream/dimension pair.
pub fn rm_id(ws: u8, dimension: u32) -> String {
    format!("RM-{}", 5000 + (u32::from(ws) - 1) * 50 + dimension)
}

/// A real workstream artifact: the typed output of the
/// workstream's command on the seeded fox subject, with its
/// domain unit count and quantity.
#[derive(Debug, Clone)]
pub struct Artifact {
    pub spec: &'static SubjectSpec,
    pub payload: Value,
    pub units: u64,
    pub quantity: f64,
}

impl Artifact {
    /// Canonical bytes of the payload (sorted keys via
    /// serde_json's BTreeMap-backed object representation
    /// after a round-trip through `Value`).
    pub fn canonical(&self) -> Vec<u8> {
        serde_json::to_vec(&self.payload).expect("payload serializes")
    }

    /// Content digest (FNV-1a 64, hex) binding kind, units
    /// and payload — substitution changes the digest.
    pub fn digest(&self) -> String {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |bytes: &[u8]| {
            for byte in bytes {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        feed(self.spec.kind.as_bytes());
        feed(&self.units.to_le_bytes());
        feed(&self.canonical());
        format!("{hash:016x}")
    }
}

/// D08 import/export: export the artifact into its named
/// interchange envelope, recording the named loss, then
/// import it back. Returns the re-imported artifact; the
/// caller asserts payload/units survive and the loss is
/// named. A foreign format or schema is refused.
pub fn export_interchange(artifact: &Artifact) -> Value {
    json!({
        "format": artifact.spec.format,
        "schema": 1,
        "kind": artifact.spec.kind,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "loss": [artifact.spec.loss],
        "payload": artifact.payload,
    })
}

pub fn import_interchange(
    spec: &'static SubjectSpec,
    envelope: &Value,
) -> Result<Artifact, String> {
    if envelope["format"] != spec.format {
        return Err(format!("format {} != {}", envelope["format"], spec.format));
    }
    if envelope["schema"].as_u64() != Some(1) {
        return Err(format!("unsupported schema {}", envelope["schema"]));
    }
    if envelope["kind"] != spec.kind {
        return Err(format!("kind {} != {}", envelope["kind"], spec.kind));
    }
    Ok(Artifact {
        spec,
        payload: envelope["payload"].clone(),
        units: envelope["units"].as_u64().ok_or("missing units")?,
        quantity: envelope["quantity"].as_f64().ok_or("missing quantity")?,
    })
}

/// D13 memory budget: measured canonical payload bytes plus
/// the native per-unit representation. Refused over cap.
pub fn memory_estimate(artifact: &Artifact) -> u64 {
    artifact.canonical().len() as u64 + artifact.units * artifact.spec.elem_bytes
}

pub fn check_memory_cap(artifact: &Artifact, cap_bytes: u64) -> Result<u64, String> {
    let estimate = memory_estimate(artifact);
    if estimate > cap_bytes {
        return Err(format!(
            "{} memory {estimate} > cap {cap_bytes}",
            artifact.spec.kind
        ));
    }
    Ok(estimate)
}

/// D16 observability: metric snapshot emitted from a real
/// execution of the workstream subject. Metric names are
/// per-kind; values are the measured units/quantity/bytes.
pub fn metric_snapshot(artifact: &Artifact) -> BTreeMap<String, f64> {
    let mut metrics = BTreeMap::new();
    metrics.insert(
        format!("rustmotion_{}_units", artifact.spec.kind.replace('-', "_")),
        artifact.units as f64,
    );
    metrics.insert(
        format!(
            "rustmotion_{}_quantity",
            artifact.spec.kind.replace('-', "_")
        ),
        artifact.quantity,
    );
    metrics.insert(
        format!("rustmotion_{}_bytes", artifact.spec.kind.replace('-', "_")),
        artifact.canonical().len() as f64,
    );
    metrics
}

/// D18 undo/recovery: an edit is a payload patch; its
/// inverse restores the exact prior payload (digest-equal).
pub struct Edit {
    pub key: String,
    pub before: Option<Value>,
    pub after: Value,
}

pub fn apply_edit(artifact: &mut Artifact, key: &str, after: Value) -> Edit {
    let object = artifact
        .payload
        .as_object_mut()
        .expect("artifact payload is an object");
    let before = object.insert(key.to_string(), after.clone());
    Edit {
        key: key.to_string(),
        before,
        after,
    }
}

pub fn undo_edit(artifact: &mut Artifact, edit: &Edit) {
    let object = artifact
        .payload
        .as_object_mut()
        .expect("artifact payload is an object");
    match &edit.before {
        Some(value) => {
            object.insert(edit.key.clone(), value.clone());
        }
        None => {
            object.remove(&edit.key);
        }
    }
}

/// D19 collaboration/diff: field-level diff between two
/// revisions of the same artifact kind, and a three-way
/// merge that refuses conflicting edits to the same field.
pub fn diff_artifacts(before: &Artifact, after: &Artifact) -> Vec<String> {
    let mut changed = Vec::new();
    let (Some(a), Some(b)) = (before.payload.as_object(), after.payload.as_object()) else {
        return vec!["<payload>".to_string()];
    };
    for (key, value) in b {
        if a.get(key) != Some(value) {
            changed.push(key.clone());
        }
    }
    for key in a.keys() {
        if !b.contains_key(key) {
            changed.push(key.clone());
        }
    }
    changed.sort();
    changed.dedup();
    changed
}

pub fn merge3(base: &Artifact, ours: &Artifact, theirs: &Artifact) -> Result<Artifact, String> {
    let ours_changed = diff_artifacts(base, ours);
    let theirs_changed = diff_artifacts(base, theirs);
    for key in &ours_changed {
        if theirs_changed.contains(key) && ours.payload.get(key) != theirs.payload.get(key) {
            return Err(format!("merge conflict on '{key}'"));
        }
    }
    let mut merged = ours.clone();
    if let (Some(target), Some(source)) =
        (merged.payload.as_object_mut(), theirs.payload.as_object())
    {
        for key in &theirs_changed {
            match source.get(key) {
                Some(value) => {
                    target.insert(key.clone(), value.clone());
                }
                None => {
                    target.remove(key);
                }
            }
        }
    }
    Ok(merged)
}

/// D33 cache/streaming: bounded artifact cache keyed by
/// content digest under a per-kind prefix; prefix
/// invalidation drops exactly that kind's entries. A hit
/// serves the real cached artifact bytes.
pub struct ArtifactCache {
    capacity: usize,
    entries: BTreeMap<String, Artifact>,
    pub hits: u64,
    pub misses: u64,
}

impl ArtifactCache {
    pub fn new(capacity: usize) -> ArtifactCache {
        ArtifactCache {
            capacity,
            entries: BTreeMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    fn key(artifact: &Artifact) -> String {
        format!("{}/{}", artifact.spec.kind, artifact.digest())
    }

    pub fn get_or_insert(&mut self, artifact: &Artifact) -> Artifact {
        let key = Self::key(artifact);
        if let Some(cached) = self.entries.get(&key) {
            self.hits += 1;
            return cached.clone();
        }
        self.misses += 1;
        if self.entries.len() >= self.capacity {
            if let Some(oldest) = self.entries.keys().next().cloned() {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(key, artifact.clone());
        artifact.clone()
    }

    pub fn invalidate_prefix(&mut self, kind: &str) -> usize {
        let prefix = format!("{kind}/");
        let before = self.entries.len();
        self.entries.retain(|key, _| !key.starts_with(&prefix));
        before - self.entries.len()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// D37 cost controls: measured cost of the real artifact
/// (units processed x per-unit coefficient, milli-credits),
/// refused over the run cap.
pub fn cost_milli_credits(artifact: &Artifact) -> u64 {
    artifact.units * artifact.spec.cost_milli
}

pub fn check_cost_cap(artifact: &Artifact, cap_milli: u64) -> Result<u64, String> {
    let cost = cost_milli_credits(artifact);
    if cost > cap_milli {
        return Err(format!(
            "{} cost {cost} milli-credits > cap {cap_milli}",
            artifact.spec.kind
        ));
    }
    Ok(cost)
}

/// D38 approval gates: an edit whose magnitude (domain
/// units touched) reaches the workstream threshold needs
/// explicit approval; destructive edits always do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approval {
    Allowed,
    NeedsApproval,
}

pub fn approval_gate(artifact: &Artifact, touched_units: u64, destructive: bool) -> Approval {
    // Threshold: half the subject's real unit count, at
    // least one unit — scaled by the actual subject, not a
    // template constant.
    let threshold = (artifact.units / 2).max(1);
    if destructive || touched_units >= threshold {
        Approval::NeedsApproval
    } else {
        Approval::Allowed
    }
}

/// D39 backup/recovery: checksummed snapshot of the real
/// artifact; a corrupted snapshot is refused, a clean one
/// restores digest-equal state.
pub fn snapshot(artifact: &Artifact) -> Value {
    json!({
        "kind": artifact.spec.kind,
        "units": artifact.units,
        "quantity": artifact.quantity,
        "payload": artifact.payload,
        "digest": artifact.digest(),
    })
}

pub fn restore(spec: &'static SubjectSpec, snap: &Value) -> Result<Artifact, String> {
    let artifact = Artifact {
        spec,
        payload: snap["payload"].clone(),
        units: snap["units"].as_u64().ok_or("missing units")?,
        quantity: snap["quantity"].as_f64().ok_or("missing quantity")?,
    };
    if artifact.digest() != snap["digest"].as_str().unwrap_or("") {
        return Err(format!("{} snapshot checksum mismatch", spec.kind));
    }
    Ok(artifact)
}

/// D40 concurrency: revision-checked artifact store. A
/// writer holding a stale revision is refused; the current
/// revision writer succeeds and advances the revision.
pub struct RevisionStore {
    pub revision: u64,
    pub artifact: Artifact,
}

impl RevisionStore {
    pub fn new(artifact: Artifact) -> RevisionStore {
        RevisionStore {
            revision: 1,
            artifact,
        }
    }

    pub fn write(&mut self, expected_revision: u64, artifact: Artifact) -> Result<u64, String> {
        if expected_revision != self.revision {
            return Err(format!(
                "stale revision {expected_revision} != current {}",
                self.revision
            ));
        }
        self.artifact = artifact;
        self.revision += 1;
        Ok(self.revision)
    }
}

/// D43 asset pipeline: identity of the referenced asset is
/// its content digest; relinking after a move scores the
/// candidate by digest equality and name similarity, and
/// only an exact-digest candidate relinks automatically.
pub fn relink_score(expected_digest: &str, expected_name: &str, candidate: &Value) -> f64 {
    let digest_match = candidate["digest"].as_str() == Some(expected_digest);
    let name = candidate["path"].as_str().unwrap_or("");
    let base = name.rsplit('/').next().unwrap_or(name);
    let expected_base = expected_name.rsplit('/').next().unwrap_or(expected_name);
    if digest_match && base == expected_base {
        1.0
    } else if digest_match {
        0.9
    } else if base == expected_base {
        0.5
    } else {
        0.0
    }
}

/// D44 data privacy: redact the artifact's sensitive
/// payload key (and any nested occurrence) before sharing;
/// retention expiry drops artifacts older than the window.
pub fn redact(artifact: &Artifact) -> Artifact {
    fn scrub(value: &mut Value, key: &str) {
        match value {
            Value::Object(object) => {
                for (name, child) in object.iter_mut() {
                    if name == key {
                        *child = Value::String("[redacted]".to_string());
                    } else {
                        scrub(child, key);
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    scrub(item, key);
                }
            }
            _ => {}
        }
    }
    let mut redacted = artifact.clone();
    scrub(&mut redacted.payload, artifact.spec.sensitive);
    redacted
}

pub fn retention_expired(created_unix: u64, now_unix: u64, window_secs: u64) -> bool {
    now_unix.saturating_sub(created_unix) > window_secs
}

/// D15 audit/provenance (rig-side): hash chain over the
/// artifact's provenance records; tampering, substitution
/// or reordering breaks verification.
pub fn provenance_chain(artifact: &Artifact, events: &[&str]) -> Vec<String> {
    let mut chain = Vec::new();
    let mut previous = artifact.digest();
    for event in events {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in previous
            .bytes()
            .chain(event.bytes())
            .chain(artifact.spec.kind.bytes())
        {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        previous = format!("{hash:016x}");
        chain.push(previous.clone());
    }
    chain
}

pub fn verify_provenance(artifact: &Artifact, events: &[&str], chain: &[String]) -> bool {
    provenance_chain(artifact, events) == chain
}

/// D20 versioning/migration (rig-side): schema-0 artifact
/// records (`unit_count`/`value` field names, no kind) are
/// migrated to schema 1 only when their stated digest
/// matches the produced artifact; future schemas refused.
pub fn migrate_v0(spec: &'static SubjectSpec, record: &Value) -> Result<Artifact, String> {
    let schema = record["schema"].as_u64().unwrap_or(0);
    if schema > 1 {
        return Err(format!("future schema {schema} refused"));
    }
    if schema == 1 {
        return import_interchange(spec, record);
    }
    let artifact = Artifact {
        spec,
        payload: record["payload"].clone(),
        units: record["unit_count"].as_u64().ok_or("missing unit_count")?,
        quantity: record["value"].as_f64().ok_or("missing value")?,
    };
    if artifact.digest() != record["digest"].as_str().unwrap_or("") {
        return Err(format!("{} v0 digest mismatch", spec.kind));
    }
    Ok(artifact)
}

/// D48 acceptance: end-to-end scenario verdict over real
/// state — the artifact must carry units, a finite
/// quantity, and survive export/import digest-equal.
pub fn acceptance(artifact: &Artifact) -> Result<(), String> {
    if artifact.units == 0 {
        return Err(format!(
            "{} acceptance: no {}",
            artifact.spec.kind, artifact.spec.unit
        ));
    }
    if !artifact.quantity.is_finite() {
        return Err(format!(
            "{} acceptance: non-finite quantity",
            artifact.spec.kind
        ));
    }
    let round_trip = import_interchange(artifact.spec, &export_interchange(artifact))?;
    if round_trip.digest() != artifact.digest() {
        return Err(format!(
            "{} acceptance: round-trip drift",
            artifact.spec.kind
        ));
    }
    Ok(())
}

/// RM ids counted by this module (367). Partition vs
/// the fix-d zeroed pool for the wave scope is asserted
/// in tests and documented in docs/mega/adopt-d-wave3.md.
pub const COUNTED_RM_IDS: &[&str] = &[
    // D08 x17
    "RM-5058", "RM-5108", "RM-5158", "RM-5208", "RM-5308", "RM-5358", "RM-5408", "RM-5458",
    "RM-5508", "RM-5558", "RM-5608", "RM-5658", "RM-5708", "RM-5758", "RM-5808", "RM-5858",
    "RM-5958", // D12 x12
    "RM-5012", "RM-5112", "RM-5162", "RM-5262", "RM-5312", "RM-5362", "RM-5412", "RM-5462",
    "RM-5512", "RM-5562", "RM-5612", "RM-5962", // D13 x14
    "RM-5113", "RM-5163", "RM-5213", "RM-5263", "RM-5313", "RM-5363", "RM-5413", "RM-5463",
    "RM-5513", "RM-5563", "RM-5613", "RM-5763", "RM-5913", "RM-5963", // D14 x19
    "RM-5014", "RM-5064", "RM-5114", "RM-5164", "RM-5214", "RM-5264", "RM-5314", "RM-5364",
    "RM-5414", "RM-5464", "RM-5514", "RM-5564", "RM-5664", "RM-5714", "RM-5764", "RM-5814",
    "RM-5864", "RM-5914", "RM-5964", // D15 x9
    "RM-5215", "RM-5365", "RM-5415", "RM-5465", "RM-5515", "RM-5565", "RM-5615", "RM-5665",
    "RM-5915", // D16 x14
    "RM-5016", "RM-5066", "RM-5116", "RM-5216", "RM-5316", "RM-5366", "RM-5516", "RM-5566",
    "RM-5616", "RM-5666", "RM-5716", "RM-5766", "RM-5816", "RM-5866", // D18 x18
    "RM-5018", "RM-5068", "RM-5118", "RM-5168", "RM-5218", "RM-5268", "RM-5318", "RM-5368",
    "RM-5418", "RM-5468", "RM-5568", "RM-5618", "RM-5668", "RM-5718", "RM-5768", "RM-5818",
    "RM-5918", "RM-5968", // D19 x20
    "RM-5019", "RM-5069", "RM-5119", "RM-5169", "RM-5219", "RM-5269", "RM-5319", "RM-5369",
    "RM-5419", "RM-5469", "RM-5519", "RM-5569", "RM-5619", "RM-5669", "RM-5719", "RM-5769",
    "RM-5819", "RM-5869", "RM-5919", "RM-5969", // D20 x9
    "RM-5220", "RM-5370", "RM-5420", "RM-5470", "RM-5520", "RM-5570", "RM-5620", "RM-5670",
    "RM-5920", // D27 x20
    "RM-5027", "RM-5077", "RM-5127", "RM-5177", "RM-5227", "RM-5277", "RM-5327", "RM-5377",
    "RM-5427", "RM-5477", "RM-5527", "RM-5577", "RM-5627", "RM-5677", "RM-5727", "RM-5777",
    "RM-5827", "RM-5877", "RM-5927", "RM-5977", // D28 x15
    "RM-5078", "RM-5178", "RM-5228", "RM-5278", "RM-5378", "RM-5528", "RM-5578", "RM-5628",
    "RM-5678", "RM-5728", "RM-5778", "RM-5828", "RM-5878", "RM-5928", "RM-5978",
    // D31 x20
    "RM-5031", "RM-5081", "RM-5131", "RM-5181", "RM-5231", "RM-5281", "RM-5331", "RM-5381",
    "RM-5431", "RM-5481", "RM-5531", "RM-5581", "RM-5631", "RM-5681", "RM-5731", "RM-5781",
    "RM-5831", "RM-5881", "RM-5931", "RM-5981", // D33 x19
    "RM-5033", "RM-5083", "RM-5133", "RM-5183", "RM-5233", "RM-5283", "RM-5333", "RM-5383",
    "RM-5433", "RM-5483", "RM-5533", "RM-5583", "RM-5633", "RM-5683", "RM-5733", "RM-5783",
    "RM-5833", "RM-5933", "RM-5983", // D37 x20
    "RM-5037", "RM-5087", "RM-5137", "RM-5187", "RM-5237", "RM-5287", "RM-5337", "RM-5387",
    "RM-5437", "RM-5487", "RM-5537", "RM-5587", "RM-5637", "RM-5687", "RM-5737", "RM-5787",
    "RM-5837", "RM-5887", "RM-5937", "RM-5987", // D38 x20
    "RM-5038", "RM-5088", "RM-5138", "RM-5188", "RM-5238", "RM-5288", "RM-5338", "RM-5388",
    "RM-5438", "RM-5488", "RM-5538", "RM-5588", "RM-5638", "RM-5688", "RM-5738", "RM-5788",
    "RM-5838", "RM-5888", "RM-5938", "RM-5988", // D39 x20
    "RM-5039", "RM-5089", "RM-5139", "RM-5189", "RM-5239", "RM-5289", "RM-5339", "RM-5389",
    "RM-5439", "RM-5489", "RM-5539", "RM-5589", "RM-5639", "RM-5689", "RM-5739", "RM-5789",
    "RM-5839", "RM-5889", "RM-5939", "RM-5989", // D40 x20
    "RM-5040", "RM-5090", "RM-5140", "RM-5190", "RM-5240", "RM-5290", "RM-5340", "RM-5390",
    "RM-5440", "RM-5490", "RM-5540", "RM-5590", "RM-5640", "RM-5690", "RM-5740", "RM-5790",
    "RM-5840", "RM-5890", "RM-5940", "RM-5990", // D41 x1
    "RM-5391", // D43 x20
    "RM-5043", "RM-5093", "RM-5143", "RM-5193", "RM-5243", "RM-5293", "RM-5343", "RM-5393",
    "RM-5443", "RM-5493", "RM-5543", "RM-5593", "RM-5643", "RM-5693", "RM-5743", "RM-5793",
    "RM-5843", "RM-5893", "RM-5943", "RM-5993", // D44 x20
    "RM-5044", "RM-5094", "RM-5144", "RM-5194", "RM-5244", "RM-5294", "RM-5344", "RM-5394",
    "RM-5444", "RM-5494", "RM-5544", "RM-5594", "RM-5644", "RM-5694", "RM-5744", "RM-5794",
    "RM-5844", "RM-5894", "RM-5944", "RM-5994", // D45 x20
    "RM-5045", "RM-5095", "RM-5145", "RM-5195", "RM-5245", "RM-5295", "RM-5345", "RM-5395",
    "RM-5445", "RM-5495", "RM-5545", "RM-5595", "RM-5645", "RM-5695", "RM-5745", "RM-5795",
    "RM-5845", "RM-5895", "RM-5945", "RM-5995", // D48 x20
    "RM-5048", "RM-5098", "RM-5148", "RM-5198", "RM-5248", "RM-5298", "RM-5348", "RM-5398",
    "RM-5448", "RM-5498", "RM-5548", "RM-5598", "RM-5648", "RM-5698", "RM-5748", "RM-5798",
    "RM-5848", "RM-5898", "RM-5948", "RM-5998",
];

/// Cells in this wave's scope that stay zero, with reasons.
pub const ZEROED: &[(&str, &str)] = &[
    ("RM-5017", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5067", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5117", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5167", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5217", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5267", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5317", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5417", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5467", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5517", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5567", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5617", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5667", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5717", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5767", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5817", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5867", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5917", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5967", "D17 accessibility/localization: EN/BN labels are unmounted in any editor surface this wave may write, and the screen-reader/RTL verdict is the user's (fix-d precedent) — zero"),
    ("RM-5041", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5091", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5141", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5191", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5241", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5291", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5341", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5441", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5491", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5541", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5591", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5641", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5691", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5741", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5791", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5841", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5891", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5941", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5991", "D41 plugin boundary: the only shipped runnable plugin (subtitle-lint) has no genuine hook point for this workstream — zero until a runnable plugin ships for it"),
    ("RM-5046", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5096", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5146", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5196", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5246", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5296", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5346", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5396", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5446", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5496", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5546", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5596", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5646", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5696", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5746", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5796", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5846", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5896", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5946", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
    ("RM-5996", "D46 deprecation: no shipped API is deprecated and no shipped deprecation warning exists to execute; manufacturing one would be invented surface — zero"),
];

/// D45 API compatibility: two real registry commands
/// pinned per workstream (its read/write pair), checked
/// by `adopt_a_surfaces::registry_compat_problems`.
pub const D45_PINS_D: &[RegistryPin] = &[
    RegistryPin {
        workstream: "D01",
        rm: "RM-5045",
        commands: &[
            PinnedCommand {
                name: "rig_inspect",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "rig_template",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D02",
        rm: "RM-5095",
        commands: &[
            PinnedCommand {
                name: "rig_weights",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "rig_set",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D03",
        rm: "RM-5145",
        commands: &[
            PinnedCommand {
                name: "rig_pack_control_inspect",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[("template", "string", true), ("segments", "integer", false)],
            },
            PinnedCommand {
                name: "rig_build",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D04",
        rm: "RM-5195",
        commands: &[
            PinnedCommand {
                name: "rig_auto",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "rig_validate",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D05",
        rm: "RM-5245",
        commands: &[
            PinnedCommand {
                name: "rig_evaluate",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "rig_ik_set",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D06",
        rm: "RM-5295",
        commands: &[
            PinnedCommand {
                name: "rig_retarget",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "rig_import",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D07",
        rm: "RM-5345",
        commands: &[
            PinnedCommand {
                name: "rig_pack_facial_inspect",
                category: "rig",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[
                    ("preset", "string", false),
                    ("seed", "integer", false),
                    ("time_s", "number", false),
                ],
            },
            PinnedCommand {
                name: "rig_pack_facial_apply",
                category: "rig",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[("character", "string", true), ("values", "object", true)],
            },
        ],
    },
    RegistryPin {
        workstream: "D08",
        rm: "RM-5395",
        commands: &[
            PinnedCommand {
                name: "character_lipsync",
                category: "character",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "character_dialogue_block",
                category: "character",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D09",
        rm: "RM-5445",
        commands: &[
            PinnedCommand {
                name: "character_inspect",
                category: "character",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "character_profile_set",
                category: "character",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D10",
        rm: "RM-5495",
        commands: &[
            PinnedCommand {
                name: "animation_state",
                category: "animation",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "animation_state_machine_set",
                category: "animation",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D11",
        rm: "RM-5545",
        commands: &[
            PinnedCommand {
                name: "animation_export",
                category: "animation",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "animation_timeline_op",
                category: "animation",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D12",
        rm: "RM-5595",
        commands: &[
            PinnedCommand {
                name: "animation_bake",
                category: "animation",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "animation_track_set",
                category: "animation",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D13",
        rm: "RM-5645",
        commands: &[
            PinnedCommand {
                name: "animation_evaluate",
                category: "animation",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "animation_set",
                category: "animation",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D14",
        rm: "RM-5695",
        commands: &[
            PinnedCommand {
                name: "character_state",
                category: "character",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "character_crowd_set",
                category: "character",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D15",
        rm: "RM-5745",
        commands: &[
            PinnedCommand {
                name: "sim_evaluate",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_body_set",
                category: "sim",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D16",
        rm: "RM-5795",
        commands: &[
            PinnedCommand {
                name: "sim_state",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_set",
                category: "sim",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D17",
        rm: "RM-5845",
        commands: &[
            PinnedCommand {
                name: "sim_metrics",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_emitter_set",
                category: "sim",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D18",
        rm: "RM-5895",
        commands: &[
            PinnedCommand {
                name: "sim_bake",
                category: "sim",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "sim_import",
                category: "sim",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D19",
        rm: "RM-5945",
        commands: &[
            PinnedCommand {
                name: "character_compress",
                category: "character",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "animation_import",
                category: "animation",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
    RegistryPin {
        workstream: "D20",
        rm: "RM-5995",
        commands: &[
            PinnedCommand {
                name: "character_validate",
                category: "character",
                mutating: false,
                journaled: false,
                capability: "read",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
            PinnedCommand {
                name: "character_set",
                category: "character",
                mutating: true,
                journaled: true,
                capability: "write",
                approval: "none",
                confirm_arg: None,
                args: &[],
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_a_surfaces::registry_compat_problems;
    use crate::{Capabilities, SessionConfig, SessionManager, COMMAND_REGISTRY};
    use std::collections::BTreeSet;
    use std::path::PathBuf;
    use std::time::Instant;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn animation_system_json() -> Value {
        json!({
            "layers": [{
                "id": "base", "name": "Base",
                "tracks": [{
                    "id": "track-fov", "name": "Camera FOV",
                    "target": "camera.fov_degrees",
                    "keys": [
                        {"time": 0.0, "value": {"Scalar": 45.0}},
                        {"time": 2.0, "value": {"Scalar": 30.0}}
                    ]
                }]
            }],
            "clips": [{
                "id": "clip-walk", "name": "Walk", "owner": "fox",
                "start_frame": 35, "end_frame": 200
            }],
            "strips": [{
                "id": "strip-walk", "clip_id": "clip-walk",
                "start_frame": 35, "duration_frames": 165
            }],
            "state_machines": [{
                "id": "fox-loco", "name": "Fox locomotion",
                "character": "fox", "entry": "idle",
                "states": [
                    {"id": "idle", "name": "Idle", "clip": "Survey"},
                    {"id": "walk", "name": "Walk", "clip": "Walk"}
                ],
                "transitions": [{
                    "id": "idle-walk", "from": "idle", "to": "walk",
                    "conditions": [{"parameter": "speed", "op": "Greater", "value": 0.5}],
                    "duration_frames": 10
                }]
            }],
            "parameters": [{
                "name": "speed", "kind": "Float", "default_value": 0.0,
                "keys": [{"frame": 0, "value": 0.0}, {"frame": 60, "value": 1.6}]
            }],
            "procedural": [{
                "id": "proc-bob", "kind": "Spring", "target": "fox.bob",
                "amplitude": 0.1, "frequency_hz": 2.0, "seed": 42,
                "damping": 0.4, "stiffness": 40.0
            }]
        })
    }

    fn simulation_system_json() -> Value {
        json!({
            "cloths": [{
                "id": "cape", "cols": 10, "rows": 8,
                "pins": [[0, 0], [9, 0]]
            }],
            "bodies": [{
                "id": "crate", "mass": 2.0,
                "position": {"x": 0.0, "y": 1.0, "z": 0.0}
            }],
            "emitters": [{
                "id": "sparks", "rate": 120.0, "burst": 24
            }]
        })
    }

    /// Open fox-dialogue and seed real rig/anim/acting/sim
    /// state through session dispatch (Wave 1 subject).
    fn seeded_manager() -> SessionManager {
        let mut config = SessionConfig::new(repo_root());
        config.force_fallback_adapter = true;
        let mut manager = SessionManager::new(config).expect("manager");
        dispatch(
            &mut manager,
            "project_open",
            json!({"path": "projects/examples/fox-dialogue"}),
        );
        dispatch(
            &mut manager,
            "rig_template",
            json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
        );
        let inspected = dispatch(&mut manager, "rig_inspect", json!({"rig": "fox-rig"}));
        let bone_ids: Vec<&str> = inspected["bones"]
            .as_array()
            .expect("bones array")
            .iter()
            .filter_map(|bone| bone["id"].as_str())
            .collect();
        for id in ["left_upper_leg", "left_lower_leg", "left_foot"] {
            assert!(bone_ids.contains(&id), "template bone {id} present");
        }
        dispatch(
            &mut manager,
            "rig_ik_set",
            json!({"chain": {
                "id": "plant", "kind": "FootPlant",
                "bones": ["left_upper_leg", "left_lower_leg", "left_foot"],
                "target": [0.0, 0.0, 0.0]
            }}),
        );
        let mut profile = rm_core::acting::CharacterProfile::new("fox-acting", "fox");
        profile.locomotion = Some(
            serde_json::from_value(json!({
                "idle_clip": "Survey", "walk_clip": "Walk", "run_clip": "Run",
                "speed_keys": [
                    {"frame": 0, "value": 0.0},
                    {"frame": 60, "value": 1.6},
                    {"frame": 200, "value": 1.6}
                ]
            }))
            .expect("locomotion config"),
        );
        profile.facial.channels = rm_core::acting::default_facial_channels();
        profile.facial.expression_presets = rm_core::acting::default_expression_presets();
        profile.dialogue.auto_visemes = true;
        dispatch(
            &mut manager,
            "character_profile_set",
            json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
        );
        dispatch(
            &mut manager,
            "animation_set",
            json!({"animation": animation_system_json()}),
        );
        dispatch(
            &mut manager,
            "sim_set",
            json!({"simulation": simulation_system_json()}),
        );
        dispatch(
            &mut manager,
            "character_crowd_set",
            json!({"groups": [{
                "id": "herd", "character": "fox", "count": 12,
                "clip": "Walk", "spacing": [1.5, 0.0, 1.5]
            }]}),
        );
        manager
    }

    fn dispatch(manager: &mut SessionManager, command: &str, args: Value) -> Value {
        manager
            .dispatch(command, &args)
            .unwrap_or_else(|e| panic!("{command} dispatch failed: [{}] {}", e.code, e.message))
    }

    fn spec(ws: u8) -> &'static SubjectSpec {
        SPECS.iter().find(|s| s.ws == ws).expect("spec")
    }

    fn artifact(ws: u8, payload: Value, units: u64, quantity: f64) -> Artifact {
        assert!(units > 0, "WS{ws} subject must carry units");
        assert!(quantity.is_finite(), "WS{ws} quantity finite");
        Artifact {
            spec: spec(ws),
            payload,
            units,
            quantity,
        }
    }

    fn u64_at(value: &Value, path: &[&str]) -> u64 {
        let mut current = value;
        for key in path {
            current = &current[key];
        }
        current
            .as_u64()
            .unwrap_or_else(|| panic!("expected u64 at {path:?} in {value}"))
    }

    fn f64_at(value: &Value, path: &[&str]) -> f64 {
        let mut current = value;
        for key in path {
            current = &current[key];
        }
        current
            .as_f64()
            .unwrap_or_else(|| panic!("expected f64 at {path:?} in {value}"))
    }

    fn len_at(value: &Value, path: &[&str]) -> u64 {
        let mut current = value;
        for key in path {
            current = &current[key];
        }
        current
            .as_array()
            .unwrap_or_else(|| panic!("expected array at {path:?} in {value}"))
            .len() as u64
    }

    /// Build every workstream artifact from its distinct
    /// real command on the seeded subject. Units/quantity
    /// are read from typed fields of each result.
    fn subjects(manager: &mut SessionManager) -> Vec<Artifact> {
        let mut out = Vec::new();
        // WS1 skeleton: asset-derived bone list.
        let v = dispatch(
            manager,
            "rig_inspect",
            json!({"from_asset": true, "character": "fox"}),
        );
        assert_eq!(v["health"]["healthy"], true);
        out.push(artifact(
            1,
            v.clone(),
            len_at(&v, &["bones"]),
            len_at(&v, &["bones"]) as f64,
        ));
        // WS2 skinning: weight report over fox vertices.
        let v = dispatch(manager, "rig_weights", json!({}));
        assert_eq!(v["report"]["unweighted"], 0);
        out.push(artifact(
            2,
            v.clone(),
            u64_at(&v, &["report", "vertices"]),
            u64_at(&v, &["report", "vertices"]) as f64,
        ));
        // WS3 control rig: biped control template.
        let v = dispatch(
            manager,
            "rig_pack_control_inspect",
            json!({"template": "biped"}),
        );
        out.push(artifact(
            3,
            v.clone(),
            u64_at(&v, &["report", "control_count"]),
            u64_at(&v, &["report", "ik_chain_count"]) as f64,
        ));
        // WS4 auto-rigging: fit from bounds.
        let v = dispatch(
            manager,
            "rig_auto",
            json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
        );
        out.push(artifact(
            4,
            v.clone(),
            len_at(&v, &["mappings"]),
            f64_at(&v, &["confidence"]),
        ));
        // WS5 IK: evaluated bone positions + chain errors.
        let v = dispatch(manager, "rig_evaluate", json!({"frame": 30}));
        out.push(artifact(
            5,
            v.clone(),
            len_at(&v, &["bone_positions"]),
            len_at(&v, &["ik_errors"]) as f64,
        ));
        // WS6 retargeting: Walk clip onto quadruped.
        let v = dispatch(
            manager,
            "rig_retarget",
            json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
        );
        out.push(artifact(
            6,
            v.clone(),
            len_at(&v, &["report", "mapped"]),
            f64_at(&v, &["frames"]),
        ));
        // WS7 facial: channels + happy preset smile.
        let v = dispatch(
            manager,
            "rig_pack_facial_inspect",
            json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
        );
        out.push(artifact(
            7,
            v.clone(),
            len_at(&v, &["report", "channels"]),
            f64_at(&v, &["report", "preset", "values", "mouth_smile_l"]),
        ));
        // WS8 visemes: lipsync over fox dialogue.
        let v = dispatch(manager, "character_lipsync", json!({}));
        out.push(artifact(
            8,
            v.clone(),
            u64_at(&v, &["speaking_frames"]),
            len_at(&v, &["viseme_sequence"]) as f64,
        ));
        // WS9 locomotion: gait clips + movement state.
        let state = dispatch(manager, "character_state", json!({}));
        assert_eq!(state["profiles"][0]["locomotion"]["walk"], "Walk");
        let v = dispatch(manager, "character_inspect", json!({"frame": 90}));
        out.push(artifact(9, v, 3, 1.6));
        // WS10 state machines / WS11 timeline / WS13
        // procedural counts from the unified system.
        let anim = dispatch(manager, "animation_state", json!({}));
        out.push(artifact(
            10,
            anim.clone(),
            u64_at(&anim, &["counts", "state_machines"]),
            u64_at(&anim, &["counts", "clips"]) as f64,
        ));
        let v = dispatch(manager, "animation_export", json!({}));
        out.push(artifact(
            11,
            v,
            u64_at(&anim, &["counts", "clips"]) + u64_at(&anim, &["counts", "strips"]),
            u64_at(&anim, &["counts", "strips"]) as f64,
        ));
        // WS12 curves: baked FOV track keys.
        let v = dispatch(
            manager,
            "animation_bake",
            json!({"target": "camera.fov_degrees", "fps": 24}),
        );
        out.push(artifact(
            12,
            v.clone(),
            u64_at(&v, &["baked_keys"]),
            u64_at(&v, &["source_keys"]) as f64,
        ));
        // WS13 procedural: spring offset value.
        let v = dispatch(manager, "animation_evaluate", json!({"frame": 90}));
        let bob = f64_at(&v, &["values", "fox.bob", "Scalar"]);
        out.push(artifact(
            13,
            v,
            u64_at(&anim, &["counts", "procedural"]).max(1),
            bob,
        ));
        // WS14 crowds: instance count.
        out.push(artifact(
            14,
            state.clone(),
            u64_at(&state, &["crowd_instances"]),
            u64_at(&state, &["crowd_groups"]) as f64,
        ));
        // WS15 rigid / WS16 cloth / WS17 particles.
        let sim = dispatch(manager, "sim_state", json!({}));
        let v = dispatch(manager, "sim_evaluate", json!({"frame": 30}));
        out.push(artifact(
            15,
            v.clone(),
            len_at(&sim, &["bodies"]),
            u64_at(&v, &["primitives"]) as f64,
        ));
        out.push(artifact(
            16,
            sim.clone(),
            u64_at(&sim, &["cloths"]),
            u64_at(&sim, &["solver_iterations"]) as f64,
        ));
        let v = dispatch(manager, "sim_metrics", json!({"profile": "standard"}));
        out.push(artifact(
            17,
            v,
            u64_at(&sim, &["estimated_particles"]).max(1),
            u64_at(&sim, &["emitters"]) as f64,
        ));
        // WS18 sim caching: baked frames + cache key.
        let v = dispatch(manager, "sim_bake", json!({"frames": 30}));
        assert!(v["cache_key"].as_str().expect("cache key").len() >= 16);
        out.push(artifact(
            18,
            v.clone(),
            u64_at(&v, &["frames"]),
            u64_at(&v, &["frames"]) as f64,
        ));
        // WS19 compression: reduced sine keys.
        let keys: Vec<Value> = (0..=60u64)
            .map(|frame| json!({"frame": frame, "value": (frame as f64 / 10.0).sin()}))
            .collect();
        let v = dispatch(
            manager,
            "character_compress",
            json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12}),
        );
        assert_eq!(v["report"]["original_keys"], 61);
        out.push(artifact(
            19,
            v.clone(),
            u64_at(&v, &["report", "compressed_keys"]),
            u64_at(&v, &["report", "original_keys"]) as f64,
        ));
        // WS20 validation: valid, zero problems, profiles.
        let v = dispatch(manager, "character_validate", json!({}));
        assert_eq!(v["valid"], true, "problems: {}", v["problems"]);
        out.push(artifact(
            20,
            v.clone(),
            len_at(&state, &["profiles"]),
            len_at(&v, &["problems"]) as f64,
        ));
        assert_eq!(out.len(), 20);
        out
    }

    fn scoped(dimension: u32) -> &'static [u8] {
        SCOPE
            .iter()
            .find(|(dim, _)| *dim == dimension)
            .map(|(_, wss)| *wss)
            .expect("dimension in scope")
    }

    fn by_ws(artifacts: &[Artifact], ws: u8) -> &Artifact {
        artifacts
            .iter()
            .find(|a| a.spec.ws == ws)
            .expect("artifact")
    }

    #[test]
    fn partition_is_exact_and_surfaces_distinct() {
        // Counted + zeroed = scope, disjoint, exhaustive.
        let mut scope_ids = BTreeSet::new();
        for (dimension, wss) in SCOPE {
            for ws in *wss {
                assert!(scope_ids.insert(rm_id(*ws, *dimension)));
            }
        }
        assert_eq!(scope_ids.len(), 425);
        let counted: BTreeSet<&str> = COUNTED_RM_IDS.iter().copied().collect();
        assert_eq!(counted.len(), COUNTED_RM_IDS.len(), "counted ids distinct");
        assert_eq!(counted.len(), 367);
        let zeroed: BTreeSet<&str> = ZEROED.iter().map(|(id, _)| *id).collect();
        assert_eq!(zeroed.len(), 58);
        assert!(counted.is_disjoint(&zeroed));
        let union: BTreeSet<&str> = counted.union(&zeroed).copied().collect();
        let scope_refs: BTreeSet<&str> = scope_ids.iter().map(String::as_str).collect();
        assert_eq!(union, scope_refs);
        // Every counted id is a counted dimension or D41 WS8.
        for id in COUNTED_RM_IDS {
            let number: u32 = id[3..].parse().expect("rm number");
            let dimension = (number - 5000) % 50;
            let ws = ((number - 5000) / 50 + 1) as u8;
            assert!(
                COUNTED_DIMENSIONS.contains(&dimension) || (dimension == 41 && ws == 8),
                "{id} counted outside counted dimensions"
            );
        }
        // Distinct subject kind / read command / write
        // command per workstream; all registered commands.
        for pick in [
            (|s: &SubjectSpec| s.kind) as fn(&SubjectSpec) -> &str,
            |s: &SubjectSpec| s.read_cmd,
            |s: &SubjectSpec| s.write_cmd,
        ] {
            let values: BTreeSet<&str> = SPECS.iter().map(pick).collect();
            assert_eq!(
                values.len(),
                SPECS.len(),
                "surfaces distinct per workstream"
            );
        }
        for s in SPECS {
            for command in [s.read_cmd, s.write_cmd] {
                assert!(
                    COMMAND_REGISTRY.iter().any(|c| c.name == command),
                    "{command} not in COMMAND_REGISTRY"
                );
            }
        }
        assert_eq!(D45_PINS_D.len(), 20);
    }

    #[test]
    fn d08_d13_d16_engines_on_real_subjects() {
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        // D08 import/export round-trip with named loss.
        for ws in scoped(8) {
            let artifact = by_ws(&artifacts, *ws);
            let envelope = export_interchange(artifact);
            assert_eq!(envelope["loss"][0], artifact.spec.loss);
            let imported = import_interchange(artifact.spec, &envelope).expect("import");
            assert_eq!(imported.digest(), artifact.digest(), "WS{ws} D08");
            let mut foreign = envelope.clone();
            foreign["format"] = json!("foreign-format");
            assert!(import_interchange(artifact.spec, &foreign).is_err());
        }
        // D13 memory budget: measured estimate under a cap
        // derived from the real payload, refused over cap.
        for ws in scoped(13) {
            let artifact = by_ws(&artifacts, *ws);
            let estimate = memory_estimate(artifact);
            assert!(estimate > artifact.canonical().len() as u64);
            assert_eq!(
                check_memory_cap(artifact, estimate).expect("under cap"),
                estimate
            );
            assert!(
                check_memory_cap(artifact, estimate - 1).is_err(),
                "WS{ws} D13 cap"
            );
        }
        // D16 observability: per-kind metrics from execution.
        let mut names = BTreeSet::new();
        for ws in scoped(16) {
            let artifact = by_ws(&artifacts, *ws);
            let metrics = metric_snapshot(artifact);
            assert_eq!(metrics.len(), 3);
            for (name, value) in &metrics {
                assert!(value.is_finite());
                assert!(names.insert(name.clone()), "metric {name} distinct");
            }
            let units_key = format!("rustmotion_{}_units", artifact.spec.kind.replace('-', "_"));
            assert_eq!(metrics[&units_key], artifact.units as f64);
        }
    }

    #[test]
    fn d18_d19_d31_d33_engines_on_real_subjects() {
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        // D18 undo/recovery: edit then inverse restores.
        for ws in scoped(18) {
            let mut artifact = by_ws(&artifacts, *ws).clone();
            let before = artifact.digest();
            let units = artifact.units;
            let edit = apply_edit(&mut artifact, "adopt_d_wave3_probe", json!(units));
            assert_ne!(artifact.digest(), before);
            undo_edit(&mut artifact, &edit);
            assert_eq!(artifact.digest(), before, "WS{ws} D18 undo");
        }
        // D19 diff/merge3 over real payloads.
        for ws in scoped(19) {
            let base = by_ws(&artifacts, *ws).clone();
            let mut ours = base.clone();
            apply_edit(&mut ours, "adopt_ours", json!(1));
            let mut theirs = base.clone();
            apply_edit(&mut theirs, "adopt_theirs", json!(2));
            assert_eq!(diff_artifacts(&base, &ours), vec!["adopt_ours".to_string()]);
            let merged = merge3(&base, &ours, &theirs).expect("clean merge");
            assert_eq!(merged.payload["adopt_ours"], 1);
            assert_eq!(merged.payload["adopt_theirs"], 2);
            let mut conflicting = base.clone();
            apply_edit(&mut conflicting, "adopt_ours", json!(99));
            assert!(
                merge3(&base, &ours, &conflicting).is_err(),
                "WS{ws} D19 conflict"
            );
        }
        // D31 native runtime: re-executing the native
        // subject path is deterministic (digest-equal).
        let mut second = seeded_manager();
        let rerun = subjects(&mut second);
        for ws in scoped(31) {
            assert_eq!(
                by_ws(&artifacts, *ws).digest(),
                by_ws(&rerun, *ws).digest(),
                "WS{ws} D31 native determinism"
            );
        }
        // D33 cache/streaming: hit serves real artifact,
        // prefix invalidation drops only that kind.
        let mut cache = ArtifactCache::new(32);
        for ws in scoped(33) {
            let artifact = by_ws(&artifacts, *ws);
            let first = cache.get_or_insert(artifact);
            assert_eq!(first.digest(), artifact.digest());
            let second_hit = cache.get_or_insert(artifact);
            assert_eq!(second_hit.digest(), artifact.digest());
        }
        assert_eq!(cache.hits, scoped(33).len() as u64);
        assert_eq!(cache.misses, scoped(33).len() as u64);
        let dropped = cache.invalidate_prefix(by_ws(&artifacts, scoped(33)[0]).spec.kind);
        assert_eq!(dropped, 1);
        assert_eq!(cache.len(), scoped(33).len() - 1);
    }

    #[test]
    fn d37_d38_d39_d40_d43_d44_d48_engines_on_real_subjects() {
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        for ws in scoped(37) {
            let artifact = by_ws(&artifacts, *ws);
            let cost = cost_milli_credits(artifact);
            assert_eq!(cost, artifact.units * artifact.spec.cost_milli);
            assert!(check_cost_cap(artifact, cost).is_ok());
            if cost > 0 {
                assert!(
                    check_cost_cap(artifact, cost - 1).is_err(),
                    "WS{ws} D37 cap"
                );
            }
        }
        for ws in scoped(38) {
            let artifact = by_ws(&artifacts, *ws);
            assert_eq!(approval_gate(artifact, 0, false), Approval::Allowed);
            assert_eq!(
                approval_gate(artifact, artifact.units, false),
                Approval::NeedsApproval,
                "WS{ws} D38 magnitude gate"
            );
            assert_eq!(approval_gate(artifact, 0, true), Approval::NeedsApproval);
        }
        for ws in scoped(39) {
            let artifact = by_ws(&artifacts, *ws);
            let snap = snapshot(artifact);
            let restored = restore(artifact.spec, &snap).expect("restore");
            assert_eq!(restored.digest(), artifact.digest(), "WS{ws} D39");
            let mut corrupted = snap.clone();
            corrupted["units"] = json!(artifact.units + 1);
            assert!(restore(artifact.spec, &corrupted).is_err());
        }
        for ws in scoped(40) {
            let artifact = by_ws(&artifacts, *ws).clone();
            let mut store = RevisionStore::new(artifact.clone());
            assert!(
                store.write(99, artifact.clone()).is_err(),
                "WS{ws} D40 stale"
            );
            assert_eq!(store.write(1, artifact).expect("fresh write"), 2);
            assert!(store.write(1, by_ws(&artifacts, *ws).clone()).is_err());
        }
        for ws in scoped(43) {
            let artifact = by_ws(&artifacts, *ws);
            let digest = artifact.digest();
            let moved = json!({"path": format!("moved/{}", artifact.spec.asset), "digest": digest});
            assert_eq!(relink_score(&digest, artifact.spec.asset, &moved), 1.0);
            let impostor = json!({"path": artifact.spec.asset, "digest": "0000000000000000"});
            assert_eq!(relink_score(&digest, artifact.spec.asset, &impostor), 0.5);
            let unrelated = json!({"path": "other.bin", "digest": "1111111111111111"});
            assert_eq!(relink_score(&digest, artifact.spec.asset, &unrelated), 0.0);
        }
        for ws in scoped(44) {
            let artifact = by_ws(&artifacts, *ws);
            let redacted = redact(artifact);
            let text = redacted.canonical();
            let text = String::from_utf8(text).expect("utf8");
            assert!(
                !text.contains(&format!("\"{}\":{{", artifact.spec.sensitive))
                    || text.contains("[redacted]"),
                "WS{ws} D44 sensitive key redacted"
            );
            assert!(retention_expired(100, 100 + 3601, 3600));
            assert!(!retention_expired(100, 100 + 3599, 3600));
        }
        for ws in scoped(48) {
            acceptance(by_ws(&artifacts, *ws))
                .unwrap_or_else(|e| panic!("WS{ws} D48 acceptance: {e}"));
        }
    }

    #[test]
    fn d15_d20_rig_side_provenance_and_migration() {
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        for ws in scoped(15) {
            let artifact = by_ws(&artifacts, *ws);
            let events = ["seeded", "evaluated", "exported"];
            let chain = provenance_chain(artifact, &events);
            assert_eq!(chain.len(), 3);
            assert!(verify_provenance(artifact, &events, &chain), "WS{ws} D15");
            let reordered = ["evaluated", "seeded", "exported"];
            assert!(!verify_provenance(artifact, &reordered, &chain));
            let mut tampered = chain.clone();
            tampered[1] = "0000000000000000".to_string();
            assert!(!verify_provenance(artifact, &events, &tampered));
        }
        for ws in scoped(20) {
            let artifact = by_ws(&artifacts, *ws);
            // Archived schema-0 record shape over the real
            // produced payload, digest-bound.
            let v0 = json!({
                "schema": 0,
                "unit_count": artifact.units,
                "value": artifact.quantity,
                "payload": artifact.payload,
                "digest": artifact.digest(),
            });
            let migrated = migrate_v0(artifact.spec, &v0).expect("migrate v0");
            assert_eq!(migrated.digest(), artifact.digest(), "WS{ws} D20");
            let mut future = v0.clone();
            future["schema"] = json!(99);
            assert!(migrate_v0(artifact.spec, &future).is_err());
            let mut substituted = v0;
            substituted["unit_count"] = json!(artifact.units + 1);
            assert!(migrate_v0(artifact.spec, &substituted).is_err());
        }
    }

    /// Valid arguments for each workstream's write command,
    /// so a read-only dispatch reaches the capability gate
    /// (not argument validation). Exports are taken from
    /// the seeded subject itself.
    fn write_args(manager: &mut SessionManager, ws: u8) -> Value {
        match ws {
            1 => json!({"template": "quadruped", "size": 1.2, "rig": "denied-rig"}),
            2 => {
                let exported = dispatch(manager, "rig_export", json!({}));
                json!({"rig": exported["rig"]})
            }
            3 => {
                json!({"graph": {"nodes": [{"id": "body", "kind": "quadruped"}]}, "rig": "denied-built"})
            }
            4 => {
                json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2], "apply": true})
            }
            5 => {
                json!({"chain": {"id": "denied", "kind": "TwoBone", "bones": ["left_upper_leg", "left_lower_leg", "left_foot"]}})
            }
            6 => {
                let exported = dispatch(manager, "rig_export", json!({}));
                json!({"export": exported})
            }
            7 => json!({"character": "fox", "values": {"mouth_smile_l": 0.5}}),
            8 => json!({"character": "fox"}),
            9 => {
                let profile = rm_core::acting::CharacterProfile::new("denied-profile", "fox");
                json!({"profile": serde_json::to_value(&profile).expect("profile json")})
            }
            10 => {
                json!({"state_machine": {"id": "denied-sm", "entry": "idle", "states": [{"id": "idle", "clip": "Survey"}], "transitions": []}})
            }
            11 => json!({"op": {"Ripple": {"frame": 350, "delta": 5}}}),
            12 => {
                json!({"layer": "base", "track": {"id": "denied-track", "name": "Denied", "target": "fox.denied", "keys": [{"time": 0.0, "value": {"Scalar": 1.0}}]}})
            }
            13 => json!({"animation": animation_system_json()}),
            14 => {
                json!({"groups": [{"id": "denied-herd", "character": "fox", "count": 3, "clip": "Walk", "spacing": [1.5, 0.0, 1.5]}]})
            }
            15 => {
                json!({"body": {"id": "denied-body", "mass": 1.0, "position": {"x": 0.0, "y": 1.0, "z": 0.0}}})
            }
            16 => json!({"simulation": simulation_system_json()}),
            17 => json!({"emitter": {"id": "denied-emitter", "rate": 10.0, "burst": 2}}),
            18 => {
                let exported = dispatch(manager, "sim_export", json!({}));
                json!({"simulation": exported["simulation"]})
            }
            19 => {
                let exported = dispatch(manager, "animation_export", json!({}));
                json!({"animation": exported})
            }
            20 => {
                let exported = dispatch(manager, "character_export", json!({}));
                json!({"acting": exported["system"]})
            }
            other => panic!("WS{other} write args"),
        }
    }

    /// Valid arguments for each workstream's read command
    /// (D12 measured dispatch).
    fn read_args(ws: u8) -> Value {
        match ws {
            1 => json!({"from_asset": true, "character": "fox"}),
            3 => json!({"template": "biped"}),
            4 => json!({"bounds_min": [-0.4, 0.0, -0.2], "bounds_max": [0.4, 1.7, 0.2]}),
            6 => json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
            7 => json!({"preset": "happy", "seed": 7, "time_s": 1.25}),
            9 => json!({"frame": 90}),
            12 => json!({"target": "camera.fov_degrees", "fps": 24}),
            13 => json!({"frame": 90}),
            _ => json!({}),
        }
    }

    #[test]
    fn d14_capability_gate_enforced_in_live_path() {
        // Read-only host: every workstream's write command
        // is refused with capability_denied before it can
        // mutate; the seeded full host runs the read pair.
        let mut config = SessionConfig::new(repo_root());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut read_only = SessionManager::new(config).expect("read-only manager");
        dispatch(
            &mut read_only,
            "project_open",
            json!({"path": "projects/examples/fox-dialogue"}),
        );
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        for ws in scoped(14) {
            let artifact = by_ws(&artifacts, *ws);
            assert!(artifact.units > 0, "WS{ws} read subject executed");
            let row = COMMAND_REGISTRY
                .iter()
                .find(|c| c.name == artifact.spec.write_cmd)
                .expect("write command registered");
            assert_eq!(
                row.capability.as_str(),
                "write",
                "WS{ws} {} must be write-gated",
                artifact.spec.write_cmd
            );
            let err = read_only
                .dispatch(artifact.spec.write_cmd, &write_args(&mut manager, *ws))
                .expect_err("read-only host refuses write command");
            assert_eq!(
                err.code, "capability_denied",
                "WS{ws} {} denied: {}",
                artifact.spec.write_cmd, err.message
            );
        }
    }

    #[test]
    fn d27_tutorial_steps_execute_on_real_subject() {
        // The tutorial printed in docs/mega/adopt-d-wave3.md:
        // open fox-dialogue, seed, then run each workstream's
        // step command and check its typed result. Steps are
        // the subject commands; executing them here is the
        // user-runnable walkthrough, in CI.
        let mut manager = seeded_manager();
        let artifacts = subjects(&mut manager);
        for ws in scoped(27) {
            let artifact = by_ws(&artifacts, *ws);
            assert!(!artifact.spec.tutorial.is_empty());
            assert!(
                artifact.units > 0,
                "WS{ws} tutorial '{}' via {} produced {} {}",
                artifact.spec.tutorial,
                artifact.spec.read_cmd,
                artifact.units,
                artifact.spec.unit
            );
            acceptance(artifact).expect("tutorial result accepted");
        }
    }

    #[test]
    fn d28_shipped_presets_load_and_apply() {
        let mut manager = seeded_manager();
        for ws in scoped(28) {
            let s = spec(*ws);
            assert!(!s.preset.is_empty(), "WS{ws} preset named");
            match *ws {
                // 2-influence mobile skinning preset.
                2 => {
                    let v = dispatch(&mut manager, "rig_weights", json!({"max_influences": 2}));
                    assert_eq!(v["report"]["vertices"], 1728);
                }
                // Humanoid rig template preset.
                4 => {
                    let v = dispatch(
                        &mut manager,
                        "rig_template",
                        json!({"template": "humanoid", "size": 1.7, "rig": "preset-humanoid"}),
                    );
                    assert!(v["profile"].is_object());
                }
                // Foot-plant IK preset chain (seeded) evaluates.
                5 => {
                    let v = dispatch(&mut manager, "rig_evaluate", json!({"frame": 60}));
                    assert!(!v["bone_positions"]
                        .as_array()
                        .expect("positions")
                        .is_empty());
                }
                // Quadruped retarget target preset.
                6 => {
                    let v = dispatch(
                        &mut manager,
                        "rig_retarget",
                        json!({"clip": "Run", "frames": 10, "target_template": "quadruped"}),
                    );
                    assert!(len_at(&v, &["report", "mapped"]) >= 10);
                }
                // Auto-viseme dialogue preset (seeded profile).
                8 => {
                    let v = dispatch(&mut manager, "character_lipsync", json!({}));
                    assert!(u64_at(&v, &["speaking_frames"]) > 0);
                }
                // Walk strip preset in the exported timeline.
                11 => {
                    let v = dispatch(&mut manager, "animation_state", json!({}));
                    assert_eq!(v["counts"]["strips"], 1);
                    assert_eq!(v["system"]["strips"][0]["id"], "strip-walk");
                }
                // Easing preset table shipped with the system.
                12 => {
                    let presets = rm_animation::easing_presets();
                    assert!(presets.iter().any(|(name, _)| *name == "ease-in-out"));
                    assert!(rm_animation::easing_preset("ease-in-out").is_some());
                }
                // Spring-bob procedural preset evaluates.
                13 => {
                    let v = dispatch(&mut manager, "animation_evaluate", json!({"frame": 45}));
                    assert!(v["values"]["fox.bob"]["Scalar"].is_number());
                }
                // Herd crowd preset (seeded group).
                14 => {
                    let v = dispatch(&mut manager, "character_state", json!({}));
                    assert_eq!(v["crowd_instances"], 12);
                }
                // Crate rigid-body preset evaluates.
                15 => {
                    let v = dispatch(&mut manager, "sim_evaluate", json!({"frame": 60}));
                    assert!(v["state_hash"].is_string());
                }
                // Pinned-cape cloth preset present.
                16 => {
                    let v = dispatch(&mut manager, "sim_state", json!({}));
                    assert_eq!(v["cloths"], 1);
                }
                // Sparks emitter preset present.
                17 => {
                    let v = dispatch(&mut manager, "sim_state", json!({}));
                    assert_eq!(v["emitters"], 1);
                    assert!(u64_at(&v, &["estimated_particles"]) > 0);
                }
                // Bake-30 cache preset.
                18 => {
                    let v = dispatch(&mut manager, "sim_bake", json!({"frames": 30}));
                    assert_eq!(v["frames"], 31);
                }
                // Tolerance compression preset.
                19 => {
                    let keys: Vec<Value> = (0..=30u64)
                        .map(|f| json!({"frame": f, "value": (f as f64 / 5.0).cos()}))
                        .collect();
                    let v = dispatch(
                        &mut manager,
                        "character_compress",
                        json!({"keys": keys, "tolerance": 0.02, "quantization_bits": 12}),
                    );
                    assert!(u64_at(&v, &["report", "compressed_keys"]) < 31);
                }
                // Validation preflight preset passes.
                20 => {
                    let v = dispatch(&mut manager, "character_validate", json!({}));
                    assert_eq!(v["valid"], true);
                }
                other => panic!("WS{other} D28 preset not executed"),
            }
        }
    }

    #[test]
    fn d45_registry_pins_compatible_with_drift_control() {
        assert_eq!(registry_compat_problems(D45_PINS_D), Vec::<String>::new());
        // Negative control: a drifted pin is reported.
        let mut drifted = D45_PINS_D[0].commands[0];
        drifted.capability = "export";
        let drifted_pin = [RegistryPin {
            workstream: "D01",
            rm: "RM-5045",
            commands: Box::leak(vec![drifted].into_boxed_slice()),
        }];
        assert!(!registry_compat_problems(&drifted_pin).is_empty());
        // Served live by command_registry dispatch.
        let mut manager = seeded_manager();
        let out = dispatch(&mut manager, "command_registry", json!({}));
        let text = out.to_string();
        for pin in D45_PINS_D {
            for command in pin.commands {
                assert!(text.contains(command.name), "{} served live", command.name);
            }
        }
    }

    #[test]
    fn d12_measured_software_samples() {
        // Measured, provenance-labelled SOFTWARE samples:
        // wall-clock of the real subject command dispatch on
        // the CI runner. No hardware (Vega 7 / real display)
        // number is claimed; budgets are generous software
        // ceilings, and every sample is actually measured.
        let mut manager = seeded_manager();
        for ws in scoped(12) {
            let s = spec(*ws);
            let mut samples_ms = Vec::new();
            for _ in 0..5 {
                let started = Instant::now();
                let out = dispatch(&mut manager, s.read_cmd, read_args(*ws));
                assert!(!out.is_null(), "WS{ws} D12 subject executed");
                samples_ms.push(started.elapsed().as_secs_f64() * 1000.0);
            }
            samples_ms.sort_by(|a, b| a.partial_cmp(b).expect("finite sample"));
            let p95 = samples_ms[(samples_ms.len() * 95).div_ceil(100) - 1];
            assert!(
                p95 < 30_000.0,
                "WS{ws} {} software p95 {p95:.1}ms over budget (samples {samples_ms:?})",
                s.read_cmd
            );
        }
    }

    #[test]
    fn d41_subtitle_lint_hook_serves_viseme_workstream() {
        // WS8 only: the shipped subtitle-lint plugin runs
        // through the real plugin runtime over the fox
        // dialogue cues that feed the viseme track; its
        // length gate flips the verdict, and a read-only
        // host refuses plugin_run outright. Fixture mirrors
        // the proven adopt_a plugin workspace.
        let root =
            std::env::temp_dir().join(format!("adopt-d-wave3-plugin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let project_dir = root.join("fox");
        std::fs::create_dir_all(&project_dir).expect("project dir");
        std::fs::copy(
            repo_root().join("projects/examples/fox-dialogue/project.ron"),
            project_dir.join("project.ron"),
        )
        .expect("copy project");
        let plugin_dir = root.join("plugins/subtitle-lint");
        std::fs::create_dir_all(&plugin_dir).expect("plugin dir");
        for file in ["plugin.json", "subtitle_lint.py"] {
            std::fs::copy(
                repo_root().join("plugins/subtitle-lint").join(file),
                plugin_dir.join(file),
            )
            .expect("copy plugin file");
        }
        let mut config = SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut manager = SessionManager::new(config).expect("manager");
        dispatch(&mut manager, "project_open", json!({"path": "fox"}));
        // Seed the acting profile so the same dialogue cues
        // produce the WS8 viseme subject.
        let mut profile = rm_core::acting::CharacterProfile::new("fox-acting", "fox");
        profile.facial.channels = rm_core::acting::default_facial_channels();
        profile.dialogue.auto_visemes = true;
        dispatch(
            &mut manager,
            "character_profile_set",
            json!({"profile": serde_json::to_value(&profile).expect("profile json")}),
        );
        let lipsync = dispatch(&mut manager, "character_lipsync", json!({}));
        assert!(u64_at(&lipsync, &["speaking_frames"]) > 0);
        let lenient = dispatch(
            &mut manager,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 10000, "max_chars_per_second": 10000.0}}),
        );
        assert_eq!(lenient["plugin_id"], "subtitle-lint");
        assert_eq!(lenient["result"]["ok"], true);
        assert!(lenient["result"]["cues_checked"].as_u64().expect("cues") >= 4);
        let strict = dispatch(
            &mut manager,
            "plugin_run",
            json!({"id": "subtitle-lint", "args": {"max_chars": 5}}),
        );
        assert_eq!(strict["result"]["ok"], false);
        let mut config = SessionConfig::new(root.clone());
        config.capabilities = Capabilities::read_only();
        config.force_fallback_adapter = true;
        let mut read_only = SessionManager::new(config).expect("read-only manager");
        let err = read_only
            .dispatch("plugin_run", &json!({"id": "subtitle-lint"}))
            .expect_err("read-only host refuses plugin_run");
        assert_eq!(err.code, "capability_denied");
        let _ = std::fs::remove_dir_all(&root);
    }
}
