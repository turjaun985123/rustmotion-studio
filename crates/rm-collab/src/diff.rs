//! Entity-level project diff and frame visual diff.
//!
//! Project diff answers "what changed between these two project
//! versions" at the level reviewers think in — scenes, objects,
//! characters, tracks, cues, dialogue, audio, layers, assets,
//! markers — not RON text lines. Entities match by stable UID
//! when both sides carry one, else by a kind-specific fallback
//! key (id, or `target:property` for tracks, `@start_frame` for
//! dialogue/cues). Field-level changes come from serializing
//! each entity to `serde_json::Value` and diffing recursively,
//! with caps so a huge project cannot produce an unbounded
//! report (summary counts are always exact; only the listed
//! details are capped, and truncation is flagged).
//!
//! Known matching limits, stated plainly: an entity moved to a
//! different scene reads as removed + added, and a UID-less
//! dialogue line whose start frame changes reads as removed +
//! added. Saving as format v4 (stable UIDs) removes both.
//!
//! Frame diff reuses the 8x8 block-average idea from the CLI's
//! `frame-stats` golden check: per-block mean luminance compared
//! between two PNGs (or two frame-stats JSON documents via their
//! block hashes), reporting changed blocks and merged regions.

use std::collections::BTreeMap;
use std::path::Path;

use rm_core::Project;
use serde::Serialize;
use serde_json::{json, Value};

use crate::{invalid, CollabError, CollabResult};

/// Max field changes listed per changed entity.
pub const MAX_FIELD_CHANGES: usize = 50;
/// Max entities listed per added/removed/changed list.
pub const MAX_LISTED_ENTITIES: usize = 200;
/// Max characters of a single before/after value in the report.
const MAX_VALUE_CHARS: usize = 160;

#[derive(Debug, Clone, Serialize)]
pub struct FieldChange {
    /// Dotted path inside the entity, e.g. `transform.position.x`
    /// or `keys[1].value.y`.
    pub path: String,
    pub before: Value,
    pub after: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityRef {
    pub kind: String,
    /// Fallback match key (id or kind-specific label).
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub name: String,
    /// Owning scene id for multi-scene projects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EntityChange {
    pub kind: String,
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene: Option<String>,
    pub changes: Vec<FieldChange>,
    /// True when `changes` hit [`MAX_FIELD_CHANGES`].
    pub truncated: bool,
    /// Wave 9: true when a node's parent changed (reparent).
    #[serde(default, skip_serializing_if = "is_false")]
    pub reparented: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct KindSummary {
    pub added: usize,
    pub removed: usize,
    pub changed: usize,
    pub unchanged: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectDiff {
    pub before_name: String,
    pub after_name: String,
    /// Exact counts per entity kind (never capped).
    pub summary: BTreeMap<String, KindSummary>,
    pub totals: KindSummary,
    /// Top-level scalar changes (name, resolution, fps,
    /// duration, format version).
    pub project_changes: Vec<FieldChange>,
    pub added: Vec<EntityRef>,
    pub removed: Vec<EntityRef>,
    pub changed: Vec<EntityChange>,
    /// True when any list hit [`MAX_LISTED_ENTITIES`].
    pub truncated: bool,
}

impl ProjectDiff {
    pub fn is_empty(&self) -> bool {
        self.totals.added == 0
            && self.totals.removed == 0
            && self.totals.changed == 0
            && self.project_changes.is_empty()
    }
}

struct Entity {
    kind: &'static str,
    key: String,
    uid: Option<String>,
    name: String,
    scene: Option<String>,
    value: Value,
}

fn to_value<T: Serialize>(entity: &T) -> Value {
    serde_json::to_value(entity).unwrap_or(Value::Null)
}

fn uid_of(uid: &str) -> Option<String> {
    if uid.is_empty() {
        None
    } else {
        Some(uid.to_string())
    }
}

/// Collect every diffable entity of a project. Scene entities
/// serialize without their nested collections (those are diffed
/// as their own kinds, attributed to the scene) so one object
/// edit does not also report as a scene edit.
fn collect(project: &Project) -> Vec<Entity> {
    let mut out: Vec<Entity> = Vec::new();
    let mut push =
        |kind, key: String, uid: &str, name: String, scene: Option<String>, value: Value| {
            out.push(Entity {
                kind,
                key,
                uid: uid_of(uid),
                name,
                scene,
                value,
            });
        };

    // Per-scene content: either the top-level fields
    // (single-scene form) or each scene's fields.
    struct SceneView<'a> {
        scene_id: Option<String>,
        objects: &'a [rm_core::SceneObject],
        tracks: &'a [rm_core::AnimationTrack],
        characters: &'a [rm_core::Character],
        actions: &'a [rm_core::ActionClip],
        audio: &'a [rm_core::AudioClip],
        dialogue: &'a [rm_core::DialogueLine],
        cues: &'a [rm_core::SubtitleCue],
        layers: &'a [rm_core::Layer],
        transitions: &'a [rm_core::Transition],
        groups: &'a [rm_core::Group],
        nodes: &'a [rm_core::SceneNode],
        rigs: &'a [rm_core::rig::Rig],
        acting: &'a rm_core::acting::CharacterActingSystem,
        simulation: &'a rm_core::sim::SimulationSystem,
    }
    let views: Vec<SceneView<'_>> = if project.is_multi_scene() {
        project
            .scenes
            .iter()
            .map(|scene| SceneView {
                scene_id: Some(scene.id.clone()),
                objects: &scene.objects,
                tracks: &scene.tracks,
                characters: &scene.characters,
                actions: &scene.actions,
                audio: &scene.audio_clips,
                dialogue: &scene.dialogue,
                cues: &scene.subtitle_cues,
                layers: &scene.layers,
                transitions: &scene.transitions,
                groups: &scene.groups,
                nodes: &scene.nodes,
                rigs: &scene.rigs,
                acting: &scene.acting,
                simulation: &scene.simulation,
            })
            .collect()
    } else {
        vec![SceneView {
            scene_id: None,
            objects: &project.objects,
            tracks: &project.tracks,
            characters: &project.characters,
            actions: &project.actions,
            audio: &project.audio_clips,
            dialogue: &project.dialogue,
            cues: &project.subtitle_cues,
            layers: &project.layers,
            transitions: &project.transitions,
            groups: &project.groups,
            nodes: &project.nodes,
            rigs: &project.rigs,
            acting: &project.acting,
            simulation: &project.simulation,
        }]
    };

    for scene in &project.scenes {
        let mut value = to_value(scene);
        if let Some(obj) = value.as_object_mut() {
            for nested in [
                "objects",
                "tracks",
                "characters",
                "actions",
                "audio_clips",
                "dialogue",
                "subtitle_cues",
                "layers",
                "transitions",
                "groups",
                "nodes",
                "rigs",
                "acting",
                "simulation",
            ] {
                obj.remove(nested);
            }
        }
        push(
            "scene",
            scene.id.clone(),
            &scene.uid,
            if scene.name.is_empty() {
                scene.id.clone()
            } else {
                scene.name.clone()
            },
            None,
            value,
        );
    }

    for view in &views {
        let scene = view.scene_id.clone();
        for object in view.objects {
            push(
                "object",
                object.id.clone(),
                &object.uid,
                object.id.clone(),
                scene.clone(),
                to_value(object),
            );
        }
        for track in view.tracks {
            let key = format!("{}:{:?}", track.target, track.property);
            push(
                "track",
                key.clone(),
                &track.uid,
                key,
                scene.clone(),
                to_value(track),
            );
        }
        for character in view.characters {
            push(
                "character",
                character.id.clone(),
                &character.uid,
                character.id.clone(),
                scene.clone(),
                to_value(character),
            );
        }
        for action in view.actions {
            let key = format!(
                "{}:{}@{}",
                action.character, action.clip, action.start_frame
            );
            push(
                "action",
                key.clone(),
                &action.uid,
                key,
                scene.clone(),
                to_value(action),
            );
        }
        for clip in view.audio {
            push(
                "audio",
                clip.id.clone(),
                &clip.uid,
                clip.id.clone(),
                scene.clone(),
                to_value(clip),
            );
        }
        for line in view.dialogue {
            let key = format!("@{}", line.start_frame);
            let name = format!(
                "{}@{}",
                line.character.as_deref().unwrap_or("dialogue"),
                line.start_frame
            );
            push(
                "dialogue",
                key,
                &line.uid,
                name,
                scene.clone(),
                to_value(line),
            );
        }
        for cue in view.cues {
            let key = format!("@{}", cue.start_frame);
            push(
                "cue",
                key.clone(),
                &cue.uid,
                format!("cue{key}"),
                scene.clone(),
                to_value(cue),
            );
        }
        for layer in view.layers {
            push(
                "layer",
                layer.id.clone(),
                &layer.uid,
                layer.id.clone(),
                scene.clone(),
                to_value(layer),
            );
        }
        for transition in view.transitions {
            let key = format!("{:?}@{}", transition.kind, transition.start_frame);
            push(
                "transition",
                key.clone(),
                &transition.uid,
                key,
                scene.clone(),
                to_value(transition),
            );
        }
        for group in view.groups {
            push(
                "group",
                group.id.clone(),
                &group.uid,
                group.id.clone(),
                scene.clone(),
                to_value(group),
            );
        }
        for node in view.nodes {
            push(
                "node",
                node.name.clone(),
                &node.uid,
                node.name.clone(),
                scene.clone(),
                to_value(node),
            );
        }
        // Wave 14 acting profiles diff as their own kind.
        for profile in &view.acting.profiles {
            push(
                "character_profile",
                profile.id.clone(),
                "",
                profile.character.clone(),
                scene.clone(),
                to_value(profile),
            );
        }
        // Wave 15 simulation bodies/joints/emitters diff as
        // their own kinds.
        for body in &view.simulation.bodies {
            push(
                "sim_body",
                body.id.clone(),
                "",
                body.id.clone(),
                scene.clone(),
                to_value(body),
            );
        }
        for joint in &view.simulation.joints {
            push(
                "sim_joint",
                joint.id.clone(),
                "",
                joint.id.clone(),
                scene.clone(),
                to_value(joint),
            );
        }
        for emitter in &view.simulation.emitters {
            push(
                "sim_emitter",
                emitter.id.clone(),
                "",
                emitter.id.clone(),
                scene.clone(),
                to_value(emitter),
            );
        }
        // Wave 13 rigs diff as their own entity kind (RM-1393).
        for rig in view.rigs {
            push(
                "rig",
                rig.id.clone(),
                "",
                if rig.name.is_empty() {
                    rig.id.clone()
                } else {
                    rig.name.clone()
                },
                scene.clone(),
                to_value(rig),
            );
        }
    }

    for prefab in &project.prefabs {
        push(
            "prefab",
            prefab.id.clone(),
            &prefab.uid,
            prefab.id.clone(),
            None,
            to_value(prefab),
        );
    }

    for asset in &project.assets {
        push(
            "asset",
            asset.id.clone(),
            &asset.uid,
            asset.path.clone(),
            None,
            to_value(asset),
        );
    }
    for marker in &project.markers {
        push(
            "marker",
            marker.name.clone(),
            &marker.uid,
            marker.name.clone(),
            None,
            to_value(marker),
        );
    }
    for region in &project.regions {
        push(
            "region",
            region.name.clone(),
            &region.uid,
            region.name.clone(),
            None,
            to_value(region),
        );
    }
    for transition in &project.sequence_transitions {
        let key = format!("after_scene:{}", transition.after_scene);
        push(
            "sequence_transition",
            key.clone(),
            &transition.uid,
            key,
            None,
            to_value(transition),
        );
    }

    // Disambiguate duplicate fallback keys within (kind, scene)
    // by occurrence order, so two dialogue lines at one frame
    // still match deterministically.
    let mut seen: BTreeMap<(String, Option<String>, String), usize> = BTreeMap::new();
    for entity in &mut out {
        let group = (
            entity.kind.to_string(),
            entity.scene.clone(),
            entity.key.clone(),
        );
        let count = seen.entry(group).or_insert(0);
        if *count > 0 {
            entity.key = format!("{}#{}", entity.key, count);
        }
        *count += 1;
    }
    out
}

fn summarize_value(value: &Value) -> Value {
    match value {
        Value::String(text) if text.chars().count() > MAX_VALUE_CHARS => {
            let truncated: String = text.chars().take(MAX_VALUE_CHARS).collect();
            json!(format!("{truncated}…"))
        }
        Value::Array(items) if items.len() > 8 => {
            json!({"$array_len": items.len(), "$first": items.iter().take(3).map(summarize_value).collect::<Vec<_>>()})
        }
        Value::Object(map) if map.len() > 12 => {
            json!({"$object_keys": map.keys().take(12).collect::<Vec<_>>()})
        }
        other => other.clone(),
    }
}

fn diff_values(path: &str, before: &Value, after: &Value, out: &mut Vec<FieldChange>) {
    if before == after || out.len() >= MAX_FIELD_CHANGES {
        return;
    }
    match (before, after) {
        (Value::Object(b), Value::Object(a)) => {
            let mut keys: Vec<&String> = b.keys().chain(a.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                let child = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                match (b.get(key), a.get(key)) {
                    (Some(bv), Some(av)) => diff_values(&child, bv, av, out),
                    (Some(bv), None) => out.push(FieldChange {
                        path: child,
                        before: summarize_value(bv),
                        after: Value::Null,
                    }),
                    (None, Some(av)) => out.push(FieldChange {
                        path: child,
                        before: Value::Null,
                        after: summarize_value(av),
                    }),
                    (None, None) => {}
                }
                if out.len() >= MAX_FIELD_CHANGES {
                    return;
                }
            }
        }
        (Value::Array(b), Value::Array(a)) if b.len() == a.len() => {
            for (index, (bv, av)) in b.iter().zip(a.iter()).enumerate() {
                diff_values(&format!("{path}[{index}]"), bv, av, out);
                if out.len() >= MAX_FIELD_CHANGES {
                    return;
                }
            }
        }
        _ => out.push(FieldChange {
            path: path.to_string(),
            before: summarize_value(before),
            after: summarize_value(after),
        }),
    }
}

/// Diff two loaded projects.
pub fn diff_projects(before: &Project, after: &Project) -> ProjectDiff {
    let before_entities = collect(before);
    let after_entities = collect(after);

    // Match: UID first (kind+scene+uid), then fallback key.
    let mut after_by_uid: BTreeMap<(String, Option<String>, String), usize> = BTreeMap::new();
    let mut after_by_key: BTreeMap<(String, Option<String>, String), usize> = BTreeMap::new();
    for (index, entity) in after_entities.iter().enumerate() {
        if let Some(uid) = &entity.uid {
            after_by_uid.insert(
                (entity.kind.to_string(), entity.scene.clone(), uid.clone()),
                index,
            );
        }
        after_by_key.insert(
            (
                entity.kind.to_string(),
                entity.scene.clone(),
                entity.key.clone(),
            ),
            index,
        );
    }
    let mut matched_after: Vec<bool> = vec![false; after_entities.len()];
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    let mut removed: Vec<EntityRef> = Vec::new();
    for (index, entity) in before_entities.iter().enumerate() {
        let found = entity
            .uid
            .as_ref()
            .and_then(|uid| {
                after_by_uid.get(&(entity.kind.to_string(), entity.scene.clone(), uid.clone()))
            })
            .or_else(|| {
                after_by_key.get(&(
                    entity.kind.to_string(),
                    entity.scene.clone(),
                    entity.key.clone(),
                ))
            })
            .copied()
            .filter(|&after_index| !matched_after[after_index]);
        match found {
            Some(after_index) => {
                matched_after[after_index] = true;
                pairs.push((index, after_index));
            }
            None => removed.push(entity_ref(entity)),
        }
    }
    let added: Vec<EntityRef> = after_entities
        .iter()
        .enumerate()
        .filter(|(index, _)| !matched_after[*index])
        .map(|(_, entity)| entity_ref(entity))
        .collect();

    let mut summary: BTreeMap<String, KindSummary> = BTreeMap::new();
    for entity in &added {
        summary.entry(entity.kind.clone()).or_default().added += 1;
    }
    for entity in &removed {
        summary.entry(entity.kind.clone()).or_default().removed += 1;
    }
    let mut changed: Vec<EntityChange> = Vec::new();
    for (before_index, after_index) in pairs {
        let b = &before_entities[before_index];
        let a = &after_entities[after_index];
        if b.value == a.value {
            summary.entry(b.kind.to_string()).or_default().unchanged += 1;
            continue;
        }
        summary.entry(b.kind.to_string()).or_default().changed += 1;
        let mut changes = Vec::new();
        diff_values("", &b.value, &a.value, &mut changes);
        let truncated = changes.len() >= MAX_FIELD_CHANGES;
        let reparented = b.kind == "node" && b.value.get("parent") != a.value.get("parent");
        changed.push(EntityChange {
            kind: a.kind.to_string(),
            key: a.key.clone(),
            uid: a.uid.clone().or_else(|| b.uid.clone()),
            name: a.name.clone(),
            scene: a.scene.clone(),
            changes,
            truncated,
            reparented,
        });
    }

    let mut totals = KindSummary::default();
    for kind in summary.values() {
        totals.added += kind.added;
        totals.removed += kind.removed;
        totals.changed += kind.changed;
        totals.unchanged += kind.unchanged;
    }

    let mut project_changes = Vec::new();
    let before_head = json!({
        "format_version": before.format_version,
        "name": before.name,
        "width": before.width,
        "height": before.height,
        "fps": before.fps,
        "duration_frames": before.duration_frames,
    });
    let after_head = json!({
        "format_version": after.format_version,
        "name": after.name,
        "width": after.width,
        "height": after.height,
        "fps": after.fps,
        "duration_frames": after.duration_frames,
    });
    diff_values("", &before_head, &after_head, &mut project_changes);

    let truncated = added.len() > MAX_LISTED_ENTITIES
        || removed.len() > MAX_LISTED_ENTITIES
        || changed.len() > MAX_LISTED_ENTITIES;
    ProjectDiff {
        before_name: before.name.clone(),
        after_name: after.name.clone(),
        summary,
        totals,
        project_changes,
        added: added.into_iter().take(MAX_LISTED_ENTITIES).collect(),
        removed: removed.into_iter().take(MAX_LISTED_ENTITIES).collect(),
        changed: changed.into_iter().take(MAX_LISTED_ENTITIES).collect(),
        truncated,
    }
}

fn entity_ref(entity: &Entity) -> EntityRef {
    EntityRef {
        kind: entity.kind.to_string(),
        key: entity.key.clone(),
        uid: entity.uid.clone(),
        name: entity.name.clone(),
        scene: entity.scene.clone(),
    }
}

/// Load two projects (directories or `.ron` files) and diff them.
pub fn diff_project_paths(before: &Path, after: &Path) -> CollabResult<ProjectDiff> {
    let (before_project, _) = Project::load(before)
        .map_err(|e| invalid(format!("cannot load {}: {e}", before.display())))?;
    let (after_project, _) = Project::load(after)
        .map_err(|e| invalid(format!("cannot load {}: {e}", after.display())))?;
    Ok(diff_projects(&before_project, &after_project))
}

fn compact(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > 80 {
        let truncated: String = text.chars().take(80).collect();
        format!("{truncated}…")
    } else {
        text
    }
}

/// Human-readable diff text (the JSON form is the structured
/// contract; this is for terminals and review reports).
pub fn diff_text(diff: &ProjectDiff) -> String {
    let mut out = format!(
        "diff {} -> {}: {} added, {} removed, {} changed, {} unchanged\n",
        diff.before_name,
        diff.after_name,
        diff.totals.added,
        diff.totals.removed,
        diff.totals.changed,
        diff.totals.unchanged
    );
    for change in &diff.project_changes {
        out.push_str(&format!(
            "~ project {}: {} -> {}\n",
            change.path,
            compact(&change.before),
            compact(&change.after)
        ));
    }
    let scene_suffix = |scene: &Option<String>| match scene {
        Some(scene) => format!(" [scene {scene}]"),
        None => String::new(),
    };
    for entity in &diff.added {
        out.push_str(&format!(
            "+ {} {}{}\n",
            entity.kind,
            entity.name,
            scene_suffix(&entity.scene)
        ));
    }
    for entity in &diff.removed {
        out.push_str(&format!(
            "- {} {}{}\n",
            entity.kind,
            entity.name,
            scene_suffix(&entity.scene)
        ));
    }
    for entity in &diff.changed {
        out.push_str(&format!(
            "~ {} {}{}{}\n",
            entity.kind,
            entity.name,
            scene_suffix(&entity.scene),
            if entity.reparented {
                " (reparented)"
            } else {
                ""
            }
        ));
        for change in &entity.changes {
            out.push_str(&format!(
                "    {}: {} -> {}\n",
                change.path,
                compact(&change.before),
                compact(&change.after)
            ));
        }
        if entity.truncated {
            out.push_str("    … (field changes truncated)\n");
        }
    }
    if diff.truncated {
        out.push_str("… (entity lists truncated; summary counts are exact)\n");
    }
    if diff.is_empty() {
        out.push_str("no entity changes\n");
    }
    out
}

// ---- frame visual diff ----------------------------------------------------

/// Block grid edge for frame diff (matches `frame-stats`).
pub const FRAME_BLOCKS: usize = 8;

#[derive(Debug, Clone, Serialize)]
pub struct BlockChange {
    pub block_x: usize,
    pub block_y: usize,
    pub before_mean: f64,
    pub after_mean: f64,
    pub delta: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlockRegion {
    pub block_x: usize,
    pub block_y: usize,
    pub width_blocks: usize,
    pub height_blocks: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct FrameDiff {
    pub width: u32,
    pub height: u32,
    pub blocks_x: usize,
    pub blocks_y: usize,
    pub changed_blocks: usize,
    pub total_blocks: usize,
    pub changed: Vec<BlockChange>,
    /// Changed blocks merged into rectangles (row runs merged
    /// vertically when identical).
    pub regions: Vec<BlockRegion>,
    /// Mean absolute per-channel difference over all pixels.
    pub mean_abs_diff: f64,
}

fn block_means(rgba: &[u8], width: u32, height: u32) -> Vec<f64> {
    let (w, h) = (width as usize, height as usize);
    let mut means = Vec::with_capacity(FRAME_BLOCKS * FRAME_BLOCKS);
    for by in 0..FRAME_BLOCKS {
        for bx in 0..FRAME_BLOCKS {
            let (x0, x1) = (
                bx * w / FRAME_BLOCKS,
                ((bx + 1) * w / FRAME_BLOCKS)
                    .max(bx * w / FRAME_BLOCKS + 1)
                    .min(w),
            );
            let (y0, y1) = (
                by * h / FRAME_BLOCKS,
                ((by + 1) * h / FRAME_BLOCKS)
                    .max(by * h / FRAME_BLOCKS + 1)
                    .min(h),
            );
            let mut sum = 0.0f64;
            let mut count = 0usize;
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = (y * w + x) * 4;
                    if i + 2 < rgba.len() {
                        sum +=
                            (f64::from(rgba[i]) + f64::from(rgba[i + 1]) + f64::from(rgba[i + 2]))
                                / 3.0;
                        count += 1;
                    }
                }
            }
            means.push(if count > 0 { sum / count as f64 } else { 0.0 });
        }
    }
    means
}

fn merge_regions(changed: &[BlockChange]) -> Vec<BlockRegion> {
    // Row runs first.
    let mut runs: Vec<BlockRegion> = Vec::new();
    for block in changed {
        if let Some(last) = runs.last_mut() {
            if last.block_y == block.block_y
                && last.block_x + last.width_blocks == block.block_x
                && last.height_blocks == 1
            {
                last.width_blocks += 1;
                continue;
            }
        }
        runs.push(BlockRegion {
            block_x: block.block_x,
            block_y: block.block_y,
            width_blocks: 1,
            height_blocks: 1,
        });
    }
    // Merge identical runs on consecutive rows.
    let mut regions: Vec<BlockRegion> = Vec::new();
    for run in runs {
        if let Some(existing) = regions.iter_mut().find(|r| {
            r.block_x == run.block_x
                && r.width_blocks == run.width_blocks
                && r.block_y + r.height_blocks == run.block_y
        }) {
            existing.height_blocks += 1;
        } else {
            regions.push(run);
        }
    }
    regions
}

/// Compare two RGBA buffers of the same dimensions. A block is
/// "changed" when its mean luminance moves by more than
/// `threshold` (0–255 scale; 8.0 is a sensible default).
pub fn diff_rgba(
    before: &[u8],
    after: &[u8],
    width: u32,
    height: u32,
    threshold: f64,
) -> CollabResult<FrameDiff> {
    let expected = width as usize * height as usize * 4;
    if before.len() != expected || after.len() != expected {
        return Err(invalid(format!(
            "frame buffers must be {expected} bytes for {width}x{height} RGBA (got {} and {})",
            before.len(),
            after.len()
        )));
    }
    let before_means = block_means(before, width, height);
    let after_means = block_means(after, width, height);
    let mut changed = Vec::new();
    for (index, (b, a)) in before_means.iter().zip(after_means.iter()).enumerate() {
        let delta = a - b;
        if delta.abs() > threshold {
            changed.push(BlockChange {
                block_x: index % FRAME_BLOCKS,
                block_y: index / FRAME_BLOCKS,
                before_mean: *b,
                after_mean: *a,
                delta,
            });
        }
    }
    let mean_abs_diff = if before.is_empty() {
        0.0
    } else {
        before
            .iter()
            .zip(after.iter())
            .map(|(x, y)| (*x as f64 - *y as f64).abs())
            .sum::<f64>()
            / before.len() as f64
    };
    let regions = merge_regions(&changed);
    Ok(FrameDiff {
        width,
        height,
        blocks_x: FRAME_BLOCKS,
        blocks_y: FRAME_BLOCKS,
        changed_blocks: changed.len(),
        total_blocks: FRAME_BLOCKS * FRAME_BLOCKS,
        changed,
        regions,
        mean_abs_diff,
    })
}

/// Compare two PNG files (dimensions must match).
pub fn diff_png_files(before: &Path, after: &Path, threshold: f64) -> CollabResult<FrameDiff> {
    let load = |path: &Path| -> CollabResult<(Vec<u8>, u32, u32)> {
        let img = image::open(path)
            .map_err(|e| CollabError::Io(format!("cannot open {}: {e}", path.display())))?;
        let (w, h) = (img.width(), img.height());
        Ok((img.to_rgba8().into_raw(), w, h))
    };
    let (before_rgba, bw, bh) = load(before)?;
    let (after_rgba, aw, ah) = load(after)?;
    if (bw, bh) != (aw, ah) {
        return Err(invalid(format!(
            "frame dimensions differ: {} is {bw}x{bh}, {} is {aw}x{ah}",
            before.display(),
            after.display()
        )));
    }
    diff_rgba(&before_rgba, &after_rgba, bw, bh, threshold)
}

#[derive(Debug, Clone, Serialize)]
pub struct FrameFileDiff {
    pub file: String,
    pub changed_blocks: usize,
    pub total_blocks: usize,
    pub mean_abs_diff: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FrameDirDiff {
    pub compared: usize,
    pub changed_frames: usize,
    pub only_in_before: Vec<String>,
    pub only_in_after: Vec<String>,
    pub frames: Vec<FrameFileDiff>,
}

fn png_files(dir: &Path) -> CollabResult<Vec<String>> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| CollabError::Io(format!("cannot read {}: {e}", dir.display())))?;
    let mut files: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
        })
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    files.sort();
    Ok(files)
}

/// Compare two directories of PNG frames, paired by file name.
pub fn diff_png_dirs(before: &Path, after: &Path, threshold: f64) -> CollabResult<FrameDirDiff> {
    let before_files = png_files(before)?;
    let after_files = png_files(after)?;
    let only_in_before: Vec<String> = before_files
        .iter()
        .filter(|f| !after_files.contains(f))
        .cloned()
        .collect();
    let only_in_after: Vec<String> = after_files
        .iter()
        .filter(|f| !before_files.contains(f))
        .cloned()
        .collect();
    let mut frames = Vec::new();
    for file in before_files.iter().filter(|f| after_files.contains(f)) {
        let diff = diff_png_files(&before.join(file), &after.join(file), threshold)?;
        frames.push(FrameFileDiff {
            file: file.clone(),
            changed_blocks: diff.changed_blocks,
            total_blocks: diff.total_blocks,
            mean_abs_diff: diff.mean_abs_diff,
        });
    }
    let changed_frames = frames.iter().filter(|f| f.changed_blocks > 0).count();
    Ok(FrameDirDiff {
        compared: frames.len(),
        changed_frames,
        only_in_before,
        only_in_after,
        frames,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct FrameStatsDiff {
    /// Hamming distance between the two 8x8 block hashes.
    pub changed_blocks: u32,
    pub total_blocks: u32,
    pub before_block_hash: String,
    pub after_block_hash: String,
    pub mean_rgb_delta: [f64; 3],
    pub stddev_rgb_delta: [f64; 3],
}

/// Compare two `rustmotion frame-stats` JSON documents.
pub fn diff_frame_stats(before: &Value, after: &Value) -> CollabResult<FrameStatsDiff> {
    let hash = |value: &Value, side: &str| -> CollabResult<(String, u64)> {
        let text = value
            .get("block_hash")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid(format!("{side} frame-stats has no block_hash")))?;
        let parsed = u64::from_str_radix(text, 16)
            .map_err(|_| invalid(format!("{side} block_hash '{text}' is not hex")))?;
        Ok((text.to_string(), parsed))
    };
    let (before_hash, before_bits) = hash(before, "before")?;
    let (after_hash, after_bits) = hash(after, "after")?;
    let triple = |value: &Value, key: &str| -> [f64; 3] {
        let mut out = [0.0; 3];
        if let Some(items) = value.get(key).and_then(Value::as_array) {
            for (slot, item) in out.iter_mut().zip(items.iter()) {
                *slot = item.as_f64().unwrap_or(0.0);
            }
        }
        out
    };
    let before_mean = triple(before, "mean_rgb");
    let after_mean = triple(after, "mean_rgb");
    let before_std = triple(before, "stddev_rgb");
    let after_std = triple(after, "stddev_rgb");
    Ok(FrameStatsDiff {
        changed_blocks: (before_bits ^ after_bits).count_ones(),
        total_blocks: 64,
        before_block_hash: before_hash,
        after_block_hash: after_hash,
        mean_rgb_delta: [
            after_mean[0] - before_mean[0],
            after_mean[1] - before_mean[1],
            after_mean[2] - before_mean[2],
        ],
        stddev_rgb_delta: [
            after_std[0] - before_std[0],
            after_std[1] - before_std[1],
            after_std[2] - before_std[2],
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(ron: &str) -> Project {
        Project::from_ron(ron).expect("test project parses")
    }

    const BASE: &str = r#"(
        format_version: 3, name: "demo", width: 640, height: 360,
        fps: 30, duration_frames: 120,
        objects: [(
            id: "cube", kind: Cube,
            transform: (position: (x: 0.0, y: 0.0, z: 0.0)),
            material: (base_color: (r: 0.8, g: 0.2, b: 0.1, a: 1.0)),
        )],
        dialogue: [(
            text: "hello", start_frame: 10, duration_frames: 30, language: "en",
        )],
        layers: [(
            id: "title", start_frame: 0, duration_frames: 60,
            kind: Text(text: "Title"),
        )],
        markers: [(name: "intro", frame: 0)],
    )"#;

    #[test]
    fn diff_mutated_copy() {
        let before = project(BASE);
        let mut after = before.clone();
        after.name = "demo-2".into();
        after.objects[0].transform.position.x = 1.5;
        after.dialogue[0].text = "hello world".into();
        after.layers.clear();
        after.markers.push(rm_core::Marker {
            uid: String::new(),
            name: "outro".into(),
            frame: 100,
            color: rm_core::Color::default(),
            note: String::new(),
        });
        let diff = diff_projects(&before, &after);
        assert_eq!(diff.totals.added, 1, "{:?}", diff.summary);
        assert_eq!(diff.totals.removed, 1);
        assert_eq!(diff.totals.changed, 2);
        assert_eq!(diff.project_changes.len(), 1);
        assert_eq!(diff.project_changes[0].path, "name");
        let object = diff
            .changed
            .iter()
            .find(|c| c.kind == "object")
            .expect("object changed");
        assert!(
            object
                .changes
                .iter()
                .any(|c| c.path == "transform.position.x" && c.after == json!(1.5)),
            "{:?}",
            object.changes
        );
        let text = diff_text(&diff);
        assert!(text.contains("+ marker outro"), "{text}");
        assert!(text.contains("- layer title"), "{text}");
        assert!(text.contains("~ dialogue"), "{text}");
        // Identical projects diff empty.
        assert!(diff_projects(&before, &before).is_empty());
    }

    #[test]
    fn diff_matches_by_uid_across_rename() {
        let mut before = project(BASE);
        before.ensure_uids();
        let mut after = before.clone();
        after.objects[0].id = "box".into();
        let diff = diff_projects(&before, &after);
        assert_eq!(diff.totals.added, 0);
        assert_eq!(diff.totals.removed, 0);
        assert_eq!(diff.totals.changed, 1);
        assert_eq!(diff.changed[0].name, "box");
    }

    #[test]
    fn frame_diff_blocks_and_stats() {
        let mut before = vec![0u8; 16 * 16 * 4];
        for px in before.chunks_exact_mut(4) {
            px[3] = 255;
        }
        let mut after = before.clone();
        // Light the top-left quadrant.
        for y in 0..8 {
            for x in 0..8 {
                let i = (y * 16 + x) * 4;
                after[i] = 255;
                after[i + 1] = 255;
                after[i + 2] = 255;
            }
        }
        let diff = diff_rgba(&before, &after, 16, 16, 8.0).expect("frame diff");
        assert_eq!(diff.changed_blocks, 16);
        assert_eq!(diff.total_blocks, 64);
        assert_eq!(diff.regions.len(), 1);
        assert_eq!(diff.regions[0].width_blocks, 4);
        assert_eq!(diff.regions[0].height_blocks, 4);
        assert!(diff.mean_abs_diff > 0.0);
        assert_eq!(
            diff_rgba(&before, &before, 16, 16, 8.0)
                .expect("identical")
                .changed_blocks,
            0
        );

        let stats = diff_frame_stats(
            &json!({"block_hash": "0000000000000000", "mean_rgb": [1.0, 2.0, 3.0], "stddev_rgb": [0.0, 0.0, 0.0]}),
            &json!({"block_hash": "00000000000000ff", "mean_rgb": [2.0, 2.0, 3.0], "stddev_rgb": [1.0, 0.0, 0.0]}),
        )
        .expect("stats diff");
        assert_eq!(stats.changed_blocks, 8);
        assert_eq!(stats.mean_rgb_delta[0], 1.0);
    }

    #[test]
    fn diff_nodes_reparented_and_prefabs() {
        let before = project(
            r#"(
                format_version: 4, name: "nodes", width: 640, height: 360,
                fps: 30, duration_frames: 60,
                nodes: [
                    (uid: "rm-node-a", name: "set", kind: Group),
                    (uid: "rm-node-b", name: "tower", kind: Mesh(geometry: Cube),
                     parent: Some("rm-node-a")),
                ],
                prefabs: [(uid: "rm-prefab-l", id: "lamp", nodes: [
                    (name: "bulb", kind: Mesh(geometry: Sphere)),
                ])],
            )"#,
        );
        let after = project(
            r#"(
                format_version: 4, name: "nodes", width: 640, height: 360,
                fps: 30, duration_frames: 60,
                nodes: [
                    (uid: "rm-node-a", name: "set", kind: Group),
                    (uid: "rm-node-b", name: "tower", kind: Mesh(geometry: Cube)),
                    (uid: "rm-node-c", name: "orb", kind: Mesh(geometry: Sphere),
                     tags: ["prop"]),
                ],
                prefabs: [(uid: "rm-prefab-l", id: "lamp", description: "v2", nodes: [
                    (name: "bulb", kind: Mesh(geometry: Sphere)),
                ])],
            )"#,
        );
        let diff = diff_projects(&before, &after);
        assert_eq!(diff.summary["node"].added, 1);
        assert_eq!(diff.summary["node"].changed, 1);
        assert_eq!(diff.summary["prefab"].changed, 1);
        let tower = diff
            .changed
            .iter()
            .find(|c| c.kind == "node" && c.name == "tower")
            .expect("tower changed");
        assert!(tower.reparented);
        assert!(tower.changes.iter().any(|c| c.path == "parent"));
        let text = diff_text(&diff);
        assert!(text.contains("+ node orb"), "{text}");
        assert!(text.contains("(reparented)"), "{text}");
    }
}
