//! Wave 9 scene-graph commands: `node_*` / `prefab_*` /
//! `scene_*` mutations and queries over the world model.
//!
//! Mutations build typed bridge `Edit`s, so they inherit
//! undo/redo, validation-before-commit, audit, and journaling.
//! In multi-scene projects node edits wrap in `InScene`
//! (`scene` argument, default 0); prefab create/delete are
//! project-global. Queries evaluate the scene graph at `frame`
//! (default: the session playhead) and answer from the
//! deterministic evaluation — the same data the renderer uses.

use rm_core::world::{
    debug_visualization, prefab_diagnostics, scene_snapshot, EvaluatedNode, NodeQuery, PickOptions,
    Ray,
};
use rm_core::{NodeComponent, PrefabDef, Project, SceneNode, Transform, Vec3};
use rm_editor_bridge::{Edit, EditorError};
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str, arg_str_opt, arg_u64_opt, invalid, SessionManager, SessionResult,
    StructuredError,
};

/// Map a bridge error to a structured error, preserving stable
/// world codes (`[world_cycle]` etc.) when validation produced
/// one.
fn map_error(error: EditorError) -> StructuredError {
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

fn to_json<T: serde::Serialize>(value: T) -> SessionResult<Value> {
    serde_json::to_value(value).map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
}

/// Accept `[x, y, z]` or `{x, y, z}`.
fn parse_vec3(value: Option<&Value>, what: &str) -> SessionResult<Option<Vec3>> {
    let Some(value) = value else {
        return Ok(None);
    };
    if let Some(array) = value.as_array() {
        if array.len() == 3 {
            let mut parts = [0.0f32; 3];
            for (i, part) in array.iter().enumerate() {
                parts[i] = part
                    .as_f64()
                    .ok_or_else(|| invalid(format!("{what}[{i}] must be a number")))?
                    as f32;
            }
            return Ok(Some(Vec3::new(parts[0], parts[1], parts[2])));
        }
        return Err(invalid(format!("{what} must have exactly 3 components")));
    }
    if value.is_object() {
        let get = |key: &str| -> SessionResult<f32> {
            Ok(value
                .get(key)
                .and_then(Value::as_f64)
                .ok_or_else(|| invalid(format!("{what}.{key} must be a number")))?
                as f32)
        };
        return Ok(Some(Vec3::new(get("x")?, get("y")?, get("z")?)));
    }
    Err(invalid(format!("{what} must be [x,y,z] or {{x,y,z}}")))
}

fn vec3_json(value: &Value) -> Value {
    match parse_vec3(Some(value), "value") {
        Ok(Some(v)) => json!({"x": v.x, "y": v.y, "z": v.z}),
        _ => value.clone(),
    }
}

/// Accept `[r,g,b]` / `[r,g,b,a]` or `{r,g,b,a}`; returns the
/// object form serde expects.
fn color_json(value: &Value) -> Value {
    if let Some(array) = value.as_array() {
        let part =
            |i: usize, fallback: f64| array.get(i).and_then(Value::as_f64).unwrap_or(fallback);
        return json!({
            "r": part(0, 0.8), "g": part(1, 0.8),
            "b": part(2, 0.8), "a": part(3, 1.0),
        });
    }
    value.clone()
}

fn parse_transform(args: &Value, base: Transform) -> SessionResult<Transform> {
    let mut transform = base;
    if let Some(raw) = args.get("transform") {
        transform = serde_json::from_value(raw.clone())
            .map_err(|e| invalid(format!("invalid transform: {e}")))?;
    }
    if let Some(position) = parse_vec3(args.get("position"), "position")? {
        transform.position = position;
    }
    if let Some(rotation) = parse_vec3(
        args.get("rotation")
            .or_else(|| args.get("rotation_euler_deg")),
        "rotation",
    )? {
        transform.rotation_euler_deg = rotation;
    }
    if let Some(scale) = parse_vec3(args.get("scale"), "scale")? {
        transform.scale = scale;
    }
    Ok(transform)
}

fn string_list(args: &Value, key: &str) -> SessionResult<Vec<String>> {
    match args.get(key) {
        None => Ok(Vec::new()),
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

/// Build a `SceneNode` from flat agent-friendly arguments
/// (`name`, `kind`, plus kind payload fields), or pass through a
/// full `node` object when present.
fn node_from_args(args: &Value) -> SessionResult<SceneNode> {
    if let Some(raw) = args.get("node") {
        return serde_json::from_value(raw.clone())
            .map_err(|e| invalid(format!("invalid node: {e}")));
    }
    let name = arg_str(args, "name")?;
    let kind_name = arg_str_opt(args, "kind").unwrap_or("group");
    let color = args.get("color").map(color_json);
    let material = match &color {
        Some(color) => json!({"base_color": color}),
        None => json!({}),
    };
    let geometry = arg_str_opt(args, "geometry").unwrap_or("Cube");
    let kind = match kind_name.to_ascii_lowercase().replace('-', "_").as_str() {
        "group" => json!("Group"),
        "mesh" => json!({"Mesh": {"geometry": geometry, "material": material}}),
        "camera" => json!({"Camera": {
            "fov_degrees": args.get("fov_degrees").cloned().unwrap_or(json!(45.0)),
            "active": arg_bool(args, "active", false),
            "look_at": args.get("look_at").map(vec3_json),
            "shot": arg_str_opt(args, "shot").unwrap_or(""),
        }}),
        "light" => json!({"Light": {
            "light": arg_str_opt(args, "light").unwrap_or("Point"),
            "color": color.clone().unwrap_or_else(|| json!({"r":1.0,"g":1.0,"b":1.0,"a":1.0})),
            "intensity": args.get("intensity").cloned().unwrap_or(json!(1.0)),
            "range": args.get("range").cloned().unwrap_or(json!(0.0)),
            "direction": args.get("direction").map(vec3_json)
                .unwrap_or_else(|| json!({"x":0.0,"y":-1.0,"z":0.0})),
            "cast_shadow": arg_bool(args, "cast_shadow", false),
        }}),
        "character" => json!({"Character": {
            "asset": arg_str(args, "asset")?,
            "clip": arg_str_opt(args, "clip"),
        }}),
        "rig" => json!({"Rig": {
            "skeleton_asset": arg_str_opt(args, "asset"),
            "character": arg_str_opt(args, "character"),
        }}),
        "particle" => json!({"Particle": {
            "seed": args.get("seed").cloned().unwrap_or(json!(0)),
            "count": args.get("count").cloned().unwrap_or(json!(0)),
            "spread": args.get("spread").cloned().unwrap_or(json!(1.0)),
        }}),
        "audio" => json!({"Audio": {
            "clip": arg_str_opt(args, "asset").or_else(|| arg_str_opt(args, "clip")),
            "gain_db": args.get("gain_db").cloned().unwrap_or(json!(0.0)),
            "spatial": arg_bool(args, "spatial", false),
            "range": args.get("range").cloned().unwrap_or(json!(0.0)),
        }}),
        "overlay" => json!({"Overlay": {"layer": arg_str_opt(args, "layer")}}),
        "text" => json!({"Text": {
            "text": arg_str_opt(args, "text").unwrap_or(""),
            "font_size_px": args.get("font_size_px").cloned().unwrap_or(json!(48.0)),
        }}),
        "sprite" => json!({"Sprite": {
            "asset": arg_str(args, "asset")?,
            "billboard": arg_bool(args, "billboard", true),
        }}),
        "curve" => {
            let points = args
                .get("points")
                .and_then(Value::as_array)
                .map(|items| items.iter().map(vec3_json).collect::<Vec<_>>())
                .unwrap_or_default();
            json!({"Curve": {"points": points, "closed": arg_bool(args, "closed", false)}})
        }
        "environment" => json!({"Environment": {
            "sky_color": color.clone().unwrap_or_else(|| json!({"r":0.2,"g":0.3,"b":0.5,"a":1.0})),
            "fog_density": args.get("fog_density").cloned().unwrap_or(json!(0.0)),
        }}),
        "terrain" => json!({"Terrain": {
            "size": args.get("size").map(vec3_json)
                .unwrap_or_else(|| json!({"x":10.0,"y":0.0,"z":10.0})),
            "material": material,
        }}),
        "physics" => json!({"Physics": {
            "body": arg_str_opt(args, "body").unwrap_or("Static"),
            "mass": args.get("mass").cloned().unwrap_or(json!(1.0)),
            "collider": arg_str_opt(args, "collider").unwrap_or("Box"),
        }}),
        "scene_ref" => json!({"SceneRef": {
            "target_scene": arg_str(args, "target_scene")?,
            "time_offset_frames": args.get("time_offset_frames").cloned().unwrap_or(json!(0)),
        }}),
        "prefab_instance" => json!({"PrefabInstance": {
            "prefab": arg_str(args, "prefab")?,
            "overrides": args.get("overrides").cloned().unwrap_or_else(|| json!([])),
        }}),
        other => {
            return Err(invalid(format!(
                "unknown node kind '{other}' (group|mesh|camera|light|rig|character|particle|audio|overlay|text|sprite|curve|environment|terrain|physics|scene_ref|prefab_instance)"
            )))
        }
    };
    let transform = parse_transform(args, Transform::default())?;
    let raw = json!({
        "name": name,
        "kind": kind,
        "parent": arg_str_opt(args, "parent"),
        "order": args.get("order").cloned().unwrap_or(json!(0)),
        "transform": to_json(transform)?,
        "pivot": args.get("pivot").map(vec3_json)
            .unwrap_or_else(|| json!({"x":0.0,"y":0.0,"z":0.0})),
        "visible": arg_bool(args, "visible", true),
        "selectable": arg_bool(args, "selectable", true),
        "locked": arg_bool(args, "locked", false),
        "render_enabled": arg_bool(args, "render_enabled", true),
        "layers": string_list(args, "layers")?,
        "tags": string_list(args, "tags")?,
        "metadata": args.get("metadata").cloned().unwrap_or_else(|| json!({})),
        "components": args.get("components").cloned().unwrap_or_else(|| json!([])),
    });
    serde_json::from_value(raw).map_err(|e| invalid(format!("invalid node: {e}")))
}

fn evaluated_json(node: &EvaluatedNode) -> SessionResult<Value> {
    Ok(json!({
        "uid": node.uid,
        "name": node.name,
        "kind": node.kind_str(),
        "parent_uid": node.parent_uid,
        "depth": node.depth,
        "sibling_index": node.sibling_index,
        "visible": node.visible,
        "render_enabled": node.render_enabled,
        "selectable": node.selectable,
        "locked": node.locked,
        "layers": node.layers,
        "tags": node.tags,
        "metadata": node.metadata,
        "components": to_json(&node.components)?,
        "kind_payload": to_json(&node.kind)?,
        "local_transform": to_json(node.local_transform)?,
        "pivot": to_json(node.pivot)?,
        "world_transform": to_json(node.world_transform)?,
        "world_position": to_json(node.world_position())?,
        "world_matrix": node.world_matrix.0,
        "world_bounds": to_json(node.world_bounds)?,
        "world_sphere": to_json(node.world_sphere)?,
        "local_bounds": to_json(node.local_bounds)?,
        "source_uid": node.source_uid(),
        "renderable": node.is_renderable(),
    }))
}

impl SessionManager {
    /// Scene view for queries: (scene index when multi-scene,
    /// materialized project, frame).
    fn scene_view(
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

    /// Apply one world edit (wrapped in InScene for multi-scene
    /// projects unless `global`), returning session state.
    fn apply_world(
        &mut self,
        session_id: &str,
        args: &Value,
        edit: Edit,
        global: bool,
        reason: &str,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let session = self.session_mut(session_id);
        let multi = session.editor()?.project().is_multi_scene();
        let edit = if multi && !global {
            Edit::InScene {
                scene: arg_u64_opt(args, "scene").unwrap_or(0) as usize,
                edit: Box::new(edit),
            }
        } else {
            edit
        };
        session
            .editor_mut()?
            .apply_batch(&[edit])
            .map_err(map_error)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(session_id, "state_changed", json!({"reason": reason}));
        Ok(value)
    }

    pub(crate) fn cmd_node_create(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let node = node_from_args(args)?;
        self.apply_world(
            session_id,
            args,
            Edit::AddNode {
                node: Box::new(node),
            },
            false,
            "node_create",
        )
    }

    pub(crate) fn cmd_node_delete(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::DeleteNode {
            uid: arg_str(args, "uid")?.to_string(),
            cascade: arg_bool(args, "cascade", false),
        };
        self.apply_world(session_id, args, edit, false, "node_delete")
    }

    pub(crate) fn cmd_node_duplicate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::DuplicateNode {
            uid: arg_str(args, "uid")?.to_string(),
        };
        self.apply_world(session_id, args, edit, false, "node_duplicate")
    }

    pub(crate) fn cmd_node_move(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        // Merge partial position/rotation/scale over the current
        // local transform.
        let uid = arg_str(args, "uid")?.to_string();
        let (_, view, _) = self.scene_view(session_id, args)?;
        let current = view
            .nodes
            .iter()
            .find(|n| n.uid == uid || n.name == uid)
            .map(|n| n.transform)
            .ok_or_else(|| {
                StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
            })?;
        let transform = parse_transform(args, current)?;
        let pivot = parse_vec3(args.get("pivot"), "pivot")?;
        let edit = Edit::SetNodeTransform {
            uid,
            transform,
            pivot,
        };
        self.apply_world(session_id, args, edit, false, "node_move")
    }

    pub(crate) fn cmd_node_reparent(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::ReparentNode {
            uid: arg_str(args, "uid")?.to_string(),
            parent: arg_str_opt(args, "parent").map(str::to_string),
            order: args.get("order").and_then(Value::as_i64).map(|v| v as i32),
        };
        self.apply_world(session_id, args, edit, false, "node_reparent")
    }

    pub(crate) fn cmd_node_group(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::GroupNodes {
            uids: string_list(args, "uids")?,
            name: arg_str_opt(args, "name").unwrap_or("group").to_string(),
        };
        self.apply_world(session_id, args, edit, false, "node_group")
    }

    pub(crate) fn cmd_node_ungroup(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::UngroupNode {
            uid: arg_str(args, "uid")?.to_string(),
        };
        self.apply_world(session_id, args, edit, false, "node_ungroup")
    }

    pub(crate) fn cmd_node_tag(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let edit = Edit::TagNode {
            uid: arg_str(args, "uid")?.to_string(),
            tag: arg_str(args, "tag")?.to_string(),
            present: arg_bool(args, "present", true),
        };
        self.apply_world(session_id, args, edit, false, "node_tag")
    }

    pub(crate) fn cmd_node_set_flags(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let flag = |key: &str| args.get(key).and_then(Value::as_bool);
        let edit = Edit::SetNodeFlags {
            uid: arg_str(args, "uid")?.to_string(),
            visible: flag("visible"),
            selectable: flag("selectable"),
            locked: flag("locked"),
            render_enabled: flag("render_enabled"),
        };
        self.apply_world(session_id, args, edit, false, "node_set_flags")
    }

    pub(crate) fn cmd_node_set_layers(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::SetNodeLayers {
            uid: arg_str(args, "uid")?.to_string(),
            layers: string_list(args, "layers")?,
        };
        self.apply_world(session_id, args, edit, false, "node_set_layers")
    }

    pub(crate) fn cmd_node_set_metadata(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::SetNodeMetadata {
            uid: arg_str(args, "uid")?.to_string(),
            key: arg_str(args, "key")?.to_string(),
            value: arg_str_opt(args, "value").map(str::to_string),
        };
        self.apply_world(session_id, args, edit, false, "node_set_metadata")
    }

    pub(crate) fn cmd_node_rename(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::RenameNode {
            uid: arg_str(args, "uid")?.to_string(),
            name: arg_str(args, "name")?.to_string(),
        };
        self.apply_world(session_id, args, edit, false, "node_rename")
    }

    pub(crate) fn cmd_node_component_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let component: NodeComponent = if let Some(raw) = args.get("component") {
            serde_json::from_value(raw.clone())
                .map_err(|e| invalid(format!("invalid component: {e}")))?
        } else {
            let kind = arg_str(args, "component_kind")?;
            let color = args.get("color").map(color_json);
            let raw = match kind {
                "renderable" => json!({"Renderable": {
                    "geometry": arg_str_opt(args, "geometry").unwrap_or("Cube"),
                    "material": color.map(|c| json!({"base_color": c})).unwrap_or_else(|| json!({})),
                }}),
                "animatable" => json!({"Animatable": {
                    "clip": arg_str_opt(args, "clip"),
                    "speed": args.get("speed").cloned().unwrap_or(json!(1.0)),
                }}),
                "physics" => json!({"Physics": {
                    "body": arg_str_opt(args, "body").unwrap_or("Static"),
                    "mass": args.get("mass").cloned().unwrap_or(json!(1.0)),
                    "collider": arg_str_opt(args, "collider").unwrap_or("Box"),
                    "friction": args.get("friction").cloned().unwrap_or(json!(0.0)),
                    "restitution": args.get("restitution").cloned().unwrap_or(json!(0.0)),
                }}),
                "audio" => json!({"Audio": {
                    "clip": arg_str_opt(args, "asset").or_else(|| arg_str_opt(args, "clip")),
                    "gain_db": args.get("gain_db").cloned().unwrap_or(json!(0.0)),
                    "spatial": arg_bool(args, "spatial", false),
                    "range": args.get("range").cloned().unwrap_or(json!(0.0)),
                }}),
                "script" => json!({"Script": {
                    "script": arg_str(args, "script")?,
                    "entry": arg_str_opt(args, "entry").unwrap_or("main"),
                }}),
                other => {
                    return Err(invalid(format!(
                    "unknown component kind '{other}' (renderable|animatable|physics|audio|script)"
                )))
                }
            };
            serde_json::from_value(raw).map_err(|e| invalid(format!("invalid component: {e}")))?
        };
        let edit = Edit::SetNodeComponent {
            uid: arg_str(args, "uid")?.to_string(),
            component,
        };
        self.apply_world(session_id, args, edit, false, "node_component_set")
    }

    pub(crate) fn cmd_node_component_remove(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::RemoveNodeComponent {
            uid: arg_str(args, "uid")?.to_string(),
            component_kind: arg_str(args, "component_kind")?.to_string(),
        };
        self.apply_world(session_id, args, edit, false, "node_component_remove")
    }

    pub(crate) fn cmd_prefab_create(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let prefab: PrefabDef = if let Some(raw) = args.get("prefab") {
            serde_json::from_value(raw.clone())
                .map_err(|e| invalid(format!("invalid prefab: {e}")))?
        } else {
            let nodes: Vec<SceneNode> = match args.get("nodes") {
                Some(raw) => serde_json::from_value(raw.clone())
                    .map_err(|e| invalid(format!("invalid prefab nodes: {e}")))?,
                None => Vec::new(),
            };
            PrefabDef {
                uid: String::new(),
                id: arg_str(args, "id")?.to_string(),
                name: arg_str_opt(args, "name").unwrap_or("").to_string(),
                nodes,
                dependencies: string_list(args, "dependencies")?,
                description: arg_str_opt(args, "description").unwrap_or("").to_string(),
            }
        };
        self.apply_world(
            session_id,
            args,
            Edit::AddPrefab { prefab },
            true,
            "prefab_create",
        )
    }

    pub(crate) fn cmd_prefab_delete(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::DeletePrefab {
            id: arg_str(args, "id")?.to_string(),
        };
        self.apply_world(session_id, args, edit, true, "prefab_delete")
    }

    pub(crate) fn cmd_prefab_instantiate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let overrides = match args.get("overrides") {
            Some(raw) => serde_json::from_value(raw.clone())
                .map_err(|e| invalid(format!("invalid overrides: {e}")))?,
            None => Vec::new(),
        };
        let edit = Edit::InstantiatePrefab {
            prefab: arg_str(args, "prefab")?.to_string(),
            name: arg_str_opt(args, "name")
                .unwrap_or_else(|| arg_str_opt(args, "prefab").unwrap_or("instance"))
                .to_string(),
            parent: arg_str_opt(args, "parent").map(str::to_string),
            transform: parse_transform(args, Transform::default())?,
            overrides,
        };
        self.apply_world(session_id, args, edit, false, "prefab_instantiate")
    }

    pub(crate) fn cmd_scene_ref_create(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::AddSceneRefNode {
            name: arg_str_opt(args, "name").unwrap_or("scene-ref").to_string(),
            target_scene: arg_str(args, "target_scene")?.to_string(),
            parent: arg_str_opt(args, "parent").map(str::to_string),
            transform: parse_transform(args, Transform::default())?,
            time_offset_frames: args
                .get("time_offset_frames")
                .and_then(Value::as_i64)
                .unwrap_or(0),
        };
        self.apply_world(session_id, args, edit, false, "scene_ref_create")
    }

    pub(crate) fn cmd_active_layers_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let edit = Edit::SetActiveLayers {
            layers: string_list(args, "layers")?,
        };
        self.apply_world(session_id, args, edit, false, "active_layers_set")
    }

    // ---- queries ---------------------------------------------------

    pub(crate) fn cmd_scene_nodes(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);
        let nodes = evaluation
            .nodes
            .iter()
            .map(evaluated_json)
            .collect::<SessionResult<Vec<_>>>()?;
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "active_layers": view.active_layers,
            "nodes": nodes,
            "authored": to_json(&view.nodes)?,
            "stats": to_json(&evaluation.stats)?,
        }))
    }

    pub(crate) fn cmd_node_query(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let evaluation = view.node_evaluation(frame);
        let near = match (
            parse_vec3(
                args.get("near_position")
                    .or_else(|| args.get("near").and_then(|n| n.get("position"))),
                "near_position",
            )?,
            args.get("near_radius")
                .or_else(|| args.get("near").and_then(|n| n.get("radius")))
                .and_then(Value::as_f64),
        ) {
            (Some(position), Some(radius)) => Some((position, radius as f32)),
            _ => None,
        };
        let query = NodeQuery {
            tag: arg_str_opt(args, "tag").map(str::to_string),
            kind: arg_str_opt(args, "kind").map(str::to_string),
            name_contains: arg_str_opt(args, "name")
                .or_else(|| arg_str_opt(args, "name_contains"))
                .map(str::to_string),
            layer: arg_str_opt(args, "layer").map(str::to_string),
            parent_uid: arg_str_opt(args, "parent").map(str::to_string),
            subtree_of: arg_str_opt(args, "subtree").map(str::to_string),
            near,
            visible_only: arg_bool(args, "visible_only", false),
            renderable_only: arg_bool(args, "renderable_only", false),
        };
        let matches = evaluation
            .query(&query)
            .iter()
            .map(|node| evaluated_json(node))
            .collect::<SessionResult<Vec<_>>>()?;
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "count": matches.len(),
            "nodes": matches,
        }))
    }

    fn evaluated_node(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<(Option<usize>, Project, u64, EvaluatedNode)> {
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let uid = arg_str(args, "uid")?;
        let evaluation = view.node_evaluation(frame);
        let node = evaluation.get(uid).cloned().ok_or_else(|| {
            StructuredError::new("not_found", format!("no node '{uid}' in this scene"))
        })?;
        Ok((scene, view, frame, node))
    }

    pub(crate) fn cmd_node_get(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame, node) = self.evaluated_node(session_id, args)?;
        let authored = view
            .nodes
            .iter()
            .find(|n| n.uid == node.uid || n.name == node.name);
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "node": evaluated_json(&node)?,
            "authored": authored.map(to_json).transpose()?,
        }))
    }

    pub(crate) fn cmd_node_world_transform(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, _view, frame, node) = self.evaluated_node(session_id, args)?;
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "uid": node.uid,
            "name": node.name,
            "kind": node.kind_str(),
            "local_transform": to_json(node.local_transform)?,
            "pivot": to_json(node.pivot)?,
            "world_transform": to_json(node.world_transform)?,
            "world_position": to_json(node.world_position())?,
            "world_matrix": node.world_matrix.0,
            "parent_world_matrix": node.parent_world_matrix.0,
            "parent_uid": node.parent_uid,
        }))
    }

    pub(crate) fn cmd_node_bounds(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, _view, frame, node) = self.evaluated_node(session_id, args)?;
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "uid": node.uid,
            "name": node.name,
            "kind": node.kind_str(),
            "local_bounds": to_json(node.local_bounds)?,
            "world_bounds": to_json(node.world_bounds)?,
            "world_sphere": to_json(node.world_sphere)?,
        }))
    }

    pub(crate) fn cmd_node_pick(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let origin = parse_vec3(args.get("origin"), "origin")?
            .ok_or_else(|| invalid("missing argument 'origin' ([x,y,z])"))?;
        let direction = parse_vec3(args.get("direction"), "direction")?
            .ok_or_else(|| invalid("missing argument 'direction' ([x,y,z])"))?;
        let ray = Ray::new(origin, direction)
            .map_err(|e| StructuredError::new(e.code, e.message.clone()))?;
        let options = PickOptions {
            selectable_only: arg_bool(args, "selectable_only", true),
            include_hidden: arg_bool(args, "include_hidden", false),
            max_distance: args
                .get("max_distance")
                .and_then(Value::as_f64)
                .map(|v| v as f32)
                .unwrap_or(f32::INFINITY),
        };
        let evaluation = view.node_evaluation(frame);
        let hits = evaluation.pick_all(ray, options);
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "hit": hits.first().map(to_json).transpose()?,
            "hits": to_json(&hits)?,
        }))
    }

    pub(crate) fn cmd_scene_stats(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let stats = view.scene_stats(frame);
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "stats": to_json(&stats)?,
            "counts": {
                "objects": view.objects.len(),
                "characters": view.characters.len(),
                "groups": view.groups.len(),
                "nodes": view.nodes.len(),
                "prefabs": view.prefabs.len(),
                "layers": view.layers.len(),
            },
            "active_layers": view.active_layers,
        }))
    }

    pub(crate) fn cmd_scene_snapshot(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let snapshot = scene_snapshot(&view.node_evaluation(frame));
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "snapshot": to_json(&snapshot)?,
        }))
    }

    pub(crate) fn cmd_node_debug(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (scene, view, frame) = self.scene_view(session_id, args)?;
        let aspect = args
            .get("aspect")
            .and_then(Value::as_f64)
            .map(|v| v as f32)
            .unwrap_or(view.width as f32 / view.height.max(1) as f32);
        let debug = debug_visualization(&view.node_evaluation(frame), aspect);
        Ok(json!({
            "scene": scene,
            "frame": frame,
            "debug": to_json(&debug)?,
        }))
    }

    pub(crate) fn cmd_prefab_list(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        Ok(json!({
            "prefabs": project.prefabs.iter().map(|prefab| json!({
                "uid": prefab.uid,
                "id": prefab.id,
                "name": prefab.name,
                "description": prefab.description,
                "dependencies": prefab.dependencies,
                "template_nodes": prefab.nodes.iter().map(|n| json!({
                    "uid": n.uid, "name": n.name, "kind": n.kind.as_str(),
                    "parent": n.parent,
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        }))
    }

    pub(crate) fn cmd_prefab_diagnostics(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let session = self.session_mut(session_id);
        let project = session.editor()?.project();
        let scene_nodes: Vec<&[SceneNode]> = if project.is_multi_scene() {
            project.scenes.iter().map(|s| s.nodes.as_slice()).collect()
        } else {
            vec![project.nodes.as_slice()]
        };
        let diagnostics = prefab_diagnostics(&scene_nodes, &project.prefabs);
        Ok(json!({"diagnostics": diagnostics}))
    }
}
