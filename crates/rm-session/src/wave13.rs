//! Wave 13 rigging commands (RM-1351..1400): rig state /
//! inspect / validate / evaluate, rig/pose/IK upserts,
//! retargeting, builder graph, auto-rigging, templates,
//! export/import/diff, weight tools. Mutations build typed
//! bridge `Edit`s (undo/redo, validation-before-commit,
//! audit, journal).

use std::collections::HashMap;
use std::path::PathBuf;

use rm_core::rig::{self, Rig};
use rm_core::Project;
use rm_editor_bridge::Edit;
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str, arg_str_opt, arg_u64_opt, invalid, SessionManager, SessionResult,
    StructuredError,
};

fn parse<T: serde::de::DeserializeOwned>(value: &Value, what: &str) -> SessionResult<T> {
    serde_json::from_value(value.clone()).map_err(|e| invalid(format!("invalid {what}: {e}")))
}

impl SessionManager {
    fn rig_project(&mut self, session_id: &str, args: &Value) -> SessionResult<Project> {
        let session = self.session_mut(session_id);
        let project = session.editor()?.project().clone();
        if project.is_multi_scene() {
            let scene = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
            if scene >= project.scenes.len() {
                return Err(invalid(format!("scene index {scene} out of range")));
            }
            Ok(project.materialize_scene(scene))
        } else {
            Ok(project)
        }
    }

    fn rig_project_dir(&mut self, session_id: &str) -> SessionResult<PathBuf> {
        let session = self.session_mut(session_id);
        Ok(session.editor()?.project_dir().to_path_buf())
    }

    fn apply_rig_edit(
        &mut self,
        session_id: &str,
        args: &Value,
        edit: Edit,
        reason: &str,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let session = self.session_mut(session_id);
        let multi = session.editor()?.project().is_multi_scene();
        let edit = if multi {
            let scene = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
            Edit::InScene {
                scene,
                edit: Box::new(edit),
            }
        } else {
            edit
        };
        session
            .editor_mut()?
            .apply_batch(&[edit])
            .map_err(StructuredError::from)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(session_id, "state_changed", json!({ "reason": reason }));
        Ok(value)
    }

    fn find_rig(&mut self, session_id: &str, args: &Value) -> SessionResult<(Project, Rig)> {
        let project = self.rig_project(session_id, args)?;
        let rig_id = arg_str_opt(args, "rig");
        let character = arg_str_opt(args, "character");
        let rig = project
            .rigs
            .iter()
            .find(|rig| {
                rig_id.map(|id| rig.id == id).unwrap_or(false)
                    || character
                        .map(|c| rig.character.as_deref() == Some(c))
                        .unwrap_or(false)
            })
            .or_else(|| project.rigs.first())
            .cloned()
            .ok_or_else(|| invalid("project has no rigs; use rig_template or rig_set first"))?;
        Ok((project, rig))
    }

    fn load_character_model(
        &mut self,
        session_id: &str,
        project: &Project,
        character_id: &str,
    ) -> SessionResult<rm_character::Model> {
        let character = project
            .characters
            .iter()
            .find(|c| c.id == character_id)
            .ok_or_else(|| invalid(format!("unknown character '{character_id}'")))?;
        let dir = self.rig_project_dir(session_id)?;
        rm_character::Model::load(&dir.join(&character.asset))
            .map_err(|e| invalid(format!("cannot load character asset: {e}")))
    }

    pub(crate) fn cmd_rig_state(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.rig_project(session_id, args)?;
        Ok(json!({
            "rigs": project.rigs.iter().map(|rig| json!({
                "id": rig.id,
                "name": rig.name,
                "character": rig.character,
                "profile": rig.profile,
                "schema_version": rig.schema_version,
                "bones": rig.bones.len(),
                "skins": rig.skins.len(),
                "skinning_mode": format!("{:?}", rig.skinning_mode),
                "weight_view_bone": rig.weight_view_bone,
                "sockets": rig.sockets.len(),
                "constraints": rig.constraints.len(),
                "ik_chains": rig.ik_chains.iter().map(|c| json!({
                    "id": c.id, "kind": format!("{:?}", c.kind), "bones": c.bones,
                })).collect::<Vec<_>>(),
                "poses": rig.poses.iter().map(|p| p.id.clone()).collect::<Vec<_>>(),
                "pose_blends": rig.pose_blends.len(),
                "facial_channels": rig.facial_channels.iter().map(|c| c.name.clone()).collect::<Vec<_>>(),
                "correctives": rig.correctives.len(),
                "spring_bones": rig.spring_bones.len(),
            })).collect::<Vec<_>>(),
            "diagnostics": project.validate_rigs(),
            "invariants": rig::RIG_INVARIANTS,
            "schema_version": rig::RIG_SCHEMA_VERSION,
        }))
    }

    pub(crate) fn cmd_rig_inspect(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        // Asset-derived inspection when a character is named
        // and no rig exists yet (or `from_asset` is set).
        let project = self.rig_project(session_id, args)?;
        let from_asset = arg_bool(args, "from_asset", false);
        let rig = if from_asset || project.rigs.is_empty() {
            let character_id = arg_str_opt(args, "character")
                .or_else(|| project.characters.first().map(|c| c.id.as_str()))
                .ok_or_else(|| invalid("no character to inspect"))?
                .to_string();
            let model = self.load_character_model(session_id, &project, &character_id)?;
            model.to_rig(&format!("{character_id}-rig"), Some(&character_id))
        } else {
            self.find_rig(session_id, args)?.1
        };
        let profile = if rig.profile.is_empty() {
            "humanoid"
        } else {
            &rig.profile
        };
        let worlds = rig.rest_world();
        Ok(json!({
            "rig": rig.id,
            "character": rig.character,
            "profile": rig::profile_report(&rig, profile),
            "health": rig::rig_health(&rig, None, profile),
            "bones": rig.bones.iter().map(|bone| {
                let world = worlds.iter().find(|w| w.id == bone.id);
                json!({
                    "id": bone.id,
                    "name": bone.name,
                    "parent": bone.parent,
                    "role": bone.role,
                    "length": bone.length,
                    "rest_translation": bone.rest_translation,
                    "bind_translation": bone.bind_translation,
                    "world_position": world.map(|w| w.position),
                    "depth": world.map(|w| w.depth),
                    "limits": bone.limits,
                    "rotation_order": format!("{:?}", bone.rotation_order),
                })
            }).collect::<Vec<_>>(),
            "debug_overlay": rig::rig_debug_overlay(&rig, &rig::reset_to_bind(&rig), 0),
        }))
    }

    pub(crate) fn cmd_rig_validate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.rig_project(session_id, args)?;
        let mut reports = Vec::new();
        for rig in &project.rigs {
            let profile = if rig.profile.is_empty() {
                "humanoid"
            } else {
                &rig.profile
            };
            // Weight health from the bound character asset.
            let weights = match &rig.character {
                Some(character_id) => self
                    .load_character_model(session_id, &project, character_id)
                    .ok()
                    .map(|model| model.vertex_influences()),
                None => None,
            };
            reports.push(rig::rig_health(rig, weights.as_deref(), profile));
        }
        let problems = project.validate_rigs();
        Ok(json!({
            "valid": problems.is_empty(),
            "problems": problems,
            "reports": reports,
        }))
    }

    pub(crate) fn cmd_rig_set(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let mut rig: Rig = parse(
            args.get("rig").ok_or_else(|| invalid("missing 'rig'"))?,
            "rig",
        )?;
        rig.normalize();
        self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_set")
    }

    pub(crate) fn cmd_rig_delete(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let id = arg_str(args, "rig")?.to_string();
        self.apply_rig_edit(session_id, args, Edit::DeleteRig { id }, "rig_delete")
    }

    pub(crate) fn cmd_rig_template(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let template = arg_str_opt(args, "template").unwrap_or("humanoid");
        let size = args.get("size").and_then(|v| v.as_f64()).unwrap_or(1.7) as f32;
        let mut rig = match template {
            "humanoid" | "biped" => rig::humanoid_template(size),
            "quadruped" => rig::quadruped_template(size),
            "prop" => rig::prop_template(),
            other => return Err(invalid(format!("unknown rig template '{other}'"))),
        };
        if let Some(id) = arg_str_opt(args, "rig") {
            rig.id = id.to_string();
            rig.name = id.to_string();
        }
        if let Some(character) = arg_str_opt(args, "character") {
            rig.character = Some(character.to_string());
        }
        // Thumbnails for library poses.
        let thumbnails: Vec<String> = rig
            .poses
            .iter()
            .map(|pose| rig::pose_thumbnail_svg(&rig, pose))
            .collect();
        for (pose, thumbnail) in rig.poses.iter_mut().zip(thumbnails) {
            pose.thumbnail_svg = Some(thumbnail);
        }
        let report = rig::profile_report(&rig, &rig.profile.clone());
        let state =
            self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_template")?;
        Ok(json!({ "state": state, "profile": report }))
    }

    pub(crate) fn cmd_rig_pose_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let (project, mut rig) = self.find_rig(session_id, args)?;
        let _ = project;
        if let Some(pose_value) = args.get("pose") {
            let mut pose: rig::RigPose = parse(pose_value, "pose")?;
            pose.thumbnail_svg = Some(rig::pose_thumbnail_svg(&rig, &pose));
            match rig.poses.iter_mut().find(|p| p.id == pose.id) {
                Some(existing) => *existing = pose,
                None => rig.poses.push(pose),
            }
        }
        if let Some(blend_value) = args.get("blend") {
            let blend: rig::PoseBlend = parse(blend_value, "pose blend")?;
            match rig.pose_blends.iter_mut().find(|b| b.id == blend.id) {
                Some(existing) => *existing = blend,
                None => rig.pose_blends.push(blend),
            }
        }
        if args.get("pose").is_none() && args.get("blend").is_none() {
            return Err(invalid("provide 'pose' and/or 'blend'"));
        }
        self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_pose_set")
    }

    pub(crate) fn cmd_rig_ik_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let (_, mut rig) = self.find_rig(session_id, args)?;
        let chain: rig::IkChain = parse(
            args.get("chain")
                .ok_or_else(|| invalid("missing 'chain'"))?,
            "IK chain",
        )?;
        match rig.ik_chains.iter_mut().find(|c| c.id == chain.id) {
            Some(existing) => *existing = chain,
            None => rig.ik_chains.push(chain),
        }
        self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_ik_set")
    }

    pub(crate) fn cmd_rig_evaluate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (project, rig) = self.find_rig(session_id, args)?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let character_id = rig
            .character
            .clone()
            .ok_or_else(|| invalid("rig is not bound to a character"))?;
        let model = self.load_character_model(session_id, &project, &character_id)?;
        let character = project
            .characters
            .iter()
            .find(|c| c.id == character_id)
            .ok_or_else(|| invalid(format!("unknown character '{character_id}'")))?;
        let root_motion = character.root_motion;
        let base_pose_at = |at_frame: u64| {
            let plan = project.pose_plan(&character_id, at_frame);
            if plan.state.is_some() || !plan.additive_joints.is_empty() {
                model.evaluate_pose_plan(&plan, root_motion)
            } else {
                let actions: Vec<_> = project
                    .actions
                    .iter()
                    .filter(|a| a.character == character_id)
                    .cloned()
                    .collect();
                model.evaluate_actions(&actions, at_frame, project.fps, root_motion)
            }
        };
        let (_, evaluation) = model.apply_rig(&rig, frame, project.fps, base_pose_at);
        Ok(json!({
            "frame": frame,
            "rig": rig.id,
            "character": character_id,
            "bone_positions": evaluation.bone_positions.iter()
                .map(|(id, p)| json!({"bone": id, "position": p})).collect::<Vec<_>>(),
            "ik_errors": evaluation.ik_errors.iter()
                .map(|(id, e)| json!({"chain": id, "error": e})).collect::<Vec<_>>(),
            "facial_values": evaluation.facial_values.iter()
                .map(|(name, v)| json!({"name": name, "value": v})).collect::<Vec<_>>(),
            "morph_overrides": evaluation.morph_overrides.iter()
                .map(|(name, v)| json!({"name": name, "value": v})).collect::<Vec<_>>(),
            "socket_positions": evaluation.socket_positions.iter()
                .map(|(id, p)| json!({"socket": id, "position": p})).collect::<Vec<_>>(),
            "pose_hash": evaluation.pose_hash,
        }))
    }

    pub(crate) fn cmd_rig_retarget(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (project, source_rig) = self.find_rig(session_id, args)?;
        // Target: another project rig, or a template.
        let target_rig = if let Some(target_id) = arg_str_opt(args, "target_rig") {
            project
                .rigs
                .iter()
                .find(|r| r.id == target_id)
                .cloned()
                .ok_or_else(|| invalid(format!("unknown target rig '{target_id}'")))?
        } else {
            let template = arg_str_opt(args, "target_template").unwrap_or("quadruped");
            let size = args.get("size").and_then(|v| v.as_f64()).unwrap_or(1.2) as f32;
            match template {
                "humanoid" | "biped" => rig::humanoid_template(size),
                "quadruped" => rig::quadruped_template(size),
                "prop" => rig::prop_template(),
                other => return Err(invalid(format!("unknown target template '{other}'"))),
            }
        };
        let options = rig::RetargetOptions {
            proportion_scaling: arg_bool(args, "proportion_scaling", true),
            root_motion: arg_bool(args, "root_motion", true),
            in_place: arg_bool(args, "in_place", false),
        };
        let clip = arg_str_opt(args, "clip").unwrap_or("Walk").to_string();
        let frames = arg_u64_opt(args, "frames").unwrap_or(30);
        let character_id = source_rig
            .character
            .clone()
            .ok_or_else(|| invalid("source rig is not bound to a character"))?;
        let model = self.load_character_model(session_id, &project, &character_id)?;
        let (poses, report) = rm_character::rigging::retarget_model_clip(
            &model,
            &source_rig,
            &target_rig,
            &clip,
            frames,
            project.fps,
            options,
        )
        .ok_or_else(|| invalid(format!("clip '{clip}' not found in character asset")))?;
        Ok(json!({
            "clip": clip,
            "frames": poses.len(),
            "report": report,
            "first_pose_bones": poses.first().map(|p| p.len()).unwrap_or(0),
        }))
    }

    pub(crate) fn cmd_rig_build(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        let graph: rig::RigBuilderGraph = parse(
            args.get("graph")
                .ok_or_else(|| invalid("missing 'graph'"))?,
            "rig builder graph",
        )?;
        let rig_id = arg_str_opt(args, "rig").unwrap_or("built-rig");
        let mut rig = rig::build_rig(&graph, rig_id).map_err(invalid)?;
        if let Some(character) = arg_str_opt(args, "character") {
            rig.character = Some(character.to_string());
        }
        let summary = json!({
            "rig": rig.id,
            "bones": rig.bones.len(),
            "sockets": rig.sockets.len(),
            "ik_chains": rig.ik_chains.len(),
        });
        if arg_bool(args, "apply", true) {
            let state =
                self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_build")?;
            Ok(json!({ "state": state, "summary": summary }))
        } else {
            Ok(json!({ "summary": summary, "rig": rig }))
        }
    }

    pub(crate) fn cmd_rig_auto(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let bounds_min: [f32; 3] = parse(
            args.get("bounds_min")
                .ok_or_else(|| invalid("missing 'bounds_min'"))?,
            "bounds_min",
        )?;
        let bounds_max: [f32; 3] = parse(
            args.get("bounds_max")
                .ok_or_else(|| invalid("missing 'bounds_max'"))?,
            "bounds_max",
        )?;
        let landmarks: HashMap<String, [f32; 3]> = match args.get("landmarks") {
            Some(value) => parse(value, "landmarks")?,
            None => HashMap::new(),
        };
        let report = rig::auto_rig_humanoid(bounds_min, bounds_max, &landmarks);
        if arg_bool(args, "apply", false) {
            let mut rig = report.rig.clone();
            if let Some(character) = arg_str_opt(args, "character") {
                rig.character = Some(character.to_string());
            }
            let state =
                self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_auto")?;
            Ok(json!({
                "state": state,
                "confidence": report.confidence,
                "mappings": report.mappings,
                "notes": report.notes,
            }))
        } else {
            Ok(json!({
                "confidence": report.confidence,
                "mappings": report.mappings,
                "notes": report.notes,
                "rig": report.rig,
            }))
        }
    }

    pub(crate) fn cmd_rig_export(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (_, rig) = self.find_rig(session_id, args)?;
        Ok(rig::export_rig_json(&rig))
    }

    pub(crate) fn cmd_rig_import(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let value = args
            .get("export")
            .ok_or_else(|| invalid("missing 'export'"))?;
        let mut rig = rig::import_rig_json(value).map_err(invalid)?;
        if let Some(character) = arg_str_opt(args, "character") {
            rig.character = Some(character.to_string());
        }
        self.apply_rig_edit(session_id, args, Edit::UpsertRig { rig }, "rig_import")
    }

    pub(crate) fn cmd_rig_diff(&mut self, session_id: &str, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let (_, rig) = self.find_rig(session_id, args)?;
        let other_value = args
            .get("export")
            .ok_or_else(|| invalid("missing 'export' (other rig export)"))?;
        let other = rig::import_rig_json(other_value).map_err(invalid)?;
        Ok(json!({ "diff": rig::rig_diff(&rig, &other, None, None) }))
    }

    pub(crate) fn cmd_rig_weights(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let (project, rig) = self.find_rig(session_id, args)?;
        let character_id = rig
            .character
            .clone()
            .ok_or_else(|| invalid("rig is not bound to a character"))?;
        let model = self.load_character_model(session_id, &project, &character_id)?;
        let vertices = model.vertex_influences();
        let max_influences = arg_u64_opt(args, "max_influences").unwrap_or(4) as u32;
        let report = rig::validate_weights(&vertices, max_influences);
        let pruned: Vec<_> = vertices
            .iter()
            .map(|influences| rig::prune_weights(influences, max_influences as usize, 0.001))
            .collect();
        let pruned_report = rig::validate_weights(&pruned, max_influences);
        // Weight exchange sample for one bone.
        let bone_name = arg_str_opt(args, "bone").unwrap_or("b_Head_05");
        let joint_index = rig
            .skins
            .first()
            .and_then(|skin| skin.joints.iter().position(|j| j == bone_name))
            .unwrap_or(0);
        let weight_set = rig::export_weight_set(
            rig.skins.first().map(|s| s.mesh.as_str()).unwrap_or("mesh"),
            bone_name,
            &vertices,
            joint_index,
        );
        Ok(json!({
            "report": report,
            "pruned_report": pruned_report,
            "weight_set_bone": bone_name,
            "weight_set_nonzero": weight_set.weights.iter().filter(|w| **w > 0.0).count(),
            "weight_set_max": weight_set.weights.iter().copied().fold(0.0f32, f32::max),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SessionConfig, SessionManager};

    fn manager_with_project() -> SessionManager {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut config = SessionConfig::new(root);
        config.force_fallback_adapter = true;
        let mut manager = SessionManager::new(config).expect("manager");
        manager
            .dispatch(
                "project_open",
                &json!({"path": "projects/examples/fox-dialogue"}),
            )
            .expect("open");
        manager
    }

    #[test]
    fn rig_commands_roundtrip() {
        let mut manager = manager_with_project();
        let inspected = manager
            .dispatch(
                "rig_inspect",
                &json!({"from_asset": true, "character": "fox"}),
            )
            .expect("inspect");
        assert_eq!(inspected["bones"].as_array().unwrap().len(), 24);
        assert_eq!(inspected["health"]["healthy"], true);
        manager
            .dispatch(
                "rig_template",
                &json!({"template": "quadruped", "size": 1.2, "rig": "fox-rig", "character": "fox"}),
            )
            .expect("template");
        let state = manager.dispatch("rig_state", &json!({})).expect("state");
        assert_eq!(state["rigs"][0]["id"], "fox-rig");
        let validated = manager
            .dispatch("rig_validate", &json!({}))
            .expect("validate");
        assert_eq!(validated["valid"], true);
        let exported = manager.dispatch("rig_export", &json!({})).expect("export");
        assert_eq!(exported["format"], "rustmotion-rig");
        let retargeted = manager
            .dispatch(
                "rig_retarget",
                &json!({"clip": "Walk", "frames": 10, "target_template": "quadruped"}),
            )
            .expect("retarget");
        assert!(retargeted["report"]["mapped"].as_array().unwrap().len() >= 10);
        let weights = manager
            .dispatch("rig_weights", &json!({}))
            .expect("weights");
        assert_eq!(weights["report"]["unweighted"], 0);
    }
}
