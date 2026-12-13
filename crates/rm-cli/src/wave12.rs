//! Wave 12 CLI surfaces: `rustmotion anim` inspection,
//! evaluation, events, validation, pose hashes, bake,
//! export/import, glTF clip import, easing presets.
//! JSON-per-line output; exit 2 validation, 4 I/O.

use std::path::PathBuf;

use clap::Subcommand;
use rm_character::Model;
use rm_core::animation::{export_animation_json, import_animation_json};
use rm_core::Project;

use crate::{load_project, log_event, CliError};

#[derive(Subcommand)]
pub enum AnimCommand {
    /// Animation system summary, diagnostics, invariants and
    /// the full system JSON for a project (scene optional).
    Inspect {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Evaluated animation values, pose plans, events, shot
    /// and parameters at one frame (deterministic).
    Evaluate {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Animation events in a frame range [from, to).
    Events {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        from: u64,
        #[arg(long)]
        to: Option<u64>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Validate the animation system (structural + references).
    Validate {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Deterministic value/pose hashes over a frame range.
    PoseHash {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        from: u64,
        #[arg(long)]
        to: Option<u64>,
        #[arg(long, default_value_t = 1)]
        step: u64,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Export the animation system as portable JSON.
    Export {
        project: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Import animation JSON into a project file (rewrites the
    /// project RON in place; --merge appends instead).
    Import {
        project: PathBuf,
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        merge: bool,
    },
    /// Bake/sample one track to dense keys with tolerance
    /// reduction; includes the loop continuity report.
    Bake {
        project: PathBuf,
        #[arg(long)]
        target: String,
        #[arg(long)]
        fps: Option<u32>,
        #[arg(long, default_value_t = 0.0)]
        tolerance: f32,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Import a glTF/GLB clip as unified animation tracks.
    ImportGltf {
        model: PathBuf,
        #[arg(long)]
        clip: String,
        #[arg(long, default_value = "character")]
        owner: String,
        #[arg(long, default_value_t = 30)]
        fps: u32,
    },
    /// Built-in easing curve presets.
    Presets,
}

fn scene_view(project: &Project, scene: Option<usize>) -> Result<Project, CliError> {
    if project.is_multi_scene() {
        let index = scene.unwrap_or(0);
        if index >= project.scenes.len() {
            return Err(CliError::validation(format!(
                "scene index {index} out of range ({} scenes)",
                project.scenes.len()
            )));
        }
        Ok(project.materialize_scene(index))
    } else {
        Ok(project.clone())
    }
}

pub fn cmd_anim(command: AnimCommand) -> Result<(), CliError> {
    match command {
        AnimCommand::Presets => {
            log_event(serde_json::json!({
                "event": "anim.presets",
                "easing_presets": rm_animation::easing_presets().iter()
                    .map(|(name, curve)| serde_json::json!({"name": name, "bezier": curve}))
                    .collect::<Vec<_>>(),
                "invariants": rm_animation::ANIMATION_INVARIANTS,
            }));
            Ok(())
        }
        AnimCommand::Inspect { project, scene } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let system = &view.animation;
            log_event(serde_json::json!({
                "event": "anim.inspect",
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
                "diagnostics": view.validate_animation(),
                "system": system,
            }));
            Ok(())
        }
        AnimCommand::Evaluate {
            project,
            frame,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            log_event(serde_json::json!({
                "event": "anim.evaluate",
                "frame": frame,
                "values": view.animation_values(frame),
                "value_hash": format!("{:016x}", view.animation.value_hash(frame, view.fps)),
                "pose_plans": view.characters.iter().map(|c| {
                    let plan = view.pose_plan(&c.id, frame);
                    serde_json::json!({
                        "character": c.id,
                        "state": plan.state,
                        "blend_weight": plan.blend_weight,
                        "clips": plan.clips,
                        "additive_joints": plan.additive_joints,
                        "pose_hash": format!("{:016x}", plan.hash()),
                    })
                }).collect::<Vec<_>>(),
                "events": view.animation.events_in_range(frame, frame + 1, view.duration_frames),
                "shot": view.animation.shot_at(frame),
                "parameters": view.animation.parameters.iter().map(|p| serde_json::json!({
                    "name": p.name, "value": p.value_at(frame),
                })).collect::<Vec<_>>(),
                "ducking_gain": view.ducking_gain(frame, -12.0, 5, 10),
            }));
            Ok(())
        }
        AnimCommand::Events {
            project,
            from,
            to,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let to = to.unwrap_or(view.duration_frames);
            log_event(serde_json::json!({
                "event": "anim.events",
                "from": from,
                "to": to,
                "events": view.animation.events_in_range(from, to, view.duration_frames),
            }));
            Ok(())
        }
        AnimCommand::Validate { project, scene } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let diagnostics = view.validate_animation();
            log_event(serde_json::json!({
                "event": "anim.validate",
                "valid": diagnostics.is_empty(),
                "diagnostics": diagnostics,
            }));
            if diagnostics.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(
                    "animation validation failed (see diagnostics)".to_string(),
                ))
            }
        }
        AnimCommand::PoseHash {
            project,
            from,
            to,
            step,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let to = to.unwrap_or(view.duration_frames);
            let step = step.max(1);
            let mut hashes = Vec::new();
            let mut frame = from;
            while frame < to {
                hashes.push(serde_json::json!({
                    "frame": frame,
                    "value_hash": format!("{:016x}", view.animation.value_hash(frame, view.fps)),
                    "pose_hashes": view.characters.iter().map(|c| serde_json::json!({
                        "character": c.id,
                        "hash": format!("{:016x}", view.pose_plan(&c.id, frame).hash()),
                    })).collect::<Vec<_>>(),
                }));
                frame += step;
            }
            log_event(serde_json::json!({
                "event": "anim.pose_hash",
                "hashes": hashes,
            }));
            Ok(())
        }
        AnimCommand::Export {
            project,
            output,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let exported = export_animation_json(&view.animation, view.fps);
            match output {
                Some(path) => {
                    let text = serde_json::to_string_pretty(&exported)
                        .map_err(|e| CliError::io(e.to_string()))?;
                    std::fs::write(&path, text).map_err(|e| CliError::io(e.to_string()))?;
                    log_event(serde_json::json!({
                        "event": "anim.export",
                        "output": path,
                    }));
                }
                None => log_event(exported),
            }
            Ok(())
        }
        AnimCommand::Import {
            project: project_path,
            input,
            merge,
        } => {
            let (mut project, file) = load_project(&project_path)?;
            let text = std::fs::read_to_string(&input).map_err(|e| CliError::io(e.to_string()))?;
            let value: serde_json::Value =
                serde_json::from_str(&text).map_err(|e| CliError::validation(e.to_string()))?;
            let system = import_animation_json(&value).map_err(CliError::validation)?;
            if project.is_multi_scene() {
                return Err(CliError::validation(
                    "anim import targets single-scene projects; use session animation_import with a scene index for multi-scene".to_string(),
                ));
            }
            if merge {
                project.animation.layers.extend(system.layers);
                project.animation.clips.extend(system.clips);
                project.animation.strips.extend(system.strips);
                project
                    .animation
                    .state_machines
                    .extend(system.state_machines);
                project.animation.parameters.extend(system.parameters);
                project.animation.events.extend(system.events);
            } else {
                project.animation = system;
            }
            project
                .validate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            let ron = project.to_ron().map_err(|e| CliError::io(e.to_string()))?;
            std::fs::write(&file, ron).map_err(|e| CliError::io(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "anim.import",
                "project": file,
                "merge": merge,
            }));
            Ok(())
        }
        AnimCommand::Bake {
            project,
            target,
            fps,
            tolerance,
            scene,
        } => {
            let (project, _file) = load_project(&project)?;
            let view = scene_view(&project, scene)?;
            let track = view
                .animation
                .layers
                .iter()
                .flat_map(|l| l.tracks.iter())
                .find(|t| t.target == target)
                .ok_or_else(|| {
                    CliError::validation(format!("no animation track targets '{target}'"))
                })?;
            let sampled = rm_animation::sample_track(track, fps.unwrap_or(view.fps), tolerance);
            log_event(serde_json::json!({
                "event": "anim.bake",
                "target": target,
                "source_keys": track.keys.len(),
                "baked_keys": sampled.keys.len(),
                "loop_report": track.loop_report(),
                "track": sampled,
            }));
            Ok(())
        }
        AnimCommand::ImportGltf {
            model,
            clip,
            owner,
            fps,
        } => {
            let model = Model::load(&model).map_err(|e| CliError::validation(e.to_string()))?;
            let imported = model.clip_to_anim_clip(&clip, &owner, fps).ok_or_else(|| {
                CliError::validation(format!(
                    "clip '{clip}' not found (available: {})",
                    model
                        .clips
                        .iter()
                        .map(|c| c.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            })?;
            log_event(serde_json::json!({
                "event": "anim.import_gltf",
                "clip": imported,
            }));
            Ok(())
        }
    }
}
