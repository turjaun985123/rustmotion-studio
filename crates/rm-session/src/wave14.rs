//! Wave 14 character acting commands (RM-1401..1450):
//! state/inspect/validate/evaluate, profile/gesture/dialogue
//! blocking mutations via typed bridge edits, lip-sync,
//! crowd, clip library, compression, export/import, health.

use rm_core::acting::{
    self, ActingBeat, CharacterActingSystem, CharacterProfile, CrowdGroup, GestureAssignment,
};
use rm_core::Project;
use rm_editor_bridge::Edit;
use serde_json::{json, Value};

use crate::{
    arg_str, arg_str_opt, arg_u64_opt, invalid, SessionManager, SessionResult, StructuredError,
};

fn parse<T: serde::de::DeserializeOwned>(value: &Value, what: &str) -> SessionResult<T> {
    serde_json::from_value(value.clone()).map_err(|e| invalid(format!("invalid {what}: {e}")))
}

impl SessionManager {
    fn acting_project(&mut self, session_id: &str, args: &Value) -> SessionResult<Project> {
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

    fn apply_acting_edit(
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
            .map_err(StructuredError::from)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(session_id, "state_changed", json!({ "reason": reason }));
        Ok(value)
    }

    fn acting_character(&self, project: &Project, args: &Value) -> SessionResult<String> {
        if let Some(character) = arg_str_opt(args, "character") {
            return Ok(character.to_string());
        }
        project
            .acting
            .profiles
            .first()
            .map(|profile| profile.character.clone())
            .ok_or_else(|| invalid("project has no acting profiles; use character_set first"))
    }

    pub(crate) fn cmd_character_state(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        Ok(json!({
            "schema_version": project.acting.schema_version,
            "profiles": project.acting.profiles.iter().map(|profile| json!({
                "id": profile.id,
                "character": profile.character,
                "rig": profile.rig,
                "locomotion": profile.locomotion.as_ref().map(|loco| json!({
                    "idle": loco.idle_clip, "walk": loco.walk_clip, "run": loco.run_clip,
                    "root_motion": format!("{:?}", loco.root_motion),
                })),
                "blend_samples": profile.blend_space.as_ref().map(|s| s.samples.len()).unwrap_or(0),
                "gestures": profile.gestures.len(),
                "anchors": profile.anchors.len(),
                "props": profile.props.len(),
                "facial_channels": profile.facial.channels.len(),
                "emotions": profile.emotions.len(),
                "lod": profile.lod.level,
            })).collect::<Vec<_>>(),
            "crowd_groups": project.acting.crowd_groups.len(),
            "crowd_instances": project.acting.crowd_groups.iter().map(|g| g.count).sum::<u32>(),
            "clip_library": project.acting.clip_library.len(),
            "retarget_profiles": project.acting.retarget_profiles.len(),
            "acting_beats": project.acting.acting_beats.len(),
            "notes": project.acting.notes.len(),
            "invariants": acting::ACTING_INVARIANTS,
        }))
    }

    pub(crate) fn cmd_character_inspect(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        let character = self.acting_character(&project, args)?;
        let frame = arg_u64_opt(args, "frame").unwrap_or(0);
        let evaluation = project
            .acting_evaluation(&character, frame)
            .ok_or_else(|| invalid(format!("no acting profile for character '{character}'")))?;
        Ok(json!({
            "character": character,
            "frame": frame,
            "evaluation": evaluation,
            "crowd": project.acting_crowd_instances(&character, frame),
            "pose_plan": project.pose_plan(&character, frame),
        }))
    }

    pub(crate) fn cmd_character_validate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        let problems = project.validate_acting();
        Ok(json!({ "valid": problems.is_empty(), "problems": problems }))
    }

    pub(crate) fn cmd_character_evaluate(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.cmd_character_inspect(session_id, args)
    }

    pub(crate) fn cmd_character_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let system: CharacterActingSystem = match args.get("acting") {
            Some(value) => parse(value, "acting system")?,
            None => parse(args, "acting system")?,
        };
        self.apply_acting_edit(
            session_id,
            args,
            Edit::SetActing {
                acting: Box::new(system),
            },
            "character_set",
        )
    }

    pub(crate) fn cmd_character_profile_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let profile: CharacterProfile = match args.get("profile") {
            Some(value) => parse(value, "character profile")?,
            None => {
                let character = arg_str(args, "character")?;
                if args
                    .get("preset")
                    .and_then(Value::as_str)
                    .map(|preset| preset == "social")
                    .unwrap_or(false)
                {
                    acting::social_preset(character)
                } else {
                    let mut profile =
                        CharacterProfile::new(&format!("{character}-acting"), character);
                    profile.facial.channels = acting::default_facial_channels();
                    profile.facial.expression_presets = acting::default_expression_presets();
                    profile
                }
            }
        };
        self.apply_acting_edit(
            session_id,
            args,
            Edit::UpsertCharacterProfile {
                profile: Box::new(profile),
            },
            "character_profile_set",
        )
    }

    pub(crate) fn cmd_character_profile_delete(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let id = arg_str(args, "id")?.to_string();
        self.apply_acting_edit(
            session_id,
            args,
            Edit::DeleteCharacterProfile { id },
            "character_profile_delete",
        )
    }

    pub(crate) fn cmd_character_gesture_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.acting_project(session_id, args)?;
        let character = self.acting_character(&project, args)?;
        let mut profile = project
            .acting_profile(&character)
            .cloned()
            .ok_or_else(|| invalid(format!("no acting profile for '{character}'")))?;
        let gesture: GestureAssignment = match args.get("gesture") {
            Some(value) => parse(value, "gesture")?,
            None => GestureAssignment {
                id: arg_str_opt(args, "id").unwrap_or("gesture").to_string(),
                kind: arg_str_opt(args, "kind").unwrap_or("explain").to_string(),
                clip: arg_str_opt(args, "clip").map(str::to_string),
                start_frame: arg_u64_opt(args, "start_frame").unwrap_or(0),
                duration_frames: arg_u64_opt(args, "duration_frames").unwrap_or(60),
                weight: args.get("weight").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                bones: Vec::new(),
                trigger: "manual".to_string(),
            },
        };
        match profile.gestures.iter_mut().find(|g| g.id == gesture.id) {
            Some(existing) => *existing = gesture,
            None => profile.gestures.push(gesture),
        }
        self.apply_acting_edit(
            session_id,
            args,
            Edit::UpsertCharacterProfile {
                profile: Box::new(profile),
            },
            "character_gesture_set",
        )
    }

    pub(crate) fn cmd_character_dialogue_block(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        // Dialogue blocking: beats + auto viseme/gesture flags
        // for a character (RM-1430/RM-1416).
        let project = self.acting_project(session_id, args)?;
        let character = self.acting_character(&project, args)?;
        let mut profile = project
            .acting_profile(&character)
            .cloned()
            .unwrap_or_else(|| CharacterProfile::new(&format!("{character}-acting"), &character));
        profile.dialogue.auto_visemes = true;
        profile.dialogue.auto_gestures = true;
        if let Some(kinds) = args.get("gesture_kinds").and_then(Value::as_array) {
            profile.dialogue.gesture_kinds = kinds
                .iter()
                .filter_map(|kind| kind.as_str().map(str::to_string))
                .collect();
        }
        let mut system = project.acting.clone();
        match system.profiles.iter_mut().find(|p| p.id == profile.id) {
            Some(existing) => *existing = profile,
            None => system.profiles.push(profile),
        }
        for line in project
            .dialogue
            .iter()
            .filter(|line| line.character.as_deref() == Some(character.as_str()))
        {
            let beat = ActingBeat {
                id: format!("dialogue-{}-{}", character, line.start_frame),
                kind: "emphasis".to_string(),
                character: character.clone(),
                frame: line.start_frame,
                duration_frames: line.duration_frames,
                label: line.text.chars().take(48).collect(),
                target: None,
            };
            match system.acting_beats.iter_mut().find(|b| b.id == beat.id) {
                Some(existing) => *existing = beat,
                None => system.acting_beats.push(beat),
            }
        }
        self.apply_acting_edit(
            session_id,
            args,
            Edit::SetActing {
                acting: Box::new(system),
            },
            "character_dialogue_block",
        )
    }

    pub(crate) fn cmd_character_lipsync(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        let character = self.acting_character(&project, args)?;
        let from = arg_u64_opt(args, "from_frame").unwrap_or(0);
        let to = arg_u64_opt(args, "to_frame")
            .unwrap_or(project.duration_frames)
            .min(project.duration_frames);
        let mut frames = Vec::new();
        let mut visemes = Vec::new();
        for frame in from..to {
            if let Some(evaluation) = project.acting_evaluation(&character, frame) {
                if evaluation.dialogue_state == "speaking" {
                    if visemes.last() != Some(&evaluation.viseme) {
                        visemes.push(evaluation.viseme.clone());
                    }
                    frames.push(json!({
                        "frame": frame,
                        "viseme": evaluation.viseme,
                        "jaw_open": evaluation.jaw_open,
                        "blink": evaluation.blink,
                        "eye_contact": evaluation.eye_contact,
                    }));
                }
            }
        }
        Ok(json!({
            "character": character,
            "speaking_frames": frames.len(),
            "viseme_sequence": visemes,
            "frames": frames,
        }))
    }

    pub(crate) fn cmd_character_crowd_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let groups: Vec<CrowdGroup> = match args.get("groups") {
            Some(value) => parse(value, "crowd groups")?,
            None => vec![parse(args, "crowd group")?],
        };
        self.apply_acting_edit(
            session_id,
            args,
            Edit::SetCrowdGroups { groups },
            "character_crowd_set",
        )
    }

    pub(crate) fn cmd_character_clip_library(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        let query = arg_str_opt(args, "query").unwrap_or("").to_lowercase();
        let tag = arg_str_opt(args, "tag").unwrap_or("").to_lowercase();
        let entries: Vec<Value> = project
            .acting
            .clip_library
            .iter()
            .filter(|entry| {
                (query.is_empty()
                    || entry.name.to_lowercase().contains(&query)
                    || entry.clip.to_lowercase().contains(&query)
                    || entry.category.to_lowercase().contains(&query))
                    && (tag.is_empty() || entry.tags.iter().any(|t| t.to_lowercase() == tag))
            })
            .map(|entry| serde_json::to_value(entry).unwrap_or(Value::Null))
            .collect();
        Ok(json!({ "count": entries.len(), "entries": entries }))
    }

    pub(crate) fn cmd_character_compress(
        &mut self,
        _session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let keys: Vec<(u64, f32)> = args
            .get("keys")
            .and_then(Value::as_array)
            .map(|array| {
                array
                    .iter()
                    .filter_map(|entry| {
                        let frame = entry.get("frame")?.as_u64()?;
                        let value = entry.get("value")?.as_f64()? as f32;
                        Some((frame, value))
                    })
                    .collect()
            })
            .unwrap_or_default();
        if keys.is_empty() {
            return Err(invalid("character_compress needs keys [{frame, value}]"));
        }
        let tolerance = args
            .get("tolerance")
            .and_then(Value::as_f64)
            .unwrap_or(0.02) as f32;
        let bits = arg_u64_opt(args, "quantization_bits").unwrap_or(12) as u32;
        let (compressed, report) = acting::compress_scalar_track(&keys, tolerance, bits);
        Ok(json!({
            "report": report,
            "keys": compressed.iter().map(|(frame, value)| json!({
                "frame": frame, "value": value,
            })).collect::<Vec<_>>(),
        }))
    }

    pub(crate) fn cmd_character_export(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        Ok(acting::export_acting_json(&project.acting))
    }

    pub(crate) fn cmd_character_import(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let value = args.get("export").cloned().unwrap_or_else(|| args.clone());
        let system = acting::import_acting_json(&value).map_err(invalid)?;
        self.apply_acting_edit(
            session_id,
            args,
            Edit::SetActing {
                acting: Box::new(system),
            },
            "character_import",
        )
    }

    pub(crate) fn cmd_character_health(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.acting_project(session_id, args)?;
        Ok(project.acting_health())
    }

    pub(crate) fn cmd_character_template(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let a = arg_str(args, "character_a")?;
        let b = arg_str(args, "character_b")?;
        let system = acting::dialogue_template_system(a, b);
        self.apply_acting_edit(
            session_id,
            args,
            Edit::SetActing {
                acting: Box::new(system),
            },
            "character_template",
        )
    }
}
