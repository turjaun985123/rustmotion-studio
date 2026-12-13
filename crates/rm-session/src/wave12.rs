//! Wave 12 animation commands (RM-1301..1350): unified
//! animation state/evaluate, track/clip/strip/state-machine
//! upserts, parameter setting, events, timeline operations,
//! bake/loop diagnostics, export/import. Mutations build
//! typed bridge `Edit`s (undo/redo, validation-before-commit,
//! audit, journal).

use rm_animation::{
    easing_presets, AnimClip, AnimEvent, AnimLayer, AnimParameter, AnimTrack, AnimationSystem,
    ClipStrip, ParameterKind, StateMachine,
};
use rm_core::animation::{
    animation_diff, export_animation_json, import_animation_json, TimelineOp,
};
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
    fn anim_project(&mut self, session_id: &str, args: &Value) -> SessionResult<Project> {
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

    fn apply_anim_edit(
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

    fn set_system(
        &mut self,
        session_id: &str,
        args: &Value,
        system: AnimationSystem,
        reason: &str,
    ) -> SessionResult<Value> {
        self.apply_anim_edit(
            session_id,
            args,
            Edit::SetAnimation { animation: system },
            reason,
        )
    }

    pub(crate) fn cmd_animation_state(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.anim_project(session_id, args)?;
        let system = &project.animation;
        Ok(json!({
            "counts": {
                "layers": system.layers.len(),
                "tracks": system.layers.iter().map(|l| l.tracks.len()).sum::<usize>(),
                "clips": system.clips.len(),
                "strips": system.strips.len(),
                "state_machines": system.state_machines.len(),
                "parameters": system.parameters.len(),
                "events": system.events.len(),
                "constraints": system.constraints.len(),
                "drivers": system.drivers.len(),
                "procedural": system.procedural.len(),
                "sequences": system.sequences.len(),
                "shots": system.shots.len(),
            },
            "diagnostics": project.validate_animation(),
            "invariants": rm_animation::ANIMATION_INVARIANTS,
            "easing_presets": easing_presets().iter().map(|(name, curve)| json!({"name": name, "bezier": curve})).collect::<Vec<_>>(),
            "system": system,
        }))
    }

    pub(crate) fn cmd_animation_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let system: AnimationSystem = parse(
            args.get("animation")
                .ok_or_else(|| invalid("missing 'animation'"))?,
            "animation system",
        )?;
        self.set_system(session_id, args, system, "animation_set")
    }

    pub(crate) fn cmd_animation_evaluate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.anim_project(session_id, args)?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let values = project.animation_values(frame);
        let pose_plans: Vec<Value> = project
            .characters
            .iter()
            .map(|character| {
                let plan = project.pose_plan(&character.id, frame);
                json!({
                    "character": character.id,
                    "state": plan.state,
                    "blend_weight": plan.blend_weight,
                    "clips": plan.clips,
                    "additive_joints": plan.additive_joints,
                    "pose_hash": format!("{:016x}", plan.hash()),
                })
            })
            .collect();
        let from = arg_u64_opt(args, "events_from").unwrap_or(frame);
        let to = arg_u64_opt(args, "events_to").unwrap_or(frame + 1);
        Ok(json!({
            "frame": frame,
            "values": values,
            "value_hash": format!("{:016x}", project.animation.value_hash(frame, project.fps)),
            "pose_plans": pose_plans,
            "events": project.animation.events_in_range(from, to, project.duration_frames),
            "shot": project.animation.shot_at(frame),
            "parameters": project.animation.parameters.iter().map(|p| json!({
                "name": p.name, "value": p.value_at(frame),
            })).collect::<Vec<_>>(),
            "ducking_gain": project.ducking_gain(frame, -12.0, 5, 10),
        }))
    }

    pub(crate) fn cmd_animation_track_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let track: AnimTrack = parse(
            args.get("track")
                .ok_or_else(|| invalid("missing 'track'"))?,
            "animation track",
        )?;
        let layer_id = arg_str_opt(args, "layer").unwrap_or("base").to_string();
        let project = self.anim_project(session_id, args)?;
        let mut system = project.animation.clone();
        let layer = match system.layers.iter_mut().find(|l| l.id == layer_id) {
            Some(layer) => layer,
            None => {
                system.layers.push(AnimLayer {
                    id: layer_id.clone(),
                    name: layer_id.clone(),
                    ..Default::default()
                });
                system.layers.last_mut().expect("just pushed")
            }
        };
        if let Some(mode) = args.get("mode") {
            layer.mode = parse(mode, "layer mode")?;
        }
        if let Some(weight) = args.get("weight").and_then(|v| v.as_f64()) {
            layer.weight = weight as f32;
        }
        match layer
            .tracks
            .iter_mut()
            .find(|t| t.target == track.target && (track.id.is_empty() || t.id == track.id))
        {
            Some(existing) => *existing = track,
            None => layer.tracks.push(track),
        }
        self.set_system(session_id, args, system, "animation_track_set")
    }

    pub(crate) fn cmd_animation_clip_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.anim_project(session_id, args)?;
        let mut system = project.animation.clone();
        if let Some(clip_value) = args.get("clip") {
            let clip: AnimClip = parse(clip_value, "animation clip")?;
            match system.clips.iter_mut().find(|c| c.id == clip.id) {
                Some(existing) => *existing = clip,
                None => system.clips.push(clip),
            }
        }
        if let Some(strip_value) = args.get("strip") {
            let strip: ClipStrip = parse(strip_value, "clip strip")?;
            match system.strips.iter_mut().find(|s| s.id == strip.id) {
                Some(existing) => *existing = strip,
                None => system.strips.push(strip),
            }
        }
        if args.get("clip").is_none() && args.get("strip").is_none() {
            return Err(invalid("provide 'clip' and/or 'strip'"));
        }
        self.set_system(session_id, args, system, "animation_clip_set")
    }

    pub(crate) fn cmd_animation_state_machine_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let machine: StateMachine = parse(
            args.get("state_machine")
                .ok_or_else(|| invalid("missing 'state_machine'"))?,
            "state machine",
        )?;
        let project = self.anim_project(session_id, args)?;
        let mut system = project.animation.clone();
        match system
            .state_machines
            .iter_mut()
            .find(|m| m.id == machine.id)
        {
            Some(existing) => *existing = machine,
            None => system.state_machines.push(machine),
        }
        if let Some(parameters) = args.get("parameters") {
            let parameters: Vec<AnimParameter> = parse(parameters, "parameters")?;
            for parameter in parameters {
                match system
                    .parameters
                    .iter_mut()
                    .find(|p| p.name == parameter.name)
                {
                    Some(existing) => *existing = parameter,
                    None => system.parameters.push(parameter),
                }
            }
        }
        self.set_system(session_id, args, system, "animation_state_machine_set")
    }

    pub(crate) fn cmd_animation_parameter_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let name = arg_str(args, "name")?.to_string();
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let value = args
            .get("value")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| invalid("missing numeric 'value'"))? as f32;
        // Create the parameter first if needed.
        let project = self.anim_project(session_id, args)?;
        if project.animation.parameter(&name).is_none() {
            let kind: ParameterKind = match args.get("kind") {
                Some(kind) => parse(kind, "parameter kind")?,
                None => ParameterKind::Float,
            };
            let mut system = project.animation.clone();
            system.parameters.push(AnimParameter {
                name: name.clone(),
                kind,
                default_value: 0.0,
                keys: Vec::new(),
                trigger_frames: Vec::new(),
            });
            self.set_system(session_id, args, system, "animation_parameter_create")?;
        }
        self.apply_anim_edit(
            session_id,
            args,
            Edit::SetAnimParameter { name, frame, value },
            "animation_parameter_set",
        )
    }

    pub(crate) fn cmd_animation_event_add(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let event: AnimEvent = parse(
            args.get("event")
                .ok_or_else(|| invalid("missing 'event'"))?,
            "animation event",
        )?;
        let project = self.anim_project(session_id, args)?;
        let mut system = project.animation.clone();
        system.events.push(event);
        system.events.sort_by_key(|e| e.frame);
        self.set_system(session_id, args, system, "animation_event_add")
    }

    pub(crate) fn cmd_animation_timeline_op(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let op: TimelineOp = parse(
            args.get("op").ok_or_else(|| invalid("missing 'op'"))?,
            "timeline operation",
        )?;
        self.apply_anim_edit(
            session_id,
            args,
            Edit::TimelineOp { op },
            "animation_timeline_op",
        )
    }

    pub(crate) fn cmd_animation_bake(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let target = arg_str(args, "target")?;
        let project = self.anim_project(session_id, args)?;
        let track = project
            .animation
            .layers
            .iter()
            .flat_map(|l| l.tracks.iter())
            .find(|t| t.target == target)
            .ok_or_else(|| invalid(format!("no animation track targets '{target}'")))?;
        let fps = arg_u64_opt(args, "fps").unwrap_or(project.fps as u64) as u32;
        let tolerance = args
            .get("tolerance")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as f32;
        let sampled = rm_animation::sample_track(track, fps, tolerance);
        Ok(json!({
            "target": target,
            "source_keys": track.keys.len(),
            "baked_keys": sampled.keys.len(),
            "loop_report": track.loop_report(),
            "track": sampled,
        }))
    }

    pub(crate) fn cmd_animation_export(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.anim_project(session_id, args)?;
        Ok(export_animation_json(&project.animation, project.fps))
    }

    pub(crate) fn cmd_animation_import(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let value = args
            .get("animation")
            .ok_or_else(|| invalid("missing 'animation'"))?;
        let system = import_animation_json(value).map_err(invalid)?;
        if arg_bool(args, "merge", false) {
            let project = self.anim_project(session_id, args)?;
            let diff = animation_diff(&project.animation, &system);
            let mut merged = project.animation.clone();
            merged.layers.extend(system.layers);
            merged.clips.extend(system.clips);
            merged.strips.extend(system.strips);
            merged.state_machines.extend(system.state_machines);
            merged.parameters.extend(system.parameters);
            merged.events.extend(system.events);
            let state = self.set_system(session_id, args, merged, "animation_import")?;
            return Ok(json!({ "state": state, "diff": diff }));
        }
        self.set_system(session_id, args, system, "animation_import")
    }

    pub(crate) fn cmd_animation_diff(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.anim_project(session_id, args)?;
        let other_value = args
            .get("animation")
            .ok_or_else(|| invalid("missing 'animation'"))?;
        let other = import_animation_json(other_value).map_err(invalid)?;
        Ok(json!({
            "diff": animation_diff(&project.animation, &other),
        }))
    }

    pub(crate) fn cmd_animation_pose_hash(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.anim_project(session_id, args)?;
        let from = arg_u64_opt(args, "from_frame").unwrap_or(0);
        let to = arg_u64_opt(args, "to_frame").unwrap_or(project.duration_frames);
        let step = arg_u64_opt(args, "step").unwrap_or(1).max(1);
        let mut hashes = Vec::new();
        let mut frame = from;
        while frame < to {
            hashes.push(json!({
                "frame": frame,
                "value_hash": format!("{:016x}", project.animation.value_hash(frame, project.fps)),
                "pose_hashes": project.characters.iter().map(|c| json!({
                    "character": c.id,
                    "hash": format!("{:016x}", project.pose_plan(&c.id, frame).hash()),
                })).collect::<Vec<_>>(),
            }));
            frame += step;
        }
        Ok(json!({ "hashes": hashes }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SessionConfig, SessionManager};

    fn manager_with_project() -> (SessionManager, std::path::PathBuf) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut config = SessionConfig::new(root.clone());
        config.force_fallback_adapter = true;
        let mut manager = SessionManager::new(config).expect("manager");
        manager
            .dispatch(
                "project_open",
                &json!({"path": "projects/examples/fox-dialogue"}),
            )
            .expect("open");
        (manager, root)
    }

    #[test]
    fn animation_commands_roundtrip() {
        let (mut manager, _root) = manager_with_project();
        let state = manager
            .dispatch("animation_state", &json!({}))
            .expect("state");
        assert_eq!(state["counts"]["layers"], 0);
        manager
            .dispatch(
                "animation_track_set",
                &json!({
                    "layer": "base",
                    "track": {
                        "target": "camera.fov_degrees",
                        "keys": [
                            {"time": 0.0, "value": {"Scalar": 45.0}},
                            {"time": 2.0, "value": {"Scalar": 30.0}}
                        ]
                    }
                }),
            )
            .expect("track set");
        let evaluated = manager
            .dispatch("animation_evaluate", &json!({"frame": 30}))
            .expect("evaluate");
        assert_eq!(evaluated["values"]["camera.fov_degrees"]["Scalar"], 37.5);
        manager
            .dispatch(
                "animation_parameter_set",
                &json!({"name": "speed", "frame": 31, "value": 1.0}),
            )
            .expect("parameter");
        let exported = manager
            .dispatch("animation_export", &json!({}))
            .expect("export");
        assert_eq!(exported["format"], "rustmotion-animation");
        let baked = manager
            .dispatch(
                "animation_bake",
                &json!({"target": "camera.fov_degrees", "tolerance": 0.01}),
            )
            .expect("bake");
        assert!(baked["baked_keys"].as_u64().unwrap() >= 2);
    }
}
