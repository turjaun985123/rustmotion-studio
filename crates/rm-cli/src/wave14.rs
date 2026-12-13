//! Wave 14 CLI: `rustmotion character` inspect/validate/
//! evaluate/lipsync/health/compress/export/import/preset/
//! template/visemes. JSON-per-line; exit 2 validation.

use std::path::PathBuf;

use clap::Subcommand;
use rm_core::acting;
use rm_core::Project;

use crate::{load_project, log_event, CliError};

#[derive(Subcommand)]
pub enum CharacterCommand {
    /// Acting summary + invariants.
    Inspect {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Validate acting references/ranges.
    Validate {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Evaluate acting at a frame (state/clips/facial/viseme/
    /// gaze/props/crowd/hash).
    Evaluate {
        project: PathBuf,
        #[arg(long, default_value_t = 0)]
        frame: u64,
        #[arg(long)]
        character: Option<String>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Lip-sync diagnostics over the dialogue range.
    Lipsync {
        project: PathBuf,
        #[arg(long)]
        character: Option<String>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Preflight health: viseme coverage, eye-contact ratio.
    Health {
        project: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Compress a scalar track from a JSON keys file
    /// ([{frame, value}]) with measured error report.
    Compress {
        keys: PathBuf,
        #[arg(long, default_value_t = 0.02)]
        tolerance: f32,
        #[arg(long, default_value_t = 12)]
        quantization_bits: u32,
    },
    /// Export acting system JSON.
    Export {
        project: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Import acting JSON into a project (rewrites RON).
    Import {
        project: PathBuf,
        input: PathBuf,
        #[arg(long)]
        scene: Option<usize>,
    },
    /// Print a social-media explainer profile preset.
    Preset {
        #[arg(long, default_value = "fox")]
        character: String,
    },
    /// Print the two-character dialogue template system.
    Template {
        #[arg(long, default_value = "a")]
        character_a: String,
        #[arg(long, default_value = "b")]
        character_b: String,
    },
    /// Speakable units + visemes for text (Bangla + English).
    Visemes { text: String },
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

fn character_id(project: &Project, character: Option<String>) -> Result<String, CliError> {
    character
        .or_else(|| {
            project
                .acting
                .profiles
                .first()
                .map(|profile| profile.character.clone())
        })
        .ok_or_else(|| CliError::validation("project has no acting profiles".to_string()))
}

pub fn cmd_character(command: CharacterCommand) -> Result<(), CliError> {
    match command {
        CharacterCommand::Inspect { project, scene } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            log_event(serde_json::json!({
                "event": "character.inspect",
                "profiles": project.acting.profiles.iter().map(|p| serde_json::json!({
                    "id": p.id, "character": p.character, "rig": p.rig,
                    "gestures": p.gestures.len(), "props": p.props.len(),
                    "facial_channels": p.facial.channels.len(), "lod": p.lod.level,
                })).collect::<Vec<_>>(),
                "crowd_instances": project.acting.crowd_groups.iter().map(|g| g.count).sum::<u32>(),
                "clip_library": project.acting.clip_library.len(),
                "acting_beats": project.acting.acting_beats.len(),
                "invariants": acting::ACTING_INVARIANTS,
            }));
            Ok(())
        }
        CharacterCommand::Validate { project, scene } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            let problems = project.validate_acting();
            log_event(serde_json::json!({
                "event": "character.validate",
                "valid": problems.is_empty(),
                "problems": problems,
            }));
            if problems.is_empty() {
                Ok(())
            } else {
                Err(CliError::validation(problems.join("; ")))
            }
        }
        CharacterCommand::Evaluate {
            project,
            frame,
            character,
            scene,
        } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            let character = character_id(&project, character)?;
            let evaluation = project
                .acting_evaluation(&character, frame)
                .ok_or_else(|| {
                    CliError::validation(format!("no acting profile for '{character}'"))
                })?;
            log_event(serde_json::json!({
                "event": "character.evaluate",
                "evaluation": evaluation,
                "crowd": project.acting_crowd_instances(&character, frame),
                "pose_hash": project.pose_plan(&character, frame).hash(),
            }));
            Ok(())
        }
        CharacterCommand::Lipsync {
            project,
            character,
            scene,
        } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            let character = character_id(&project, character)?;
            let mut sequence: Vec<String> = Vec::new();
            let mut speaking = 0u64;
            let mut jaw_max = 0.0f32;
            let mut eye_contact = 0u64;
            for frame in 0..project.duration_frames {
                if let Some(evaluation) = project.acting_evaluation(&character, frame) {
                    if evaluation.dialogue_state == "speaking" {
                        speaking += 1;
                        jaw_max = jaw_max.max(evaluation.jaw_open);
                        if evaluation.eye_contact {
                            eye_contact += 1;
                        }
                        if sequence.last() != Some(&evaluation.viseme) {
                            sequence.push(evaluation.viseme);
                        }
                    }
                }
            }
            log_event(serde_json::json!({
                "event": "character.lipsync",
                "character": character,
                "speaking_frames": speaking,
                "viseme_sequence": sequence,
                "jaw_max": jaw_max,
                "eye_contact_frames": eye_contact,
            }));
            Ok(())
        }
        CharacterCommand::Health { project, scene } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            let mut health = project.acting_health();
            health["event"] = serde_json::json!("character.health");
            log_event(health);
            Ok(())
        }
        CharacterCommand::Compress {
            keys,
            tolerance,
            quantization_bits,
        } => {
            let text = std::fs::read_to_string(&keys).map_err(|e| CliError::io(e.to_string()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid keys JSON: {e}")))?;
            let keys: Vec<(u64, f32)> = value
                .as_array()
                .map(|array| {
                    array
                        .iter()
                        .filter_map(|entry| {
                            Some((
                                entry.get("frame")?.as_u64()?,
                                entry.get("value")?.as_f64()? as f32,
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if keys.is_empty() {
                return Err(CliError::validation(
                    "keys file must be [{frame, value}]".to_string(),
                ));
            }
            let (compressed, report) =
                acting::compress_scalar_track(&keys, tolerance, quantization_bits);
            log_event(serde_json::json!({
                "event": "character.compress",
                "report": report,
                "keys": compressed.iter().map(|(frame, value)| serde_json::json!({
                    "frame": frame, "value": value,
                })).collect::<Vec<_>>(),
            }));
            Ok(())
        }
        CharacterCommand::Export {
            project,
            output,
            scene,
        } => {
            let (project, _) = load_project(&project)?;
            let project = scene_view(&project, scene)?;
            let exported = acting::export_acting_json(&project.acting);
            match output {
                Some(path) => {
                    std::fs::write(
                        &path,
                        serde_json::to_string_pretty(&exported).unwrap_or_default(),
                    )
                    .map_err(|e| CliError::io(e.to_string()))?;
                    log_event(serde_json::json!({
                        "event": "character.export",
                        "output": path.display().to_string(),
                    }));
                }
                None => log_event(exported),
            }
            Ok(())
        }
        CharacterCommand::Import {
            project: project_path,
            input,
            scene,
        } => {
            let (mut project, project_file) = load_project(&project_path)?;
            let text = std::fs::read_to_string(&input).map_err(|e| CliError::io(e.to_string()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| CliError::validation(format!("invalid acting JSON: {e}")))?;
            let system = acting::import_acting_json(&value).map_err(CliError::validation)?;
            if project.is_multi_scene() {
                let index = scene.unwrap_or(0);
                if index >= project.scenes.len() {
                    return Err(CliError::validation(format!(
                        "scene index {index} out of range"
                    )));
                }
                project.scenes[index].acting = system;
            } else {
                project.acting = system;
            }
            project
                .validate()
                .map_err(|e| CliError::validation(e.to_string()))?;
            let ron = project
                .to_ron()
                .map_err(|e| CliError::validation(e.to_string()))?;
            std::fs::write(&project_file, ron).map_err(|e| CliError::io(e.to_string()))?;
            log_event(serde_json::json!({
                "event": "character.import",
                "profiles": project.acting.profiles.len()
                    + project.scenes.iter().map(|s| s.acting.profiles.len()).sum::<usize>(),
            }));
            Ok(())
        }
        CharacterCommand::Preset { character } => {
            log_event(serde_json::json!({
                "event": "character.preset",
                "profile": acting::social_preset(&character),
            }));
            Ok(())
        }
        CharacterCommand::Template {
            character_a,
            character_b,
        } => {
            log_event(serde_json::json!({
                "event": "character.template",
                "system": acting::dialogue_template_system(&character_a, &character_b),
            }));
            Ok(())
        }
        CharacterCommand::Visemes { text } => {
            let units = acting::speakable_units(&text);
            log_event(serde_json::json!({
                "event": "character.visemes",
                "units": units,
                "visemes": units.iter().map(|u| acting::viseme_for_unit(u)).collect::<Vec<_>>(),
            }));
            Ok(())
        }
    }
}
